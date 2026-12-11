# AutoTube Compiler (ytc) — Rust Edition

Port Rust dari pipeline ytc: CLI + web server yang melakukan riset tren, copywriting,
humanizer, render HyperFrames, dan publikasi Postiz dalam satu alur 5-pass.
Mode remix mengubah video YouTube menjadi konten orisinal dengan kemiripan n-gram rendah.

## Instalasi

```bash
# Rust toolchain (stable)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
source $HOME/.cargo/env

cd rust
cargo build --release
```

Binary hasil build: `rust/target/release/ytc` dan `rust/target/release/ytc-server`.

Dependensi eksternal opsional (pipeline tetap jalan tanpa ini):
- `python3` + `edge-tts` + `youtube-transcript-api` — voiceover & transkrip YouTube
- `yt-dlp` — metadata YouTube
- `npx` + HyperFrames skill — render asli
- `ffmpeg` — mux video + audio

## CLI

```bash
# Kompilasi topik baru
ytc build "Rahasia AI di Tahun 2026" --format shorts --lang id --publish

# Remix video YouTube → konten fresh
ytc remix "https://www.youtube.com/watch?v=VIDEO_ID" --format shorts --lang id --publish

# Lihat build yang tersedia
ytc builds

# Bantuan
ytc --help
ytc build --help
ytc remix --help
```

## Web Server

```bash
ytc-server
# buka http://localhost:8000
```

Endpoint:

| Method | Path | Fungsi |
|--------|------|--------|
| GET | `/` | Dashboard |
| GET | `/api/health` | Health check |
| POST | `/api/compile` | `{topic, format, lang, publish}` |
| POST | `/api/remix` | `{source_url, format, lang, publish}` |
| GET | `/api/status/{id}` | Status & log job |
| GET | `/api/builds` | Daftar build |
| GET | `/api/preview/{slug}` | Stream output.mp4 |

## Konfigurasi

Salin `.env.example` di root repo ke `.env`. Variabel yang dibaca:
`OPENAI_API_KEY`, `LLM_BASE_URL`, `LLM_MODEL`, `POSTIZ_API_URL`, `POSTIZ_API_KEY`, `DEFAULT_LANG`.

## Artefak

Sama seperti versi Python, disimpan di `build/<slug>/`:
`00_source.json` (remix), `01_research.json`, `02_ir_storyboard.json`,
`03_optimized_ir.json`, `voiceover.mp3`, `index.html`, `output.mp4`, `manifest.json`.

## Strategi Freshness

`build_fresh_script` hanya memakai 9 kata pertama dari tiap insight, lalu menyisipkannya
ke template kalimat baru. `freshness_score` menghitung overlap 8-word n-gram dengan sumber;
jika > 12%, dijalankan rewrite tambahan. Target overlap < 15%.
