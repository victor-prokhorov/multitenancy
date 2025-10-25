# Database Migration Guide - Enterprise Edition

## Architecture Overview

**Pattern**: Kubernetes-native pre-deployment Job with PostgreSQL advisory locks

```
CI/CD Pipeline
  ├─ Build & Push Image to ECR
  ├─ Run Migration Job (Kubernetes Job) ← BLOCKS deployment
  │   └─ PostgreSQL Advisory Lock (prevents concurrent migrations)
  └─ Deploy 100 pods (only if migration succeeds)
```

## Key Technical Decisions

### 1. PostgreSQL Advisory Locks (Not Application-Level Locking)

**Why**: With 100 pods, multiple migration processes could start simultaneously during deployment.

**How it works**:
```rust
// Lock ID: 1234567890 (shared across all migration processes)
SELECT pg_advisory_lock(1234567890);  // Blocks until lock available
// Run migrations...
SELECT pg_advisory_unlock(1234567890);
```

**Benefits**:
- Database-level coordination (no external service needed)
- Automatic release on connection close (crash-safe)
- First process runs migration, others wait and skip (already applied)

### 2. SHA-256 Hash Validation (Not `DefaultHasher`)

**Why**: Detect if migration SQL was modified after being applied.

**Before** (BROKEN):
```rust
DefaultHasher::new()  // ❌ Not stable across Rust versions/platforms
```

**After** (FIXED):
```rust
Sha256::new()  // ✅ Cryptographically secure, stable hash
```

**Impact**: Migration hash for `initial_schema.sql` changes if SQL content changes → system rejects re-run.

### 3. Pre-Deployment Job (Not Init Container)

**Why init containers don't work at 100 pod scale**:
- 100 pods × 1 migration per pod = 100 concurrent migration attempts
- Even with advisory locks, 100 database connections wasted waiting
- Slower pod startup (every pod waits for migration)

**Why pre-deployment Job is better**:
- Single Job runs once per deployment
- 100 pods only start after migration completes
- Clean separation: migration = Job, app = Deployment
- Better observability (dedicated Job logs)

### 4. Rolling Update Strategy for 100 Pods

**Configuration**:
```yaml
strategy:
  type: RollingUpdate
  rollingUpdate:
    maxSurge: 25%        # +25 pods during rollout (max 125 total)
    maxUnavailable: 0    # Never drop below 100 ready pods
```

**Math**:
- Start with 100 pods
- Create 25 new pods (125 total)
- When new pods ready → terminate 25 old pods (back to 100)
- Repeat until all 100 pods updated

**Why 25% surge**:
- Fast rollout (~4 batches of 25 pods)
- Acceptable resource overhead (25% extra capacity)
- Zero downtime (always ≥100 pods ready)

### 5. Graceful Shutdown (60s Termination Grace Period)

**Problem**: When pod terminates, in-flight HTTP requests get killed.

**Solution**:
```yaml
terminationGracePeriodSeconds: 60
lifecycle:
  preStop:
    exec:
      command: ["/bin/sh", "-c", "sleep 15"]
```

**Timeline**:
```
t=0s:  Kubernetes sends SIGTERM
       preStop hook: sleep 15s (load balancer deregisters pod)

t=15s: Application receives SIGTERM
       Stops accepting new requests
       Finishes in-flight requests

t=60s: SIGKILL if still running (force kill)
```

### 6. Health Check Probes (Now ENABLED)

**Startup Probe** (allows 60s for database connection pool):
```yaml
startupProbe:
  failureThreshold: 12
  periodSeconds: 5
  # 12 × 5s = 60s max startup time
```

**Readiness Probe** (traffic routing):
```yaml
readinessProbe:
  periodSeconds: 5
  # Pod receives traffic only when /health returns 200
```

**Liveness Probe** (crash detection):
```yaml
livenessProbe:
  periodSeconds: 10
  failureThreshold: 3
  # Kill pod if /health fails 3 times (30s)
```

## Migration Execution Flow

```
1. Jenkins triggers deployment (commit a1b2c3d)
   │
2. Build image → public.ecr.aws/a5z7b1k9/purchase-api:a1b2c3d
   │
3. Create migration Job: purchase-api-migration-a1b2c3d
   │
   ├─ Job starts pod
   │   │
   │   ├─ Acquire advisory lock (pg_advisory_lock)
   │   │   └─ If locked → WAIT (other migration in progress)
   │   │
   │   ├─ For each migration:
   │   │   ├─ Hash SQL with SHA-256
   │   │   ├─ Check if hash exists in migrations table
   │   │   └─ If not exist:
   │   │       ├─ BEGIN transaction
   │   │       ├─ Execute SQL
   │   │       ├─ INSERT INTO migrations (name, hash)
   │   │       └─ COMMIT
   │   │
   │   └─ Release advisory lock
   │
4. Wait for Job completion (timeout: 30 minutes)
   │
5. If Job succeeds:
   │   ├─ kubectl set image deployment/purchase-api-full ...
   │   └─ Rolling update (25 pods at a time)
   │
6. If Job fails:
   └─ ABORT deployment (old version keeps running)
```

## Database Connection Pooling at Scale

**Critical Issue**: 100 pods × 5 connections = 500 connections

**RDS Limits**:
- `db.t3.micro`: ~87 max connections ❌
- `db.t3.small`: ~215 max connections ❌
- `db.t3.medium`: ~430 max connections ❌
- `db.t3.large`: ~961 max connections ✅

**Solutions**:

**Option 1**: Upgrade RDS instance class
```hcl
instance_class = "db.t3.large"
```

**Option 2**: Reduce connections per pod
```rust
PgPoolOptions::new()
    .max_connections(2)  // 100 × 2 = 200 connections
```

**Option 3**: RDS Proxy (best for enterprise)
- Connection pooling across all pods
- ~10-15 actual database connections
- Automatic failover, IAM auth

## Adding New Migrations

**1. Create SQL file**:
```bash
# services/purchase-service/migrations/008_add_feature.sql
CREATE TABLE IF NOT EXISTS feature (
    id UUID PRIMARY KEY,
    name VARCHAR(255) NOT NULL
);
```

**2. Add to code**:
```rust
// services/purchase-service/src/migrations.rs
run_migration(
    pool,
    "add_feature",
    include_str!("../migrations/008_add_feature.sql"),
).await?;
```

**3. Commit and push**:
```bash
git add . && git commit -m "Add feature table" && git push
# Jenkins automatically runs migration → deploys app
```

## Rollback Strategy

**Application Rollback** (instant):
```bash
kubectl rollout undo deployment/purchase-api-full -n production
```

**Database Rollback** (manual):
- Create reverse migration SQL
- Add to migrations.rs
- Deploy normally

**⚠️ WARNING**: No automated database rollbacks. Plan schema changes to be backward-compatible.

## Troubleshooting

### Migration hangs (>5 min, no logs)

**Cause**: Waiting for advisory lock

**Fix**:
```sql
-- Find lock holder
SELECT pid, application_name, state
FROM pg_stat_activity
WHERE pid IN (
    SELECT pid FROM pg_locks WHERE locktype = 'advisory' AND objid = 1234567890
);

-- Kill stale lock
SELECT pg_terminate_backend(12345);  -- Replace with actual PID
```

### "InconsistentSchema" error

**Cause**: Migration SQL was modified after being applied

**Fix**: Don't modify applied migrations. Create new migration instead.

### Out of database connections

**Cause**: 100 pods × 5 connections > RDS max connections

**Fix**: Upgrade RDS to `db.t3.large` or use RDS Proxy

## Production Checklist

- [ ] RDS upgraded to `db.t3.large` or larger
- [ ] RDS Multi-AZ enabled
- [ ] Database credentials in Kubernetes Secret (not hardcoded)
- [ ] External Secrets Operator configured
- [ ] Pod anti-affinity configured (spread across nodes)
- [ ] Prometheus alerts for migration failures
- [ ] Tested rollback procedure in staging

## Key Files

| File | Purpose |
|------|---------|
| `deployment-db-migration.yaml` | Migration Job definition |
| `src/migrations.rs` | Migration logic with advisory locks |
| `migrations/*.sql` | Migration SQL files |
| `Jenkinsfile` | CI/CD pipeline orchestration |
| `deployment-full.yaml` | 100-pod deployment config |
