use crate::config::{get_appdata_dir, get_cloudflared_path};
use crate::engine::TrackerEngine;
use crate::web_html::render_html_page;
use crate::win32::{is_admin, open_url_in_browser, relaunch_as_admin};
use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn find_free_port(start_port: u16, max_tries: u16) -> u16 {
    for p in start_port..start_port.saturating_add(max_tries) {
        if TcpListener::bind(("127.0.0.1", p)).is_ok() {
            return p;
        }
    }
    start_port
}

struct PreviewClientGuard {
    engine: Arc<TrackerEngine>,
}

impl Drop for PreviewClientGuard {
    fn drop(&mut self) {
        self.engine.remove_web_preview_client();
    }
}

struct TunnelProcessGuard {
    child: Option<Child>,
    log_path: std::path::PathBuf,
    runtime_path: std::path::PathBuf,
}

impl Drop for TunnelProcessGuard {
    fn drop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        let _ = fs::remove_file(&self.log_path);
        let _ = fs::remove_file(&self.runtime_path);
    }
}

fn extract_trycloudflare_url(content: &str) -> Option<String> {
    let prefix = "https://";
    let suffix = ".trycloudflare.com";
    let mut search_from = 0;
    while let Some(rel) = content[search_from..].find(prefix) {
        let start = search_from + rel;
        let rest = &content[start + prefix.len()..];
        if let Some(end_rel) = rest.find(suffix) {
            let sub = &rest[..end_rel];
            if !sub.is_empty() && sub.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
                return Some(format!("{prefix}{sub}{suffix}"));
            }
        }
        search_from = start + prefix.len();
    }
    None
}

fn write_http_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn handle_client(
    mut stream: TcpStream,
    engine: Arc<TrackerEngine>,
    html: Arc<String>,
    tunnel_active: Arc<std::sync::atomic::AtomicBool>,
) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    let mut reader = match stream.try_clone() {
        Ok(s) => BufReader::new(s),
        Err(_) => return,
    };

    let mut request_line = String::new();
    if reader.read_line(&mut request_line).unwrap_or(0) == 0 {
        return;
    }
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    if parts.len() < 2 {
        return;
    }
    let method = parts[0];
    let full_path = parts[1];
    let path = full_path.split('?').next().unwrap_or(full_path);

    let mut content_length: usize = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse::<usize>().unwrap_or(0).min(1024 * 1024);
            }
        }
    }

    let mut body = vec![0u8; content_length];
    if content_length > 0 && reader.read_exact(&mut body).is_err() {
        write_http_response(&mut stream, "400 Bad Request", "text/plain", b"Bad body");
        return;
    }

    match (method, path) {
        ("GET", "/") | ("GET", "/index.html") => {
            write_http_response(&mut stream, "200 OK", "text/html; charset=utf-8", html.as_bytes());
        }
        ("GET", "/video_feed") => {
            let _ = stream.set_write_timeout(Some(Duration::from_secs(3)));
            let hdr = "HTTP/1.1 200 OK\r\nContent-Type: multipart/x-mixed-replace; boundary=frame\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n";
            if stream.write_all(hdr.as_bytes()).is_err() {
                return;
            }
            engine.add_web_preview_client();
            let _guard = PreviewClientGuard {
                engine: Arc::clone(&engine),
            };
            let mut last_seq: u64 = 0;
            while engine.is_alive.load(Ordering::Relaxed) {
                let jpg_arc = {
                    let mut slot = engine.preview_mutex.lock().unwrap();
                    if slot.frame_seq == last_seq {
                        let (s, _) = engine
                            .preview_cond
                            .wait_timeout(slot, Duration::from_millis(500))
                            .unwrap();
                        slot = s;
                    }
                    if !engine.is_alive.load(Ordering::Relaxed) {
                        break;
                    }
                    if slot.frame_seq == last_seq {
                        None
                    } else {
                        last_seq = slot.frame_seq;
                        slot.latest_jpeg.clone()
                    }
                };
                if let Some(jpg) = jpg_arc {
                    let part_hdr = format!(
                        "--frame\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
                        jpg.len()
                    );
                    if stream.write_all(part_hdr.as_bytes()).is_err()
                        || stream.write_all(&jpg).is_err()
                        || stream.write_all(b"\r\n").is_err()
                        || stream.flush().is_err()
                    {
                        break;
                    }
                }
            }
        }
        ("GET", "/api/status") => {
            let payload = engine.get_status_json().to_string();
            write_http_response(&mut stream, "200 OK", "application/json", payload.as_bytes());
        }
        ("POST", "/api/toggle") => {
            engine.toggle_running();
            let payload = engine.get_status_json().to_string();
            write_http_response(&mut stream, "200 OK", "application/json", payload.as_bytes());
        }
        ("POST", "/api/update") => {
            let map = match serde_json::from_slice::<Value>(&body) {
                Ok(Value::Object(m)) => m,
                _ => serde_json::Map::new(),
            };
            let updated = engine.apply_updates(&map, true).to_string();
            write_http_response(&mut stream, "200 OK", "application/json", updated.as_bytes());
        }
        ("POST", "/api/test_input") => {
            let used_mode = engine.test_input_pulse();
            let payload = json!({ "status": "ok", "mode": used_mode }).to_string();
            write_http_response(&mut stream, "200 OK", "application/json", payload.as_bytes());
        }
        ("POST", "/api/elevate") => {
            if is_admin() {
                let payload = json!({ "status": "already_admin", "launched": false }).to_string();
                write_http_response(&mut stream, "200 OK", "application/json", payload.as_bytes());
                return;
            }
            let launch_mode = engine.state.lock().unwrap().launch_mode.clone();
            let launched = relaunch_as_admin(&launch_mode);
            let payload = json!({ "status": "ok", "launched": launched }).to_string();
            write_http_response(&mut stream, "200 OK", "application/json", payload.as_bytes());
            if launched {
                let eng = Arc::clone(&engine);
                tunnel_active.store(false, Ordering::SeqCst);
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(400));
                    eng.shutdown();
                    std::process::exit(0);
                });
            }
        }
        _ => {
            write_http_response(&mut stream, "404 Not Found", "text/plain", b"Not Found");
        }
    }
}

pub fn run_web_and_tunnel(engine: Arc<TrackerEngine>, background: bool) {
    let port = find_free_port(5000, 20);
    let listener = match TcpListener::bind(("127.0.0.1", port)) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("[Web] Failed to bind 127.0.0.1:{port}: {e}");
            return;
        }
    };
    let _ = listener.set_nonblocking(true);

    let html = Arc::new(render_html_page());
    let tunnel_active = Arc::new(std::sync::atomic::AtomicBool::new(true));

    let eng_srv = Arc::clone(&engine);
    let html_srv = Arc::clone(&html);
    let ta_srv = Arc::clone(&tunnel_active);
    std::thread::spawn(move || {
        while eng_srv.is_alive.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, _)) => {
                    let e = Arc::clone(&eng_srv);
                    let h = Arc::clone(&html_srv);
                    let ta = Arc::clone(&ta_srv);
                    std::thread::spawn(move || handle_client(stream, e, h, ta));
                }
                Err(ref err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(15));
                }
                Err(_) => break,
            }
        }
    });

    let app_dir = get_appdata_dir();
    let cf_path = get_cloudflared_path();
    let log_path = app_dir.join("tunnel.log");
    let runtime_path = app_dir.join("runtime.txt");
    let mut tunnel_guard = TunnelProcessGuard {
        child: None,
        log_path: log_path.clone(),
        runtime_path: runtime_path.clone(),
    };

    let mut tunnel_url: Option<String> = None;
    if cf_path.exists() {
        println!("\n[Cloudflare] Initializing quick tunnel on local port {port} (http2)...");
        let _ = fs::remove_file(&log_path);
        if let Ok(child) = Command::new(&cf_path)
            .args([
                "tunnel",
                "--protocol",
                "http2",
                "--url",
                &format!("http://127.0.0.1:{port}"),
                "--logfile",
                log_path.to_str().unwrap_or("tunnel.log"),
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
        {
            tunnel_guard.child = Some(child);
            for _ in 0..75 {
                if !engine.is_alive.load(Ordering::Relaxed) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(200));
                if let Ok(content) = fs::read_to_string(&log_path) {
                    if tunnel_url.is_none() {
                        tunnel_url = extract_trycloudflare_url(&content);
                    }
                    if tunnel_url.is_some()
                        && content.to_ascii_lowercase().contains("registered tunnel connection")
                    {
                        break;
                    }
                }
            }
            if let Some(ref url) = tunnel_url {
                engine.state.lock().unwrap().tunnel_url = url.clone();
            }
        }
    }

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let _ = fs::write(
        &runtime_path,
        format!(
            "timestamp={ts}\npid={}\nlocal_url=http://localhost:{port}\ntunnel_url={}\nconfig_path={}\n",
            std::process::id(),
            tunnel_url.as_deref().unwrap_or(""),
            engine.config_path.display()
        ),
    );

    println!("\n=================================================================");
    println!("   AimEX - WEB STUDIO IS LIVE!");
    println!("=================================================================");
    println!(" -> AppData Folder:    {}", app_dir.display());
    println!(" -> Config File:       {}", engine.config_path.display());
    println!(" -> Local Dashboard:   http://localhost:{port}");
    if let Some(ref url) = tunnel_url {
        println!(" -> Public Tunnel URL: {url}");
    }
    println!("=================================================================\n");

    let target_open_url = tunnel_url
        .clone()
        .unwrap_or_else(|| format!("http://localhost:{port}"));
    open_url_in_browser(&target_open_url);

    while engine.is_alive.load(Ordering::Relaxed) && tunnel_active.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(if background { 250 } else { 200 }));
    }
}
