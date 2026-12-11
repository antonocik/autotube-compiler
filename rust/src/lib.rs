//! AutoTube Compiler (ytc) — Rust edition.
//!
//! A deterministic 5-pass pipeline: research → strategy → humanizer →
//! video production → publication, plus a YouTube remix mode.

pub mod humanizer;
pub mod models;
pub mod pipeline;
pub mod publish;
pub mod research;
pub mod strategy;
pub mod util;
pub mod video;

pub use models::{OptimizedIr, ResearchArtifact, Signal, StoryboardScene, YoutubeSource};
pub use pipeline::{compile, remix, Progress};
pub use util::{Config, build_dir, extract_video_id, slugify};
