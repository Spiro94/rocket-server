mod error;
mod handlers;
mod models;

use rocket::{launch, routes};
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[launch] // replaces #[tokio::main] and #[actix_web::main]
async fn rocket() -> _ {
    // return type inferred by the macro
    // ── 1. Load .env ───────────────────────────────────────────────────────
    dotenvy::dotenv().ok();

    // ── 2. Logging ─────────────────────────────────────────────────────────
    // Rocket has built-in pretty logging. We add tracing for our own spans.
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rocket_server=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // ── 3. Database pool — same as before ──────────────────────────────────
    let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set in .env");

    let pool = PgPoolOptions::new()
        .max_connections(20)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&db_url)
        .await
        .expect("failed to connect to Postgres");

    // ── 4. Migrations — same as before ─────────────────────────────────────
    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("migrations failed");

    tracing::info!("server starting");

    // ── 5. Build the Rocket instance ───────────────────────────────────────
    rocket::build()
        .manage(pool) // registers PgPool as managed state (like with_state / app_data)
        .mount(
            "/",
            routes![
                // registers all route handlers
                handlers::health,
                handlers::list_notes,
                handlers::create_note,
                handlers::get_note,
                handlers::update_note,
                handlers::delete_note,
            ],
        )
    // Rocket reads Rocket.toml for port, workers, etc.
    // Defaults: port 8000, workers = num CPU cores
}
