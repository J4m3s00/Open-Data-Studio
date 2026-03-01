use std::time::Duration;

use actix_cors::Cors;
use actix_web::{App, HttpServer, http::header, middleware::Logger, web};
use backend::{
    api, config,
    error::{Error, Result},
    scheduler,
};
use dotenvy::dotenv;
use sqlx::{PgPool, postgres::PgPoolOptions};
use tracing::info;
use tracing_actix_web::TracingLogger;

#[actix_web::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    dotenv().ok();

    let db_pool = connect_to_postgres(5, Duration::from_secs(5))
        .await
        .expect("Failed to connect to Postgres database");

    // Start the background scheduler for cleanup jobs
    let _scheduler = scheduler::start_scheduler(db_pool.clone())
        .await
        .expect("Failed to start scheduler");

    HttpServer::new(move || {
        App::new()
            .wrap(
                Cors::default()
                    .allowed_origin("http://localhost:5173")
                    .allowed_methods(vec!["GET", "POST", "PUT", "DELETE", "PATCH"])
                    .allowed_headers(vec![header::CONTENT_TYPE, header::AUTHORIZATION])
                    .supports_credentials(),
            )
            .wrap(Logger::default())
            .wrap(TracingLogger::default())
            .app_data(web::Data::new(db_pool.clone()))
            .configure(api::configure)
    })
    .bind(("0.0.0.0", config::CONFIG.server_port))?
    .run()
    .await?;

    Ok(())
}

async fn connect_to_postgres(max_attempts: u32, wait_time: Duration) -> Result<PgPool> {
    let mut attempts = 0;
    loop {
        match PgPoolOptions::new()
            .max_connections(5)
            .connect_with(
                sqlx::postgres::PgConnectOptions::new()
                    .host(&config::CONFIG.postgres_host)
                    .port(config::CONFIG.postgres_port)
                    .username(&config::CONFIG.postgres_user)
                    .password(&config::CONFIG.postgres_password)
                    .database(&config::CONFIG.postgres_db),
            )
            .await
        {
            Ok(pool) => {
                info!(
                    "Connected to Postgres database successfully. After {} {}.",
                    attempts + 1,
                    if attempts == 0 { "attempt" } else { "attempts" }
                );
                return Ok(pool);
            }
            Err(e) => {
                attempts += 1;
                if attempts >= max_attempts {
                    return Err(Error::Database(e));
                }
                info!(
                    "Failed to connect to Postgres, attempt {}/{}. Retrying in {:?}...",
                    attempts, max_attempts, wait_time
                );
                tokio::time::sleep(wait_time).await;
            }
        }
    }
}
