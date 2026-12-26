use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct ParsedUrl {
    pub host: String,
    pub port: u16,
    pub path: String,
}

pub fn parse_http_url(url: &str) -> Result<ParsedUrl, String> {
    let rest = url
        .strip_prefix("http://")
        .ok_or_else(|| format!("only http:// URLs are supported by the local client: {}", url))?;
    let (authority, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    if authority.is_empty() {
        return Err(format!("missing host in URL: {}", url));
    }
    let (host, port) = if let Some(rest) = authority.strip_prefix('[') {
        let end = rest.find(']').ok_or_else(|| "invalid IPv6 URL".to_string())?;
        let host = &rest[..end];
        let tail = &rest[end + 1..];
        let port = if let Some(p) = tail.strip_prefix(':') {
            p.parse::<u16>().map_err(|_| "invalid port".to_string())?
        } else {
            80
        };
        (host.to_string(), port)
    } else if let Some((h, p)) = authority.rsplit_once(':') {
        (
            h.to_string(),
            p.parse::<u16>().map_err(|_| format!("invalid port in URL: {}", url))?,
        )
    } else {
        (authority.to_string(), 80)
    };
    if host.is_empty() {
        return Err(format!("missing host in URL: {}", url));
    }
    Ok(ParsedUrl {
        host,
        port,
        path: path.to_string(),
    })
}

#[derive(Clone, Debug)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl HttpResponse {
    pub fn header(&self, name: &str) -> Option<&str> {
        let needle = name.to_ascii_lowercase();
        self.headers
            .iter()
            .find(|(k, _)| *k == needle)
            .map(|(_, v)| v.as_str())
    }
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

enum Framing {
    ContentLength(u64),
    Chunked { remaining: usize, done: bool },
    Eof,
}

pub struct HttpStream {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    reader: BufReader<TcpStream>,
    framing: Framing,
}

impl HttpStream {
    pub fn header(&self, name: &str) -> Option<&str> {
        let needle = name.to_ascii_lowercase();
        self.headers
            .iter()
            .find(|(k, _)| *k == needle)
            .map(|(_, v)| v.as_str())
    }

    pub fn read_chunk(&mut self) -> io::Result<Option<Vec<u8>>> {
        match &mut self.framing {
            Framing::ContentLength(remaining) => {
                if *remaining == 0 {
                    return Ok(None);
                }
                let want = (*remaining).min(16 * 1024) as usize;
                let mut buf = vec![0u8; want];
                let n = self.reader.read(&mut buf)?;
                if n == 0 {
                    *remaining = 0;
                    return Ok(None);
                }
                buf.truncate(n);
                *remaining -= n as u64;
                Ok(Some(buf))
            }
            Framing::Chunked { remaining, done } => {
                if *done {
                    return Ok(None);
                }
                if *remaining == 0 {
                    let mut line = String::new();
                    self.reader.read_line(&mut line)?;
                    let line = line.trim();
                    let size_str = line.split(';').next().unwrap_or("").trim();
                    let size = usize::from_str_radix(size_str, 16).map_err(|_| {
                        io::Error::new(io::ErrorKind::InvalidData, format!("bad chunk size: {:?}", line))
                    })?;
                    if size == 0 {
                        // consume trailers
                        loop {
                            let mut t = String::new();
                            let n = self.reader.read_line(&mut t)?;
                            if n == 0 || t == "\r\n" || t == "\n" || t.trim().is_empty() {
                                break;
                            }
                        }
                        *done = true;
                        return Ok(None);
                    }
                    *remaining = size;
                }
                let want = (*remaining).min(16 * 1024);
                let mut buf = vec![0u8; want];
                self.reader.read_exact(&mut buf)?;
                *remaining -= want;
                if *remaining == 0 {
                    let mut crlf = [0u8; 2];
                    self.reader.read_exact(&mut crlf)?;
                }
                Ok(Some(buf))
            }
            Framing::Eof => {
                let mut buf = [0u8; 16 * 1024];
                let n = self.reader.read(&mut buf)?;
                if n == 0 {
                    Ok(None)
                } else {
                    Ok(Some(buf[..n].to_vec()))
                }
            }
        }
    }

    pub fn read_to_end(&mut self) -> io::Result<Vec<u8>> {
        let mut out = Vec::new();
        while let Some(chunk) = self.read_chunk()? {
            out.extend_from_slice(&chunk);
        }
        Ok(out)
    }
}

fn connect(url: &str, timeout: Duration) -> Result<(ParsedUrl, TcpStream), String> {
    let parsed = parse_http_url(url)?;
    let addr = format!("{}:{}", parsed.host, parsed.port);
    let stream = TcpStream::connect(&addr).map_err(|e| format!("connect {} failed: {}", addr, e))?;
    stream
        .set_read_timeout(Some(timeout))
        .map_err(|e| format!("set read timeout: {}", e))?;
    stream
        .set_write_timeout(Some(timeout))
        .map_err(|e| format!("set write timeout: {}", e))?;
    Ok((parsed, stream))
}

fn write_request(
    stream: &mut TcpStream,
    parsed: &ParsedUrl,
    method: &str,
    headers: &[(&str, &str)],
    body: Option<&[u8]>,
) -> Result<(), String> {
    let mut req = String::new();
    req.push_str(&format!("{} {} HTTP/1.1\r\n", method, parsed.path));
    if parsed.port == 80 {
        req.push_str(&format!("Host: {}\r\n", parsed.host));
    } else {
        req.push_str(&format!("Host: {}:{}\r\n", parsed.host, parsed.port));
    }
    let mut has_content_type = false;
    for (k, v) in headers {
        if k.eq_ignore_ascii_case("content-type") {
            has_content_type = true;
        }
        req.push_str(&format!("{}: {}\r\n", k, v));
    }
    if body.is_some() && !has_content_type {
        req.push_str("Content-Type: application/json\r\n");
    }
    if let Some(b) = body {
        req.push_str(&format!("Content-Length: {}\r\n", b.len()));
    }
    req.push_str("Connection: close\r\n\r\n");
    stream
        .write_all(req.as_bytes())
        .map_err(|e| format!("write request: {}", e))?;
    if let Some(b) = body {
        stream
            .write_all(b)
            .map_err(|e| format!("write request body: {}", e))?;
    }
    stream.flush().map_err(|e| format!("flush request: {}", e))
}

fn read_headers(reader: &mut BufReader<TcpStream>) -> Result<(u16, Vec<(String, String)>), String> {
    let mut status_line = String::new();
    let n = reader
        .read_line(&mut status_line)
        .map_err(|e| format!("read status line: {}", e))?;
    if n == 0 {
        return Err("empty response from server".to_string());
    }
    let mut parts = status_line.split_whitespace();
    let _http = parts.next();
    let status: u16 = parts
        .next()
        .ok_or_else(|| format!("bad status line: {}", status_line.trim()))?
        .parse()
        .map_err(|_| format!("bad status line: {}", status_line.trim()))?;

    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        let n = reader
            .read_line(&mut line)
            .map_err(|e| format!("read header: {}", e))?;
        if n == 0 {
            break;
        }
        let trim = line.trim_end_matches(['\r', '\n']);
        if trim.is_empty() {
            break;
        }
        if let Some((k, v)) = trim.split_once(':') {
            headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }
    Ok((status, headers))
}

fn header_value<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

fn framing_for(headers: &[(String, String)]) -> Result<Framing, String> {
    if let Some(te) = header_value(headers, "transfer-encoding") {
        if te.to_ascii_lowercase().contains("chunked") {
            return Ok(Framing::Chunked {
                remaining: 0,
                done: false,
            });
        }
    }
    if let Some(cl) = header_value(headers, "content-length") {
        let len: u64 = cl
            .trim()
            .parse()
            .map_err(|_| format!("bad content-length: {}", cl))?;
        return Ok(Framing::ContentLength(len));
    }
    Ok(Framing::Eof)
}

fn open_stream(
    method: &str,
    url: &str,
    headers: &[(&str, &str)],
    body: Option<&[u8]>,
    timeout: Duration,
) -> Result<HttpStream, String> {
    let (parsed, mut stream) = connect(url, timeout)?;
    write_request(&mut stream, &parsed, method, headers, body)?;
    let mut reader = BufReader::new(stream);
    let (status, resp_headers) = read_headers(&mut reader)?;
    let framing = framing_for(&resp_headers)?;
    Ok(HttpStream {
        status,
        headers: resp_headers,
        reader,
        framing,
    })
}

pub fn request_stream(
    method: &str,
    url: &str,
    headers: &[(&str, &str)],
    body: Option<&[u8]>,
    timeout: Duration,
) -> Result<HttpStream, String> {
    open_stream(method, url, headers, body, timeout)
}

pub fn request(
    method: &str,
    url: &str,
    headers: &[(&str, &str)],
    body: Option<&[u8]>,
    timeout: Duration,
) -> Result<HttpResponse, String> {
    let mut stream = open_stream(method, url, headers, body, timeout)?;
    let resp_body = stream
        .read_to_end()
        .map_err(|e| format!("read response body: {}", e))?;
    Ok(HttpResponse {
        status: stream.status,
        headers: stream.headers,
        body: resp_body,
    })
}

pub fn get(url: &str, timeout: Duration) -> Result<HttpResponse, String> {
    request("GET", url, &[], None, timeout)
}

pub fn post_json(url: &str, body: &str, timeout: Duration) -> Result<HttpResponse, String> {
    request(
        "POST",
        url,
        &[("Content-Type", "application/json"), ("Accept", "application/json")],
        Some(body.as_bytes()),
        timeout,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_urls() {
        let p = parse_http_url("http://127.0.0.1:8080/v1/chat/completions").unwrap();
        assert_eq!(p.host, "127.0.0.1");
        assert_eq!(p.port, 8080);
        assert_eq!(p.path, "/v1/chat/completions");
        let p = parse_http_url("http://localhost/health").unwrap();
        assert_eq!(p.port, 80);
        assert_eq!(p.path, "/health");
    }
}