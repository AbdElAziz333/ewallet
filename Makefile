# Cargo Build

cargo_build_gateway:
	cargo build -p gateway
cargo_build_auth:
	cargo build -p auth
cargo_build_fiat:
	cargo build -p fiat
cargo_build_indexer:
	cargo build -p indexer
cargo_build_ledger:
	cargo build -p ledger

cargo_build_all: cargo_build_gateway cargo_build_auth cargo_build_fiat cargo_build_indexer cargo_build_ledger

# Cargo Run

cargo_run_gateway:
	cargo run -p gateway
cargo_run_auth:
	cargo run -p auth
cargo_run_fiat:
	cargo run -p fiat
cargo_run_indexer:
	cargo run -p indexer
cargo_run_ledger:
	cargo run -p ledger

# SQLx Migrate
migrate_auth_table:
	sqlx migrate run --database-url postgres://aziz:aziz333@localhost:5432/auth?sslmode=disable --source ./backend/migrations/auth/
migrate_fiat_table:
	sqlx migrate run --database-url postgres://aziz:aziz333@localhost:5432/fiat?sslmode=disable --source ./backend/migrations/fiat/
migrate_indexer_table:
	sqlx migrate run --database-url postgres://aziz:aziz333@localhost:5432/indexer?sslmode=disable --source ./backend/migrations/indexer/
migrate_ledger_table:
	sqlx migrate run --database-url postgres://aziz:aziz333@localhost:5432/ledger?sslmode=disable --source ./backend/migrations/ledger/
run_all_migrations: migrate_auth_table migrate_fiat_table migrate_indexer_table migrate_ledger_table

# Docker

# Docker Build

docker_build_gateway:
	docker compose build gateway
docker_build_auth:
	docker compose build auth
docker_build_fiat:
	docker compose build fiat
docker_build_indexer:
	docker compose build indexer
docker_build_ledger:
	docker compose build ledger
docker_build_frontend:
	docker compose build frontend

docker_build_backend: docker_build_gateway docker_build_auth docker_build_fiat docker_build_indexer docker_build_ledger
docker_build_all: docker_build_backend docker_build_frontend

# Docker Push

docker_push_gateway:
	docker push abdelaziz333/ewallet-gateway:0.0.1
docker_push_auth:
	docker push abdelaziz333/ewallet-auth:0.0.1
docker_push_fiat:
	docker push abdelaziz333/ewallet-fiat:0.0.1
docker_push_indexer:
	docker push abdelaziz333/ewallet-indexer:0.0.1
docker_push_ledger:
	docker push abdelaziz333/ewallet-ledger:0.0.1
docker_push_frontend: 
	docker push abdelaziz333/ewallet-frontend:0.0.1
docker_push_all: docker_push_gateway docker_push_auth docker_push_fiat docker_push_indexer docker_push_ledger docker_push_frontend

# Docker Run

docker_run_gateway:
	docker compose -f docker-compose.yml up gateway
docker_run_auth:
	docker compose -f docker-compose.yml up auth
docker_run_fiat:
	docker compose -f docker-compose.yml up fiat
docker_run_indexer:
	docker compose -f docker-compose.yml up indexer
docker_run_ledger:
	docker compose -f docker-compose.yml up ledger
docker_run_frontend:
	docker compose -f docker-compose.yml up frontend

docker_run_apps:
	docker compose -f docker-compose.yml --profile app up

docker_run_dbs:
	docker compose -f docker-compose.yml --profile db up

docker_run_all:
	docker compose -f docker-compose.yml --profile all up

docker_down_apps:
	docker compose -f docker-compose.yml --profile app down -v

docker_down_dbs:
	docker compose -f docker-compose.yml --profile db down -v

docker_down_all:
	docker compose -f docker-compose.yml --profile all down -v