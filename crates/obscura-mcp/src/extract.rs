use obscura_browser::Page;

pub fn extract_text(page: &Page) -> String {
    page.with_dom(|dom| match dom.query_selector("body") {
        Ok(Some(body)) => dom.text_content(body),
        _ => dom.text_content(dom.document()),
    })
    .unwrap_or_default()
}

pub fn extract_html(page: &Page) -> String {
    page.with_dom(|dom| dom.outer_html(dom.document()))
        .unwrap_or_default()
}
