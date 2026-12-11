use clap::{Parser, Subcommand};
use ytc::{compile, remix, Config};

#[derive(Parser, Debug)]
#[command(name = "ytc", version = "1.0.0", about = "AutoTube Compiler — 5-pass YouTube content pipeline (Rust)")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Compile a topic into a complete YouTube video
    Build {
        /// Video topic
        topic: String,
        /// Video format
        #[arg(long, default_value = "shorts", value_parser = ["shorts", "long"])]
        format: String,
        /// Voiceover language
        #[arg(long, default_value = "id", value_parser = ["id", "en"])]
        lang: String,
        /// Publish to YouTube via Postiz
        #[arg(long)]
        publish: bool,
    },
    /// Remix a YouTube video into fresh original content
    Remix {
        /// YouTube video URL
        url: String,
        /// Video format
        #[arg(long, default_value = "shorts", value_parser = ["shorts", "long"])]
        format: String,
        /// Voiceover language
        #[arg(long, default_value = "id", value_parser = ["id", "en"])]
        lang: String,
        /// Publish to YouTube via Postiz
        #[arg(long)]
        publish: bool,
    },
    /// List all compiled builds
    Builds,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();
    let config = Config::default();

    if config.openai_api_key.is_empty() {
        eprintln!("⚠️  OPENAI_API_KEY not set — using deterministic fallbacks");
    }

    let result = match cli.command {
        Command::Build { topic, format, lang, publish } => {
            compile(&topic, &format, &lang, publish, &config, None).await.map(|_| ())
        }
        Command::Remix { url, format, lang, publish } => {
            remix(&url, &format, &lang, publish, &config, None).await.map(|_| ())
        }
        Command::Builds => {
            let root = std::path::Path::new("build");
            if root.exists() {
                let mut dirs: Vec<_> = std::fs::read_dir(root)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .filter(|e| e.path().is_dir())
                    .collect();
                dirs.sort_by_key(|e| e.file_name());
                for d in dirs {
                    let name = d.file_name().to_string_lossy().to_string();
                    let video = d.path().join("output.mp4").exists();
                    println!("{name}\tvideo={video}");
                }
            } else {
                println!("No builds yet. Run `ytc build <topic>` first.");
            }
            Ok(())
        }
    };

    if let Err(e) = result {
        eprintln!("❌ Error: {e:#}");
        std::process::exit(1);
    }
}
