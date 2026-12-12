-- Add migration script here
CREATE TABLE IF NOT EXISTS currency (
    code VARCHAR(10) PRIMARY KEY, -- e.g., "EGP", "USD", "RUB", "SOL", "ETH"
    name VARCHAR(50) NOT NULL,
    type VARCHAR(20) NOT NULL, -- "FIAT", "CRYPTO"
    decimals INT NOT NULL, -- 2 for fiat, 9 for SOL, 18 for ETH
    is_active BOOLEAN DEFAULT TRUE,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS account (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL, -- References users.id from auth_db (logically decoupled across microservices)
    currency_code VARCHAR(10) NOT NULL REFERENCES currency(code),
    account_type VARCHAR(30) NOT NULL, -- 'USER_WALLET', 'SYSTEM_FEE', 'LIQUIDITY', 'ESCROW'
    status VARCHAR(20) NOT NULL DEFAULT 'ACTIVE', -- 'ACTIVE', 'LOCKED', 'CLOSED'
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT unique_user_currency_wallet UNIQUE (user_id, currency_code, account_type)
);

CREATE TABLE IF NOT EXISTS transactions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    reference_id VARCHAR(100) UNIQUE,
    description TEXT,
    status VARCHAR(20) NOT NULL DEFAULT 'PENDING', -- 'PENDING', 'COMMITTED', 'FAILED'
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS entries (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    transaction_id UUID NOT NULL REFERENCES transactions(id),
    account_id UUID NOT NULL REFERENCES account(id),
    amount NUMERIC(38, 18) NOT NULL CHECK (amount > 0),
    type VARCHAR(10) NOT NULL CHECK (type IN ('DEBIT', 'CREDIT')),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS account_balances (
    account_id UUID PRIMARY KEY REFERENCES account(id),
    balance NUMERIC(38, 18) NOT NULL DEFAULT 0
);