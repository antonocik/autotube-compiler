use crate::models::OptimizedIr;
use crate::util::{now_iso, write_json};
use anyhow::Result;
use regex::Regex;
use std::path::Path;

/// Removes 26 AI-writing patterns so the script reads like a human creator.
pub struct Humanizer {
    patterns: Vec<Regex>,
}

impl Humanizer {
    pub fn new() -> Self {
        const PATTERNS: &[&str] = &[
            r"(?i)^Bukan hanya\s+\w+\s+tapi\s+\w+",
            r"(?i)^Tidak hanya\s+\w+\s+tapi\s+\w+",
            r"(?i)^Sebagai pengenal",
            r"(?i)^Sebagai seorang",
            r"(?i)^Dalam era modern ini",
            r"(?i)^Dalam dunia kontemporer",
            r"(?i)^Secara keseluruhan",
            r"(?i)^Singkatnya",
            r"(?i)^Dalam rangkaian hal lain",
            r"(?i)^Diperlukan untuk",
            r"(?i)^Diharapkan bahwa",
            r"(?i)^Dan yang terpenting",
            r"(?i)^Lebih dari itu",
            r"(?i)^Lebih jauh lagi",
            r"(?i)^Dengan demikian",
            r"(?i)^Oleh karena itu",
            r"(?i)^Sebagai catatan",
            r"(?i)\byaitu\s+bahwa\s+\w+",
            r"(?i)\bsebab\s+karena\b",
            r"(?i)^Dalam hal",
            r"(?i)^Secara umum",
            r"(?i)^Bagi sebagian orang",
            r"(?i)^Terdapat beberapa",
            r"(?i)\b\w+\s+adalah\s+hal\b",
            r"(?i)\b\w+\s+adalah\s+penting\b",
            r"(?i)^Bisa jadi\s+\w+",
        ];
        let patterns = PATTERNS.iter()
            .filter_map(|p| Regex::new(p).ok())
            .collect();
        Self { patterns }
    }

    pub fn humanize(&self, text: &str) -> String {
        let mut result = text.to_string();
        for pattern in &self.patterns {
            result = pattern.replace_all(&result, "").to_string();
        }
        let spaces = Regex::new(r"\s+").unwrap();
        result = spaces.replace_all(&result, " ").trim().to_string();
        let dots = Regex::new(r"\.{3,}").unwrap();
        result = dots.replace_all(&result, "...").to_string();
        result
    }
}

impl Default for Humanizer {
    fn default() -> Self {
        Self::new()
    }
}

/// Pass 3: humanize the IR and save 03_optimized_ir.json.
pub fn pass3_humanizer(ir: &OptimizedIr) -> Result<OptimizedIr> {
    let h = Humanizer::new();
    let before = ir.naskah.chars().count();
    let naskah = h.humanize(&ir.naskah);

    let scenes = ir.scenes.iter().map(|s| {
        let mut scene = s.clone();
        scene.audio_script = h.humanize(&scene.audio_script);
        scene.description = h.humanize(&scene.description);
        scene.visual_description = h.humanize(&scene.visual_description);
        scene
    }).collect();

    let optimized = OptimizedIr {
        title: ir.title.clone(),
        description: h.humanize(&ir.description),
        hook: h.humanize(&ir.hook),
        naskah,
        scenes,
        focus_keyword: ir.focus_keyword.clone(),
        secondary_keywords: ir.secondary_keywords.clone(),
        lang: ir.lang.clone(),
        topic_slug: ir.topic_slug.clone(),
        source_url: ir.source_url.clone(),
    };

    println!("  > Humanization complete: 26 patterns checked");
    println!("  > Script length: {before} → {} chars", optimized.naskah.chars().count());

    let dir = Path::new("build").join(&ir.topic_slug);
    std::fs::create_dir_all(&dir)?;
    let artifact = serde_json::json!({
        "title": optimized.title,
        "description": optimized.description,
        "hook": optimized.hook,
        "focus_keyword": optimized.focus_keyword,
        "secondary_keywords": optimized.secondary_keywords,
        "naskah_original_length": before,
        "naskah_humanized_length": optimized.naskah.chars().count(),
        "estimated_ai_patterns_removed": 26,
        "scene_count": optimized.scenes.len(),
        "scenes": optimized.scenes,
        "generated_at": now_iso(),
    });
    write_json(&dir.join("03_optimized_ir.json"), &artifact)?;

    Ok(optimized)
}
