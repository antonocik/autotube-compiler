use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Json};
use axum::routing::{get, post};
use axum::Router;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;
use ytc::{compile, remix, Config};

#[derive(Clone, Default)]
struct AppState {
    jobs: Arc<RwLock<HashMap<String, Job>>>,
}

#[derive(Clone, Serialize, Deserialize)]
struct PassState {
    num: u8,
    name: String,
    status: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct Job {
    id: String,
    topic: String,
    slug: String,
    mode: String,
    source_url: String,
    format: String,
    lang: String,
    publish: bool,
    status: String,
    current_pass: u8,
    passes: Vec<PassState>,
    logs: Vec<String>,
    error: Option<String>,
}

impl Job {
    fn new(topic: String, slug: String, mode: &str, source_url: String,
           format: String, lang: String, publish: bool) -> Self {
        let names = ["Research", "Strategy & Copywriting", "Humanizer", "Video Production", "Publication"];
        Self {
            id: Uuid::new_v4().to_string(),
            topic,
            slug,
            mode: mode.to_string(),
            source_url,
            format,
            lang,
            publish,
            status: "queued".into(),
            current_pass: 0,
            passes: names.iter().enumerate().map(|(i, n)| PassState {
                num: (i + 1) as u8,
                name: (*n).to_string(),
                status: "pending".into(),
            }).collect(),
            logs: Vec::new(),
            error: None,
        }
    }

    fn set_pass(&mut self, num: u8, status: &str) {
        if num >= 1 && num <= 5 {
            self.passes[(num - 1) as usize].status = status.to_string();
            if status == "running" {
                self.current_pass = num;
            }
        }
    }

    fn log(&mut self, msg: impl Into<String>) {
        self.logs.push(msg.into());
        if self.logs.len() > 200 {
            self.logs.remove(0);
        }
    }
}

#[derive(Deserialize)]
struct CompileRequest {
    topic: String,
    #[serde(default = "default_format")]
    format: String,
    #[serde(default = "default_lang")]
    lang: String,
    #[serde(default)]
    publish: bool,
}

#[derive(Deserialize)]
struct RemixRequest {
    source_url: String,
    #[serde(default = "default_format")]
    format: String,
    #[serde(default = "default_lang")]
    lang: String,
    #[serde(default)]
    publish: bool,
}

fn default_format() -> String { "shorts".into() }
fn default_lang() -> String { "id".into() }

fn make_callback(state: AppState, id: String) -> Box<ytc::Progress> {
    Box::new(move |pass, msg| {
        let jobs = state.jobs.clone();
        let id = id.clone();
        let msg = msg.to_string();
        tokio::spawn(async move {
            if let Some(job) = jobs.write().await.get_mut(&id) {
                job.set_pass(pass, "running");
                job.log(msg);
            }
        });
    })
}

async fn index() -> Html<String> {
    Html(DASHBOARD.to_string())
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status": "ok", "app": "AutoTube Compiler (ytc) — Rust"}))
}

async fn api_compile(
    State(state): State<AppState>,
    Json(req): Json<CompileRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    if req.topic.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let slug = ytc::slugify(&req.topic);
    let job = Job::new(req.topic.clone(), slug, "compile", String::new(),
                       req.format.clone(), req.lang.clone(), req.publish);
    let id = job.id.clone();
    state.jobs.write().await.insert(id.clone(), job);

    let cb = make_callback(state.clone(), id.clone());
    let config = Config::default();
    let topic = req.topic.clone();
    let format = req.format.clone();
    let lang = req.lang.clone();
    let publish = req.publish;
    let jobs = state.jobs.clone();
    let jid = id.clone();

    tokio::spawn(async move {
        if let Some(j) = jobs.write().await.get_mut(&jid) {
            j.status = "running".into();
        }
        match compile(&topic, &format, &lang, publish, &config, Some(cb)).await {
            Ok(_) => {
                if let Some(j) = jobs.write().await.get_mut(&jid) {
                    j.status = "done".into();
                    for p in &mut j.passes { p.status = "done".into(); }
                    j.log("=== COMPILATION COMPLETE ===");
                }
            }
            Err(e) => {
                if let Some(j) = jobs.write().await.get_mut(&jid) {
                    j.status = "error".into();
                    j.error = Some(e.to_string());
                    j.log(format!("!!! ERROR: {e}"));
                }
            }
        }
    });

    Ok(Json(serde_json::json!({"job_id": id, "mode": "compile"})))
}

async fn api_remix(
    State(state): State<AppState>,
    Json(req): Json<RemixRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    if req.source_url.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let vid = ytc::extract_video_id(&req.source_url);
    let slug = format!("remix_{}", &vid[..vid.len().min(12)]);
    let job = Job::new(format!("Remix: {vid}"), slug, "remix", req.source_url.clone(),
                       req.format.clone(), req.lang.clone(), req.publish);
    let id = job.id.clone();
    state.jobs.write().await.insert(id.clone(), job);

    let cb = make_callback(state.clone(), id.clone());
    let config = Config::default();
    let url = req.source_url.clone();
    let format = req.format.clone();
    let lang = req.lang.clone();
    let publish = req.publish;
    let jobs = state.jobs.clone();
    let jid = id.clone();

    tokio::spawn(async move {
        if let Some(j) = jobs.write().await.get_mut(&jid) {
            j.status = "running".into();
        }
        match remix(&url, &format, &lang, publish, &config, Some(cb)).await {
            Ok(_) => {
                if let Some(j) = jobs.write().await.get_mut(&jid) {
                    j.status = "done".into();
                    for p in &mut j.passes { p.status = "done".into(); }
                    j.log("=== REMIX COMPLETE ===");
                }
            }
            Err(e) => {
                if let Some(j) = jobs.write().await.get_mut(&jid) {
                    j.status = "error".into();
                    j.error = Some(e.to_string());
                    j.log(format!("!!! ERROR: {e}"));
                }
            }
        }
    });

    Ok(Json(serde_json::json!({"job_id": id, "mode": "remix"})))
}

async fn api_status(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Job>, StatusCode> {
    state.jobs.read().await.get(&id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn api_builds() -> Json<serde_json::Value> {
    let mut builds = Vec::new();
    if let Ok(entries) = std::fs::read_dir("build") {
        for e in entries.flatten() {
            if e.path().is_dir() {
                let slug = e.file_name().to_string_lossy().to_string();
                builds.push(serde_json::json!({
                    "slug": slug,
                    "has_video": e.path().join("output.mp4").exists(),
                }));
            }
        }
    }
    Json(serde_json::json!({"builds": builds}))
}

async fn api_preview(Path(slug): Path<String>) -> impl IntoResponse {
    let slug = std::path::Path::new(&slug)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let path = std::path::Path::new("build").join(&slug).join("output.mp4");
    match tokio::fs::read(path).await {
        Ok(bytes) => (StatusCode::OK, [("content-type", "video/mp4")], bytes).into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

#[tokio::main]
async fn main() {
    let state = AppState::default();
    let app = Router::new()
        .route("/", get(index))
        .route("/api/health", get(health))
        .route("/api/compile", post(api_compile))
        .route("/api/remix", post(api_remix))
        .route("/api/status/:id", get(api_status))
        .route("/api/builds", get(api_builds))
        .route("/api/preview/:slug", get(api_preview))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await.unwrap();
    println!("ytc-server (Rust) listening on http://localhost:8000");
    axum::serve(listener, app).await.unwrap();
}

const DASHBOARD: &str = r#"<!DOCTYPE html>
<html lang="id"><head><meta charset="UTF-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ytc — Rust Dashboard</title>
<style>
:root{--bg:#0b0d13;--panel:#171b26;--border:#2b3142;--text:#e9ecf5;--muted:#9aa3b8;--accent:#7c8cff;--green:#3ddc84}
*{box-sizing:border-box;margin:0;padding:0}body{font-family:system-ui,sans-serif;background:var(--bg);color:var(--text);padding:24px;max-width:1000px;margin:auto}
h1{font-size:1.5rem;margin-bottom:6px}h1 span{color:var(--accent)}.sub{color:var(--muted);font-size:.85rem;margin-bottom:20px}
.card{background:var(--panel);border:1px solid var(--border);border-radius:12px;padding:20px;margin-bottom:16px}
h2{font-size:1rem;color:var(--accent);margin-bottom:14px}input,select{width:100%;padding:11px;background:#11141d;border:1px solid var(--border);border-radius:8px;color:var(--text);margin-bottom:10px}
button{padding:11px 20px;border:0;border-radius:8px;background:linear-gradient(135deg,#7c8cff,#a78bfa);color:#fff;font-weight:700;cursor:pointer}
button.green{background:var(--green);color:#06180d}.row{display:grid;grid-template-columns:1fr 1fr;gap:10px}
.pass{display:flex;gap:10px;align-items:center;background:#11141d;border:1px solid var(--border);border-radius:8px;padding:9px 12px;margin-bottom:7px;font-size:.85rem}
.pass .n{width:24px;height:24px;border-radius:50%;background:var(--border);display:grid;place-items:center;font-size:.7rem}
.pass.running{border-color:#ffc857}.pass.done .n{background:var(--green);color:#06180d}
.log{background:#080a0f;border:1px solid var(--border);border-radius:8px;padding:12px;height:220px;overflow:auto;font:12px monospace;white-space:pre-wrap;color:#b6c0d4}
video{width:100%;max-height:400px;border-radius:8px;background:#000}
</style></head><body>
<h1><span>ytc</span> — Rust Compiler Dashboard</h1>
<div class="sub">5-pass pipeline · riset → copywriting → humanizer → render → publish</div>
<div class="card"><h2>Kompilasi Baru</h2>
<select id="mode" onchange="toggle()"><option value="compile">Topik Baru</option><option value="remix">♻️ Remix YouTube</option></select>
<input id="topic" placeholder="Topik video">
<input id="url" placeholder="https://youtube.com/watch?v=..." style="display:none">
<div class="row"><select id="format"><option value="shorts">Shorts 9:16</option><option value="long">Long 16:9</option></select>
<select id="lang"><option value="id">Indonesia</option><option value="en">English</option></select></div>
<label style="font-size:.8rem;color:var(--muted)"><input type="checkbox" id="publish" style="width:auto"> Publish ke Postiz</label><br>
<button onclick="run()" id="btn">🚀 Mulai</button></div>
<div class="card"><h2>Progres</h2><div id="passes"></div><div id="log" class="log">Menunggu...</div></div>
<div class="card"><h2>Pratinjau</h2><div id="preview">Video muncul setelah selesai.</div></div>
<script>
let jobId=null,timer=null,slug=null;
function toggle(){document.getElementById('topic').style.display=document.getElementById('mode').value==='remix'?'none':'block';document.getElementById('url').style.display=document.getElementById('mode').value==='remix'?'block':'none'}
function esc(s){return String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]))}
function run(){
 const remix=document.getElementById('mode').value==='remix';
 const body=remix?{source_url:document.getElementById('url').value.trim(),format:document.getElementById('format').value,lang:document.getElementById('lang').value,publish:document.getElementById('publish').checked}
                 :{topic:document.getElementById('topic').value.trim(),format:document.getElementById('format').value,lang:document.getElementById('lang').value,publish:document.getElementById('publish').checked};
 if(Object.values(body)[0]===''){alert('Isi input terlebih dahulu');return}
 document.getElementById('log').textContent='';document.getElementById('btn').disabled=true;
 fetch(remix?'/api/remix':'/api/compile',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)})
 .then(r=>r.json()).then(d=>{jobId=d.job_id;timer=setInterval(poll,700)}).catch(e=>{alert(e);document.getElementById('btn').disabled=false});
}
function poll(){
 fetch('/api/status/'+jobId).then(r=>r.json()).then(d=>{
  document.getElementById('passes').innerHTML=d.passes.map(p=>'<div class="pass '+p.status+'"><div class="n">'+p.num+'</div><div>'+esc(p.name)+'</div><div style="margin-left:auto;color:var(--muted)">'+p.status+'</div></div>').join('');
  document.getElementById('log').textContent=d.logs.join('\n');
  if(d.status==='done'||d.status==='error'){clearInterval(timer);document.getElementById('btn').disabled=false;
   if(d.status==='error'){document.getElementById('log').textContent+='\nERROR: '+d.error}
   else{document.getElementById('preview').innerHTML='<video controls src="/api/preview/'+esc(d.slug)+'"></video>'}}
 });
}
</script></body></html>"#;
