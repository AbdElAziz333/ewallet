# syntax=docker/dockerfile:1
#-----------------Build Stage--------------
FROM rust:1.98.1-alpine3.24 AS builder

RUN apk add --no-cache musl-dev
WORKDIR /app

# Dependency layer: identical for every service, so it is built once and reused.
COPY Cargo.toml Cargo.lock ./
COPY backend/gateway/Cargo.toml backend/gateway/
COPY backend/auth/Cargo.toml    backend/auth/
COPY backend/fiat/Cargo.toml    backend/fiat/
COPY backend/indexer/Cargo.toml backend/indexer/
COPY backend/ledger/Cargo.toml  backend/ledger/

RUN for s in gateway auth fiat indexer ledger; do \
      mkdir -p backend/$s/src && echo "fn main() {}" > backend/$s/src/main.rs; \
    done
RUN cargo build --release --workspace

# Only declare SERVICE here, after the shared layers
ARG SERVICE

COPY backend/${SERVICE}/ backend/${SERVICE}/

RUN touch backend/${SERVICE}/src/main.rs \
 && cargo build --release -p ${SERVICE} \
 && cp target/release/${SERVICE} /out-app

#---------Runtime Stage--------------
FROM scratch

WORKDIR /app

COPY --from=builder /out-app ./app
COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/

CMD ["./app"]