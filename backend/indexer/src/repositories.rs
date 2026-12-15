use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

use crate::models::{DepositAddress, DetectedDeposit};

const DEPOSIT_COLS: &str = "id, chain_name, tx_hash, log_index, block_number, block_hash, user_id, \
    sender_address, recipient_address, currency_code, amount, status, confirmations, ledger_tx_id, \
    created_at, updated_at";

pub async fn find_address(conn: &mut PgConnection, user_id: Uuid, chain: &str) -> sqlx::Result<Option<DepositAddress>> {
    sqlx::query_as::<_, DepositAddress>(
        "SELECT id, user_id, chain_name, address, derivation_index, created_at
         FROM deposit_addresses WHERE user_id = $1 AND chain_name = $2",
    )
    .bind(user_id)
    .bind(chain)
    .fetch_optional(conn)
    .await
}

pub async fn next_derivation_index(conn: &mut PgConnection) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT nextval('deposit_address_index_seq')").fetch_one(conn).await
}

pub async fn insert_address(
    conn: &mut PgConnection,
    user_id: Uuid,
    chain: &str,
    address: &str,
    index: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO deposit_addresses (user_id, chain_name, address, derivation_index)
         VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING",
    )
    .bind(user_id)
    .bind(chain)
    .bind(address)
    .bind(index)
    .execute(conn)
    .await?;
    Ok(())
}

/// (lowercase address, user_id) for every issued address on the chain.
pub async fn address_map(conn: &mut PgConnection, chain: &str) -> sqlx::Result<Vec<(String, Uuid)>> {
    sqlx::query_as::<_, (String, Uuid)>("SELECT address, user_id FROM deposit_addresses WHERE chain_name = $1")
        .bind(chain)
        .fetch_all(conn)
        .await
}

pub async fn get_cursor(conn: &mut PgConnection, chain: &str) -> sqlx::Result<Option<i64>> {
    sqlx::query_scalar("SELECT last_block_number FROM indexer_cursors WHERE chain_name = $1")
        .bind(chain)
        .fetch_optional(conn)
        .await
}

pub async fn set_cursor(conn: &mut PgConnection, chain: &str, block: i64) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO indexer_cursors (chain_name, last_block_number) VALUES ($1, $2)
         ON CONFLICT (chain_name) DO UPDATE
         SET last_block_number = GREATEST(indexer_cursors.last_block_number, EXCLUDED.last_block_number),
             updated_at = now()",
    )
    .bind(chain)
    .bind(block)
    .execute(conn)
    .await?;
    Ok(())
}

pub struct NewDeposit<'a> {
    pub chain: &'a str,
    pub tx_hash: &'a str,
    pub log_index: i32,
    pub block_number: i64,
    pub block_hash: &'a str,
    pub user_id: Uuid,
    pub sender: &'a str,
    pub recipient: &'a str,
    pub currency: &'a str,
    pub amount: &'a BigDecimal,
}

/// Idempotent. Re-scanning the same block does nothing. If the same tx now sits in a different
/// block (a reorg), an unfinished deposit is moved to the new block and reset to DETECTED.
/// CONFIRMED and CREDITED rows are never touched.
pub async fn upsert_detected(conn: &mut PgConnection, d: &NewDeposit<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO detected_deposits
            (chain_name, tx_hash, log_index, block_number, block_hash, user_id,
             sender_address, recipient_address, currency_code, amount)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         ON CONFLICT ON CONSTRAINT uq_deposit_tx DO UPDATE
         SET block_number = EXCLUDED.block_number,
             block_hash = EXCLUDED.block_hash,
             status = 'DETECTED',
             confirmations = 0,
             updated_at = now()
         WHERE detected_deposits.status IN ('DETECTED', 'REORGED')
           AND detected_deposits.block_hash <> EXCLUDED.block_hash",
    )
    .bind(d.chain)
    .bind(d.tx_hash)
    .bind(d.log_index)
    .bind(d.block_number)
    .bind(d.block_hash)
    .bind(d.user_id)
    .bind(d.sender)
    .bind(d.recipient)
    .bind(d.currency)
    .bind(d.amount)
    .execute(conn)
    .await?;

    Ok(())
}

pub async fn list_pending(conn: &mut PgConnection, chain: &str) -> sqlx::Result<Vec<DetectedDeposit>> {
    let sql = AssertSqlSafe(format!(
        "SELECT {DEPOSIT_COLS} FROM detected_deposits
         WHERE chain_name = $1 AND status IN ('DETECTED', 'CONFIRMED')
         ORDER BY block_number LIMIT 200"
    ));

    sqlx::query_as::<_, DetectedDeposit>(sql)
    .bind(chain)
    .fetch_all(conn)
    .await
}

pub async fn set_confirmations(conn: &mut PgConnection, id: Uuid, confirmations: i32) -> sqlx::Result<()> {
    sqlx::query("UPDATE detected_deposits SET confirmations = $2, updated_at = now() WHERE id = $1 AND status = 'DETECTED'")
        .bind(id)
        .bind(confirmations)
        .execute(conn)
        .await?;

    Ok(())
}

pub async fn mark_confirmed(conn: &mut PgConnection, id: Uuid, confirmations: i32) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE detected_deposits SET status = 'CONFIRMED', confirmations = $2, updated_at = now()
         WHERE id = $1 AND status = 'DETECTED'",
    )
    .bind(id)
    .bind(confirmations)
    .execute(conn)
    .await?;

    Ok(())
}

pub async fn mark_reorged(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query("UPDATE detected_deposits SET status = 'REORGED', updated_at = now() WHERE id = $1 AND status = 'DETECTED'")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

pub async fn mark_credited(conn: &mut PgConnection, id: Uuid, ledger_tx_id: Uuid) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE detected_deposits SET status = 'CREDITED', ledger_tx_id = $2, updated_at = now()
         WHERE id = $1 AND status = 'CONFIRMED'",
    )
    .bind(id)
    .bind(ledger_tx_id)
    .execute(conn)
    .await?;

    Ok(())
}

pub async fn list_user_deposits(
    conn: &mut PgConnection,
    user_id: Uuid,
    before: Option<DateTime<Utc>>,
    limit: i64,
) -> sqlx::Result<Vec<DetectedDeposit>> {
    let sql = AssertSqlSafe(format!(
        "SELECT {DEPOSIT_COLS} FROM detected_deposits
        WHERE user_id = $1 AND ($2::timestamptz IS NULL OR created_at < $2)
        ORDER BY created_at DESC, id DESC LIMIT $3"
    ));

    sqlx::query_as::<_, DetectedDeposit>(sql)
    .bind(user_id)
    .bind(before)
    .bind(limit)
    .fetch_all(conn)
    .await
}