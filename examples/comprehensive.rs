use exa_client::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = ExaClient::builder()
        .api_key(std::env::var("EXA_API_KEY")?)
        .build();

    // Example 1: Basic search
    println!("=== Basic Search ===");
    let basic_request = SearchRequest::new("Latest developments in AI")
        .with_type(SearchType::Auto)
        .with_num_results(3);

    match client.search(&basic_request).await {
        Ok(response) => {
            println!("Found {} results", response.results.len());
            for result in &response.results {
                println!("  - {}", result.title.as_deref().unwrap_or("No title"));
                println!("    URL: {}", result.url);
            }
            if let Some(cost) = response.cost_dollars {
                println!("Cost: ${:.4}", cost.total);
            }
        }
        Err(e) => eprintln!("Error: {}", e),
    }

    // Example 2: Search with content options
    println!("\n=== Search with Text Content ===");
    let content_request = SearchRequest::new("Rust programming language")
        .with_type(SearchType::Fast)
        .with_num_results(2)
        .with_contents(
            ContentsOptions::new()
                .with_text(TextOptions::Simple(true))
                .with_highlights(HighlightsOptions::Simple(true)),
        );

    match client.search(&content_request).await {
        Ok(response) => {
            for result in &response.results {
                println!("Title: {}", result.title.as_deref().unwrap_or("No title"));
                if let Some(text) = &result.text {
                    println!("Text preview: {}...", &text[..text.len().min(200)]);
                }
                if let Some(highlights) = &result.highlights {
                    println!("Highlights:");
                    for highlight in highlights.iter().take(2) {
                        println!("  - {}", &highlight[..highlight.len().min(100)]);
                    }
                }
                println!();
            }
        }
        Err(e) => eprintln!("Error: {}", e),
    }

    // Example 3: Domain-filtered search
    println!("=== Domain-Filtered Search ===");
    let filtered_request = SearchRequest::new("machine learning research")
        .with_type(SearchType::Auto)
        .with_num_results(3)
        .with_include_domains(vec![
            "arxiv.org".to_string(),
            "openai.com".to_string(),
            "deepmind.com".to_string(),
        ]);

    match client.search(&filtered_request).await {
        Ok(response) => {
            for result in &response.results {
                println!("{}: {}", result.title.as_deref().unwrap_or("No title"), result.url);
            }
        }
        Err(e) => eprintln!("Error: {}", e),
    }

    // Example 4: Deep search with summary
    println!("\n=== Deep Search with Summary ===");
    let deep_request = SearchRequest::new("Quantum computing breakthroughs 2024")
        .with_type(SearchType::Deep)
        .with_num_results(2)
        .with_contents(
            ContentsOptions::new()
                .with_summary(SummaryOptions {
                    query: Some("Key breakthroughs and their implications".to_string()),
                    schema: None,
                }),
        );

    match client.search(&deep_request).await {
        Ok(response) => {
            for result in &response.results {
                println!("Title: {}", result.title.as_deref().unwrap_or("No title"));
                if let Some(summary) = &result.summary {
                    println!("Summary: {}", summary);
                }
                println!();
            }
        }
        Err(e) => eprintln!("Error: {}", e),
    }

    Ok(())
}
