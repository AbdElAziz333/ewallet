//! Business rules. Owns the DB transactions.
use std::collections::HashMap;

use bigdecimal::BigDecimal;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    models::{AccountResponse, PostTransactionRequest, EntryRequest, TransactionResponse, TransferRequest},
    error::AppError,
    models::{EntryType, USER_WALLET},
    repositories as repo,
};

/// Get-or-create a user's wallet (and its balance row) atomically.
pub async fn get_or_create_account(
    pool: &PgPool,
    user_id: Uuid,
    currency: &str,
) -> Result<AccountResponse, AppError> {
    let mut tx = pool.begin().await?;
    let id = repo::upsert_wallet(&mut tx, user_id, currency).await?;
    repo::ensure_balance_row(&mut tx, id).await?;
    let account = repo::get_account(&mut tx, id).await?;
    tx.commit().await?;
    Ok(account)
}

/// P2P transfer. A transfer is just a 2-entry transaction.
pub async fn transfer(
    pool: &PgPool,
    from_user: Uuid,
    idempotency_key: &str,
    req: TransferRequest,
) -> Result<TransactionResponse, AppError> {
    if idempotency_key.is_empty() || idempotency_key.len() > 64 {
        return Err(AppError::Validation("Idempotency-Key must be 1-64 chars".into()));
    }

    if from_user == req.to_user_id {
        return Err(AppError::Validation("cannot transfer to yourself".into()));
    }

    let from_wallet = {
        let mut conn = pool.acquire().await?;
        repo::find_wallet(&mut conn, from_user, &req.currency_code).await?
    }
    .ok_or_else(|| AppError::Validation("you have no wallet in this currency".into()))?;

    // the recipient's wallet is created on demand
    let to_wallet = get_or_create_account(pool, req.to_user_id, &req.currency_code).await?.id;

    post_transaction(
        pool,
        PostTransactionRequest {
            // scoped per user so two users can't collide on the same key
            reference_id: format!("transfer:{from_user}:{idempotency_key}"),
            description: Some("P2P transfer".into()),
            entries: vec![
                EntryRequest { account_id: from_wallet, amount: req.amount.clone(), entry_type: EntryType::Debit },
                EntryRequest { account_id: to_wallet, amount: req.amount, entry_type: EntryType::Credit },
            ],
        },
    )
    .await
}

/// Core double-entry write path. Balance = credits - debits.
pub async fn post_transaction(
    pool: &PgPool,
    req: PostTransactionRequest,
) -> Result<TransactionResponse, AppError> {
    // 1. cheap validation before touching the DB
    if req.reference_id.trim().is_empty() || req.reference_id.len() > 200 {
        return Err(AppError::Validation("reference_id must be 1-200 chars".into()));
    }

    if req.entries.len() < 2 {
        return Err(AppError::Validation("at least 2 entries required".into()));
    }

    let zero = BigDecimal::from(0);

    if req.entries.iter().any(|e| e.amount <= zero) {
        return Err(AppError::Validation("amounts must be > 0".into()));
    }

    let mut tx = pool.begin().await?;

    // 2. idempotency: a repeated reference_id returns the original transaction
    let Some(txn) = repo::insert_transaction(&mut tx, &req.reference_id, req.description.as_deref()).await? else {
        tx.rollback().await?;
        let mut conn = pool.acquire().await?;
        let existing = repo::find_transaction_by_reference(&mut conn, &req.reference_id)
            .await?
            .ok_or(AppError::NotFound)?;
        return Ok(existing.into());
    };

    // 3. lock all affected balance rows, in sorted order (no deadlocks)
    let mut ids: Vec<Uuid> = req.entries.iter().map(|e| e.account_id).collect();
    ids.sort();
    ids.dedup();
    let locked = repo::lock_accounts(&mut tx, &ids).await?;

    if locked.len() != ids.len() {
        return Err(AppError::Validation("unknown account".into()));
    }

    let by_id: HashMap<Uuid, _> = locked.iter().map(|a| (a.id, a)).collect();

    // 4. per-account deltas and per-currency debit/credit totals
    let mut deltas: HashMap<Uuid, BigDecimal> = HashMap::new();
    let mut totals: HashMap<&str, (BigDecimal, BigDecimal)> = HashMap::new();

    for e in &req.entries {
        let acc = by_id[&e.account_id];
        if acc.status != "ACTIVE" {
            return Err(AppError::Validation(format!("account {} is not active", acc.id)));
        }

        let (_, scale) = e.amount.normalized().as_bigint_and_exponent();

        if scale > acc.decimals as i64 {
            return Err(AppError::Validation(format!(
                "{} supports at most {} decimals",
                acc.currency_code, acc.decimals
            )));
        }

        let (debits, credits) = totals
            .entry(acc.currency_code.as_str())
            .or_insert((zero.clone(), zero.clone()));

        let delta = deltas.entry(acc.id).or_insert_with(|| zero.clone());
        match e.entry_type {
            EntryType::Debit => {
                *debits += &e.amount;
                *delta -= &e.amount;
            }
            EntryType::Credit => {
                *credits += &e.amount;
                *delta += &e.amount;
            }
        }
    }

    // 5. debits must equal credits within each currency
    if totals.values().any(|(d, c)| d != c) {
        return Err(AppError::Validation("debits must equal credits per currency".into()));
    }

    // 6. user wallets can't go negative (system accounts can)
    for (id, delta) in &deltas {
        let acc = by_id[id];
        
        if acc.account_type == USER_WALLET && &acc.balance + delta < zero {
            return Err(AppError::InsufficientFunds);
        }
    }

    // 7. write entries and update balances
    for e in &req.entries {
        repo::insert_entry(&mut tx, txn.id, e.account_id, &e.amount, e.entry_type.as_str()).await?;
    }

    for (id, delta) in &deltas {
        repo::apply_delta(&mut tx, *id, delta).await?;
    }

    tx.commit().await?;
    Ok(txn.into())
}