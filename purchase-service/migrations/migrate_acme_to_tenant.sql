INSERT INTO public.tenants (schema_name) VALUES ('acme_corporation')
ON CONFLICT (schema_name) DO NOTHING;

CREATE SCHEMA IF NOT EXISTS acme_corporation;

CREATE TABLE acme_corporation.users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username VARCHAR(255) NOT NULL UNIQUE,
    email VARCHAR(255) NOT NULL UNIQUE,
    balance DECIMAL(10, 2) NOT NULL DEFAULT 0.00,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE acme_corporation.items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    description TEXT,
    price DECIMAL(10, 2) NOT NULL,
    stock INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE acme_corporation.purchases (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES acme_corporation.users(id) ON DELETE CASCADE,
    item_id UUID NOT NULL REFERENCES acme_corporation.items(id) ON DELETE CASCADE,
    quantity INTEGER NOT NULL,
    total_price DECIMAL(10, 2) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX index_purchases_user_id ON acme_corporation.purchases(user_id);
CREATE INDEX index_purchases_item_id ON acme_corporation.purchases(item_id);
CREATE INDEX index_purchases_created_at ON acme_corporation.purchases(created_at);

INSERT INTO acme_corporation.users (id, username, email, balance, created_at)
SELECT id, username, email, balance, created_at FROM public.users;

INSERT INTO acme_corporation.items (id, name, description, price, stock, created_at)
SELECT id, name, description, price, stock, created_at FROM public.items;

INSERT INTO acme_corporation.purchases (id, user_id, item_id, quantity, total_price, created_at)
SELECT id, user_id, item_id, quantity, total_price, created_at FROM public.purchases;
