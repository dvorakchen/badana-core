#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = ::badana_core::config::AppConfig::from_env();
    ::badana_core::App::new(config).run().await
}
