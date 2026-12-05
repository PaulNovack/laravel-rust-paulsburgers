#!/bin/sh
set -eu

project_root=$(CDPATH= cd "$(dirname "$0")/.." && pwd)
cd "$project_root"

if [ ! -f .env.docker ]; then
    if ! command -v openssl >/dev/null 2>&1; then
        printf '%s\n' "OpenSSL is required to generate local Docker credentials." >&2
        exit 1
    fi

    mysql_root_password=$(openssl rand -hex 32)
    mysql_password=$(openssl rand -hex 32)
    app_key=$(openssl rand -base64 32 | tr -d '\n')
    admin_password=$(openssl rand -hex 32)

    umask 077
    cat > .env.docker <<EOF
APP_PORT=8000
APP_KEY=base64:$app_key
VOICE_SERVICES_ENABLED=false
MYSQL_ROOT_PASSWORD=$mysql_root_password
MYSQL_PASSWORD=$mysql_password
ADMIN_NAME=Docker Admin
ADMIN_EMAIL=admin@localhost
ADMIN_PASSWORD=$admin_password
EOF

    printf '%s\n' "Created .env.docker with private, randomly generated credentials."
    printf '%s\n' "Initial admin email: admin@localhost"
    printf 'Initial admin password: %s\n' "$admin_password"
fi

exec docker compose --env-file .env.docker up --build "$@"
