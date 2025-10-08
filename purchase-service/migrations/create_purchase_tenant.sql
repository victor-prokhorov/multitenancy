INSERT INTO public.tenants (schema_name) VALUES ('purchase_workspace')
ON CONFLICT (schema_name) DO NOTHING;

CREATE SCHEMA IF NOT EXISTS purchase_workspace;

CREATE TABLE purchase_workspace.users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username VARCHAR(255) NOT NULL UNIQUE,
    email VARCHAR(255) NOT NULL UNIQUE,
    balance DECIMAL(10, 2) NOT NULL DEFAULT 0.00,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE purchase_workspace.items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    description TEXT,
    price DECIMAL(10, 2) NOT NULL,
    stock INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE purchase_workspace.purchases (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES purchase_workspace.users(id) ON DELETE CASCADE,
    item_id UUID NOT NULL REFERENCES purchase_workspace.items(id) ON DELETE CASCADE,
    quantity INTEGER NOT NULL,
    total_price DECIMAL(10, 2) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX index_purchases_user_id ON purchase_workspace.purchases(user_id);
CREATE INDEX index_purchases_item_id ON purchase_workspace.purchases(item_id);
CREATE INDEX index_purchases_created_at ON purchase_workspace.purchases(created_at);

INSERT INTO purchase_workspace.users (username, email, balance) VALUES
    ('emily_purchase', 'emily@purchase.com', 5000.00),
    ('david_purchase', 'david@purchase.com', 3500.00),
    ('rachel_purchase', 'rachel@purchase.com', 4200.00),
    ('james_purchase', 'james@purchase.com', 2800.00);

INSERT INTO purchase_workspace.items (name, description, price, stock) VALUES
    ('Laptop Pro', 'High-performance laptop', 2499.99, 15),
    ('Wireless Mouse', 'Ergonomic wireless mouse', 49.99, 80),
    ('Mechanical Keyboard', 'RGB mechanical keyboard', 159.99, 40),
    ('Monitor 27"', '4K UHD monitor', 599.99, 25),
    ('Webcam HD', '1080p webcam', 89.99, 50),
    ('Headset', 'Noise-canceling headset', 199.99, 35);
