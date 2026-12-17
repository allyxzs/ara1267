use std::io::{Read, Write};
use std::net::TcpListener;
use crate::nucleo::{analyze, demo_json, summary_json};
use crate::json::parse_teams;

pub const PORTA: u16 = 12670;
pub const PAGINA: &str = include_str!("pagina.html");

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 1267 on http://127.0.0.1:{}", PORTA);
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        // Read until headers + Content-Length body are complete (body may
        // arrive in a later packet than the headers).
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            match stream.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(k) => raw.extend_from_slice(&buf[..k]),
            }
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse::<usize>().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let mut parts = req.split_whitespace();
        let method = parts.next().unwrap_or("");
        let path = parts.next().unwrap_or("/");
        match (method, path) {
            ("GET", "/") => respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGINA),
            ("GET", "/api/health") => respond(&mut stream, "200 OK", "application/json",
                &format!("{{\"ok\":true,\"agente\":\"ara1267\",\"porta\":{}}}", PORTA)),
            ("GET", "/api/demo") => respond(&mut stream, "200 OK", "application/json", &demo_json()),
            ("POST", "/api/painel") => {
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
                match parse_teams(body).and_then(|t| analyze(&t)) {
                    Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                    Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                        &format!("{{\"error\":\"{}\"}}", crate::json::escape(&e))),
                }
            }
            _ => respond(&mut stream, "404 Not Found", "text/plain", "not found"),
        }
    }
    Ok(())
}
