//! Background worker: scan -> confirm -> credit, in a loop.
//!
//! Lifecycle of a deposit:
//!   DETECTED  seen in a block (not yet deep enough)
//!   CONFIRMED deep enough AND the block hash on chain still matches (no reorg)
//!   CREDITED  ledger credited (idempotent via reference_id)
//!   REORGED   the block was dropped before it got deep enough
use std::{collections::HashMap, str::FromStr, time::Duration};

use bigdecimal::BigDecimal;
use uuid::Uuid;

use crate::{
    error::AppError,
    repositories::{self as repo, NewDeposit},
    state::{AppState, CHAIN_ETHEREUM, CURRENCY_ETH},
};

/// Max new blocks scanned per tick (catch-up speed limit, keeps RPC usage sane).
const MAX_BLOCKS_PER_TICK: i64 = 50;

pub async fn run(state: AppState) {
    tracing::info!("poller started (confirmations = {})", state.confirmations);
    let mut interval = tokio::time::interval(Duration::from_secs(state.poll_interval_secs));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        interval.tick().await;

        if let Err(e) = tick(&state).await {
            // never crash the loop: RPC hiccups and ledger downtime are expected
            tracing::error!("poller tick failed: {e:?}");
        }
    }
}

async fn tick(s: &AppState) -> Result<(), AppError> {
    let head = s.rpc.block_number().await?;
    scan(s, head).await?;
    confirm_and_credit(s, head).await?;
    Ok(())
}

/// Look for native ETH transfers to our deposit addresses.
///
/// Each tick also RE-scans the last `confirmations` blocks before the cursor. That heals shallow
/// reorgs (a tx re-included in a new block gets its block updated) and catches deposits that
/// landed right after an address was created. Re-scans are idempotent thanks to the upsert.
async fn scan(s: &AppState, head: i64) -> Result<(), AppError> {
    let mut conn = s.postgres.acquire().await?;

    let last = match repo::get_cursor(&mut conn, CHAIN_ETHEREUM).await? {
        Some(c) => c,
        None => {
            let start = s.start_block.unwrap_or(head).max(1) - 1;
            repo::set_cursor(&mut conn, CHAIN_ETHEREUM, start).await?;
            start
        }
    };

    let from = (last + 1 - s.confirmations).max(0);
    let to = head.min(last + MAX_BLOCKS_PER_TICK);

    if to < from {
        return Ok(());
    }

    let addresses: HashMap<String, Uuid> = repo::address_map(&mut conn, CHAIN_ETHEREUM).await?.into_iter().collect();

    if addresses.is_empty() {
        repo::set_cursor(&mut conn, CHAIN_ETHEREUM, to).await?;
        return Ok(());
    }

    let mut scanned_to = last;
    for n in from..=to {
        let Some(block) = s.rpc.block_with_txs(n).await? else { break };

        for tx in &block.transactions {
            let Some(to_addr) = tx.to.as_deref() else { continue };

            let Some(user_id) = addresses.get(&to_addr.to_lowercase()) else { continue };

            let Some(wei) = parse_hex_u128(&tx.value) else {
                tracing::warn!("unparseable value in tx {}", tx.hash);
                continue;
            };

            if wei == 0 {
                continue;
            }

            // wei -> ETH exactly, e.g. "1000000000000000000e-18" = 1
            let amount = BigDecimal::from_str(&format!("{wei}e-18"))
                .map_err(|e| AppError::Internal(format!("amount: {e}")))?;

            repo::upsert_detected(
                &mut conn,
                &NewDeposit {
                    chain: CHAIN_ETHEREUM,
                    tx_hash: &tx.hash,
                    log_index: 0,
                    block_number: n,
                    block_hash: &block.hash,
                    user_id: *user_id,
                    sender: &tx.from,
                    recipient: &to_addr.to_lowercase(),
                    currency: CURRENCY_ETH,
                    amount: &amount,
                },
            )
            .await?;
            tracing::info!("detected deposit {} in block {n}", tx.hash);
        }

        scanned_to = scanned_to.max(n);
    }

    repo::set_cursor(&mut conn, CHAIN_ETHEREUM, scanned_to).await?;
    Ok(())
}

/// Advance every unfinished deposit as far as it can go.
async fn confirm_and_credit(s: &AppState, head: i64) -> Result<(), AppError> {
    let mut conn = s.postgres.acquire().await?;
    let pending = repo::list_pending(&mut conn, CHAIN_ETHEREUM).await?;

    for d in pending {
        let confirmations = (head - d.block_number + 1).max(0);

        if d.status == "DETECTED" {
            if confirmations < s.confirmations {
                repo::set_confirmations(&mut conn, d.id, confirmations as i32).await?;
                continue;
            }

            // deep enough: make sure our block is still part of the canonical chain
            match s.rpc.block_hash(d.block_number).await {
                Ok(Some(hash)) if hash == d.block_hash => {
                    repo::mark_confirmed(&mut conn, d.id, confirmations as i32).await?;
                }
                Ok(_) => {
                    tracing::warn!("deposit {} reorged out of block {}", d.tx_hash, d.block_number);
                    repo::mark_reorged(&mut conn, d.id).await?;
                    continue;
                }
                Err(e) => {
                    tracing::error!("block hash check failed: {e:?}");
                    continue;
                }
            }
        }

        // CONFIRMED -> CREDITED. On failure it stays CONFIRMED and is retried next tick;
        // the ledger reference_id guarantees we never credit twice.
        match s
            .ledger
            .credit_deposit(
                &format!("crypto-deposit:{}", d.id),
                "Crypto deposit",
                d.user_id,
                &d.currency_code,
                &d.amount,
            )
            .await
        {
            Ok(ledger_tx_id) => {
                repo::mark_credited(&mut conn, d.id, ledger_tx_id).await?;
                tracing::info!("credited deposit {} ({} {})", d.tx_hash, d.amount, d.currency_code);
            }
            Err(e) => tracing::error!("ledger credit failed for {}: {e:?}", d.tx_hash),
        }
    }

    Ok(())
}

fn parse_hex_u128(s: &str) -> Option<u128> {
    u128::from_str_radix(s.trim_start_matches("0x"), 16).ok()
}