use std::path::PathBuf;

/// Convert a topic into a filesystem-safe slug.
pub fn slugify(topic: &str) -> String {
    let mut out = String::new();
    let mut last_sep = false;
    for ch in topic.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_sep = false;
        } else if !last_sep {
            out.push('_');
            last_sep = true;
        }
    }
    let slug = out.trim_matches('_').to_string();
    if slug.is_empty() {
        "video".to_string()
    } else {
        slug.chars().take(50).collect()
    }
}

/// Extract an 11-character YouTube video ID from common URL forms.
pub fn extract_video_id(url: &str) -> String {
    let patterns = [
        r"youtu\.be/([0-9A-Za-z_-]{11})",
        r"(?:shorts|embed|live)/([0-9A-Za-z_-]{11})",
        r"[?&]v=([0-9A-Za-z_-]{11})",
        r"/([0-9A-Za-z_-]{11})(?:[?/#]|$)",
    ];
    for pattern in patterns {
        if let Ok(re) = regex::Regex::new(pattern) {
            if let Some(caps) = re.captures(url) {
                return caps[1].to_string();
            }
        }
    }
    // Deterministic fallback ID (first 11 hex chars of a simple FNV hash)
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in url.bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{:011x}", hash)[..11].to_string()
}

/// Build directory for a given slug.
pub fn build_dir(slug: &str) -> PathBuf {
    PathBuf::from("build").join(slug)
}

/// Write pretty JSON to a file, creating parent directories.
pub fn write_json<T: serde::Serialize>(path: &std::path::Path, value: &T) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(value)?;
    std::fs::write(path, text)?;
    Ok(())
}

/// Read JSON from a file.
pub fn read_json<T: serde::de::DeserializeOwned>(path: &std::path::Path) -> anyhow::Result<T> {
    let text = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&text)?)
}

/// Current UTC timestamp in ISO-8601 format.
pub fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// Config loaded from environment variables.
#[derive(Debug, Clone)]
pub struct Config {
    pub openai_api_key: String,
    pub llm_base_url: String,
    pub llm_model: String,
    pub postiz_api_url: String,
    pub postiz_api_key: String,
    pub default_lang: String,
}

impl Default for Config {
    fn default() -> Self {
        let _ = dotenvy::dotenv();
        Self {
            openai_api_key: std::env::var("OPENAI_API_KEY").unwrap_or_default(),
            llm_base_url: std::env::var("LLM_BASE_URL")
                .unwrap_or_else(|_| "https://api.openai.com/v1".into()),
            llm_model: std::env::var("LLM_MODEL").unwrap_or_else(|_| "gpt-4o-mini".into()),
            postiz_api_url: std::env::var("POSTIZ_API_URL")
                .unwrap_or_else(|_| "https://api.postiz.com/api/public/v1".into()),
            postiz_api_key: std::env::var("POSTIZ_API_KEY").unwrap_or_default(),
            default_lang: std::env::var("DEFAULT_LANG").unwrap_or_else(|_| "id".into()),
        }
    }
}
