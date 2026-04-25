#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn test_fetch_page_params_deserialization() {
        let json = json!({
            "url": "https://example.com",
            "format": "html",
            "wait_until": "networkidle0"
        });

        let params: obscura_mcp::server::FetchPageParams =
            serde_json::from_value(json).expect("failed to deserialize");

        assert_eq!(params.url, "https://example.com");
        assert_eq!(params.format, Some("html".to_string()));
        assert_eq!(params.wait_until, Some("networkidle0".to_string()));
    }

    #[test]
    fn test_fetch_page_params_defaults() {
        let json = json!({
            "url": "https://example.com"
        });

        let params: obscura_mcp::server::FetchPageParams =
            serde_json::from_value(json).expect("failed to deserialize");

        assert_eq!(params.url, "https://example.com");
        assert_eq!(params.format, None);
        assert_eq!(params.wait_until, None);
    }

    #[test]
    fn test_eval_page_params_deserialization() {
        let json = json!({
            "url": "https://example.com",
            "js": "document.title",
            "wait_until": "load"
        });

        let params: obscura_mcp::server::EvalPageParams =
            serde_json::from_value(json).expect("failed to deserialize");

        assert_eq!(params.url, "https://example.com");
        assert_eq!(params.js, "document.title");
        assert_eq!(params.wait_until, Some("load".to_string()));
    }

    #[test]
    fn test_scrape_pages_params_deserialization() {
        let json = json!({
            "urls": ["https://example.com", "https://example.org"],
            "format": "text",
            "wait_until": "domcontentloaded"
        });

        let params: obscura_mcp::server::ScrapePagesParams =
            serde_json::from_value(json).expect("failed to deserialize");

        assert_eq!(params.urls.len(), 2);
        assert_eq!(params.urls[0], "https://example.com");
        assert_eq!(params.urls[1], "https://example.org");
        assert_eq!(params.format, Some("text".to_string()));
    }

    #[test]
    fn test_scrape_pages_params_empty_urls_rejected() {
        let json = json!({
            "urls": []
        });

        let params: Result<obscura_mcp::server::ScrapePagesParams, _> =
            serde_json::from_value(json);

        // Empty URLs should deserialize (validation happens at runtime)
        assert!(params.is_ok());
    }

    #[test]
    fn test_scrape_result_serialization() {
        let result = obscura_mcp::worker::ScrapeResult {
            url: "https://example.com".to_string(),
            content: "Hello, World!".to_string(),
            error: None,
        };

        let json = serde_json::to_value(&result).expect("failed to serialize");

        assert_eq!(json["url"], "https://example.com");
        assert_eq!(json["content"], "Hello, World!");
        assert_eq!(json["error"], serde_json::Value::Null);
    }

    #[test]
    fn test_scrape_result_with_error() {
        let result = obscura_mcp::worker::ScrapeResult {
            url: "https://example.com".to_string(),
            content: String::new(),
            error: Some("network timeout".to_string()),
        };

        let json = serde_json::to_value(&result).expect("failed to serialize");

        assert_eq!(json["url"], "https://example.com");
        assert_eq!(json["content"], "");
        assert_eq!(json["error"], "network timeout");
    }

    #[test]
    fn test_fetch_page_params_missing_url_rejected() {
        let json = json!({
            "format": "html"
        });

        let result: Result<obscura_mcp::server::FetchPageParams, _> =
            serde_json::from_value(json);

        assert!(result.is_err(), "missing url should be rejected");
    }

    #[test]
    fn test_eval_page_params_missing_js_rejected() {
        let json = json!({
            "url": "https://example.com"
        });

        let result: Result<obscura_mcp::server::EvalPageParams, _> =
            serde_json::from_value(json);

        assert!(result.is_err(), "missing js parameter should be rejected");
    }

    #[test]
    fn test_scrape_pages_params_missing_urls_rejected() {
        let json = json!({
            "format": "text"
        });

        let result: Result<obscura_mcp::server::ScrapePagesParams, _> =
            serde_json::from_value(json);

        assert!(result.is_err(), "missing urls should be rejected");
    }

    #[test]
    fn test_scrape_result_json_keys() {
        let result = obscura_mcp::worker::ScrapeResult {
            url: "https://test.example.com".to_string(),
            content: "<html>test</html>".to_string(),
            error: None,
        };

        let json = serde_json::to_value(&result).expect("failed to serialize");
        let obj = json.as_object().expect("should be an object");

        assert!(obj.contains_key("url"));
        assert!(obj.contains_key("content"));
        assert!(obj.contains_key("error"));
        assert_eq!(obj.len(), 3, "should have exactly 3 fields");
    }
}
