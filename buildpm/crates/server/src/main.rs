//! `bpm`: server, CLI and MCP endpoint over the same core. Agents and the browser use the same tools.
mod stores;

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use bpm_core::model::Project;
use bpm_core::ops::Ctx;
use bpm_core::query::call_tool;
use bpm_core::storage::{Storage, StoreError};
use bpm_core::templates;
use bpm_core::util::Date;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tower_http::services::ServeDir;

struct App {
    store: Arc<dyn Storage>,
    /// Serialises read-modify-write cycles.
    lock: tokio::sync::Mutex<()>,
}

fn now_iso() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64;
    let d = Date((secs.div_euclid(86400)) as i32);
    let r = secs.rem_euclid(86400);
    format!("{}T{:02}:{:02}:{:02}Z", d, r / 3600, (r % 3600) / 60, r % 60)
}

fn ctx_from(h: &HeaderMap) -> Ctx {
    let at = now_iso();
    let today = h.get("x-today").and_then(|v| v.to_str().ok()).and_then(Date::parse).or_else(|| Date::parse(&at));
    let actor = h.get("x-actor").and_then(|v| v.to_str().ok()).unwrap_or("user").to_string();
    Ctx { actor, at, today }
}

type Res<T> = Result<T, (StatusCode, String)>;

fn serr(e: StoreError) -> (StatusCode, String) {
    match e {
        StoreError::NotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
        StoreError::Conflict { .. } => (StatusCode::CONFLICT, e.to_string()),
        StoreError::Io(_) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn health() -> Json<Value> { Json(json!({"ok": true, "service": "bpm", "version": env!("CARGO_PKG_VERSION")})) }
async fn tools() -> Json<Value> { Json(bpm_core::catalog::tools_json()) }

async fn list_projects(State(a): State<Arc<App>>) -> Res<Json<Value>> {
    Ok(Json(json!(a.store.list().map_err(serr)?)))
}

async fn create_project(State(a): State<Arc<App>>, headers: HeaderMap, Json(body): Json<Value>) -> Res<Json<Value>> {
    let ctx = ctx_from(&headers);
    let name = body["name"].as_str().unwrap_or("New project");
    let template = body["template"].as_str().unwrap_or("empty");
    let id = body["id"].as_str().map(String::from).unwrap_or_else(|| slug(name));
    let _g = a.lock.lock().await;
    if a.store.load(&id).is_ok() { return Err((StatusCode::CONFLICT, format!("project '{id}' already exists"))); }
    let p = templates::new_project(&id, name, template, ctx.today.unwrap()).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    a.store.save(&p, None).map_err(serr)?;
    Ok(Json(json!({"id": id, "rev": p.rev})))
}

fn slug(s: &str) -> String {
    let v: String = s.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let v = v.split('-').filter(|x| !x.is_empty()).collect::<Vec<_>>().join("-");
    if v.is_empty() { "project".into() } else { v.chars().take(48).collect() }
}

async fn get_project(State(a): State<Arc<App>>, Path(id): Path<String>) -> Res<Response> {
    let p = a.store.load(&id).map_err(serr)?;
    Ok(([(header::ETAG, format!("\"{}\"", p.rev))], Json(p)).into_response())
}

/// Browser sync: replace the stored project with the client's copy, guarded by base_rev.
async fn put_project(State(a): State<Arc<App>>, Path(id): Path<String>, Query(q): Query<HashMap<String, String>>, Json(p): Json<Project>) -> Res<Json<Value>> {
    if p.id != id { return Err((StatusCode::BAD_REQUEST, "project id in body does not match URL".into())); }
    let base = q.get("base_rev").and_then(|v| v.parse().ok());
    let _g = a.lock.lock().await;
    let mut p = p;
    // never let a revision move backwards or be reused (undo/redo restores old revs)
    if let Ok(cur) = a.store.load(&id) { if p.rev <= cur.rev { p.rev = cur.rev + 1; } }
    a.store.save(&p, base).map_err(serr)?;
    Ok(Json(json!({"ok": true, "rev": p.rev})))
}

async fn delete_project(State(a): State<Arc<App>>, Path(id): Path<String>) -> Res<Json<Value>> {
    let _g = a.lock.lock().await;
    a.store.delete(&id).map_err(serr)?;
    Ok(Json(json!({"ok": true})))
}

async fn run_tool(a: &App, id: &str, name: &str, args: Value, ctx: &Ctx) -> Res<Value> {
    let _g = a.lock.lock().await;
    let mut p = a.store.load(id).map_err(serr)?;
    let base = p.rev;
    let out = call_tool(&mut p, name, &args, ctx);
    if out.mutated {
        a.store.save(&p, Some(base)).map_err(serr)?;
    }
    Ok(json!({"ok": out.ok, "error": out.error, "value": out.value, "mutated": out.mutated, "rev": p.rev}))
}

async fn tool(State(a): State<Arc<App>>, headers: HeaderMap, Path((id, name)): Path<(String, String)>, body: Bytes) -> Res<Json<Value>> {
    let args: Value = if body.is_empty() { json!({}) } else { serde_json::from_slice(&body).map_err(|e| (StatusCode::BAD_REQUEST, format!("body must be a JSON object: {e}")))? };
    Ok(Json(run_tool(&a, &id, &name, args, &ctx_from(&headers)).await?))
}

async fn batch(State(a): State<Arc<App>>, headers: HeaderMap, Path(id): Path<String>, Json(body): Json<Value>) -> Res<Json<Value>> {
    Ok(Json(run_tool(&a, &id, "batch", body, &ctx_from(&headers)).await?))
}

async fn plan_svg(State(a): State<Arc<App>>, headers: HeaderMap, Path(id): Path<String>, Query(q): Query<HashMap<String, String>>) -> Res<Response> {
    let mut p = a.store.load(&id).map_err(serr)?;
    let args = json!({"color_by": q.get("color_by").cloned().unwrap_or("status".into()), "as_built": q.get("as_built").map_or(false, |v| v == "1" || v == "true")});
    let out = call_tool(&mut p, "plan_svg", &args, &ctx_from(&headers));
    let svg = out.value["svg"].as_str().unwrap_or("").to_string();
    Ok(([(header::CONTENT_TYPE, "image/svg+xml")], svg).into_response())
}

async fn report(State(a): State<Arc<App>>, headers: HeaderMap, Path(id): Path<String>) -> Res<Response> {
    let mut p = a.store.load(&id).map_err(serr)?;
    let out = call_tool(&mut p, "report", &json!({}), &ctx_from(&headers));
    let md = out.value["markdown"].as_str().unwrap_or("").to_string();
    Ok(([(header::CONTENT_TYPE, "text/markdown; charset=utf-8")], md).into_response())
}

async fn put_blob(State(a): State<Arc<App>>, headers: HeaderMap, Path((id, key)): Path<(String, String)>, body: Bytes) -> Res<Json<Value>> {
    let mime = headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("application/octet-stream");
    a.store.put_blob(&id, &key, &body, mime).map_err(serr)?;
    Ok(Json(json!({"ok": true, "key": key, "bytes": body.len()})))
}

async fn get_blob(State(a): State<Arc<App>>, Path((id, key)): Path<(String, String)>) -> Res<Response> {
    let (b, mime) = a.store.get_blob(&id, &key).map_err(serr)?;
    let inline = mime.starts_with("image/") && !mime.contains("svg") || mime == "application/pdf";
    let mime = if inline { mime } else { "application/octet-stream".to_string() };
    Ok(([(header::CONTENT_TYPE, mime), (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()), (header::CONTENT_SECURITY_POLICY, "default-src 'none'; sandbox".to_string())], b).into_response())
}

/// Minimal MCP (Model Context Protocol) over HTTP JSON-RPC. `?project=<id>` selects the project.
async fn mcp(State(a): State<Arc<App>>, headers: HeaderMap, Query(q): Query<HashMap<String, String>>, Json(req): Json<Value>) -> Response {
    let mut ctx = ctx_from(&headers);
    if ctx.actor == "user" { ctx.actor = "agent:mcp".into(); }
    let reply = mcp_handle(&a, q.get("project").map(|s| s.as_str()), &req, &ctx).await;
    match reply {
        Some(v) => Json(v).into_response(),
        None => StatusCode::ACCEPTED.into_response(),
    }
}

async fn mcp_handle(a: &App, project: Option<&str>, req: &Value, ctx: &Ctx) -> Option<Value> {
    let id = req.get("id").cloned();
    let method = req["method"].as_str().unwrap_or("");
    let ok = |result: Value| Some(json!({"jsonrpc": "2.0", "id": id, "result": result}));
    let err = |code: i32, msg: String| Some(json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": msg}}));
    match method {
        "initialize" => ok(json!({"protocolVersion": "2025-03-26", "capabilities": {"tools": {}}, "serverInfo": {"name": "bpm", "version": env!("CARGO_PKG_VERSION")},
            "instructions": "Build project manager. Start with the `brief` tool: it returns status and the prioritized next actions. Use `list_projects` if you don't know the project id. Every UI action is a tool; drafts (`draft`) produce messages for contractors but never send them."})),
        "notifications/initialized" | "notifications/cancelled" => None,
        "ping" => ok(json!({})),
        "tools/list" => {
            let mut tools = vec![json!({"name": "list_projects", "description": "List projects and their ids.", "inputSchema": {"type": "object", "properties": {}}}),
                json!({"name": "batch", "description": "Apply several ops atomically: {\"ops\": [{\"op\": \"add_party\", ...}, ...]}. All-or-nothing.", "inputSchema": {"type": "object", "properties": {"ops": {"type": "array"}}, "required": ["ops"]}})];
            for t in bpm_core::catalog::tools_json()["tools"].as_array().unwrap() {
                tools.push(json!({"name": t["name"], "description": format!("{} Example: {}", t["description"].as_str().unwrap_or(""), t["example"]), "inputSchema": t["input_schema"]}));
            }
            ok(json!({"tools": tools}))
        }
        "tools/call" => {
            let name = req["params"]["name"].as_str().unwrap_or("");
            let args = req["params"].get("arguments").cloned().unwrap_or(json!({}));
            if name == "list_projects" {
                let l = a.store.list().map(|l| json!(l)).unwrap_or(json!([]));
                return ok(json!({"content": [{"type": "text", "text": l.to_string()}]}));
            }
            let pid = match project.map(String::from).or_else(|| args.get("project").and_then(|v| v.as_str()).map(String::from)).or_else(|| a.store.list().ok().and_then(|l| if l.len() == 1 { Some(l[0].id.clone()) } else { None })) {
                Some(p) => p,
                None => return ok(json!({"isError": true, "content": [{"type": "text", "text": "Which project? Call list_projects, then pass ?project=<id> on the MCP URL or a `project` argument."}]})),
            };
            match run_tool(a, &pid, name, args, ctx).await {
                Ok(v) => {
                    let is_err = !v["ok"].as_bool().unwrap_or(false);
                    let text = if is_err { v["error"].as_str().unwrap_or("error").to_string() } else { serde_json::to_string(&v["value"]).unwrap_or_default() };
                    ok(json!({"isError": is_err, "content": [{"type": "text", "text": text}]}))
                }
                Err((_, m)) => ok(json!({"isError": true, "content": [{"type": "text", "text": m}]})),
            }
        }
        _ => err(-32601, format!("method not found: {method}")),
    }
}

fn arg(args: &[String], flag: &str) -> Option<String> {
    args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned()
}

async fn make_store(args: &[String]) -> Arc<dyn Storage> {
    #[cfg(feature = "s3")]
    if let Some(s3) = arg(args, "--s3") {
        let (bucket, prefix) = s3.split_once('/').unwrap_or((s3.as_str(), "bpm"));
        eprintln!("storage: s3://{bucket}/{prefix}");
        return Arc::new(stores::s3::S3Storage::new(bucket, prefix).await);
    }
    #[cfg(not(feature = "s3"))]
    if arg(args, "--s3").is_some() {
        eprintln!("this build has no S3 support: rebuild with `--features s3`");
        std::process::exit(2);
    }
    let dir = arg(args, "--data").or_else(|| std::env::var("BPM_DATA").ok()).unwrap_or_else(|| "data".into());
    eprintln!("storage: {dir}/");
    Arc::new(stores::FsStorage::new(dir))
}

fn usage() {
    eprintln!("bpm: build project manager\n\n  bpm serve [--port 8787] [--web web] [--data data | --s3 bucket/prefix]\n  bpm new <id> <name> [--template basement]\n  bpm call <project> <tool> ['{{json args}}'] [--actor agent:name] [--today YYYY-MM-DD]\n  bpm tools                     list tools (JSON)\n  bpm report <project>          weekly report (Markdown)\n  bpm svg <project> [--as-built]  2D plan as SVG\n  bpm mcp <project>             MCP over stdio\n  bpm projects                  list projects\n\nAll commands accept --data DIR (default ./data, or $BPM_DATA)");
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    let valued = ["--data", "--port", "--web", "--s3", "--actor", "--today", "--template"];
    let mut pos: Vec<&String> = vec![];
    {
        let mut i = 1;
        while i < args.len() {
            if valued.contains(&args[i].as_str()) { i += 2; continue; }
            if !args[i].starts_with("--") { pos.push(&args[i]); }
            i += 1;
        }
    }
    let pos: Vec<&&String> = pos.iter().collect();
    match cmd {
        "serve" => {
            let store = make_store(&args).await;
            let port: u16 = arg(&args, "--port").or_else(|| std::env::var("PORT").ok()).and_then(|p| p.parse().ok()).unwrap_or(8787);
            let web = arg(&args, "--web").unwrap_or_else(|| "web".into());
            let app = Arc::new(App { store, lock: tokio::sync::Mutex::new(()) });
            let router = Router::new()
                .route("/api/health", get(health))
                .route("/api/tools", get(tools))
                .route("/api/projects", get(list_projects).post(create_project))
                .route("/api/projects/:id", get(get_project).put(put_project).delete(delete_project))
                .route("/api/projects/:id/tool/:name", post(tool))
                .route("/api/projects/:id/batch", post(batch))
                .route("/api/projects/:id/plan.svg", get(plan_svg))
                .route("/api/projects/:id/report.md", get(report))
                .route("/api/projects/:id/blob/*key", get(get_blob).put(put_blob))
                .route("/mcp", post(mcp))
                .fallback_service(ServeDir::new(&web).append_index_html_on_directories(true))
                .layer(DefaultBodyLimit::max(64 * 1024 * 1024))
                .with_state(app);
            let listener = tokio::net::TcpListener::bind((arg(&args, "--bind").unwrap_or_else(|| "127.0.0.1".into()).as_str(), port)).await.expect("bind");
            eprintln!("bpm listening on http://localhost:{port}  (web: {web}/)");
            axum::serve(listener, router).await.unwrap();
        }
        "new" => {
            let store = make_store(&args).await;
            let id = pos.first().map(|s| s.to_string()).unwrap_or_else(|| { usage(); std::process::exit(2) });
            let name = pos.get(1).map(|s| s.to_string()).unwrap_or_else(|| id.clone());
            let template = arg(&args, "--template").unwrap_or_else(|| "empty".into());
            let today = arg(&args, "--today").and_then(|d| Date::parse(&d)).or_else(|| Date::parse(&now_iso())).unwrap();
            let p = templates::new_project(&id, &name, &template, today).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) });
            store.save(&p, None).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) });
            println!("created {} (rev {})", p.id, p.rev);
        }
        "call" => {
            let store = make_store(&args).await;
            let (Some(project), Some(name)) = (pos.first(), pos.get(1)) else { usage(); std::process::exit(2) };
            let a: Value = match pos.get(2) { Some(s) => serde_json::from_str(s).unwrap_or_else(|e| { eprintln!("args must be JSON: {e}"); std::process::exit(2) }), None => json!({}) };
            let mut ctx = Ctx { actor: arg(&args, "--actor").unwrap_or_else(|| "agent:cli".into()), at: now_iso(), today: None };
            ctx.today = arg(&args, "--today").and_then(|d| Date::parse(&d)).or_else(|| Date::parse(&ctx.at));
            let mut p = store.load(project).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) });
            let base = p.rev;
            let out = call_tool(&mut p, name, &a, &ctx);
            if out.mutated { store.save(&p, Some(base)).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) }); }
            println!("{}", serde_json::to_string_pretty(&json!({"ok": out.ok, "error": out.error, "value": out.value})).unwrap());
            if !out.ok { std::process::exit(1); }
        }
        "tools" => println!("{}", serde_json::to_string_pretty(&bpm_core::catalog::tools_json()).unwrap()),
        "projects" => {
            let store = make_store(&args).await;
            println!("{}", serde_json::to_string_pretty(&store.list().unwrap_or_default()).unwrap());
        }
        "report" | "svg" => {
            let store = make_store(&args).await;
            let Some(project) = pos.first() else { usage(); std::process::exit(2) };
            let mut p = store.load(project).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) });
            let ctx = Ctx { actor: "cli".into(), at: now_iso(), today: arg(&args, "--today").and_then(|d| Date::parse(&d)).or_else(|| Date::parse(&now_iso())) };
            if cmd == "report" {
                println!("{}", call_tool(&mut p, "report", &json!({}), &ctx).value["markdown"].as_str().unwrap_or(""));
            } else {
                println!("{}", call_tool(&mut p, "plan_svg", &json!({"as_built": args.iter().any(|a| a == "--as-built")}), &ctx).value["svg"].as_str().unwrap_or(""));
            }
        }
        "mcp" => {
            use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
            let store = make_store(&args).await;
            let app = App { store, lock: tokio::sync::Mutex::new(()) };
            let project = pos.first().map(|s| s.to_string());
            let mut ctx = Ctx { actor: arg(&args, "--actor").unwrap_or_else(|| "agent:mcp".into()), at: now_iso(), today: None };
            let mut lines = BufReader::new(tokio::io::stdin()).lines();
            let mut out = tokio::io::stdout();
            while let Ok(Some(line)) = lines.next_line().await {
                let Ok(req) = serde_json::from_str::<Value>(&line) else { continue };
                ctx.at = now_iso();
                ctx.today = Date::parse(&ctx.at);
                if let Some(r) = mcp_handle(&app, project.as_deref(), &req, &ctx).await {
                    let _ = out.write_all(format!("{r}\n").as_bytes()).await;
                    let _ = out.flush().await;
                }
            }
        }
        _ => usage(),
    }
}
