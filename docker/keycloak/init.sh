#!/usr/bin/env bash

set -euo pipefail

cd "$(dirname "$0")"

REALM=library-management-app
KCADM=/opt/keycloak/bin/kcadm.sh

if [[ -z "${KC_BOOTSTRAP_ADMIN_PASSWORD:-}" ]]; then
    echo "KC_BOOTSTRAP_ADMIN_PASSWORD: required" >&2
    exit 1
fi

# 一時的な認証情報の保存先
umask 077
CONFIG_DIR=$(mktemp -d)
trap 'rm -rf "$CONFIG_DIR"' EXIT

kc() {
    "$KCADM" "$@" --config "$CONFIG_DIR/kcadm.config"
}

# 管理者認証
KC_CLI_PASSWORD="$KC_BOOTSTRAP_ADMIN_PASSWORD" \
    kc config credentials \
        --server http://localhost:8080 \
        --realm master \
        --user kcadmin
#
## create library-management-app realm
#echo "Creating realm..."
#kc create realms \
#    --set realm="$REALM" \
#    --set enabled=true
#
## create library-management-api client and get the client id
#echo "Creating clients..."
#LIBRARY_MANAGEMENT_API_ID=$(kc create clients \
#    --target-realm "$REALM" \
#    --file clients/library-management-api.json \
#    --id
#)
#
## create library-management-web client and get the client id
#LIBRARY_MANAGEMENT_WEB_ID=$(kc create clients \
#    --target-realm "$REALM" \
#    --file clients/library-management-web.json \
#    --id
#)

# get existing client IDs
echo "Getting existing client IDs..."

LIBRARY_MANAGEMENT_API_ID=$(kc get clients \
    --target-realm "$REALM" \
    --query clientId=library-management-api \
    --fields id \
    --format csv \
    --noquotes
)

LIBRARY_MANAGEMENT_WEB_ID=$(kc get clients \
    --target-realm "$REALM" \
    --query clientId=library-management-web \
    --fields id \
    --format csv \
    --noquotes
)

: "${LIBRARY_MANAGEMENT_API_ID:?API client not found}"
: "${LIBRARY_MANAGEMENT_WEB_ID:?WEB client not found}"

# create audience mapper on the library-management-api client
echo "Creating audience mapper..."
kc create \
    "clients/${LIBRARY_MANAGEMENT_WEB_ID}/protocol-mappers/models" \
    --target-realm "$REALM" \
    --file mappers/library-management-api-audience.json

# create user and admin role on library-management-api client
echo "Creating client roles..."
kc create \
    "clients/${LIBRARY_MANAGEMENT_API_ID}/roles" \
    --target-realm "$REALM" \
    --set name=user
kc create \
    "clients/${LIBRARY_MANAGEMENT_API_ID}/roles" \
    --target-realm "$REALM" \
    --set name=admin

# create users
echo "Creating users..."
kc create users \
    --target-realm "$REALM" \
    --file users/aoki.json
kc create users \
    --target-realm "$REALM" \
    --file users/baba.json
kc create users \
    --target-realm "$REALM" \
    --file users/chiura.json

# assign roles
echo "Assign user roles..."
kc add-roles \
    --target-realm "$REALM" \
    --uusername aoki \
    --cclientid library-management-api \
    --rolename user
kc add-roles \
    --target-realm "$REALM" \
    --uusername baba \
    --cclientid library-management-api \
    --rolename user \
    --rolename admin
kc add-roles \
    --target-realm "$REALM" \
    --uusername chiura \
    --cclientid library-management-api \
    --rolename user

