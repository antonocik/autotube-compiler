use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A single trending signal from the research pass.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Signal {
    pub source: String,
    pub id: String,
    pub title: String,
    pub url: String,
    pub engagement: serde_json::Value,
    pub timestamp: String,
    pub keywords: Vec<String>,
}

/// A single storyboard scene.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryboardScene {
    pub id: String,
    pub title: String,
    pub description: String,
    pub visual_description: String,
    pub duration: f64,
    pub audio_script: String,
    pub elements: Vec<String>,
}

impl StoryboardScene {
    pub fn new(title: &str, description: &str, visual: &str, duration: f64, script: &str) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            title: title.to_string(),
            description: description.to_string(),
            visual_description: visual.to_string(),
            duration,
            audio_script: script.to_string(),
            elements: vec!["text overlay".into(), "relevant imagery".into()],
        }
    }
}

/// Intermediate representation passed between passes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizedIr {
    pub title: String,
    pub description: String,
    pub hook: String,
    pub naskah: String,
    pub scenes: Vec<StoryboardScene>,
    pub focus_keyword: String,
    pub secondary_keywords: Vec<String>,
    pub lang: String,
    pub topic_slug: String,
    pub source_url: Option<String>,
}

impl OptimizedIr {
    pub fn hook_duration(&self) -> f64 {
        3.0
    }

    pub fn total_duration(&self) -> f64 {
        self.hook_duration() + self.scenes.iter().map(|s| s.duration).sum::<f64>()
    }
}

/// Research artifact written to 01_research.json.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchArtifact {
    pub topic: String,
    pub topic_slug: String,
    pub signals: Vec<Signal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    pub source: String,
    pub generated_at: String,
}

/// Extracted YouTube source written to 00_source.json.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YoutubeSource {
    pub source_url: String,
    pub video_id: String,
    pub title: String,
    pub description: String,
    pub channel: String,
    pub duration: u64,
    pub transcript: String,
    pub method: String,
    pub errors: Vec<String>,
    pub extracted_at: String,
}

impl YoutubeSource {
    pub fn now() -> DateTime<Utc> {
        Utc::now()
    }
}
