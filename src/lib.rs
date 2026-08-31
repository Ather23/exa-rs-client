//! # Exa Client
//!
//! A Rust client library for the [Exa AI Search API](https://exa.ai).
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use exa_client::*;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = ExaClient::builder()
//!         .api_key(std::env::var("EXA_API_KEY")?)
//!         .build();
//!
//!     let request = SearchRequest::new("Latest developments in AI")
//!         .with_type(SearchType::Auto)
//!         .with_num_results(10);
//!
//!     let response = client.search(&request).await?;
//!
//!     for result in response.results {
//!         println!("{}: {}", result.title.unwrap_or_default(), result.url);
//!     }
//!
//!     Ok(())
//! }
//! ```

pub mod client;
pub mod error;
pub mod models;

pub use client::*;
pub use error::*;
pub use models::*;
