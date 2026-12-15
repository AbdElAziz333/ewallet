CREATE SEQUENCE deposit_address_index_seq;

CREATE TABLE deposit_addresses (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL,
    chain_name VARCHAR(50) NOT NULL,
    address VARCHAR(255) NOT NULL UNIQUE,
    derivation_index BIGINT NOT NULL UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_deposit_address_user_chain UNIQUE (user_id, chain_name)
);

CREATE TABLE indexer_cursors (
    chain_name VARCHAR(50) PRIMARY KEY,
    last_block_number BIGINT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE detected_deposits (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    chain_name VARCHAR(50) NOT NULL,
    tx_hash VARCHAR(255) NOT NULL,
    log_index INT NOT NULL DEFAULT 0,
    block_number BIGINT NOT NULL,
    block_hash VARCHAR(100) NOT NULL,
    user_id UUID NOT NULL,
    sender_address VARCHAR(255) NOT NULL,
    recipient_address VARCHAR(255) NOT NULL,
    currency_code VARCHAR(10) NOT NULL,
    amount NUMERIC(38, 18) NOT NULL CHECK (amount > 0),
    status VARCHAR(30) NOT NULL DEFAULT 'DETECTED' CHECK (status IN ('DETECTED', 'CONFIRMED', 'CREDITED', 'REORGED')),
    confirmations INT NOT NULL DEFAULT 0,
    ledger_tx_id UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_deposit_tx UNIQUE (chain_name, tx_hash, log_index)
);

CREATE INDEX idx_deposits_user ON detected_deposits (user_id, created_at DESC);
CREATE INDEX idx_deposits_pending ON detected_deposits (chain_name, block_number) WHERE status IN ('DETECTED', 'CONFIRMED');