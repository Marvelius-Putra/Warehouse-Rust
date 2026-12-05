-- Add up migration script here
CREATE TABLE merchant_products
(
    id           BIGSERIAL PRIMARY KEY,
    merchant_id  BIGINT NOT NULL REFERENCES merchants (id),
    product_id   BIGINT NOT NULL REFERENCES products (id),
    warehouse_id BIGINT NOT NULL REFERENCES warehouses (id),
    stock        BIGINT NOT NULL DEFAULT 0,
    created_at   TIMESTAMP       DEFAULT CURRENT_TIMESTAMP,
    updated_at   TIMESTAMP       DEFAULT CURRENT_TIMESTAMP,
    deleted_at   TIMESTAMP NULL
);

CREATE INDEX idx_merchant_products_merchant_id ON merchant_products (merchant_id);
CREATE INDEX idx_merchant_products_product_id ON merchant_products (product_id);
CREATE INDEX idx_merchant_products_warehouse_id ON merchant_products (warehouse_id);
