use exa_client::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = ExaClient::builder()
        .api_key(std::env::var("EXA_API_KEY")?)
        .build();

    let request = SearchRequest::new("Latest developments in AI")
        .with_type(SearchType::Auto)
        .with_num_results(5);

    let response = client.search(&request).await?;

    for result in response.results {
        println!("{}: {}", result.title.unwrap_or_default(), result.url);
    }

    Ok(())
}
