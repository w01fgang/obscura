use std::sync::Arc;

use obscura_browser::{lifecycle::WaitUntil, BrowserContext, Page};
use tokio::sync::{mpsc, oneshot};

use crate::extract::{extract_html, extract_text};

pub enum BrowserRequest {
    FetchPage {
        url: String,
        format: String,
        wait_until: String,
        reply: oneshot::Sender<anyhow::Result<String>>,
    },
    EvalPage {
        url: String,
        js: String,
        wait_until: String,
        reply: oneshot::Sender<anyhow::Result<serde_json::Value>>,
    },
    ScrapePages {
        urls: Vec<String>,
        format: String,
        wait_until: String,
        reply: oneshot::Sender<anyhow::Result<Vec<ScrapeResult>>>,
    },
}

#[derive(serde::Serialize)]
pub struct ScrapeResult {
    pub url: String,
    pub content: String,
    pub error: Option<String>,
}

pub async fn browser_worker(mut rx: mpsc::Receiver<BrowserRequest>) {
    let stealth = cfg!(feature = "stealth");
    let context = Arc::new(BrowserContext::with_options(
        "mcp".to_string(),
        None,
        stealth,
    ));
    let mut page_counter: u64 = 0;
    tracing::debug!(stealth, "browser_worker started");

    while let Some(req) = rx.recv().await {
        match req {
            BrowserRequest::FetchPage {
                url,
                format,
                wait_until,
                reply,
            } => {
                page_counter += 1;
                let id = format!("mcp-fetch-{}", page_counter);
                let ctx = context.clone();
                tokio::task::spawn_local(async move {
                    let result = fetch_one(&id, &url, &format, &wait_until, ctx).await;
                    let _ = reply.send(result);
                });
            }
            BrowserRequest::EvalPage {
                url,
                js,
                wait_until,
                reply,
            } => {
                page_counter += 1;
                let id = format!("mcp-eval-{}", page_counter);
                let ctx = context.clone();
                tokio::task::spawn_local(async move {
                    let result = eval_one(&id, &url, &js, &wait_until, ctx).await;
                    let _ = reply.send(result);
                });
            }
            BrowserRequest::ScrapePages {
                urls,
                format,
                wait_until,
                reply,
            } => {
                let ctx = context.clone();
                let start = page_counter + 1;
                page_counter += urls.len() as u64;
                tokio::task::spawn_local(async move {
                    let result = scrape_many(start, &urls, &format, &wait_until, ctx).await;
                    let _ = reply.send(Ok(result));
                });
            }
        }
    }
}

async fn fetch_one(
    id: &str,
    url: &str,
    format: &str,
    wait_until: &str,
    context: Arc<BrowserContext>,
) -> anyhow::Result<String> {
    let mut page = Page::new(id.to_string(), context);
    let wait = WaitUntil::from_str(wait_until);
    page.navigate_with_wait(url, wait).await?;
    Ok(render(&page, format))
}

async fn eval_one(
    id: &str,
    url: &str,
    js: &str,
    wait_until: &str,
    context: Arc<BrowserContext>,
) -> anyhow::Result<serde_json::Value> {
    let mut page = Page::new(id.to_string(), context);
    let wait = WaitUntil::from_str(wait_until);
    page.navigate_with_wait(url, wait).await?;
    Ok(page.evaluate(js))
}

async fn scrape_many(
    start_id: u64,
    urls: &[String],
    format: &str,
    wait_until: &str,
    context: Arc<BrowserContext>,
) -> Vec<ScrapeResult> {
    let mut handles = Vec::with_capacity(urls.len());
    for (i, url) in urls.iter().enumerate() {
        let id = format!("mcp-scrape-{}", start_id + i as u64);
        let url = url.clone();
        let format = format.to_string();
        let wait_until = wait_until.to_string();
        let ctx = context.clone();
        handles.push(tokio::task::spawn_local(async move {
            let res = fetch_one(&id, &url, &format, &wait_until, ctx).await;
            match res {
                Ok(content) => ScrapeResult {
                    url,
                    content,
                    error: None,
                },
                Err(e) => ScrapeResult {
                    url,
                    content: String::new(),
                    error: Some(e.to_string()),
                },
            }
        }));
    }
    let mut results = Vec::with_capacity(handles.len());
    for h in handles {
        match h.await {
            Ok(r) => results.push(r),
            Err(e) => results.push(ScrapeResult {
                url: String::new(),
                content: String::new(),
                error: Some(format!("task join error: {}", e)),
            }),
        }
    }
    results
}

fn render(page: &Page, format: &str) -> String {
    match format {
        "html" => extract_html(page),
        _ => extract_text(page),
    }
}
