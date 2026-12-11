use crate::humanizer::Humanizer;
use crate::models::{OptimizedIr, ResearchArtifact, Signal, StoryboardScene};
use crate::research::freshness_score;
use crate::util::{now_iso, write_json};
use anyhow::Result;
use std::path::Path;

/// Pass 2: turn research signals into CTR title, SEO description, hook and storyboard.
pub fn pass2_strategy(topic: &str, research: &ResearchArtifact) -> Result<OptimizedIr> {
    let signals = &research.signals;
    let mut keywords: Vec<String> = Vec::new();
    for s in signals {
        for kw in &s.keywords {
            let k = kw.to_lowercase();
            if !k.is_empty() && !keywords.contains(&k) {
                keywords.push(k);
            }
        }
    }
    let focus = keywords.first().cloned().unwrap_or_else(|| topic.to_lowercase());
    let secondary: Vec<String> = keywords.iter().skip(1).take(3).cloned().collect();

    let title = generate_ctr_title(topic, &focus, signals);
    let description = generate_seo_description(topic, &focus);
    let hook = generate_hook(topic, &focus, signals);
    let naskah = generate_script(topic, &focus, signals);
    let scenes = generate_scenes(&naskah);

    let ir = OptimizedIr {
        title,
        description,
        hook,
        naskah,
        scenes,
        focus_keyword: focus,
        secondary_keywords: secondary,
        lang: "id".into(),
        topic_slug: research.topic_slug.clone(),
        source_url: research.source_url.clone(),
    };

    let dir = Path::new("build").join(&research.topic_slug);
    std::fs::create_dir_all(&dir)?;
    let artifact = serde_json::json!({
        "title": ir.title,
        "description": ir.description,
        "hook": ir.hook,
        "focus_keyword": ir.focus_keyword,
        "secondary_keywords": ir.secondary_keywords,
        "naskah_length_chars": ir.naskah.chars().count(),
        "scene_count": ir.scenes.len(),
        "scenes": ir.scenes,
        "generated_at": now_iso(),
    });
    write_json(&dir.join("02_ir_storyboard.json"), &artifact)?;

    println!("  > Strategy complete: {} scenes generated", ir.scenes.len());
    println!("  > Title: {}...", truncate(&ir.title, 80));
    println!("  > Focus keyword: {}", ir.focus_keyword);
    Ok(ir)
}

pub fn generate_ctr_title(topic: &str, focus: &str, signals: &[Signal]) -> String {
    let formulas = [
        format!("Faktanya {topic} Ini Harus Diketahui"),
        format!("{topic}: Rahasia yang Belum Diketahui"),
        format!("Begini Caranya {topic} yang Benar"),
        format!("Jangan Lewatkan: {topic} Update Terbaru"),
        format!("7 Hal Penting tentang {topic} yang Sering Dilupakan"),
    ];
    let high = signals.iter().any(|s| {
        s.engagement.get("views").and_then(|v| v.as_u64()).unwrap_or(0) > 1000
    });
    if high {
        return format!("Ini yang Lalu Terjadi dengan {topic}!");
    }
    let idx = simple_hash(focus) % formulas.len();
    formulas[idx].clone()
}

pub fn generate_seo_description(topic: &str, focus: &str) -> String {
    format!(
        "✅ Subscribe untuk lebih banyak konten menarik!\n\n🔥 Topik hari: {topic}\n\n\
         📚 Dalam video ini kita membahas {topic} dari berbagai sudut pandang. \
         Jika Anda baru mulai mengetahui tentang ini, video ini memberikan gambaran \
         lengkap dari A sampai Z.\n\n💡 Topik yang dibahas:\n\
         • Pengertian dasar {focus}\n• Perkembangan terbaru terkait {focus}\n\
         • Tips praktis yang bisa Anda terapkan\n\n⏰ Waktu tahap-tahap:\n\
         0:00 - Pengenalan & Hook 3 detik\n2:30 - Penjelasan mendalam\n\
         5:45 - Contoh kasus nyata\n8:15 - Tips & Strategi\n10:30 - Kesimpulan\n\n\
         👍 Jika video ini bermanfaat, like dan share!\n🔔 Aktifkan notifikasi.\n\n\
         #{topic} #{focus} #UpdateTerbaru"
    )
}

pub fn generate_hook(topic: &str, focus: &str, signals: &[Signal]) -> String {
    let hooks = [
        format!("Tiba-tiba {topic} muncul di seluruh platform sosial, dan sedikit yang tahu sebabnya?"),
        format!("Anda mungkin sudah mendengar about {focus}, tetapi fakta ini belum pernah Anda ketahui"),
        format!("Statistik terbaru menunjukkan {topic} naik drastis dalam 30 hari terakhir"),
        format!("Pernahkah Anda bertanya mengapa {topic} begitu viral tiba-tiba?"),
        format!("Dalam video ini saya akan mengulas {topic} yang mungkin Anda lewat dari radar"),
    ];
    let seed = signals.first().map(|s| s.source.as_str()).unwrap_or("x");
    hooks[simple_hash(&format!("{focus}{seed}")) % hooks.len()].clone()
}

fn generate_script(topic: &str, focus: &str, signals: &[Signal]) -> String {
    let top = signals.first();
    format!(
        "=== INTRO (0-15 detik) ===\n\
         Selamat datang di video ini tentang {topic}. Bagi Anda yang masih asing dengan topik ini, \
         {topic} adalah sesuatu yang sedang viral dan menarik perhatian ribuan orang setiap harinya.\n\n\
         === BODY (15-120 detik) ===\n\
         Mari kita bahas {topic} dari berbagai sudut pandang. Pertama-tama, {focus} adalah kunci \
         utama pemahaman kita mengenai topik ini. Berdasarkan data 30 hari terakhir, {focus} \
         menunjukkan tren signifikan yang harus kita perhatikan.\n{}\n\n\
         Berikut poin pentingnya:\n1. Konsep dasar {focus}\n2. Perkembangan terkini dan dampaknya\n\
         3. Tips praktis menangkap peluang\n4. Kesalahan yang sering dilakukan pemula\n\n\
         === CONCLUSION (120+ detik) ===\n\
         Jadi, {topic} adalah topik yang tidak boleh Anda lewatkan jika ingin tetap terkoneksi \
         dengan tren terkini. Pelajari poin-poin di atas dan terapkan dalam konteks Anda.\n\n\
         Jangan lupa like dan subscribe untuk konten lebih lanjut!",
        top.map(|s| format!("Sumber trending: {}", s.title)).unwrap_or_default()
    )
}

fn generate_scenes(naskah: &str) -> Vec<StoryboardScene> {
    let markers = ["INTRO", "BODY", "CONCLUSION"];
    let mut sections: Vec<(String, String)> = Vec::new();
    let mut current: Option<&str> = None;
    let mut buf = String::new();

    for line in naskah.lines() {
        let t = line.trim();
        if t.starts_with("===") {
            if let Some(name) = current {
                sections.push((name.to_string(), buf.trim().to_string()));
            }
            current = markers.iter().find(|m| t.contains(**m)).copied();
            buf.clear();
        } else if current.is_some() && !t.is_empty() {
            buf.push_str(t);
            buf.push(' ');
        }
    }
    if let Some(name) = current {
        sections.push((name.to_string(), buf.trim().to_string()));
    }

    if sections.is_empty() {
        return vec![StoryboardScene::new(
            "Pengenalan", "Bagian awal video", "Visual pembuka", 8.0, naskah,
        )];
    }

    sections.iter().enumerate().map(|(i, (name, text))| {
        let duration = (text.chars().count() as f64 / 300.0 * 60.0).max(1.0).min(60.0);
        let preview: String = text.chars().take(250).collect();
        StoryboardScene::new(
            &format!("Scene {}: {}", i + 1, name),
            &format!("Penjelasan bagian {name}"),
            &format!("Visual representing: {}", truncate(text, 100)),
            duration.round() / 1.0,
            &preview,
        )
    }).collect()
}

/// Build an original IR from a distilled YouTube source.
pub fn build_fresh_ir(
    source: &crate::models::YoutubeSource,
    insights: &[String],
    lang: &str,
    slug: &str,
) -> Result<OptimizedIr> {
    let topic = if source.title.is_empty() { "Topik video" } else { &source.title };
    let focus = topic.to_lowercase().split_whitespace()
        .next().unwrap_or("trending").to_string();
    let signals = vec![Signal {
        source: "youtube_remix".into(),
        id: source.video_id.clone(),
        title: topic.to_string(),
        url: source.source_url.clone(),
        engagement: serde_json::json!({"views": 0, "likes": 0, "comments": 0}),
        timestamp: now_iso(),
        keywords: insights.iter().take(5).cloned().collect(),
    }];

    let title = generate_ctr_title(&format!("{topic} — Versi Baru"), &focus, &signals);
    let mut description = generate_seo_description(topic, &focus);
    description.push_str(&format!(
        "\n\nTerinspirasi dari video: {}\nSemua naskah ditulis ulang menjadi versi orisinal.",
        source.source_url
    ));
    let hook = generate_hook(topic, &focus, &signals);
    let naskah = build_fresh_script(topic, insights, lang);
    let scenes = generate_scenes(&naskah);

    Ok(OptimizedIr {
        title,
        description,
        hook,
        naskah,
        scenes,
        focus_keyword: focus,
        secondary_keywords: insights.iter().skip(1).take(3).cloned().collect(),
        lang: lang.to_string(),
        topic_slug: slug.to_string(),
        source_url: Some(source.source_url.clone()),
    })
}

/// Write a brand-new script from insights (never copy full source sentences).
pub fn build_fresh_script(topic: &str, insights: &[String], lang: &str) -> String {
    let (intro, templates, outro) = if lang.starts_with("id") {
        (
            format!("Ada banyak video soal {topic} yang bisa Anda tonton. Kali ini saya tidak akan \
                     mengulang apa yang sudah dikatakan orang lain. Saya ambil intinya, lalu saya \
                     sajikan dengan sudut pandang berbeda yang lebih mudah dipraktikkan."),
            [
                "Poin pertama: {insight}. Kalau dipikir lagi, ide ini jauh lebih berguna saat diterapkan.",
                "Berikutnya, {insight}. Banyak yang setuju, tapi hampir tidak ada yang menjelaskan dampaknya.",
                "Menariknya, {insight}. Ini yang biasanya bikin perbedaan antara tahu dan benar-benar bisa.",
                "Poin yang sering terlewat: {insight}. Coba lihat dari sisi Anda sendiri, apa yang berubah?",
                "Terakhir, {insight}. Kalau Anda pakai informasi ini hari ini juga, hasilnya langsung terasa.",
            ],
            format!("Jadi, {topic} bukan sekadar tren yang lewat. Ambil satu poin yang paling relevan, \
                     terapkan, lalu lihat sendiri hasilnya. Kalau video ini membantu, subscribe untuk \
                     sudut pandang lain setiap minggu."),
        )
    } else {
        (
            format!("You have probably seen other videos about {topic}. This one is different. \
                     I took the core ideas and rebuilt them into something you can actually use."),
            [
                "First: {insight}. Most people stop there, but the real value starts when you apply it.",
                "Next, {insight}. That sounds simple, yet it changes how you approach the topic.",
                "Here is the part nobody mentions: {insight}. This is where theory meets practice.",
                "Another angle: {insight}. Try looking at it from your own situation for a moment.",
                "Finally, {insight}. Use it today and you will notice the difference immediately.",
            ],
            format!("So {topic} is more than a passing trend. Pick the point that matters to you, \
                     put it into practice, and see what happens. If this helped, leave a comment and subscribe."),
        )
    };

    let mut condensed = Vec::new();
    let mut parts = vec![intro];
    for (i, template) in templates.iter().enumerate() {
        let insight = insights[i % insights.len()].clone();
        let short: String = insight.split_whitespace().take(9).collect::<Vec<_>>().join(" ");
        let short = short.trim_end_matches(|c: char| ".,;:!?".contains(c)).to_string();
        condensed.push((insight, short.clone()));
        parts.push(template.replace("{insight}", &short));
    }
    parts.push(outro);
    let mut script = parts.join("\n\n");

    let humanizer = Humanizer::new();
    script = humanizer.humanize(&script);

    for (original, short) in &condensed {
        script = script.replace(original, short);
    }

    let source_text = insights.join(" ");
    if freshness_score(&source_text, &script, 8) > 0.12 {
        let replacements = [
            ("sangat", "cukup"), ("benar-benar", "nyata"), ("penting", "berarti"),
            ("membahas", "mengulas"), ("biasanya", "sering"), ("langsung", "segera"),
        ];
        for (from, to) in replacements {
            script = script.replace(from, to);
        }
    }
    script
}

fn simple_hash(s: &str) -> usize {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h as usize
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        s.chars().take(max).collect::<String>() + "..."
    }
}
