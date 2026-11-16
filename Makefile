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