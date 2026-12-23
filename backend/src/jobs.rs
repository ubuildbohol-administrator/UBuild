//! Scheduled maintenance. Every step is idempotent and safe to run on several instances at once.
use std::time::Duration;

use tokio::time::{MissedTickBehavior, interval};
use uuid::Uuid;

use crate::{errors::Result, exec, services::images::VARIANTS, services::supabase, state::AppState};

/// Runs once at startup and then every ten minutes, so a finished week is archived within ten minutes
/// of Monday 00:00 in Manila, or as soon as the service is running again.
pub async fn run(state: AppState) {
    let mut tick = interval(Duration::from_secs(600));
    tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        tick.tick().await;
        if let Err(error) = maintain(&state).await {
            tracing::error!(code = %error.code, "maintenance failed; it will be retried");
        }
    }
}

pub async fn maintain(state: &AppState) -> Result<()> {
    let mut tx = state.db.begin(None).await?;
    let weeks: i32 = sqlx::query_scalar("select app.archive_weeks()").fetch_one(&mut *tx).await?;
    exec!(tx, "select app.purge_expired()")?;
    tx.commit().await?;
    if weeks > 0 {
        tracing::info!(weeks, "archived weekly leaderboards");
        state.cache.clear();
    }

    // Files are deleted before their queue entries, so a failure only means trying again.
    let mut tx = state.db.begin(None).await?;
    let folders: Vec<String> =
        sqlx::query_scalar("select storage_path from storage_garbage order by created_at limit 100").fetch_all(&mut *tx).await?;
    if !folders.is_empty() {
        let files: Vec<String> = folders.iter().flat_map(|f| VARIANTS.iter().map(move |(name, ..)| format!("{f}/{name}.webp"))).collect();
        supabase::remove(state, &files).await?;
        exec!(tx, "delete from storage_garbage where storage_path = any($1)", &folders)?;
    }
    tx.commit().await?;

    let mut tx = state.db.begin(None).await?;
    exec!(tx, "select app.offer_badges()")?;
    tx.commit().await?;
    // Three each time: invitations share the hourly email limit with sign-in codes.
    for _ in 0..3 {
        let mut tx = state.db.begin(None).await?;
        let next: Option<(Uuid, String)> =
            sqlx::query_as("select user_id, email from app.next_badge_email()").fetch_optional(&mut *tx).await?;
        tx.commit().await?;
        let Some((user, email)) = next else { break };
        if let Err(error) = supabase::send_badge_invitation(state, &email).await {
            let mut tx = state.db.begin(None).await?;
            exec!(tx, "select app.badge_email_failed($1)", user)?;
            tx.commit().await?;
            return Err(error);
        }
    }
    Ok(())
}
