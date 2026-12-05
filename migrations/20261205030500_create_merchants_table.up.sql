-- Add up migration script here
CREATE TABLE merchants
(
    id         BIGSERIAL PRIMARY KEY,
    keeper_id  BIGINT       NOT NULL REFERENCES users (id),
    name       VARCHAR(120) NOT NULL,
    address    TEXT,
    photo      TEXT,
    phone      VARCHAR(20),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    deleted_at TIMESTAMP NULL
);

CREATE INDEX idx_merchants_keeper_id ON merchants (keeper_id);
CREATE INDEX idx_merchants_name ON merchants (name);
CREATE INDEX idx_merchants_phone ON merchants (phone);
