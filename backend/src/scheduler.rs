use sqlx::PgPool;
use tokio_cron_scheduler::{Job, JobScheduler};
use tracing::{error, info};

use crate::db::{auth::Session, password_reset::PasswordResetToken};

/// Initialize and start the background job scheduler
pub async fn start_scheduler(db: PgPool) -> Result<JobScheduler, Box<dyn std::error::Error>> {
    let scheduler = JobScheduler::new().await?;

    // Daily cleanup job - runs at 3:00 AM every day
    let db_clone = db.clone();
    let cleanup_job = Job::new_async("0 0 3 * * *", move |_uuid, _lock| {
        let db = db_clone.clone();
        Box::pin(async move {
            info!("Running daily cleanup job...");

            // Cleanup expired sessions
            match Session::cleanup_expired_sessions(&db).await {
                Ok(count) => info!("Deleted {} expired/revoked sessions", count),
                Err(e) => error!("Failed to cleanup sessions: {}", e),
            }

            // Cleanup orphaned token history
            match Session::cleanup_orphaned_token_history(&db).await {
                Ok(count) => info!("Deleted {} orphaned token history entries", count),
                Err(e) => error!("Failed to cleanup token history: {}", e),
            }

            // Cleanup expired password reset tokens
            match PasswordResetToken::cleanup_all_expired_tokens(&db).await {
                Ok(count) => info!("Deleted {} expired password reset tokens", count),
                Err(e) => error!("Failed to cleanup password reset tokens: {}", e),
            }

            info!("Daily cleanup job completed");
        })
    })?;

    scheduler.add(cleanup_job).await?;
    scheduler.start().await?;

    info!("Scheduler started - cleanup job scheduled for 3:00 AM daily");

    Ok(scheduler)
}
