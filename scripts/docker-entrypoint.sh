#!/bin/sh
set -eu

mkdir -p /app/storage/app/public /app/storage/logs

if [ -z "${APP_URL:-}" ] && [ -n "${RAILWAY_PUBLIC_DOMAIN:-}" ]; then
  export APP_URL="https://${RAILWAY_PUBLIC_DOMAIN}"
fi

if [ -z "${APP_KEY:-}" ]; then
  export APP_KEY="$(/app/melaju-run key:generate --show | tr -d '\r\n')"
  echo "[entrypoint] WARNING: APP_KEY was not set; generated an ephemeral key for this boot. Set APP_KEY in Railway Variables so sessions persist across restarts."
fi

if [ "${RUN_MIGRATIONS:-true}" = "true" ]; then
  echo "[entrypoint] Running database migrations..."
  /app/melaju-run migrate --force
fi

if [ "${RUN_SEED:-true}" = "true" ]; then
  echo "[entrypoint] Running database seeder..."
  /app/melaju-run db:seed --force
fi

echo "[entrypoint] Starting melaju-run on 0.0.0.0:${PORT:-8000} ..."
exec /app/melaju-run serve --host 0.0.0.0 --port "${PORT:-8000}"
