-- Add up migration script here
CREATE TABLE warehouse_products
(
    id           BIGSERIAL PRIMARY KEY,
    product_id   BIGINT NOT NULL REFERENCES products (id),
    warehouse_id BIGINT NOT NULL REFERENCES warehouses (id),
    stock        BIGINT NOT NULL DEFAULT 0,
    created_at   TIMESTAMP       DEFAULT CURRENT_TIMESTAMP,
    updated_at   TIMESTAMP       DEFAULT CURRENT_TIMESTAMP,
    deleted_at   TIMESTAMP NULL
);

CREATE INDEX idx_warehouse_products_product_id ON warehouse_products (product_id);
CREATE INDEX idx_warehouse_products_warehouse_id ON warehouse_products (warehouse_id);
