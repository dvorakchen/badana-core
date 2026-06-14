#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = ::badana_core::config::AppConfig::from_env();
    let app = ::badana_core::App::new(config)?;
    app.run().await
}
