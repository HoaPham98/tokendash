use crate::app_updater::{AppUpdateResult, AppUpdateState, AppUpdateStatus};
use crate::ccusage_service::UsageService;
use rust_embed::RustEmbed;
use std::net::UdpSocket;
use tiny_http::{Header, Response, Server, StatusCode};

#[derive(RustEmbed)]
#[folder = "../build"]
pub struct WebAssets;

fn respond_json(request: tiny_http::Request, cors_header: Header, body: String) {
    let mut response = Response::from_string(body);
    response.add_header(cors_header);
    response.add_header(Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap());
    let _ = request.respond(response);
}

pub fn get_local_ip() -> String {
    if let Ok(socket) = UdpSocket::bind("0.0.0.0:0") {
        if socket.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = socket.local_addr() {
                return addr.ip().to_string();
            }
        }
    }
    "127.0.0.1".to_string()
}

pub fn start_web_server(service: UsageService, port: u16, app_updater: Option<AppUpdateState>) {
    std::thread::spawn(move || {
        let mut server = None;
        let mut active_port = port;
        for p in port..port + 5 {
            let addr = format!("0.0.0.0:{}", p);
            if let Ok(s) = Server::http(&addr) {
                println!("⚡ Desk Decor Web Server running at http://{}:{}", get_local_ip(), p);
                server = Some(s);
                active_port = p;
                break;
            }
        }

        let server = match server {
            Some(s) => s,
            None => {
                eprintln!("Failed to start web server on ports {}-{}", port, port + 4);
                return;
            }
        };

        for request in server.incoming_requests() {
            let url = request.url().to_string();
            let path = url.split('?').next().unwrap_or("/");

            // CORS headers
            let cors_header = Header::from_bytes(&b"Access-Control-Allow-Origin"[..], &b"*"[..]).unwrap();
            let cors_methods = Header::from_bytes(&b"Access-Control-Allow-Methods"[..], &b"GET, POST, OPTIONS"[..]).unwrap();
            let cors_headers = Header::from_bytes(&b"Access-Control-Allow-Headers"[..], &b"Content-Type"[..]).unwrap();

            if request.method().as_str() == "OPTIONS" {
                let mut response = Response::empty(StatusCode(200));
                response.add_header(cors_header);
                response.add_header(cors_methods);
                response.add_header(cors_headers);
                let _ = request.respond(response);
                continue;
            }

            if path == "/api/usage" {
                match service.fetch_data(false) {
                    Ok(summary) => {
                        let json = serde_json::to_string(&summary).unwrap_or_default();
                        let mut response = Response::from_string(json);
                        response.add_header(cors_header);
                        response.add_header(Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap());
                        let _ = request.respond(response);
                    }
                    Err(e) => {
                        let err_json = format!(r#"{{"error":"{}"}}"#, e);
                        let mut response = Response::from_string(err_json);
                        response.add_header(cors_header);
                        response.add_header(Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap());
                        let _ = request.respond(response);
                    }
                }
            } else if path == "/api/sessions" {
                match service.fetch_sessions(false) {
                    Ok(sessions) => {
                        let json = serde_json::to_string(&sessions).unwrap_or_default();
                        let mut response = Response::from_string(json);
                        response.add_header(cors_header);
                        response.add_header(Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap());
                        let _ = request.respond(response);
                    }
                    Err(e) => {
                        let err_json = format!(r#"{{"error":"{}"}}"#, e);
                        let mut response = Response::from_string(err_json);
                        response.add_header(cors_header);
                        response.add_header(Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap());
                        let _ = request.respond(response);
                    }
                }
            } else if path == "/api/analytics" {
                let force_refresh = url
                    .split('?')
                    .nth(1)
                    .map(|q| q.split('&').any(|kv| kv == "refresh=true" || kv == "refresh=1"))
                    .unwrap_or(false);
                match service.fetch_analytics(force_refresh) {
                    Ok(analytics) => {
                        let json = serde_json::to_string(&analytics).unwrap_or_default();
                        let mut response = Response::from_string(json);
                        response.add_header(cors_header);
                        response.add_header(Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap());
                        let _ = request.respond(response);
                    }
                    Err(e) => {
                        let err_json = serde_json::json!({ "error": e }).to_string();
                        let mut response = Response::from_string(err_json);
                        response.add_header(cors_header);
                        response.add_header(Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap());
                        let _ = request.respond(response);
                    }
                }
            } else if path == "/api/refresh" {
                match service.fetch_data(true) {
                    Ok(summary) => {
                        let json = serde_json::to_string(&summary).unwrap_or_default();
                        let mut response = Response::from_string(json);
                        response.add_header(cors_header);
                        response.add_header(Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap());
                        let _ = request.respond(response);
                    }
                    Err(e) => {
                        let err_json = format!(r#"{{"error":"{}"}}"#, e);
                        let response = Response::from_string(err_json);
                        let _ = request.respond(response);
                    }
                }
            } else if path == "/api/info" {
                let ip = get_local_ip();
                let info = serde_json::json!({
                    "local_ip": ip,
                    "port": active_port,
                    "url": format!("http://{}:{}", ip, active_port)
                });
                let mut response = Response::from_string(info.to_string());
                response.add_header(cors_header);
                response.add_header(Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap());
                let _ = request.respond(response);
            } else if path == "/api/engine/status" {
                let status = crate::engine_updater::check_engine_status();
                let json = serde_json::to_string(&status).unwrap_or_default();
                let mut response = Response::from_string(json);
                response.add_header(cors_header);
                response.add_header(Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap());
                let _ = request.respond(response);
            } else if path == "/api/engine/update" {
                match crate::engine_updater::perform_engine_update() {
                    Ok(version) => {
                        let res_json = serde_json::json!({
                            "success": true,
                            "updated_version": version
                        });
                        let mut response = Response::from_string(res_json.to_string());
                        response.add_header(cors_header);
                        response.add_header(Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap());
                        let _ = request.respond(response);
                    }
                    Err(e) => {
                        let res_json = serde_json::json!({
                            "success": false,
                            "error": e
                        });
                        respond_json(request, cors_header, res_json.to_string());
                    }
                }
            } else if path == "/api/app/status" {
                let force_check = url.contains("check=1")
                    || url.contains("check=true")
                    || url.contains("refresh=1")
                    || url.contains("refresh=true");
                let status = match &app_updater {
                    Some(updater) => {
                        if force_check {
                            updater.check_for_updates()
                        } else {
                            updater.current_status()
                        }
                    }
                    None => AppUpdateStatus {
                        current_version: env!("CARGO_PKG_VERSION").to_string(),
                        latest_version: None,
                        update_available: false,
                        downloading: false,
                        body: None,
                        last_checked: None,
                        error: None,
                    },
                };
                let json = serde_json::to_string(&status).unwrap_or_default();
                respond_json(request, cors_header, json);
            } else if path == "/api/app/update" {
                let result = match &app_updater {
                    Some(updater) => match updater.install_update() {
                        Ok(version) => {
                            updater.schedule_restart(750);
                            AppUpdateResult {
                                success: true,
                                updated_version: Some(version),
                                error: None,
                            }
                        }
                        Err(err) => AppUpdateResult {
                            success: false,
                            updated_version: None,
                            error: Some(err),
                        },
                    },
                    None => AppUpdateResult {
                        success: false,
                        updated_version: None,
                        error: Some("App updater is not available in this context.".to_string()),
                    },
                };
                let json = serde_json::to_string(&result).unwrap_or_default();
                respond_json(request, cors_header, json);
            } else {
                // Serve memory-embedded static files (HTML, JS, CSS, fonts, icons)
                let rel_path = if path == "/" {
                    "index.html"
                } else {
                    path.trim_start_matches('/')
                };

                if let Some(asset) = WebAssets::get(rel_path) {
                    let mime = mime_guess::from_path(rel_path).first_or_octet_stream();
                    let content_type = if rel_path.ends_with(".html") {
                        "text/html; charset=utf-8".to_string()
                    } else if rel_path.ends_with(".js") {
                        "application/javascript; charset=utf-8".to_string()
                    } else if rel_path.ends_with(".css") {
                        "text/css; charset=utf-8".to_string()
                    } else {
                        mime.as_ref().to_string()
                    };

                    let mut response = Response::from_data(asset.data.to_vec());
                    response.add_header(Header::from_bytes(&b"Content-Type"[..], content_type.as_bytes()).unwrap());
                    response.add_header(cors_header);
                    if rel_path == "index.html" {
                        response.add_header(Header::from_bytes(&b"Cache-Control"[..], &b"no-cache"[..]).unwrap());
                    } else {
                        response.add_header(Header::from_bytes(&b"Cache-Control"[..], &b"public, max-age=31536000, immutable"[..]).unwrap());
                    }
                    let _ = request.respond(response);
                } else if let Some(index_asset) = WebAssets::get("index.html") {
                    // Fallback to index.html for SPA client-side routing
                    let mut response = Response::from_data(index_asset.data.to_vec());
                    response.add_header(Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..]).unwrap());
                    response.add_header(cors_header);
                    response.add_header(Header::from_bytes(&b"Cache-Control"[..], &b"no-cache"[..]).unwrap());
                    let _ = request.respond(response);
                } else {
                    let mut response = Response::from_string("AI Usage: Web assets not embedded.");
                    response.add_header(cors_header);
                    let _ = request.respond(response);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_web_server_sessions_api() {
        let report: crate::model::UnifiedReport = serde_json::from_str(
            r#"{"daily":[],"session":[{"agent":"claude","period":"ses_1","inputTokens":10,"outputTokens":5,"cacheCreationTokens":0,"cacheReadTokens":0,"totalTokens":15,"totalCost":0.01,"modelsUsed":["claude-sonnet-4-6"],"modelBreakdowns":[]}],"totals":{"inputTokens":10,"outputTokens":5,"cacheCreationTokens":0,"cacheReadTokens":0,"totalTokens":15,"totalCost":0.01}}"#
        ).unwrap();
        let service = UsageService::from_report_for_test(&report);
        let port = 3899;
        start_web_server(service, port, None);
        std::thread::sleep(std::time::Duration::from_millis(200));

        if let Ok(mut stream) = std::net::TcpStream::connect(format!("127.0.0.1:{}", port)) {
            use std::io::{Read, Write};
            let req = format!("GET /api/sessions HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n", port);
            let _ = stream.write_all(req.as_bytes());
            let mut response = String::new();
            let _ = stream.read_to_string(&mut response);
            assert!(response.contains("200 OK"), "Expected 200 OK, got: {}", response);
            assert!(response.contains("application/json"), "Expected application/json header");
            assert!(response.contains("total_sessions"), "Expected total_sessions in response");
        }
    }

    #[test]
    fn test_embedded_web_assets() {
        assert!(WebAssets::get("index.html").is_some(), "index.html should be embedded");
        let index = WebAssets::get("index.html").unwrap();
        assert!(!index.data.is_empty(), "index.html should have content");

        // Test HTTP serving of embedded assets
        let service = UsageService::new();
        let port = 3898;
        start_web_server(service, port, None);
        std::thread::sleep(std::time::Duration::from_millis(200));

        use std::io::{Read, Write};
        // 1. Fetch root "/" -> returns index.html
        if let Ok(mut stream) = std::net::TcpStream::connect(format!("127.0.0.1:{}", port)) {
            let req = format!("GET / HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n", port);
            let _ = stream.write_all(req.as_bytes());
            let mut response = String::new();
            let _ = stream.read_to_string(&mut response);
            assert!(response.contains("200 OK"), "Expected 200 OK for /");
            assert!(response.contains("text/html; charset=utf-8"), "Expected text/html content-type");
        }

        // 2. Fetch static asset "/_app/version.json"
        if let Ok(mut stream) = std::net::TcpStream::connect(format!("127.0.0.1:{}", port)) {
            let req = format!("GET /_app/version.json HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n", port);
            let _ = stream.write_all(req.as_bytes());
            let mut response = String::new();
            let _ = stream.read_to_string(&mut response);
            assert!(response.contains("200 OK"), "Expected 200 OK for /_app/version.json");
            assert!(response.contains("application/json"), "Expected application/json for version.json");
        }
    }

    #[test]
    fn test_web_server_analytics_api() {
        let report: crate::model::UnifiedReport = serde_json::from_str(
            r#"{"daily":[{"period":"2026-11-27","inputTokens":10,"outputTokens":5,"cacheCreationTokens":0,"cacheReadTokens":0,"totalTokens":15,"totalCost":0.01,"modelsUsed":["claude-sonnet-4-6"],"modelBreakdowns":[]}],"session":[],"totals":{"inputTokens":10,"outputTokens":5,"cacheCreationTokens":0,"cacheReadTokens":0,"totalTokens":15,"totalCost":0.01}}"#
        ).unwrap();
        let service = UsageService::from_report_for_test(&report);
        let port = 3897;
        start_web_server(service, port, None);
        std::thread::sleep(std::time::Duration::from_millis(200));

        if let Ok(mut stream) = std::net::TcpStream::connect(format!("127.0.0.1:{}", port)) {
            use std::io::{Read, Write};
            let req = format!("GET /api/analytics HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n", port);
            let _ = stream.write_all(req.as_bytes());
            let mut response = String::new();
            let _ = stream.read_to_string(&mut response);
            assert!(response.contains("200 OK"), "Expected 200 OK, got: {}", response);
            assert!(response.contains("application/json"), "Expected application/json header");
            assert!(response.contains("\"daily\""), "Expected daily field in analytics response");
            assert!(response.contains("\"monthly\""), "Expected monthly field in analytics response");
            assert!(response.contains("\"sessions\""), "Expected sessions field in analytics response");
        }
    }

    #[test]
    fn test_web_server_engine_status_api() {
        let service = UsageService::new();
        let port = 3896;
        start_web_server(service, port, None);
        std::thread::sleep(std::time::Duration::from_millis(200));

        if let Ok(mut stream) = std::net::TcpStream::connect(format!("127.0.0.1:{}", port)) {
            use std::io::{Read, Write};
            let req = format!("GET /api/engine/status HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n", port);
            let _ = stream.write_all(req.as_bytes());
            let mut response = String::new();
            let _ = stream.read_to_string(&mut response);
            assert!(response.contains("200 OK"), "Expected 200 OK, got: {}", response);
            assert!(response.contains("application/json"), "Expected application/json header");
            assert!(response.contains("current_version"), "Expected current_version in response");
        }
    }

    #[test]
    fn test_web_server_app_status_api() {
        let service = UsageService::new();
        let updater = AppUpdateState::with_version("0.1.0");
        updater.apply_check_result(
            Ok(Some(crate::app_updater::AvailableUpdateInfo {
                version: "0.2.0".to_string(),
                body: Some("Release notes".to_string()),
            })),
            "1700000000".to_string(),
        );
        let port = 3895;
        start_web_server(service, port, Some(updater));
        std::thread::sleep(std::time::Duration::from_millis(200));

        if let Ok(mut stream) = std::net::TcpStream::connect(format!("127.0.0.1:{}", port)) {
            use std::io::{Read, Write};
            let req = format!("GET /api/app/status HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n", port);
            let _ = stream.write_all(req.as_bytes());
            let mut response = String::new();
            let _ = stream.read_to_string(&mut response);
            assert!(response.contains("200 OK"), "Expected 200 OK, got: {}", response);
            assert!(response.contains("application/json"), "Expected application/json header");
            assert!(response.contains("\"current_version\":\"0.1.0\""), "Expected current_version in response: {}", response);
            assert!(response.contains("\"latest_version\":\"0.2.0\""), "Expected latest_version in response: {}", response);
            assert!(response.contains("\"update_available\":true"), "Expected update_available in response: {}", response);
        }
    }
}
