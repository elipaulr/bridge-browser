use reqwest::{blocking::Client, redirect::Policy};
use std::{io::Read, time::Duration};
pub use url::Url;
pub const MAX_BODY: usize = 4 * 1024 * 1024;
#[derive(Debug)]
pub struct Response {
    pub url: Url,
    pub content_type: String,
    pub body: Vec<u8>,
}
#[derive(Clone)]
pub struct Network {
    client: Client,
}
pub fn validate(url: &Url) -> Result<(), String> {
    if !matches!(url.scheme(), "http" | "https") {
        return Err("Only HTTP and HTTPS URLs are supported".into());
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("Credentials in URLs are not allowed".into());
    }
    if url.host_str().is_none() {
        return Err("URL has no host".into());
    }
    Ok(())
}
pub fn resolve(base: &Url, reference: &str) -> Result<Url, String> {
    let url = base.join(reference).map_err(|e| e.to_string())?;
    validate(&url)?;
    Ok(url)
}
pub fn same_origin(a: &Url, b: &Url) -> bool {
    a.origin() == b.origin()
}
impl Network {
    pub fn new() -> Result<Self, String> {
        let client = Client::builder()
            .user_agent("Bridge/0.1 (independent experimental engine)")
            .timeout(Duration::from_secs(15))
            .connect_timeout(Duration::from_secs(5))
            .redirect(Policy::custom(|attempt| {
                if attempt.previous().len() >= 5 {
                    return attempt.error("Redirect limit exceeded");
                }
                if let Err(e) = validate(attempt.url()) {
                    return attempt.error(e);
                }
                if attempt
                    .previous()
                    .last()
                    .is_some_and(|u| u.scheme() == "https")
                    && attempt.url().scheme() == "http"
                {
                    return attempt.error("HTTPS downgrade blocked");
                }
                attempt.follow()
            }))
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self { client })
    }
    pub fn get(&self, url: &Url) -> Result<Response, String> {
        self.fetch(url, None)
    }
    pub fn resource(&self, url: &Url, document: &Url) -> Result<Response, String> {
        if !same_origin(url, document) {
            return Err("Cross-origin subresources are disabled in this prototype".into());
        }
        self.fetch(url, Some(document))
    }
    fn fetch(&self, url: &Url, origin: Option<&Url>) -> Result<Response, String> {
        validate(url)?;
        let client = if let Some(origin) = origin {
            let origin = origin.clone();
            Client::builder()
                .timeout(Duration::from_secs(10))
                .connect_timeout(Duration::from_secs(5))
                .user_agent("Bridge/0.1")
                .redirect(Policy::custom(move |attempt| {
                    if attempt.previous().len() >= 5 {
                        return attempt.error("Redirect limit exceeded");
                    }
                    if let Err(e) = validate(attempt.url()) {
                        return attempt.error(e);
                    }
                    if !same_origin(attempt.url(), &origin) {
                        return attempt.error("Cross-origin resource redirect blocked");
                    }
                    attempt.follow()
                }))
                .build()
                .map_err(|e| e.to_string())?
        } else {
            self.client.clone()
        };
        let response = client
            .get(url.clone())
            .send()
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?;
        if response
            .content_length()
            .is_some_and(|n| n > MAX_BODY as u64)
        {
            return Err("Response exceeds 4 MiB limit".into());
        }
        let final_url = response.url().clone();
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .into();
        let mut body = vec![];
        response
            .take(MAX_BODY as u64 + 1)
            .read_to_end(&mut body)
            .map_err(|e| e.to_string())?;
        if body.len() > MAX_BODY {
            return Err("Response exceeds 4 MiB limit".into());
        }
        Ok(Response {
            url: final_url,
            content_type,
            body,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };
    #[test]
    fn urls_and_origins() {
        let a = Url::parse("https://example.test/path").unwrap();
        assert_eq!(resolve(&a, "../next").unwrap().path(), "/next");
        assert!(resolve(&a, "javascript:alert(1)").is_err());
        assert!(validate(&Url::parse("https://user:pass@example.test").unwrap()).is_err());
        assert!(!same_origin(
            &a,
            &Url::parse("http://example.test").unwrap()
        ));
    }
    #[test]
    fn real_http_and_redirect() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            for n in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                let mut buf = [0; 4096];
                assert!(stream.read(&mut buf).unwrap() > 0);
                let reply = if n == 0 {
                    "HTTP/1.1 302 Found\r\nLocation: /final\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                } else {
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 12\r\nConnection: close\r\n\r\n<h1>ok</h1>!"
                };
                stream.write_all(reply.as_bytes()).unwrap();
            }
        });
        let r = Network::new()
            .unwrap()
            .get(&Url::parse(&format!("http://{addr}/start")).unwrap())
            .unwrap();
        assert_eq!(r.url.path(), "/final");
        assert_eq!(r.body, b"<h1>ok</h1>!");
        server.join().unwrap();
    }
    #[test]
    fn refuses_oversized_header() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut b = [0; 2048];
            assert!(s.read(&mut b).unwrap() > 0);
            s.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 99999999\r\nConnection: close\r\n\r\n",
            )
            .unwrap();
        });
        assert!(Network::new()
            .unwrap()
            .get(&Url::parse(&format!("http://{addr}")).unwrap())
            .unwrap_err()
            .contains("limit"));
        server.join().unwrap();
    }
}
