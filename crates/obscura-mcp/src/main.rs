use rmcp::{transport::stdio, ServiceExt};
use tokio::sync::mpsc;
use tracing_subscriber::EnvFilter;

use obscura_mcp::server::ObscuraMcp;
use obscura_mcp::worker::browser_worker;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // stderr only — stdout is reserved for MCP JSON-RPC framing
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    let (tx, rx) = mpsc::channel(32);

    let worker_thread = std::thread::Builder::new()
        .name("obscura-mcp-browser".to_string())
        .spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("build single-threaded runtime for browser worker");
            let local = tokio::task::LocalSet::new();
            rt.block_on(local.run_until(browser_worker(rx)));
        })?;

    let service = ObscuraMcp::new(tx).serve(stdio()).await?;
    service.waiting().await?;

    // Drop sender by dropping ObscuraMcp via service drop above; worker exits when channel closes.
    if let Err(e) = worker_thread.join() {
        tracing::error!("browser worker thread panicked: {:?}", e);
    }

    Ok(())
}
