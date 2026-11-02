use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::thread;

/// Serve the files under `root` over HTTP, one thread per connection.
/// Only returns if the listener stops accepting connections.
pub fn serve(listener: TcpListener, root: PathBuf) {
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let root = root.clone();
                thread::spawn(move || {
                    if let Err(e) = handle(&stream, &root) {
                        eprintln!("Warning: serve error: {e}");
                    }
                });
            }
            Err(e) => eprintln!("Warning: serve error: {e}"),
        }
    }
}

fn handle(stream: &TcpStream, root: &Path) -> io::Result<()> {
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    // Drain the headers, closing a socket with unread data resets the connection
    let mut line = String::new();
    while reader.read_line(&mut line)? > 2 {
        line.clear();
    }

    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("");
    let with_body = method != "HEAD";
    if method != "GET" && method != "HEAD" {
        return respond(stream, "405 Method Not Allowed", "", b"Method not allowed", true);
    }

    let url_path = target.split(['?', '#']).next().unwrap_or("");
    let Some(relative) = decode_path(url_path) else {
        return respond(stream, "400 Bad Request", "", b"Bad request", with_body);
    };

    let mut path = root.join(relative);
    if path.is_dir() {
        // Articles link to their files relatively, so directories need a trailing slash
        if !url_path.ends_with('/') {
            let location = format!("Location: {url_path}/\r\n");
            return respond(stream, "301 Moved Permanently", &location, b"", with_body);
        }
        path.push("index.html");
    }

    match fs::read(&path) {
        Ok(body) => {
            let content_type = format!("Content-Type: {}\r\n", content_type(&path));
            respond(stream, "200 OK", &content_type, &body, with_body)
        }
        Err(_) => respond(stream, "404 Not Found", "", b"Not found", with_body),
    }
}

fn respond(
    mut stream: &TcpStream,
    status: &str,
    headers: &str,
    body: &[u8],
    with_body: bool,
) -> io::Result<()> {
    // no-cache so the browser picks up rebuilds made in watch mode
    write!(
        stream,
        "HTTP/1.1 {status}\r\n{headers}Content-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    if with_body {
        stream.write_all(body)?;
    }
    Ok(())
}

/// Percent-decode a URL path into a path relative to the served directory.
/// Returns None for malformed paths and any attempt to leave the served directory.
fn decode_path(url_path: &str) -> Option<PathBuf> {
    let bytes = url_path.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            decoded.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            decoded.push(bytes[i]);
            i += 1;
        }
    }
    let decoded = String::from_utf8(decoded).ok()?;

    let mut path = PathBuf::new();
    for component in Path::new(&decoded).components() {
        match component {
            Component::RootDir | Component::CurDir => {}
            Component::Normal(part) => path.push(part),
            Component::ParentDir | Component::Prefix(_) => return None,
        }
    }
    Some(path)
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("json") => "application/json",
        Some("txt") => "text/plain; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("ico") => "image/x-icon",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_path_maps_urls_to_relative_paths() {
        assert_eq!(decode_path("/"), Some(PathBuf::new()));
        assert_eq!(decode_path("/css/style.css"), Some(PathBuf::from("css/style.css")));
        assert_eq!(decode_path("/my%20post/"), Some(PathBuf::from("my post")));
    }

    #[test]
    fn decode_path_rejects_traversal_and_bad_encoding() {
        assert_eq!(decode_path("/../etc/passwd"), None);
        assert_eq!(decode_path("/a/%2e%2e/%2e%2e/etc/passwd"), None);
        assert_eq!(decode_path("/bad%zz"), None);
        assert_eq!(decode_path("/truncated%2"), None);
    }
}
