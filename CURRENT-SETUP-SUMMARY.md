# Current Setup Summary

## Configuration (Cost-Optimized for Practice)

```
Pods:        4 (purchase-api-full)
             2 (purchase-api-simple)
Database:    db.t3.micro (SUFFICIENT)
Connections: 4 × 5 = 20 / 87 limit (67 headroom)
Cost:        ~$36/month
```

## All Production Features ENABLED ✅

- ✅ SHA-256 cryptographic hash validation
- ✅ PostgreSQL advisory locks (prevents race conditions)
- ✅ Health checks (startup, readiness, liveness)
- ✅ Graceful shutdown (60s grace period)
- ✅ Secrets-based database credentials
- ✅ 30-minute migration timeout
- ✅ 3 automatic retries for migrations
- ✅ Rolling updates with zero downtime
- ✅ Pod anti-affinity
- ✅ Kubernetes-native deployment

## Scaling to Production

**To handle 100+ pods**, change only 2 values:

### 1. Deployment Replicas
```yaml
# infra/kubernetes/purchase-service/deployment-full.yaml
spec:
  replicas: 100  # Change from 4
```

### 2. RDS Instance Class
```hcl
# infra/rds/main.tf
instance_class = "db.t3.large"  # Change from db.t3.micro
multi_az = true                 # Add for HA
```

**Everything else is already production-ready!**

## What Your Team Can Practice

1. **Zero-downtime deployments** (rolling updates)
2. **Database migrations** (with race condition prevention)
3. **Rollback procedures** (application + database)
4. **Health check behavior** (automatic recovery)
5. **Graceful shutdown** (no request loss)
6. **Observability** (logs, metrics, traces)

See `TEAM-PRACTICE-GUIDE.md` for exercises and scenarios.

## File Structure

```
infra/kubernetes/purchase-service/
  ├── deployment.yaml              # Simple mode (2 pods, no DB)
  ├── deployment-full.yaml         # Full mode (4 pods, with DB) ← MAIN
  ├── deployment-db-migration.yaml # Migration Job (runs before deployment)
  ├── secret.yaml                  # Database credentials template
  ├── service.yaml                 # Kubernetes Services
  ├── ingress.yaml                 # HTTP routing
  ├── namespace.yaml               # Namespace definition
  └── MIGRATION-GUIDE.md           # Technical documentation

services/purchase-service/
  ├── src/
  │   ├── migrations.rs            # Migration logic (with advisory locks)
  │   └── main.rs                  # Application entry point
  ├── migrations/                  # SQL migration files
  │   ├── initial_schema.sql
  │   ├── seed_data.sql
  │   └── ...
  └── Cargo.toml                   # Dependencies (includes sha2)

infra/cicd/purchase-api/
  └── Jenkinsfile                  # CI/CD pipeline (Kubernetes-native)

Root documentation:
  ├── MIGRATION-TO-PRODUCTION.md   # Overview of all changes
  ├── TEAM-PRACTICE-GUIDE.md       # Learning exercises for team
  └── CURRENT-SETUP-SUMMARY.md     # This file
```

## Quick Commands

### Deploy
```bash
git add .
git commit -m "Your changes"
git push origin main
# Jenkins automatically: build → migrate → deploy
```

### Rollback
```bash
kubectl rollout undo deployment/purchase-api-full -n production
```

### View Logs
```bash
# Migration logs
kubectl logs -n production -l component=migration --tail=50

# Application logs
kubectl logs -n production -l app=purchase-api,mode=full --tail=20 --prefix
```

### Check Status
```bash
kubectl get pods -n production
kubectl rollout status deployment/purchase-api-full -n production
```

### Database Migrations
```bash
# Connect to database
kubectl run -it --rm psql --image=postgres:16 \
  --env="PGPASSWORD=..." \
  -- psql -h purchase... -U postgres -d purchase

# List applied migrations
SELECT * FROM migrations ORDER BY executed_at DESC;
```

## Critical Reminders

### ⚠️ MUST DO BEFORE FIRST DEPLOYMENT

Create database secret:
```bash
kubectl create secret generic postgres-credentials \
  --from-literal=connection-string='postgresql://postgres:PASSWORD@purchase.c30wgq0y0g2i.eu-west-3.rds.amazonaws.com:5432/purchase?sslmode=require' \
  -n production
```

### ⚠️ FIRST DEPLOYMENT AFTER CODE CHANGE

Migration hashes changed (DefaultHasher → SHA-256). You may need to:
1. Deploy to staging first (test migration compatibility)
2. Or truncate migrations table (if safe, migrations are idempotent)

## Resource Usage

### Current (4 pods)
- Memory: 4 × 128Mi = 512Mi requested
- CPU: 4 × 100m = 0.4 CPU cores requested
- Database connections: 20 / 87

### Production (100 pods)
- Memory: 100 × 128Mi = 12.8 GB requested
- CPU: 100 × 100m = 10 CPU cores requested
- Database connections: 500 / 961 (with db.t3.large)

## Deployment Performance

### Current (4 pods)
- Migration: 30 seconds - 5 minutes (depends on data)
- Rollout: 3-5 minutes (1 new pod at a time)
- Total deployment: 5-10 minutes

### Production (100 pods)
- Migration: Same (runs once, not per pod)
- Rollout: 15-20 minutes (25 new pods at a time)
- Total deployment: 20-25 minutes

## Next Steps for Team

1. **Read** `TEAM-PRACTICE-GUIDE.md`
2. **Create** database secret
3. **Deploy** a simple change (add a comment)
4. **Practice** exercises in the guide
5. **Scale** to production when confident

---

**Bottom Line**: You have a production-grade pipeline running at development cost. Learn the practices now, scale later with confidence!
