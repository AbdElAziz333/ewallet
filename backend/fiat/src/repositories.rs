use chrono::{DateTime, Utc};
use bigdecimal::BigDecimal;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

use crate::models::FiatTransaction;

const COLS: &str = "id, user_id, provider, external_provider_id, idempotency_key, amount, \
                    currency_code, status, ledger_tx_id, created_at, updated_at";

/// Returns None if (user_id, idempotency_key) already exists.
pub async fn insert_deposit(
    conn: &mut PgConnection,
    user_id: Uuid,
    provider: &str,
    external_id: &str,
    idempotency_key: &str,
    amount: &BigDecimal,
    currency: &str,
) -> sqlx::Result<Option<FiatTransaction>> {
    let sql = AssertSqlSafe(format!(
        "INSERT INTO fiat_transaction
            (user_id, provider, external_provider_id, idempotency_key, amount, currency_code)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT ON CONSTRAINT uq_fiat_user_idempotency DO NOTHING
         RETURNING {COLS}"
    ));

    sqlx::query_as::<_, FiatTransaction>(sql)
    .bind(user_id)
    .bind(provider)
    .bind(external_id)
    .bind(idempotency_key)
    .bind(amount)
    .bind(currency)
    .fetch_optional(conn)
    .await
}

pub async fn find_by_idempotency_key(
    conn: &mut PgConnection,
    user_id: Uuid,
    key: &str,
) -> sqlx::Result<Option<FiatTransaction>> {
    let sql = AssertSqlSafe(format!(
        "SELECT {COLS} FROM fiat_transaction WHERE user_id = $1 AND idempotency_key = $2"
    ));

    sqlx::query_as::<_, FiatTransaction>(sql)
    .bind(user_id)
    .bind(key)
    .fetch_optional(conn)
    .await
}

pub async fn find_by_external_id(
    conn: &mut PgConnection,
    provider: &str,
    external_id: &str,
) -> sqlx::Result<Option<FiatTransaction>> {
    let sql = AssertSqlSafe(format!(
        "SELECT {COLS} FROM fiat_transaction WHERE provider = $1 AND external_provider_id = $2"
    ));

    sqlx::query_as::<_, FiatTransaction>(sql)
    .bind(provider)
    .bind(external_id)
    .fetch_optional(conn)
    .await
}

pub async fn list_deposits(
    conn: &mut PgConnection,
    user_id: Uuid,
    before: Option<DateTime<Utc>>,
    limit: i64,
) -> sqlx::Result<Vec<FiatTransaction>> {
    let sql = AssertSqlSafe(format!(
        "SELECT {COLS} FROM fiat_transaction
         WHERE user_id = $1 AND ($2::timestamptz IS NULL OR created_at < $2)
         ORDER BY created_at DESC, id DESC
         LIMIT $3"
    ));

    sqlx::query_as::<_, FiatTransaction>(sql)
    .bind(user_id)
    .bind(before)
    .bind(limit)
    .fetch_all(conn)
    .await
}

/// Only moves PENDING -> SUCCEEDED. Returns false if it was already finalised.
pub async fn mark_succeeded(conn: &mut PgConnection, id: Uuid, ledger_tx_id: Uuid) -> sqlx::Result<bool> {
    let res = sqlx::query(
        "UPDATE fiat_transaction
         SET status = 'SUCCEEDED', ledger_tx_id = $2, updated_at = now()
         WHERE id = $1 AND status = 'PENDING'",
    )
    .bind(id)
    .bind(ledger_tx_id)
    .execute(conn)
    .await?;
    Ok(res.rows_affected() == 1)
}

/// Only moves PENDING -> FAILED.
pub async fn mark_failed(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<bool> {
    let res = sqlx::query(
        "UPDATE fiat_transaction SET status = 'FAILED', updated_at = now()
         WHERE id = $1 AND status = 'PENDING'",
    )
    .bind(id)
    .execute(conn)
    .await?;
    Ok(res.rows_affected() == 1)
}