-- Add up migration script here
CREATE TABLE user_role
(
    id         BIGSERIAL PRIMARY KEY,
    role_id    BIGINT NOT NULL REFERENCES roles (id),
    user_id    BIGINT NOT NULL REFERENCES users (id),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_user_role_role_id ON user_role (role_id);
CREATE INDEX idx_user_role_user_id ON user_role (user_id);