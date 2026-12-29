use bigdecimal::BigDecimal;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    models::{CreateDepositRequest, DepositResponse, MockWebhookEvent, WebhookStatus},
    error::AppError,
    models::{PROVIDER_MOCK, STATUS_PENDING},
    repositories as repo,
    state::AppState,
};

const SUPPORTED_FIAT: [&str; 2] = ["USD", "EGP"];
const FIAT_DECIMALS: i64 = 2;
const MAX_DEPOSIT: i64 = 1_000_000;

pub async fn create_deposit(
    pool: &PgPool,
    user_id: Uuid,
    idempotency_key: &str,
    req: CreateDepositRequest,
) -> Result<DepositResponse, AppError> {
    if idempotency_key.is_empty() || idempotency_key.len() > 64 {
        return Err(AppError::Validation("Idempotency-Key must be 1-64 chars".into()));
    }

    let currency = req.currency_code.to_uppercase();
    if !SUPPORTED_FIAT.contains(&currency.as_str()) {
        return Err(AppError::Validation(format!("unsupported currency, use one of {SUPPORTED_FIAT:?}")));
    }

    if req.amount <= BigDecimal::from(0) {
        return Err(AppError::Validation("amount must be > 0".into()));
    }

    if req.amount > BigDecimal::from(MAX_DEPOSIT) {
        return Err(AppError::Validation(format!("amount must be <= {MAX_DEPOSIT}")));
    }

    let (_, scale) = req.amount.normalized().as_bigint_and_exponent();
    if scale > FIAT_DECIMALS {
        return Err(AppError::Validation(format!("at most {FIAT_DECIMALS} decimals allowed")));
    }

    // In the Stripe version this is where you'd create the PaymentIntent and use its id.
    let external_id = format!("mock_pi_{}", Uuid::new_v4().simple());

    let mut conn = pool.acquire().await?;
    let inserted = repo::insert_deposit(
        &mut conn, user_id, PROVIDER_MOCK, &external_id, idempotency_key, &req.amount, &currency,
    )
    .await?;

    let row = match inserted {
        Some(row) => row,
        // same Idempotency-Key again: return the original deposit
        None => repo::find_by_idempotency_key(&mut conn, user_id, idempotency_key)
            .await?
            .ok_or(AppError::NotFound)?,
    };
    
    Ok(row.into())
}

/// Called after the webhook signature was verified.
///
/// Retry-safe without an outbox: the deposit stays PENDING until the ledger credit succeeded.
/// If the ledger is down we return an error, the provider retries, and the ledger's
/// reference_id (`fiat-deposit:<id>`) guarantees the money is credited only once.
pub async fn handle_webhook(state: &AppState, event: MockWebhookEvent) -> Result<(), AppError> {
    let mut conn = state.postgres.acquire().await?;

    let deposit = repo::find_by_external_id(&mut conn, PROVIDER_MOCK, &event.external_provider_id)
        .await?
        .ok_or(AppError::NotFound)?;

    // already finalised: duplicate or late webhook, nothing to do
    if deposit.status != STATUS_PENDING {
        return Ok(());
    }

    match event.status {
        WebhookStatus::Failed => {
            repo::mark_failed(&mut conn, deposit.id).await?;
        }
        WebhookStatus::Succeeded => {
            // release the DB connection while we wait on the network
            drop(conn);

            // amount and user come from OUR record, never from the webhook body
            let ledger_tx_id = state
                .ledger
                .credit_deposit(
                    &format!("fiat-deposit:{}", deposit.id),
                    deposit.user_id,
                    &deposit.currency_code,
                    &deposit.amount,
                )
                .await?;

            let mut conn = state.postgres.acquire().await?;
            repo::mark_succeeded(&mut conn, deposit.id, ledger_tx_id).await?;
        }
    }
    
    Ok(())
}