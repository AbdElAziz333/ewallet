use uuid::Uuid;

use crate::{
    models::AddressResponse,
    error::AppError,
    repositories as repo,
    state::{AppState, CHAIN_ETHEREUM},
    wallet,
};

/// Get-or-create the user's deposit address.
pub async fn get_or_create_address(state: &AppState, user_id: Uuid) -> Result<AddressResponse, AppError> {
    let mut conn = state.postgres.acquire().await?;

    if let Some(a) = repo::find_address(&mut conn, user_id, CHAIN_ETHEREUM).await? {
        return Ok(a.into());
    }

    // Two concurrent first requests may each burn an index; only one insert wins and the
    // unused derived address is never handed out. Gaps in the sequence are harmless.
    let index = repo::next_derivation_index(&mut conn).await?;
    let address = wallet::derive_eth_address(&state.master_secret, index)?;
    repo::insert_address(&mut conn, user_id, CHAIN_ETHEREUM, &address, index).await?;

    let stored = repo::find_address(&mut conn, user_id, CHAIN_ETHEREUM)
        .await?
        .ok_or(AppError::NotFound)?;
    
    Ok(stored.into())
}