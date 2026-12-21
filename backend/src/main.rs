use backend::config::Config;
use backend::db;
use backend::email::EmailClient;
use backend::logs;
use backend::redis::RedisCache;
use backend::state::AppState;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    logs::init_tracing();

    let config = Config::from_env()?;
    let addr = config.server_addr;

    tracing::info!("Connecting to Postgres and running migrations");
    let pool = db::connect_and_migrate(&config.database_url).await?;

    tracing::info!("Connecting to Redis");
    let redis_cache = RedisCache::connect(&config.redis_url).await?;

    tracing::info!(
        provider = %config.email_provider,
        smtp_host = %config.smtp_host,
        smtp_port = config.smtp_port,
        "Initializing sync email client"
    );
    let email_client = EmailClient::from_config(&config)?;

    let state = AppState {
        db: pool,
        redis: redis_cache,
        email: email_client,
        config,
    };

    let app = backend::build_router(state);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, "Backend server listening");

    axum::serve(listener, app).await?;
    Ok(())
}
