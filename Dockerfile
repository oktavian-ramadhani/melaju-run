FROM node:22-bookworm-slim AS frontend
WORKDIR /app

COPY package.json package-lock.json ./
RUN npm ci

COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
COPY public ./public
RUN npm run build

FROM rust:1-bookworm AS backend
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY database ./database
COPY resources/views ./resources/views
RUN cargo build --release --locked

FROM debian:bookworm-slim AS runtime
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=backend /app/target/release/melaju-run /app/melaju-run
COPY --from=frontend /app/public /app/public
COPY --from=backend /app/resources/views /app/resources/views
COPY scripts/docker-entrypoint.sh /app/docker-entrypoint.sh

RUN sed -i 's/\r$//' /app/docker-entrypoint.sh \
    && chmod +x /app/docker-entrypoint.sh \
    && mkdir -p /app/storage/app/public /app/storage/logs

ENV APP_NAME=melaju.run \
    APP_ENV=production \
    APP_DEBUG=false \
    DB_CONNECTION=postgres \
    SESSION_DRIVER=database \
    CACHE_STORE=database \
    QUEUE_CONNECTION=sync \
    INERTIA_SSR=false \
    PHOTOS_ENABLED=true \
    PHOTOS_FACE_MODE=mock \
    PHOTOS_BIB_MODE=mock \
    PHOTOS_ALLOW_BROWSE=true \
    PHOTOS_EVENT_SCOPE=* \
    DEMO_LOGIN_ENABLED=true

EXPOSE 8000

ENTRYPOINT ["/app/docker-entrypoint.sh"]
