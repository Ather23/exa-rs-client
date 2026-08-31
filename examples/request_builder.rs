use exa_client::*;

fn main() {
    // Build a client (requires API key from environment)
    let _client = ExaClient::builder()
        .api_key(std::env::var("EXA_API_KEY").unwrap_or_else(|_| "your-api-key".to_string()))
        .build();

    // Create a basic search request
    let request = SearchRequest::new("Latest developments in AI")
        .with_type(SearchType::Auto)
        .with_num_results(10);

    // Print the JSON that would be sent
    println!("Request JSON:");
    println!("{}", serde_json::to_string_pretty(&request).unwrap());

    // Create a more complex request with content options
    let complex_request = SearchRequest::new("Rust programming")
        .with_type(SearchType::Fast)
        .with_num_results(5)
        .with_include_domains(vec!["rust-lang.org".to_string()])
        .with_contents(
            ContentsOptions::new()
                .with_text(TextOptions::Advanced(AdvancedTextOptions {
                    max_characters: Some(1000),
                    include_html_tags: Some(false),
                    verbosity: Some(Verbosity::Compact),
                    include_sections: None,
                    exclude_sections: None,
                }))
                .with_highlights(HighlightsOptions::Advanced(AdvancedHighlightsOptions {
                    query: Some("key features".to_string()),
                    dynamic: None,
                    max_characters: Some(500),
                    num_sentences: None,
                    highlights_per_url: None,
                })),
        );

    println!("\nComplex Request JSON:");
    println!("{}", serde_json::to_string_pretty(&complex_request).unwrap());

    // Example of using the client (commented out to avoid actual API call)
    /*
    #[tokio::main]
    async fn run() -> Result<(), Box<dyn std::error::Error>> {
        let response = client.search(&request).await?;
        
        for result in response.results {
            println!("Title: {}", result.title.unwrap_or_default());
            println!("URL: {}", result.url);
            if let Some(text) = result.text {
                println!("Content: {}", text);
            }
            println!();
        }
        
        Ok(())
    }
    */
}
