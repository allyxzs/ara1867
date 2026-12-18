use ara1867::{analyze, chart_svg, dataset_owned, demo_json, json_number, json_string, parse_items, report_json};
use std::io::{Read, Write};
use std::net::TcpListener;
mod web;
fn serve() {
    let listener = TcpListener::bind("127.0.0.1:18670").expect("bind 127.0.0.1:18670");
    println!("ARA 1867 Aviation Basics Notebook at http://127.0.0.1:18670");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 16384];
            let got = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..got]).to_string();
            let mut parts = req.split_whitespace();
            let method = parts.next().unwrap_or(""); let path = parts.next().unwrap_or("/");
            let (ctype, body) = match (method, path) {
                ("GET", "/") => ("text/html; charset=utf-8", web::PAGE.to_string()),
                ("GET", "/api/health") => ("application/json",
                    "{\"ok\":true,\"agente\":\"ara1867\",\"porta\":18670}".to_string()),
                ("GET", "/api/demo") => ("application/json", demo_json()),
                ("POST", "/api/estimate") | ("POST", "/api/explore") => {
                    let thr = json_number(&req, "threshold").unwrap_or(0.0);
                    let kind = json_string(&req, "kind").unwrap_or_else(|| "all".into());
                    ("application/json", report_json(&analyze(&dataset_owned(), thr, &kind)))
                }
                _ => ("text/plain", "not found".to_string()),
            };
            let status = if body == "not found" { "404 Not Found" } else { "200 OK" };
            let resp = format!("HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                status, ctype, body.len(), body);
            let _ = s.write_all(resp.as_bytes());
        }
    }
}
fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new(); let mut skip = false;
    for x in raw { if skip { skip = false; continue; } if x == "--lang" { skip = true; continue; } args.push(x); }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1867 1.0.0"),
        "demo" => println!("{}", demo_json()),
        "estimate" | "explore" => {
            let Some(path) = args.get(1) else {
                eprintln!("usage: ara1867 estimate exemplo/dados.json"); std::process::exit(2);
            };
            let src = std::fs::read_to_string(path).expect("read example file");
            let items = parse_items(&src);
            let items = if items.is_empty() { dataset_owned() } else { items };
            let thr = json_number(&src, "threshold").unwrap_or(0.0);
            let kind = json_string(&src, "kind").unwrap_or_else(|| "all".into());
            println!("{}", report_json(&analyze(&items, thr, &kind)));
        }
        "grafico" => {
            if let Some(path) = args.get(1) { std::fs::write(path, chart_svg()).expect("write chart"); }
            else { print!("{}", chart_svg()); }
        }
        "serve" => serve(),
        _ => { eprintln!("commands: demo | estimate <file> | grafico [path] | serve | --version"); std::process::exit(2); }
    }
}
