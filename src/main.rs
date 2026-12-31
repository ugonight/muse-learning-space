use anyhow::Result;
use learning_space::{run, Config};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "learning_space=info,tower_http=info".into()),
        )
        .init();
    run(Config::from_env()).await
}
