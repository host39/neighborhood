#!/usr/bin/env bash
# Verify the manual migration command on a disposable PostgreSQL cluster.
set -euo pipefail

server=${1:-target/debug/server}
image=$(docker compose config --images)
container=$(docker run --rm --detach --publish 127.0.0.1::5432 \
  --env POSTGRES_PASSWORD=postgres "$image")
trap 'docker stop "$container" >/dev/null' EXIT
port=$(docker port "$container" 5432/tcp)

admin() {
  docker exec "$container" psql -X -v ON_ERROR_STOP=1 -U postgres -d postgres "$@"
}

migrate() {
  ENVIRONMENT=local DB_SSL=false DB_HOST=127.0.0.1 DB_PORT=${port##*:} \
    DB_USER=postgres DB_PASSWORD=postgres DB_NAME="$1" \
    DB_READONLY_USER="$2" DB_READONLY_PASSWORD="$3" "$server" migrate
}

report() {
  docker exec --env "PGPASSWORD=$3" "$container" \
    psql -X -h 127.0.0.1 -v ON_ERROR_STOP=1 -U "$2" -d "$1" -Atc "$4"
}

refuses() {
  local expected=$1 output
  shift
  if output=$("$@" 2>&1) || [[ "$output" != *"$expected"* ]]; then
    printf 'Expected %s. Received:\n%s\n' "$expected" "$output" >&2
    return 1
  fi
}

for _ in $(seq 1 30); do
  if docker exec "$container" pg_isready -q -h 127.0.0.1 -U postgres -d postgres; then
    break
  fi
  sleep 1
done

admin -c 'CREATE DATABASE first' -c 'CREATE DATABASE second'
first_password='first-test-password'
second_password='second-test-password'

# An open peer database must stop the grant, including for a role that does not exist yet.
refuses 'database.readonly.other-database-access' migrate first '' "$first_password"
[[ $(admin -Atc "SELECT count(*) FROM pg_roles WHERE rolname = 'first_readonly'") == 0 ]]

admin -c 'REVOKE CONNECT ON DATABASE postgres, template1, second FROM PUBLIC' \
  -c "CREATE ROLE app_runtime LOGIN PASSWORD 'runtime-test-password'" \
  -c 'GRANT CONNECT ON DATABASE first TO app_runtime' \
  -c "CREATE ROLE readonly LOGIN PASSWORD 'legacy-test-password'" \
  -c 'GRANT CONNECT ON DATABASE first, second TO readonly'
migrate first '' "$first_password"
refuses 'permission denied for database' report first readonly legacy-test-password 'SELECT 1'
[[ $(report second readonly legacy-test-password 'SELECT current_user') == readonly ]]
admin -c 'GRANT CONNECT ON DATABASE second TO PUBLIC'
migrate second second_reporting "$second_password"
migrate first '' "$first_password"

[[ $(report first first_readonly "$first_password" 'SELECT current_user') == first_readonly ]]
[[ $(report second second_reporting "$second_password" 'SELECT current_user') == second_reporting ]]
[[ $(report first app_runtime runtime-test-password 'SELECT current_user') == app_runtime ]]
[[ $(report first first_readonly "$first_password" 'SHOW default_transaction_read_only') == on ]]
report first first_readonly "$first_password" 'SELECT id, valid_until FROM passes'
refuses 'permission denied' report first first_readonly "$first_password" 'SELECT code FROM passes'
refuses 'permission denied' report first first_readonly "$first_password" 'SELECT sealed FROM messages'
refuses 'permission denied' report first first_readonly "$first_password" 'SELECT id FROM auth.users'
refuses 'permission denied for database' report second first_readonly "$first_password" 'SELECT 1'
refuses 'permission denied for database' report first second_reporting "$second_password" 'SELECT 1'
refuses 'database.readonly.role-already-in-use' migrate second first_readonly 'replacement-password'

admin -c 'GRANT CONNECT ON DATABASE second TO first_readonly'
refuses 'database.readonly.other-database-access' migrate first '' 'replacement-password'
admin -c 'REVOKE CONNECT ON DATABASE second FROM first_readonly'
[[ $(report first first_readonly "$first_password" 'SELECT current_user') == first_readonly ]]
