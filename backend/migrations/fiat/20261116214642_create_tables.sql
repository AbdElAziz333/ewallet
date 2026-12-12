-- Add migration script here
CREATE TABLE IF NOT EXISTS fiat_transaction (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL,
    provider VARCHAR(50) NOT NULL, -- 'STRIPE', 'MOCK_BANK'
    external_provider_id VARCHAR(255), -- e.g., Stripe Payment Intent ID or webhook event ID
    amount NUMERIC(15, 2) NOT NULL CHECK (amount > 0),
    currency_code VARCHAR(10) NOT NULL,
    status VARCHAR(30) NOT NULL, -- 'PENDING', 'SUCCEEDED', 'FAILED'
    ledger_tx_id UUID, -- Reference to the corresponding transaction in ledger-service
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);