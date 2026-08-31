use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// The search mode to use for the query.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SearchType {
    /// Optimized for minimum response time, trading some search depth for speed
    /// in real-time experiences such as chat, voice agents, and autocomplete.
    Instant,

    /// Returns high-quality results with reduced latency, making it a good fit
    /// for user-facing search and interactive workflows.
    Fast,

    /// Balanced mode that optimizes for both quality and speed. Recommended for
    /// most applications.
    Auto,

    /// Performs lightweight research with synthesized results and a consistent
    /// 4-second latency, lower than full deep search.
    DeepLite,

    /// Conducts comprehensive multi-step research with synthesis.
    Deep,

    /// Adds stronger reasoning for complex analysis and decision-making tasks.
    DeepReasoning,
}

/// A data category to focus the search on.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    /// Focus on company pages and business information.
    Company,

    /// Focus on scholarly publications such as research papers, preprints, and
    /// journal articles, with structured metadata like authors, venue, and citations.
    Publication,

    /// Focus on news articles and journalism.
    News,

    /// Focus on personal websites and blogs.
    PersonalSite,

    /// Focus on financial reports and filings.
    FinancialReport,

    /// Focus on finding people profiles. Has improved quality for this purpose.
    People,

    /// Any other custom category string used as a hint for search.
    Custom(String),
}

/// Enterprise-only compliance mode.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Compliance {
    /// HIPAA compliance mode. Requires cache-only retrieval with supported parameters.
    Hipaa,
}

/// Controls text rendering verbosity for extracted page content.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verbosity {
    /// Focuses on main content only.
    Compact,

    /// Includes more surrounding page context.
    Standard,

    /// Requests the most complete rendered text available.
    Full,
}

/// Deprecated: Use `max_age_hours` instead for content freshness control.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Livecrawl {
    /// Never use live crawling.
    Never,

    /// Always use live crawling.
    Always,

    /// Use live crawling as fallback if cached content is unavailable.
    Fallback,

    /// Prioritize live crawling.
    Preferred,
}

/// Semantic page sections for filtering text extraction.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Section {
    /// Header section of the page.
    Header,

    /// Navigation menus and links.
    Navigation,

    /// Banner or hero sections.
    Banner,

    /// Main body content.
    Body,

    /// Sidebar content.
    Sidebar,

    /// Footer section.
    Footer,

    /// Metadata sections.
    Metadata,
}

/// The main search request body sent to the Exa API.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SearchRequest {
    /// The query string for the search.
    pub query: String,

    /// The search mode to use. Defaults to `auto` if not specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<SearchType>,

    /// Number of results to return. Limits vary by search type. The maximum
    /// public limit is 100 results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_results: Option<u32>,

    /// List of domains or domain paths to include in the search. Each entry can
    /// be a hostname (e.g., `example.com`), a hostname with a path prefix (e.g.,
    /// `example.com/docs`), or a wildcard subdomain (e.g., `*.example.com`).
    /// Results will only come from the matching domains or paths.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_domains: Option<Vec<String>>,

    /// List of domains or domain paths to exclude from search results. Each entry
    /// can be a hostname, a hostname with a path prefix, or a wildcard subdomain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_domains: Option<Vec<String>>,

    /// Only links with a published date after this will be returned.
    /// Must be specified in ISO 8601 format (e.g., `2023-01-01T00:00:00.000Z`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_published_date: Option<String>,

    /// Only links with a published date before this will be returned.
    /// Must be specified in ISO 8601 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_published_date: Option<String>,

    /// Content options for text, highlights, summary, extras, and freshness controls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contents: Option<ContentsOptions>,

    /// A data category to focus on. Known categories include `company`,
    /// `publication`, `news`, `personal site`, `financial report`, and `people`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<Category>,

    /// The two-letter ISO country code of the user, e.g., `US`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_location: Option<String>,

    /// Enterprise-only compliance mode. Set to `hipaa` for HIPAA mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compliance: Option<Compliance>,

    /// Enable content moderation to filter unsafe content from search results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moderation: Option<bool>,

    /// JSON schema for synthesized output. Supported root types are "text" and
    /// "object". When provided, the response includes an output object whose
    /// content matches this schema.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_schema: Option<OutputSchema>,

    /// Additional instructions that guide generated output or agent behavior.
    /// Use this for source preferences, novelty constraints, or other behavior guidance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_prompt: Option<String>,

    /// Requests server-sent events for synthesized output streaming. Streaming
    /// is currently used only when `output_schema` is provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,

    /// Additional query variations for deep-search variants. Only works with a
    /// deep-search type. When provided, these queries are used alongside the
    /// main query for broader results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_queries: Option<Vec<String>>,
}

impl SearchRequest {
    /// Create a new search request with the given query string.
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            ..Default::default()
        }
    }

    /// Set the search mode (instant, fast, auto, deep-lite, deep, deep-reasoning).
    pub fn with_type(mut self, search_type: SearchType) -> Self {
        self.r#type = Some(search_type);
        self
    }

    /// Set the number of results to return (1-100).
    pub fn with_num_results(mut self, num: u32) -> Self {
        self.num_results = Some(num);
        self
    }

    /// Restrict results to only these domains or domain paths.
    pub fn with_include_domains(mut self, domains: Vec<String>) -> Self {
        self.include_domains = Some(domains);
        self
    }

    /// Exclude results from these domains or domain paths.
    pub fn with_exclude_domains(mut self, domains: Vec<String>) -> Self {
        self.exclude_domains = Some(domains);
        self
    }

    /// Only return results published after this date (ISO 8601 format).
    pub fn with_start_published_date(mut self, date: impl Into<String>) -> Self {
        self.start_published_date = Some(date.into());
        self
    }

    /// Only return results published before this date (ISO 8601 format).
    pub fn with_end_published_date(mut self, date: impl Into<String>) -> Self {
        self.end_published_date = Some(date.into());
        self
    }

    /// Set content options for text, highlights, summary, and extras.
    pub fn with_contents(mut self, contents: ContentsOptions) -> Self {
        self.contents = Some(contents);
        self
    }

    /// Set the data category to focus the search on.
    pub fn with_category(mut self, category: Category) -> Self {
        self.category = Some(category);
        self
    }

    /// Set the user's location as a two-letter ISO country code (e.g., "US").
    pub fn with_user_location(mut self, location: impl Into<String>) -> Self {
        self.user_location = Some(location.into());
        self
    }

    /// Set the compliance mode (e.g., HIPAA).
    pub fn with_compliance(mut self, compliance: Compliance) -> Self {
        self.compliance = Some(compliance);
        self
    }

    /// Enable or disable content moderation for unsafe content filtering.
    pub fn with_moderation(mut self, enabled: bool) -> Self {
        self.moderation = Some(enabled);
        self
    }

    /// Set a JSON schema for synthesized structured output.
    pub fn with_output_schema(mut self, schema: OutputSchema) -> Self {
        self.output_schema = Some(schema);
        self
    }

    /// Set additional instructions to guide generated output or agent behavior.
    pub fn with_system_prompt(mut self, prompt: impl Into<String>) -> Self {
        self.system_prompt = Some(prompt.into());
        self
    }

    /// Enable or disable streaming for synthesized output (requires `output_schema`).
    pub fn with_stream(mut self, enabled: bool) -> Self {
        self.stream = Some(enabled);
        self
    }

    /// Set additional query variations for deep-search variants.
    pub fn with_additional_queries(mut self, queries: Vec<String>) -> Self {
        self.additional_queries = Some(queries);
        self
    }
}

/// Options for controlling what content to extract from search results.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ContentsOptions {
    /// Text extraction options for each result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<TextOptions>,

    /// Text snippets the LLM identifies as most relevant from each page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highlights: Option<HighlightsOptions>,

    /// Options for LLM-generated summary of the webpage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<SummaryOptions>,

    /// Extra parameters for links, images, and code blocks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extras: Option<ExtrasOptions>,

    /// Maximum age of cached content in hours. Positive values use cached content
    /// if it is less than this many hours old; 0 fetches fresh content; -1 always
    /// uses cache. Maximum supported value is 720 hours.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_age_hours: Option<i32>,

    /// The number of subpages to crawl. The actual number crawled may be limited
    /// by system constraints.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subpages: Option<u32>,

    /// Term to find specific subpages of search results. Can be a single string
    /// or an array of strings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subpage_target: Option<SubpageTarget>,

    /// Deprecated: Use `max_age_hours` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub livecrawl: Option<Livecrawl>,

    /// The timeout for livecrawling in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub livecrawl_timeout: Option<u32>,
}

impl ContentsOptions {
    /// Create a new empty contents options builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set text extraction options.
    pub fn with_text(mut self, text: TextOptions) -> Self {
        self.text = Some(text);
        self
    }

    /// Set highlights extraction options.
    pub fn with_highlights(mut self, highlights: HighlightsOptions) -> Self {
        self.highlights = Some(highlights);
        self
    }

    /// Set summary generation options.
    pub fn with_summary(mut self, summary: SummaryOptions) -> Self {
        self.summary = Some(summary);
        self
    }

    /// Set extra content options (links, images, code blocks).
    pub fn with_extras(mut self, extras: ExtrasOptions) -> Self {
        self.extras = Some(extras);
        self
    }

    /// Set maximum age of cached content in hours.
    pub fn with_max_age_hours(mut self, hours: i32) -> Self {
        self.max_age_hours = Some(hours);
        self
    }

    /// Set the number of subpages to crawl.
    pub fn with_subpages(mut self, count: u32) -> Self {
        self.subpages = Some(count);
        self
    }

    /// Set the target term(s) for finding specific subpages.
    pub fn with_subpage_target(mut self, target: SubpageTarget) -> Self {
        self.subpage_target = Some(target);
        self
    }
}

/// Text extraction options for search results.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TextOptions {
    /// Simple toggle: `true` returns full page text with default settings.
    Simple(bool),

    /// Advanced options for controlling text extraction.
    Advanced(AdvancedTextOptions),
}

/// Advanced options for controlling text extraction from pages.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedTextOptions {
    /// Maximum character limit for the full page text. Useful for controlling
    /// response size and API costs. Maximum supported value is 10000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_characters: Option<u32>,

    /// If true, include lightweight HTML tags in returned text instead of plain
    /// markdown-style text. Use `max_age_hours: 0` when you need this applied
    /// to freshly fetched content.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_html_tags: Option<bool>,

    /// Controls text rendering verbosity: compact (main content), standard
    /// (more context), or full (most complete).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verbosity: Option<Verbosity>,

    /// Only include content from these semantic page sections.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_sections: Option<Vec<Section>>,

    /// Exclude content from these semantic page sections.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_sections: Option<Vec<Section>>,
}

/// Options for extracting relevant text snippets (highlights) from pages.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum HighlightsOptions {
    /// Simple toggle: `true` returns highlights with default settings.
    Simple(bool),

    /// Advanced options for steering highlight extraction.
    Advanced(AdvancedHighlightsOptions),
}

/// Advanced options for controlling highlight extraction from pages.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedHighlightsOptions {
    /// Custom query that guides which highlights the LLM picks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,

    /// Enable Dynamic Highlights (research preview): considers all results
    /// together and allocates a single shared context budget across the result
    /// set instead of a per-document budget. Not compatible with `max_characters`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic: Option<bool>,

    /// Maximum number of characters to return for highlights per URL.
    /// Maximum supported value is 10000. Not compatible with `dynamic`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_characters: Option<u32>,

    /// Deprecated: Will be removed in a future release. Currently mapped to a
    /// character budget of about 1333 characters per sentence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_sentences: Option<u32>,

    /// Deprecated: Will be removed in a future release. Currently ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highlights_per_url: Option<u32>,
}

/// Options for LLM-generated summary of a webpage.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SummaryOptions {
    /// Custom query for the LLM-generated summary.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,

    /// JSON schema for structured output from summary.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema: Option<serde_json::Value>,
}

/// Extra parameters for extracting links, images, and code blocks from pages.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ExtrasOptions {
    /// Number of URLs to return from each webpage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<u32>,

    /// Number of images to return for each result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_links: Option<u32>,

    /// Number of rich image links to return for each result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rich_image_links: Option<u32>,

    /// Number of rich links to return for each result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rich_links: Option<u32>,

    /// Number of code blocks to return for each result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_blocks: Option<u32>,
}

/// Target term(s) for finding specific subpages of search results.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SubpageTarget {
    /// A single target term.
    Single(String),

    /// Multiple target terms.
    Multiple(Vec<String>),
}

/// JSON schema for synthesized output from the search.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum OutputSchema {
    /// Text output type with optional description.
    Text {
        /// Description of the expected text output.
        #[serde(skip_serializing_if = "Option::is_none")]
        description: Option<String>,
    },

    /// Object output type with properties and required fields.
    Object {
        /// Description of the expected object output.
        #[serde(skip_serializing_if = "Option::is_none")]
        description: Option<String>,

        /// Properties of the output object, mapped to JSON schema values.
        properties: HashMap<String, serde_json::Value>,

        /// List of required property names.
        required: Vec<String>,

        /// Whether additional properties are allowed in the output.
        #[serde(skip_serializing_if = "Option::is_none")]
        additional_properties: Option<bool>,
    },
}
