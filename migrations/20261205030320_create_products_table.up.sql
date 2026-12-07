-- Add up migration script here
CREATE TABLE products
(
    id          BIGSERIAL PRIMARY KEY,
    category_id BIGINT       NOT NULL REFERENCES categories (id),
    name        VARCHAR(120) NOT NULL,
    barcode     VARCHAR(100),
    about       TEXT,
    thumbnail   TEXT,
    price       BIGINT       NOT NULL DEFAULT 0,
    is_popular  BOOLEAN               DEFAULT FALSE,
    created_at  TIMESTAMP             DEFAULT CURRENT_TIMESTAMP,
    updated_at  TIMESTAMP             DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_products_category_id ON products (category_id);
CREATE INDEX idx_products_name ON products (name);
CREATE INDEX idx_products_barcode ON products (barcode);
