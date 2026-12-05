-- Add up migration script here
CREATE TABLE transaction_products
(
    id             BIGSERIAL PRIMARY KEY,
    transaction_id BIGINT NOT NULL REFERENCES transactions (id),
    product_id     BIGINT NOT NULL REFERENCES products (id),
    price          BIGINT NOT NULL DEFAULT 0,
    sub_total      BIGINT NOT NULL DEFAULT 0,
    created_at     TIMESTAMP       DEFAULT CURRENT_TIMESTAMP,
    updated_at     TIMESTAMP       DEFAULT CURRENT_TIMESTAMP,
    deleted_at     TIMESTAMP NULL
);

CREATE INDEX idx_transaction_products_transaction_id ON transaction_products (transaction_id);
CREATE INDEX idx_transaction_products_product_id ON transaction_products (product_id);
