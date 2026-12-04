FROM node:24-bookworm-slim AS frontend

WORKDIR /app

COPY package.json package-lock.json ./
RUN npm ci

COPY . .
RUN npm run build

FROM rust:1.100-trixie

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        build-essential \
        ca-certificates \
        clang \
        cmake \
        curl \
        libclang-dev \
        libssl-dev \
        pkg-config \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY . .
COPY --from=frontend /app/public/build ./public/build

RUN cargo build --locked --release \
    && groupadd --system --gid 10001 burgerjoint \
    && useradd --system --uid 10001 --gid burgerjoint --home-dir /app --no-create-home burgerjoint \
    && mkdir -p /app/storage/app/models /app/storage/app/public \
    && ln -s /app/storage/app/public /app/public/storage \
    && chmod 755 /app/docker/entrypoint.sh \
    && chown -R burgerjoint:burgerjoint /app/storage /app/database/data/menus

EXPOSE 8000

USER burgerjoint

ENTRYPOINT ["/app/docker/entrypoint.sh"]
CMD ["/app/target/release/burgerjoint"]
