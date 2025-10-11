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

curl http://localhost:3000/purchases/$USER_ID -H "Tenant-ID: acme_corporation"
```

```sh
./target/release/purchase-client create-user alice alice@example.com 1000.00
./target/release/purchase-client create-item Coffee --description "Premium beans" 15.99 100
./target/release/purchase-client create-item Sandwich 10.00 50
./target/release/purchase-client list-users
./target/release/purchase-client list-items
USER_ID=$(./target/release/purchase-client list-users | jq -r '.[0].id')
ITEM_ID=$(./target/release/purchase-client list-items | jq -r '.[0].id')
./target/release/purchase-client get-user $USER_ID
./target/release/purchase-client get-user $USER_ID | jq '{username, balance}'
./target/release/purchase-client purchase $USER_ID $ITEM_ID 2
./target/release/purchase-client get-purchases $USER_ID
./target/release/purchase-client get-purchases $USER_ID | jq 'length'
./target/release/purchase-client -t ajax_tenant list-users
```

```sh
USER_ID=$(./target/release/purchase-client create-user bob bob@example.com 100.00 | jq -r '.id')
ITEM_ID=$(./target/release/purchase-client create-item "Sandwich" 30.00 10 | jq -r '.id')
./target/release/purchase-client get-user $USER_ID | jq '{id, username, balance}'
```

```sh
./target/release/purchase-client purchase $USER_ID $ITEM_ID 1
./target/release/purchase-client purchase $USER_ID $ITEM_ID 1
./target/release/purchase-client get-purchases $USER_ID
./target/release/purchase-client get-user $USER_ID | jq '{id, username, balance}'
```

[https://docs.stripe.com/api/idempotent_requests](https://docs.stripe.com/api/idempotent_requests)
