https://docs.stripe.com/api/idempotent_requests

## Setup

### Create Database Secret in Kubernetes

Before deploying, create the database secret in the production namespace:

```sh
kubectl create secret generic purchase-db-secret \
  --from-literal=username="postgres" \
  --from-literal=password="ad)WZJ(E#bnYLr[3U{67K4Q\$IfW1MN97" \
  --from-literal=host="purchase.c30wgq0y0g2i.eu-west-3.rds.amazonaws.com" \
  --from-literal=port="5432" \
  --from-literal=database="purchase" \
  --namespace=production

# Verify it was created
kubectl get secret purchase-db-secret -n production
```

## Database Connection

To connect to the production RDS database:

```sh
export PGPASSWORD='ad)WZJ(E#bnYLr[3U{67K4Q$IfW1MN97'
psql -h purchase.c30wgq0y0g2i.eu-west-3.rds.amazonaws.com -p 5432 -U postgres -d purchase --set=sslmode=require
```

Useful queries:
```sql
-- See which migrations have been applied
SELECT * FROM migrations ORDER BY executed_at;

-- See all schemas (multi-tenancy)
SELECT schema_name FROM information_schema.schemata;

-- See tables in public schema
\dt public.*

-- See tables in tenant schemas
\dt acme_corporation.*
\dt ajax.*
```

## API Examples

```sh
curl -X POST http://localhost:3000/users \
  -H "Tenant-ID: acme_corporation" \
  -H "Content-Type: application/json" \
  -d '{"username": "test", "email": "test@example.com", "balance": "1000.00"}'

curl -X POST http://localhost:3000/items \
  -H "Tenant-ID: acme_corporation" \
  -H "Content-Type: application/json" \
  -d '{"name": "Coffee", "description": "Premium beans", "price": "10.00", "stock": 100}'

curl http://localhost:3000/users -H "Tenant-ID: acme_corporation"

curl http://localhost:3000/items -H "Tenant-ID: acme_corporation"

export USER_ID=<paste-id-here>

export ITEM_ID=<paste-id-here>

curl -X POST http://localhost:3000/purchases \
  -H "Tenant-ID: acme_corporation" \
  -H "Idempotency-Key: fea40830-aef7-4d58-8e26-f2d686f7bdd8" \
  -H "Content-Type: application/json" \
  -d "{\"user_id\": \"$USER_ID\", \"item_id\": \"$ITEM_ID\", \"quantity\": 2}"
```
