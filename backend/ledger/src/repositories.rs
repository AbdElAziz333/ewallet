//! Plain SQL functions. They take `&mut PgConnection` so the service can run
//! several of them inside one DB transaction. No business logic here.
use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    dtos::{AccountResponse, EntryResponse},
    models::{Currency, LockedAccount, Transaction, USER_WALLET},
};

pub async fn list_currencies(conn: &mut PgConnection) -> sqlx::Result<Vec<Currency>> {
    sqlx::query_as::<_, Currency>(
        "SELECT code, name, type AS kind, decimals, is_active
         FROM currency WHERE is_active ORDER BY code",
    )
    .fetch_all(conn)
    .await
}

pub async fn list_accounts(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<Vec<AccountResponse>> {
    sqlx::query_as::<_, AccountResponse>(
        "SELECT a.id, a.currency_code, a.account_type, a.status, b.balance
         FROM account a JOIN account_balances b ON b.account_id = a.id
         WHERE a.user_id = $1 ORDER BY a.currency_code",
    )
    .bind(user_id)
    .fetch_all(conn)
    .await
}

pub async fn get_account(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<AccountResponse> {
    sqlx::query_as::<_, AccountResponse>(
        "SELECT a.id, a.currency_code, a.account_type, a.status, b.balance
         FROM account a JOIN account_balances b ON b.account_id = a.id
         WHERE a.id = $1",
    )
    .bind(id)
    .fetch_one(conn)
    .await
}

pub async fn account_belongs_to(conn: &mut PgConnection, account_id: Uuid, user_id: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM account WHERE id = $1 AND user_id = $2)")
        .bind(account_id)
        .bind(user_id)
        .fetch_one(conn)
        .await
}

pub async fn find_wallet(conn: &mut PgConnection, user_id: Uuid, currency: &str) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar(
        "SELECT id FROM account WHERE user_id = $1 AND currency_code = $2 AND account_type = $3",
    )
    .bind(user_id)
    .bind(currency)
    .bind(USER_WALLET)
    .fetch_optional(conn)
    .await
}

/// Always returns the account id; the no-op UPDATE makes RETURNING work on conflict.
pub async fn upsert_wallet(conn: &mut PgConnection, user_id: Uuid, currency: &str) -> sqlx::Result<Uuid> {
    sqlx::query_scalar(
        "INSERT INTO account (user_id, currency_code, account_type) VALUES ($1, $2, $3)
         ON CONFLICT ON CONSTRAINT unique_user_currency_wallet DO UPDATE SET status = account.status
         RETURNING id",
    )
    .bind(user_id)
    .bind(currency)
    .bind(USER_WALLET)
    .fetch_one(conn)
    .await
}

pub async fn ensure_balance_row(conn: &mut PgConnection, account_id: Uuid) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO account_balances (account_id) VALUES ($1) ON CONFLICT DO NOTHING")
        .bind(account_id)
        .execute(conn)
        .await?;
    Ok(())
}

pub async fn list_entries(
    conn: &mut PgConnection,
    account_id: Uuid,
    before: Option<DateTime<Utc>>,
    limit: i64,
) -> sqlx::Result<Vec<EntryResponse>> {
    sqlx::query_as::<_, EntryResponse>(
        "SELECT id, transaction_id, account_id, amount, type AS entry_type, created_at
         FROM entries
         WHERE account_id = $1 AND ($2::timestamptz IS NULL OR created_at < $2)
         ORDER BY created_at DESC, id DESC
         LIMIT $3",
    )
    .bind(account_id)
    .bind(before)
    .bind(limit)
    .fetch_all(conn)
    .await
}

/// Returns None if `reference_id` already exists (idempotent replay).
pub async fn insert_transaction(
    conn: &mut PgConnection,
    reference_id: &str,
    description: Option<&str>,
) -> sqlx::Result<Option<Transaction>> {
    sqlx::query_as::<_, Transaction>(
        "INSERT INTO transactions (reference_id, description) VALUES ($1, $2)
         ON CONFLICT (reference_id) DO NOTHING
         RETURNING id, reference_id, description, status, created_at",
    )
    .bind(reference_id)
    .bind(description)
    .fetch_optional(conn)
    .await
}

pub async fn find_transaction_by_reference(
    conn: &mut PgConnection,
    reference_id: &str,
) -> sqlx::Result<Option<Transaction>> {
    sqlx::query_as::<_, Transaction>(
        "SELECT id, reference_id, description, status, created_at FROM transactions WHERE reference_id = $1",
    )
    .bind(reference_id)
    .fetch_optional(conn)
    .await
}

/// Locks the balance rows. `ids` MUST be sorted so concurrent transfers lock in the same order.
pub async fn lock_accounts(conn: &mut PgConnection, ids: &[Uuid]) -> sqlx::Result<Vec<LockedAccount>> {
    sqlx::query_as::<_, LockedAccount>(
        "SELECT a.id, a.currency_code, a.account_type, a.status, c.decimals, b.balance
         FROM account_balances b
         JOIN account a ON a.id = b.account_id
         JOIN currency c ON c.code = a.currency_code
         WHERE a.id = ANY($1)
         ORDER BY a.id
         FOR UPDATE OF b",
    )
    .bind(ids)
    .fetch_all(conn)
    .await
}

pub async fn insert_entry(
    conn: &mut PgConnection,
    transaction_id: Uuid,
    account_id: Uuid,
    amount: &BigDecimal,
    entry_type: &str,
) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO entries (transaction_id, account_id, amount, type) VALUES ($1, $2, $3, $4)")
        .bind(transaction_id)
        .bind(account_id)
        .bind(amount)
        .bind(entry_type)
        .execute(conn)
        .await?;
    Ok(())
}

pub async fn apply_delta(conn: &mut PgConnection, account_id: Uuid, delta: &BigDecimal) -> sqlx::Result<()> {
    sqlx::query("UPDATE account_balances SET balance = balance + $2 WHERE account_id = $1")
        .bind(account_id)
        .bind(delta)
        .execute(conn)
        .await?;
    Ok(())
}