use tracing::info;

#[actix_web::main]
async fn main() -> anyhow::Result<()> {
    logging::init();

    let client = awc::Client::default();

    let mut response = client
        .get("http://localhost:8080/healthcheck")
        .send()
        .await
        .map_err(|err| anyhow::anyhow!("healthcheck request failed: {err:#}"))?;

    let body = response.body().await?;

    anyhow::ensure!(body == "Healthy", "unexpected healthcheck body");

    info!("OK");
    Ok(())
}
