DB_URL=${1:-"postgres://postgres:lokal@localhost:5433/warehouse_rust"}

run_sql_file() {
    local file=$1
    local description=$2

    echo "Menjalankan $description..."
    if psql "$DB_URL" -f "$file" > /dev/null 2>&1; then
        echo "Berhasil menjalankan $description"
    else
        echo "Gagal menjalankan $description"
        exit 1
    fi
    echo "------------------------"
}

echo "Menjalankan seeder..."
run_sql_file "seeders/seed_users.sql" "Seed users"

echo "Seeder berhasil dijalankan"
echo ""
echo "Verifikasi data:"
psql "$DB_URL" -c "
SELECT
    u.id,
    u.name,
    u.email,
    r.name as role_name
FROM public.users u
LEFT JOIN public.user_role ur ON u.id = ur.user_id
LEFT JOIN public.roles r ON ur.role_id = r.id
ORDER BY u.id;
" | column -t -s '|'