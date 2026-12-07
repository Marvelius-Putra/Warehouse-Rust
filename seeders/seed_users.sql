-- Seeder untuk membuat sample users dengan role manager dan keeper
--
-- Cara generate bcrypt hash untuk password:
-- 1. Di Rust:
--    bcrypt::hash("password123", bcrypt::DEFAULT_COST)
-- 2. Di Python:
--    import bcrypt
--    bcrypt.hashpw(b"password123", bcrypt.gensalt(rounds=12)).decode()
-- 3. Online tool: https://bcrypt-generator.com/ (rounds: 12)
--
-- Default password untuk kedua user: password123

-- Insert roles (manager dan keeper) jika belum ada
INSERT INTO roles (name, created_at, updated_at)
SELECT v.name, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP
FROM (VALUES
    ('manager'),
    ('keeper')
) AS v(name)
WHERE NOT EXISTS (
    SELECT 1
    FROM roles r
    WHERE r.name = v.name
);

-- Insert user manager
-- Password: password123 (bcrypt hash dengan cost 12)
-- Catatan: Hash ini untuk password "password123"
-- Untuk generate hash baru di Rust, gunakan: bcrypt::hash("password123", bcrypt::DEFAULT_COST)
-- Atau di Python: bcrypt.hashpw(b'password123', bcrypt.gensalt(rounds=12))
INSERT INTO users (name, email, password, phone, created_at, updated_at)
VALUES
    (
        'Manager Sample',
        'manager@example.com',
        '$2b$12$4QtVarVBKmcvZ0upepFlDu.0Q4qp6cYdGepxnTsf.ANWcIhbTiuaC', -- password123
        '081234567890',
        CURRENT_TIMESTAMP,
        CURRENT_TIMESTAMP
    )
ON CONFLICT (email) DO NOTHING;

-- Insert user keeper
-- Password: password123 (bcrypt hash dengan cost 12)
-- Catatan: Hash ini untuk password "password123"
INSERT INTO users (name, email, password, phone, created_at, updated_at)
VALUES
    (
        'Keeper Sample',
        'keeper@example.com',
        '$2b$12$4QtVarVBKmcvZ0upepFlDu.0Q4qp6cYdGepxnTsf.ANWcIhbTiuaC', -- password123
        '081234567891',
        CURRENT_TIMESTAMP,
        CURRENT_TIMESTAMP
    )
ON CONFLICT (email) DO NOTHING;

-- Assign role ke masing-masing user di tabel user_role
INSERT INTO user_role (role_id, user_id, created_at, updated_at)
SELECT r.id, u.id, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP
FROM (VALUES
    ('manager@example.com', 'manager'),
    ('keeper@example.com', 'keeper')
) AS mapping(email, role_name)
JOIN users u ON u.email = mapping.email
JOIN roles r ON r.name = mapping.role_name
WHERE NOT EXISTS (
    SELECT 1
    FROM user_role ur
    WHERE ur.user_id = u.id
      AND ur.role_id = r.id
);
