# Build the frontend assets first; the manifest must exist before the Rust
# binary starts in production. Vite inlines the Reverb address into the bundle,
# so pass the browser-facing WebSocket settings as build arguments.
FROM node:24-slim AS assets
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY resources resources
COPY vite.config.ts tsconfig.json ./
ARG VITE_REVERB_APP_KEY=kiln-app-key
ARG VITE_REVERB_HOST=localhost
ARG VITE_REVERB_PORT=8080
ARG VITE_REVERB_SCHEME=http
ENV VITE_REVERB_APP_KEY=$VITE_REVERB_APP_KEY \
    VITE_REVERB_HOST=$VITE_REVERB_HOST \
    VITE_REVERB_PORT=$VITE_REVERB_PORT \
    VITE_REVERB_SCHEME=$VITE_REVERB_SCHEME
RUN npm run build

FROM rust:1-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && echo '' > src/lib.rs
# Warm the dependency cache so source changes rebuild fast.
RUN cargo build
COPY . .
COPY --from=assets /app/public/build public/build
RUN touch src/lib.rs && cargo build --release && strip target/release/kiln

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends git ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 10001 kiln \
    && mkdir -p /app/storage \
    && chown -R kiln:kiln /app
WORKDIR /app
COPY --chown=kiln:kiln --from=build /app/target/release/kiln /app/kiln
COPY --chown=kiln:kiln --from=assets /app/public/build /app/public/build
ENV APP_BASE_PATH=/app \
    HOME=/home/kiln
USER kiln
EXPOSE 8000
ENTRYPOINT ["/app/kiln"]
CMD []
