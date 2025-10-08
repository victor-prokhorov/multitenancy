INSERT INTO public.tenants (schema_name) VALUES ('ajax_corporation')
ON CONFLICT (schema_name) DO NOTHING;

CREATE SCHEMA IF NOT EXISTS ajax_corporation;

CREATE TABLE ajax_corporation.users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username VARCHAR(255) NOT NULL UNIQUE,
    email VARCHAR(255) NOT NULL UNIQUE,
    balance DECIMAL(10, 2) NOT NULL DEFAULT 0.00,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE ajax_corporation.items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    description TEXT,
    price DECIMAL(10, 2) NOT NULL,
    stock INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE ajax_corporation.purchases (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES ajax_corporation.users(id) ON DELETE CASCADE,
    item_id UUID NOT NULL REFERENCES ajax_corporation.items(id) ON DELETE CASCADE,
    quantity INTEGER NOT NULL,
    total_price DECIMAL(10, 2) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX index_purchases_user_id ON ajax_corporation.purchases(user_id);
CREATE INDEX index_purchases_item_id ON ajax_corporation.purchases(item_id);
CREATE INDEX index_purchases_created_at ON ajax_corporation.purchases(created_at);

INSERT INTO ajax_corporation.users (username, email, balance) VALUES
    ('john_ajax', 'john@ajax.com', 2500.00),
    ('sarah_ajax', 'sarah@ajax.com', 1800.00),
    ('mike_ajax', 'mike@ajax.com', 3200.00),
    ('lisa_ajax', 'lisa@ajax.com', 950.00),
    ('tom_ajax', 'tom@ajax.com', 1450.00),
    ('amy_ajax', 'amy@ajax.com', 2100.00);

INSERT INTO ajax_corporation.items (name, description, price, stock) VALUES
    ('Desktop Computer', 'Powerful workstation desktop', 1499.99, 12),
    ('Tablet', '10-inch tablet with stylus', 599.99, 20),
    ('External SSD', '1TB portable SSD', 129.99, 45),
    ('Docking Station', 'USB-C docking station', 249.99, 18),
    ('Ergonomic Chair', 'Adjustable office chair', 349.99, 8),
    ('Standing Desk', 'Electric height-adjustable desk', 699.99, 5),
    ('Wireless Charger', 'Fast wireless charging pad', 34.99, 55),
    ('Cable Management Kit', 'Complete cable organizer set', 24.99, 70),
    ('Bluetooth Speaker', 'Portable waterproof speaker', 79.99, 32),
    ('Graphics Tablet', 'Drawing tablet with pen', 189.99, 15);
