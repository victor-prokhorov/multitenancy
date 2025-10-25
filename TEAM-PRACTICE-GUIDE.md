# Team Practice Guide - Production-Ready Pipeline (Cost-Optimized)

## Current Configuration (Learning Mode)

**Scale**: 4 pods (cost-effective for practice)
**Database**: db.t3.micro (sufficient for 20 connections)
**All production practices**: ENABLED ✅

This setup allows your team to practice enterprise deployment patterns without enterprise costs.

## Infrastructure Costs (Current Setup)

```
RDS db.t3.micro:        ~$15/month
4 Kubernetes pods:      ~$20/month (depends on node size)
ECR storage:            ~$1/month
Total:                  ~$36/month
```

**Scaling to production (100 pods)**:
```
RDS db.t3.large:        ~$140/month
100 Kubernetes pods:    ~$500/month
Total:                  ~$640/month
```

## What Your Team Can Practice

### 1. **Safe Deployments** (No Downtime)

**Practice scenario**: Deploy a code change

```bash
# Make a small change
echo "// Updated" >> services/purchase-service/src/main.rs

# Commit and push
git add .
git commit -m "Practice: Minor update"
git push origin main

# Watch Jenkins deploy with zero downtime
# - Migration runs first
# - 4 pods rolling update (1 new pod at a time)
# - Health checks ensure traffic only to ready pods
```

**What to observe**:
- Migration Job completes before deployment
- Rolling update: 5 pods max (4 old + 1 new)
- Old pods stay up until new pods are ready
- No 502 errors (graceful shutdown)

### 2. **Database Migrations** (Race Condition Prevention)

**Practice scenario**: Add a new table

```bash
# Create migration
cat > services/purchase-service/migrations/008_practice.sql << 'EOF'
CREATE TABLE IF NOT EXISTS practice_table (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
EOF

# Add to code
# Edit src/migrations.rs:
run_migration(
    pool,
    "practice_table",
    include_str!("../migrations/008_practice.sql"),
).await?;

# Deploy
git add . && git commit -m "Practice: Add table" && git push
```

**What to observe**:
- PostgreSQL advisory lock acquired
- Migration runs exactly once (even with 4 pods starting)
- SHA-256 hash stored in migrations table
- Deployment only proceeds if migration succeeds

**Experiment**: Start 2 deployments simultaneously → only 1 migration runs

### 3. **Rollback Procedures** (Disaster Recovery)

**Practice scenario**: Deploy bad code, then rollback

```bash
# Deploy "broken" code (simulate error)
# ... make changes, commit, push ...

# Watch deployment
kubectl get pods -n production -w

# If something goes wrong, rollback immediately
kubectl rollout undo deployment/purchase-api-full -n production

# Verify rollback
kubectl rollout status deployment/purchase-api-full -n production
```

**What to observe**:
- Old revision still running (zero downtime)
- Rollback happens in ~1-2 minutes
- Database schema stays (no auto-rollback)

### 4. **Health Check Behavior** (Automatic Recovery)

**Practice scenario**: Kill a pod, watch Kubernetes recover

```bash
# Get pod name
POD=$(kubectl get pods -n production -l app=purchase-api,mode=full -o jsonpath='{.items[0].metadata.name}')

# Kill pod
kubectl delete pod $POD -n production

# Watch recovery
kubectl get pods -n production -w
```

**What to observe**:
- Kubernetes starts new pod immediately
- Startup probe allows 60s for database connection
- Readiness probe prevents traffic until /health returns 200
- Liveness probe kills pod if /health fails 3 times

### 5. **Graceful Shutdown** (No Request Loss)

**Practice scenario**: Deploy while sending traffic

```bash
# Terminal 1: Send continuous requests
while true; do
  curl http://YOUR_INGRESS/full/health
  sleep 0.5
done

# Terminal 2: Deploy new version
git commit --allow-empty -m "Practice: Graceful shutdown test"
git push
```

**What to observe**:
- No connection errors during deployment
- Pods sleep 15s before shutting down (load balancer deregister)
- In-flight requests complete within 60s grace period

### 6. **Observability** (Monitoring Deployments)

**Practice viewing logs and metrics**:

```bash
# Migration logs
kubectl logs -n production -l component=migration --tail=50

# Application logs (all pods)
kubectl logs -n production -l app=purchase-api,mode=full --tail=20 --prefix=true

# Pod status
kubectl get pods -n production -l app=purchase-api

# Deployment history
kubectl rollout history deployment/purchase-api-full -n production

# Check specific revision
kubectl rollout history deployment/purchase-api-full -n production --revision=3
```

## Practice Exercises for Team

### Exercise 1: Add a Column (Backward-Compatible)

**Goal**: Practice safe schema changes

```sql
-- migrations/009_add_user_status.sql
ALTER TABLE public.users
ADD COLUMN IF NOT EXISTS status VARCHAR(50) NOT NULL DEFAULT 'active';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_users_status ON public.users(status);
```

**Why it's safe**:
- `IF NOT EXISTS` = idempotent
- `DEFAULT 'active'` = old code still works
- `CONCURRENTLY` = no table lock

### Exercise 2: Simulate Migration Failure

**Goal**: Understand failure recovery

```sql
-- migrations/010_intentional_error.sql
-- This will fail (table already exists without IF NOT EXISTS)
CREATE TABLE users (id UUID);
```

**What happens**:
1. Migration Job fails
2. Deployment aborted (old version keeps running)
3. Team fixes migration, redeploys
4. Advisory lock ensures no partial state

### Exercise 3: Test Connection Pool Exhaustion

**Goal**: Understand database limits

```bash
# Simulate many connections
for i in {1..100}; do
  kubectl run load-$i --image=postgres:16 --rm -it \
    --env="PGPASSWORD=..." \
    -- psql -h purchase... -U postgres -d purchase -c "SELECT pg_sleep(30);" &
done

# Observe
kubectl logs -n production -l app=purchase-api --tail=20 | grep -i "pool\|connection"
```

**Current limits**:
- 4 pods × 5 connections = 20 connections
- db.t3.micro = ~87 max connections
- Headroom: 67 connections (safe)

### Exercise 4: Scale Up (Practice for Production)

**Goal**: Test scaling to 10 pods (still cost-effective)

```yaml
# Edit deployment-full.yaml
spec:
  replicas: 10  # From 4
```

**Deploy and observe**:
```bash
git commit -am "Scale to 10 pods"
git push

# Watch rolling update
kubectl get pods -n production -w

# Verify connections
# 10 pods × 5 connections = 50 connections (still under limit)
```

**Roll back**:
```yaml
spec:
  replicas: 4
```

## Troubleshooting Practice

### Scenario 1: Migration Hangs

**Symptoms**: Migration Job running >5 minutes, no logs

**Debug**:
```sql
-- Connect to database
kubectl run -it --rm psql --image=postgres:16 \
  --env="PGPASSWORD=..." \
  -- psql -h purchase... -U postgres -d purchase

-- Check advisory locks
SELECT
  locktype,
  pid,
  pg_stat_activity.application_name,
  pg_stat_activity.state,
  pg_stat_activity.query
FROM pg_locks
JOIN pg_stat_activity ON pg_locks.pid = pg_stat_activity.pid
WHERE locktype = 'advisory';

-- Kill stale lock if needed
SELECT pg_terminate_backend(12345);  -- Use actual PID
```

### Scenario 2: Pod Stuck in CrashLoopBackOff

**Debug**:
```bash
# Check logs
kubectl logs -n production POD_NAME --previous

# Common causes:
# - Database connection failed (wrong credentials)
# - Migration failed (schema mismatch)
# - Health check failing (app not listening on :3000)

# Describe pod for events
kubectl describe pod POD_NAME -n production
```

### Scenario 3: 502 Bad Gateway

**Debug**:
```bash
# Check readiness
kubectl get pods -n production -o wide

# Check service endpoints
kubectl get endpoints -n production

# Check ingress
kubectl describe ingress -n production

# Common causes:
# - No pods ready (readiness probe failing)
# - Ingress misconfigured
# - Service selector mismatch
```

## Team Learning Checklist

- [ ] Deploy a code change (watch rolling update)
- [ ] Add a database migration (observe advisory lock)
- [ ] Rollback a deployment
- [ ] Kill a pod (watch Kubernetes recover)
- [ ] View migration logs
- [ ] Check applied migrations in database
- [ ] Simulate migration failure (understand abort behavior)
- [ ] Test graceful shutdown (no request loss)
- [ ] Scale to 10 pods temporarily
- [ ] Practice emergency rollback procedure

## Scaling to Production

When ready for production load:

```yaml
# deployment-full.yaml
spec:
  replicas: 100  # From 4
```

```hcl
# infra/rds/main.tf
instance_class = "db.t3.large"  # From db.t3.micro
multi_az = true                 # Add for HA
```

**All other configs are already production-ready**:
- ✅ SHA-256 hash validation
- ✅ PostgreSQL advisory locks
- ✅ Health checks enabled
- ✅ Graceful shutdown configured
- ✅ Secrets-based credentials
- ✅ 30-min migration timeout
- ✅ Pod anti-affinity
- ✅ Proper rollout strategy

**Just change 2 numbers** (replicas + RDS instance class) and you're production-ready!

## Questions & Answers

**Q**: Why 4 pods and not 2?
**A**: 4 is minimum for practicing rolling updates with `maxSurge: 25%` (1 extra pod). With 2 pods, you'd only practice 1-pod deployments.

**Q**: Can we use db.t3.micro forever?
**A**: Yes, until you need >60 connections. At 4 pods × 5 connections = 20, you have plenty of headroom.

**Q**: What if migration takes >30 minutes?
**A**: Increase `activeDeadlineSeconds` in `deployment-db-migration.yaml`. 30 min is generous for most schema changes.

**Q**: How do we practice 100-pod deployments?
**A**: Temporarily scale to 10-20 pods (still cheap), test rolling update, then scale back down.

**Q**: What's the easiest first practice exercise?
**A**: Deploy a comment change. It's safe, reversible, and demonstrates the full pipeline.

## Next Steps

1. **Week 1**: Practice simple deployments (code changes only)
2. **Week 2**: Practice adding migrations (schema changes)
3. **Week 3**: Practice rollbacks and failure scenarios
4. **Week 4**: Test scaling (10 pods), monitor resource usage
5. **Month 2**: Graduate to staging with production-like load

Your team now has a **production-grade pipeline at development cost**. All practices learned here transfer directly to 100+ pod production deployments!
