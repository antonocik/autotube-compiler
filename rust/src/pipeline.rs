use crate::humanizer::pass3_humanizer;
use crate::models::{OptimizedIr, ResearchArtifact};
use crate::publish::pass5_publication;
use crate::research::{distill_insights, extract_youtube_content, freshness_score, pass1_research};
use crate::strategy::{build_fresh_ir, pass2_strategy};
use crate::util::{build_dir, extract_video_id, now_iso, write_json, Config};
use crate::video::pass4_video;
use anyhow::Result;

/// Progress callback: (pass_number, message).
pub type Progress = dyn Fn(u8, &str) + Send + Sync;

fn report(cb: &Option<Box<Progress>>, pass: u8, msg: &str) {
    if let Some(cb) = cb {
        cb(pass, msg);
    }
}

/// Compile a topic through all five passes.
pub async fn compile(
    topic: &str,
    format: &str,
    lang: &str,
    publish: bool,
    config: &Config,
    cb: Option<Box<Progress>>,
) -> Result<OptimizedIr> {
    let slug = crate::util::slugify(topic);
    std::fs::create_dir_all(build_dir(&slug))?;

    println!("{}", "=".repeat(60));
    println!("AutoTube Compiler (ytc) — Rust Edition");
    println!("{}", "=".repeat(60));
    println!("Topic: {topic}\nFormat: {format}\nLanguage: {lang}\nPublish: {publish}\n");

    report(&cb, 1, "Research started");
    println!("\nPASS 1: Research");
    let research = pass1_research(topic, &slug)?;
    write_json(&build_dir(&slug).join("01_research.json"), &research)?;
    println!("  > Research complete: {} signals", research.signals.len());
    report(&cb, 1, &format!("Research complete: {} signals", research.signals.len()));

    report(&cb, 2, "Strategy started");
    println!("\nPASS 2: Strategy & Copywriting");
    let mut ir = pass2_strategy(topic, &research)?;
    ir.lang = lang.to_string();
    report(&cb, 2, "Strategy complete");

    report(&cb, 3, "Humanizer started");
    println!("\nPASS 3: Humanizer");
    let humanized = pass3_humanizer(&ir)?;
    report(&cb, 3, "Humanizer complete");

    report(&cb, 4, "Video production started");
    println!("\nPASS 4: Video Production");
    let mut manifest = pass4_video(&humanized, format)?;
    report(&cb, 4, "Video production complete");

    report(&cb, 5, "Publication started");
    println!("\nPASS 5: Publication");
    let mp4 = build_dir(&slug).join("output.mp4");
    let result = pass5_publication(&humanized, &mp4, format, publish, config).await?;
    manifest["publication"] = result.clone();
    write_json(&build_dir(&slug).join("manifest.json"), &manifest)?;
    report(&cb, 5, &format!("Publication: {}", result.get("status").and_then(|v| v.as_str()).unwrap_or("unknown")));

    println!("\n{}", "=".repeat(60));
    println!("COMPILATION COMPLETE!");
    println!("Build: {}", build_dir(&slug).display());
    println!("{}", "=".repeat(60));
    Ok(humanized)
}

/// Remix a YouTube URL into fresh original content.
pub async fn remix(
    url: &str,
    format: &str,
    lang: &str,
    publish: bool,
    config: &Config,
    cb: Option<Box<Progress>>,
) -> Result<OptimizedIr> {
    let video_id = extract_video_id(url);
    let slug = format!("remix_{}", &video_id[..video_id.len().min(12)]);
    std::fs::create_dir_all(build_dir(&slug))?;

    println!("{}", "=".repeat(60));
    println!("AutoTube Compiler (ytc) — REMIX MODE (Rust)");
    println!("{}", "=".repeat(60));
    println!("Source: {url}\nFormat: {format}\nLanguage: {lang}\nPublish: {publish}\n");

    report(&cb, 1, "Extracting YouTube source");
    println!("\nPASS 0: Extract YouTube Source");
    let source = extract_youtube_content(url).await?;
    write_json(&build_dir(&slug).join("00_source.json"), &source)?;
    println!("  > Method: {}", source.method);
    println!("  > Title: {}", source.title);
    println!("  > Transcript: {} chars", source.transcript.chars().count());

    report(&cb, 1, "Distilling insights");
    println!("\nPASS 1: Distil Insights");
    let insights = distill_insights(&source.transcript, &source.title, 6);
    let research_signals = insights.iter().map(|insight| crate::models::Signal {
        source: "youtube".into(),
        id: source.video_id.clone(),
        title: insight.clone(),
        url: url.to_string(),
        engagement: serde_json::json!({"views": 0, "likes": 0, "comments": 0}),
        timestamp: now_iso(),
        keywords: insight.split_whitespace().take(5).map(|w| w.to_string()).collect(),
    }).collect();
    let research: ResearchArtifact = ResearchArtifact {
        topic: source.title.clone(),
        topic_slug: slug.clone(),
        signals: research_signals,
        source_url: Some(url.to_string()),
        source: "youtube_remix".into(),
        generated_at: now_iso(),
    };
    write_json(&build_dir(&slug).join("01_research.json"), &research)?;
    println!("  > {} insights distilled", insights.len());

    report(&cb, 2, "Writing fresh strategy");
    println!("\nPASS 2: Fresh Strategy & Copywriting");
    let ir = build_fresh_ir(&source, &insights, lang, &slug)?;
    let similarity = freshness_score(&insights.join(" "), &ir.naskah, 8);
    let ir_artifact = serde_json::json!({
        "title": ir.title,
        "description": ir.description,
        "hook": ir.hook,
        "focus_keyword": ir.focus_keyword,
        "source_url": url,
        "source_video_id": video_id,
        "insights": insights,
        "ngram_overlap_with_source": (similarity * 10000.0).round() / 10000.0,
        "scene_count": ir.scenes.len(),
        "generated_at": now_iso(),
    });
    write_json(&build_dir(&slug).join("02_ir_storyboard.json"), &ir_artifact)?;
    println!("  > Title: {}", ir.title);
    println!("  > Overlap: {:.2}% (target < 15%)", similarity * 100.0);
    report(&cb, 2, "Fresh strategy complete");

    report(&cb, 3, "Humanizer started");
    println!("\nPASS 3: Humanizer");
    let humanized = pass3_humanizer(&ir)?;

    report(&cb, 4, "Video production started");
    println!("\nPASS 4: Video Production");
    let mut manifest = pass4_video(&humanized, format)?;
    manifest["remix"] = serde_json::json!({
        "source_url": url,
        "source_video_id": video_id,
        "extraction_method": source.method,
        "insight_count": insights.len(),
        "ngram_overlap": (similarity * 10000.0).round() / 10000.0,
        "is_fresh": similarity < 0.15,
    });
    report(&cb, 4, "Video production complete");

    report(&cb, 5, "Publication started");
    println!("\nPASS 5: Publication");
    let mp4 = build_dir(&slug).join("output.mp4");
    let result = pass5_publication(&humanized, &mp4, format, publish, config).await?;
    manifest["publication"] = result;
    write_json(&build_dir(&slug).join("manifest.json"), &manifest)?;
    report(&cb, 5, "Publication complete");

    println!("\n{}", "=".repeat(60));
    println!("REMIX COMPLETE! Fresh score: {:.1}%", (1.0 - similarity) * 100.0);
    println!("{}", "=".repeat(60));
    Ok(humanized)
}
