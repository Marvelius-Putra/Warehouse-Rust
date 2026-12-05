-- Add up migration script here
CREATE TABLE transactions
(
    id               BIGSERIAL PRIMARY KEY,
    name             VARCHAR(255) NOT NULL,
    phone            VARCHAR(20),
    email            VARCHAR(255),
    address          TEXT,
    sub_total        BIGINT       NOT NULL DEFAULT 0,
    tax_total        BIGINT       NOT NULL DEFAULT 0,
    grand_total      BIGINT       NOT NULL DEFAULT 0,
    merchant_id      BIGINT       NOT NULL REFERENCES merchants (id),
    payment_status   VARCHAR(50)  NOT NULL DEFAULT 'pending',
    payment_method   VARCHAR(50),
    payment_code     VARCHAR(100),
    order_id         VARCHAR(100),
    transaction_code VARCHAR(100),
    payment_token    TEXT,
    callback_url     TEXT,
    expired_at       TIMESTAMP NULL,
    notes            TEXT,
    currency         VARCHAR(10)  NOT NULL DEFAULT 'IDR',
    fraud_status     VARCHAR(50),
    created_at       TIMESTAMP             DEFAULT CURRENT_TIMESTAMP,
    updated_at       TIMESTAMP             DEFAULT CURRENT_TIMESTAMP,
    deleted_at       TIMESTAMP NULL
);

CREATE INDEX idx_transactions_merchant_id ON transactions (merchant_id);
CREATE INDEX idx_transactions_order_id ON transactions (order_id);
CREATE INDEX idx_transactions_transaction_code ON transactions (transaction_code);
CREATE INDEX idx_transactions_payment_status ON transactions (payment_status);
