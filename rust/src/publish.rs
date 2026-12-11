use crate::models::OptimizedIr;
use crate::util::Config;
use anyhow::Result;
use std::path::Path;

/// Pass 5: upload and schedule the video through the Postiz Public API.
pub async fn pass5_publication(
    ir: &OptimizedIr,
    mp4_path: &Path,
    format: &str,
    publish: bool,
    config: &Config,
) -> Result<serde_json::Value> {
    println!("  → Pass 5: Publication (Postiz API YouTube)...");

    if !publish {
        println!("  → Skipping publication (enable with --publish)");
        return Ok(serde_json::json!({"status": "skipped", "published": false}));
    }
    if config.postiz_api_key.is_empty() {
        println!("  ⚠️  POSTIZ_API_KEY not set, skipping publication");
        return Ok(serde_json::json!({"status": "skipped", "reason": "no_api_key", "published": false}));
    }

    let endpoint = format!("{}/posts", config.postiz_api_url.trim_end_matches('/'));
    let tags = generate_tags(&ir.title, &ir.focus_keyword);

    let mut form = reqwest::multipart::Form::new()
        .text("platform", "youtube")
        .text("format", format.to_string())
        .text("title", ir.title.clone())
        .text("description", ir.description.clone())
        .text("status", "private")
        .text("tags", tags.join(","));

    if mp4_path.exists() {
        let bytes = std::fs::read(mp4_path)?;
        let file_name = mp4_path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("output.mp4")
            .to_string();
        let part = reqwest::multipart::Part::bytes(bytes)
            .file_name(file_name)
            .mime_str("video/mp4")?;
        form = form.part("video", part);
    }

    let client = reqwest::Client::new();
    let response = client
        .post(&endpoint)
        .bearer_auth(&config.postiz_api_key)
        .multipart(form)
        .send()
        .await;

    match response {
        Ok(resp) => {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let mut result: serde_json::Value = serde_json::from_str(&body)
                .unwrap_or_else(|_| serde_json::json!({"status": "unknown", "raw": body.chars().take(500).collect::<String>()}));
            result["status_code"] = serde_json::json!(status.as_u16());
            let published = status.is_success();
            result["published"] = serde_json::json!(published);
            if published {
                println!("  > Post published successfully via Postiz API!");
            } else {
                println!("  > Postiz API response: {} - {}", status, result);
            }
            Ok(result)
        }
        Err(e) => {
            println!("  > Postiz API error: {e}");
            Ok(serde_json::json!({"status": "error", "error": e.to_string(), "published": false}))
        }
    }
}

fn generate_tags(title: &str, focus: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in title.to_lowercase().split_whitespace() {
        let clean: String = word.chars().filter(|c| c.is_alphanumeric()).collect();
        if clean.len() > 3 && !out.contains(&clean) {
            out.push(clean);
        }
    }
    for tag in ["trending", "update", "informasi", "terbaru", focus] {
        if !tag.is_empty() && !out.iter().any(|t| t == tag) {
            out.push(tag.to_string());
        }
    }
    out.truncate(15);
    out
}
