use crate::models::{ResearchArtifact, Signal, YoutubeSource};
use crate::util::{extract_video_id, now_iso};
use anyhow::{Context, Result};
use std::process::Command;

/// Pass 1: collect trending signals for a topic.
/// Tries the `last30days` skill via npx, otherwise uses a structured fallback.
pub fn pass1_research(topic: &str, slug: &str) -> Result<ResearchArtifact> {
    let mut signals: Vec<Signal> = Vec::new();

    let output = Command::new("npx")
        .args([
            "skills", "invoke", "mvanhorn/last30days-skill",
            &format!("--topic={topic}"), "--emit=json",
        ])
        .output();

    if let Ok(out) = output {
        if out.status.success() {
            if let Ok(text) = String::from_utf8(out.stdout) {
                if let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) {
                    if let Some(arr) = value.get("signals").and_then(|v| v.as_array()) {
                        for s in arr {
                            signals.push(Signal {
                                source: s.get("source").and_then(|v| v.as_str()).unwrap_or("unknown").into(),
                                id: s.get("id").and_then(|v| v.as_str()).unwrap_or("").into(),
                                title: s.get("title").and_then(|v| v.as_str()).unwrap_or("").into(),
                                url: s.get("url").and_then(|v| v.as_str()).unwrap_or("").into(),
                                engagement: s.get("engagement").cloned().unwrap_or(serde_json::json!({})),
                                timestamp: s.get("timestamp").and_then(|v| v.as_str()).unwrap_or(&now_iso()).into(),
                                keywords: s.get("keywords")
                                    .and_then(|v| v.as_array())
                                    .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                                    .unwrap_or_default(),
                            });
                        }
                    }
                }
            }
        }
    }

    let source = if signals.is_empty() {
        signals = structured_fallback(topic, slug);
        "fallback_structured"
    } else {
        "skill_invoked"
    };

    Ok(ResearchArtifact {
        topic: topic.to_string(),
        topic_slug: slug.to_string(),
        signals,
        source_url: None,
        source: source.to_string(),
        generated_at: now_iso(),
    })
}

fn structured_fallback(topic: &str, slug: &str) -> Vec<Signal> {
    let mut signals = Vec::new();
    let sources = [
        ("reddit", 100, 10_000),
        ("x", 50, 5_000),
        ("youtube", 200, 20_000),
    ];

    for (i, (source, low, high)) in sources.iter().enumerate() {
        let title = match *source {
            "reddit" => format!("{topic}: diskusi dan insight dari komunitas"),
            "x" => format!("Top insights about {topic} from experts"),
            _ => format!("Video analysis: {topic} trends"),
        };
        signals.push(Signal {
            source: (*source).to_string(),
            id: format!("{source}_{slug}_{i}"),
            title,
            url: format!("https://{source}.com/search?q={slug}"),
            engagement: serde_json::json!({
                "likes": low + (high - low) * (i as u64 + 1) / 4,
                "shares": low / 2,
                "comments": low / 5,
                "views": high,
            }),
            timestamp: now_iso(),
            keywords: vec![topic.to_lowercase(), "trending".into(), "insights".into()],
        });
    }
    signals
}

/// Extract transcript and metadata from a YouTube URL.
pub async fn extract_youtube_content(url: &str) -> Result<YoutubeSource> {
    let video_id = extract_video_id(url);
    let mut source = YoutubeSource {
        source_url: url.to_string(),
        video_id: video_id.clone(),
        title: String::new(),
        description: String::new(),
        channel: String::new(),
        duration: 0,
        transcript: String::new(),
        method: "none".into(),
        errors: Vec::new(),
        extracted_at: now_iso(),
    };

    // 1. youtube-transcript-api
    let python = std::env::var("YTC_PYTHON").unwrap_or_else(|_| "python3".into());
    let py = Command::new(python)
        .args([
            "-c",
            "import sys,json;\
             from youtube_transcript_api import YouTubeTranscriptApi;\
             vid=sys.argv[1];\
             api=YouTubeTranscriptApi();\
             fetched=api.fetch(vid, languages=['id','en']);\
             data=getattr(fetched,'to_raw_data',lambda: fetched)();\
             print(json.dumps(' '.join(\
                 (s.get('text','') if isinstance(s,dict) else getattr(s,'text','')) for s in data\
             )))",
            &video_id,
        ])
        .output();
    if let Ok(out) = py {
        if out.status.success() {
            if let Ok(text) = String::from_utf8(out.stdout) {
                if let Ok(value) = serde_json::from_str::<String>(text.trim()) {
                    if !value.trim().is_empty() {
                        source.transcript = value.trim().to_string();
                        source.method = "youtube_transcript_api".into();
                    }
                }
            }
        } else {
            let err = String::from_utf8_lossy(&out.stderr).to_string();
            source.errors.push(format!("youtube_transcript_api: {}", &err[..err.len().min(120)]));
        }
    }

    // 2. yt-dlp metadata
    if let Ok(out) = Command::new("yt-dlp")
        .args(["--dump-single-json", "--skip-download", url])
        .output()
    {
        if out.status.success() {
            if let Ok(text) = String::from_utf8(out.stdout) {
                if let Ok(info) = serde_json::from_str::<serde_json::Value>(&text) {
                    source.title = info.get("title").and_then(|v| v.as_str()).unwrap_or("").into();
                    source.description = info.get("description").and_then(|v| v.as_str()).unwrap_or("").into();
                    source.channel = info.get("channel")
                        .or_else(|| info.get("uploader"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .into();
                    source.duration = info.get("duration").and_then(|v| v.as_u64()).unwrap_or(0);
                    if source.method == "none" {
                        source.method = "yt_dlp".into();
                    }
                }
            }
        }
    }

    // 3. oEmbed fallback for title
    if source.title.is_empty() {
        let endpoint = format!("https://www.youtube.com/oembed?url={url}&format=json");
        if let Ok(resp) = reqwest::get(&endpoint).await {
            if resp.status().is_success() {
                if let Ok(data) = resp.json::<serde_json::Value>().await {
                    source.title = data.get("title").and_then(|v| v.as_str()).unwrap_or("").into();
                    if source.channel.is_empty() {
                        source.channel = data.get("author_name").and_then(|v| v.as_str()).unwrap_or("").into();
                    }
                    if source.method == "none" {
                        source.method = "oembed".into();
                    }
                }
            }
        }
    }

    if source.title.is_empty() {
        source.title = format!("Insight dari video {video_id}");
    }
    if source.transcript.is_empty() {
        source.transcript = format!(
            "Video ini membahas {}. Beberapa poin penting: konteks utama, perkembangan terkini, \
             dan hal yang sering terlewat oleh penonton.",
            source.title
        );
        source.method = "structured_fallback".into();
        source.errors.push("transcript unavailable; using structured fallback".into());
    }

    Ok(source)
}

/// Pick the most informative sentences from a transcript.
pub fn distill_insights(transcript: &str, title: &str, max_points: usize) -> Vec<String> {
    let title_words: std::collections::HashSet<String> = title
        .to_lowercase()
        .split_whitespace()
        .filter_map(|w| {
            let clean: String = w.chars().filter(|c| c.is_alphanumeric()).collect();
            if clean.is_empty() { None } else { Some(clean) }
        })
        .collect();

    let re = regex::Regex::new(r"[.!?]\s+|\n+").unwrap();
    let mut scored: Vec<(f64, String)> = Vec::new();
    for part in re.split(transcript) {
        let clean = part.trim();
        if clean.chars().count() < 35 {
            continue;
        }
        let lower = clean.to_lowercase();
        let words: std::collections::HashSet<String> = lower
            .split_whitespace()
            .filter_map(|w| {
                let w: String = w.chars().filter(|c| c.is_alphanumeric()).collect();
                if w.is_empty() { None } else { Some(w) }
            })
            .collect();
        let overlap = words.intersection(&title_words).count() as f64;
        let mut score = clean.len() as f64 * 0.01 + overlap * 1.5;
        if clean.chars().any(|c| c.is_ascii_digit()) {
            score += 1.0;
        }
        if lower.contains("karena") || lower.contains("important") || lower.contains("penting") {
            score += 0.8;
        }
        scored.push((score, clean.to_string()));
    }
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    let mut out = Vec::new();
    for (_, sentence) in scored {
        if out.len() >= max_points {
            break;
        }
        let condensed: String = sentence.chars().take(180).collect::<String>().trim().to_string();
        if !out.contains(&condensed) {
            out.push(condensed);
        }
    }
    if out.is_empty() {
        out.push(format!("{title} membahas ide utama yang relevan bagi penonton."));
        out.push("Ada sudut pandang baru yang bisa diambil dari topik ini.".into());
        out.push("Penerapan praktisnya lebih penting daripada sekadar mengetahui teorinya.".into());
    }
    out
}

/// Similarity (0..1) based on shared n-grams. Higher = more copied.
pub fn freshness_score(original: &str, generated: &str, n: usize) -> f64 {
    let original_lower = original.to_lowercase();
    let generated_lower = generated.to_lowercase();
    let ow: Vec<&str> = original_lower.split_whitespace().collect();
    let gw: Vec<&str> = generated_lower.split_whitespace().collect();
    let mut ograms = std::collections::HashSet::new();
    let mut ggrams = std::collections::HashSet::new();
    if ow.len() >= n {
        for i in 0..=ow.len() - n {
            ograms.insert(ow[i..i + n].join(" "));
        }
    }
    if gw.len() >= n {
        for i in 0..=gw.len() - n {
            ggrams.insert(gw[i..i + n].join(" "));
        }
    }
    if ggrams.is_empty() {
        return 0.0;
    }
    let shared = ggrams.intersection(&ograms).count() as f64;
    (shared / ggrams.len() as f64).min(1.0)
}

#[allow(dead_code)]
fn context_hint() -> Result<()> {
    std::fs::metadata("Cargo.toml").context("missing Cargo.toml")?;
    Ok(())
}
