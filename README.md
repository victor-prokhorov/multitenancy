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

[https://docs.stripe.com/api/idempotent_requests](https://docs.stripe.com/api/idempotent_requests)
