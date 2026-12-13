use bridge_networking::{Network, Response, Url, MAX_BODY};

pub const MAX_PAGE_BYTES: usize = 12 * 1024 * 1024;
pub const MAX_DECODED_IMAGES: usize = 64 * 1024 * 1024;
pub const MAX_STYLESHEET_BYTES: usize = 256 * 1024;

pub fn mime(content_type: &str) -> String {
    content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase()
}

pub fn display_text(text: &str) -> String {
    text.chars()
        .filter(|c| {
            !c.is_control()
                && !matches!(c,
        '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
        .take(2048)
        .collect()
}

pub struct ResourceBudget {
    remaining: usize,
    decoded_remaining: usize,
}
impl ResourceBudget {
    pub fn new(document_bytes: usize) -> Self {
        Self {
            remaining: MAX_PAGE_BYTES.saturating_sub(document_bytes),
            decoded_remaining: MAX_DECODED_IMAGES,
        }
    }
    pub fn fetch(
        &mut self,
        network: &Network,
        url: &Url,
        document: &Url,
        limit: usize,
    ) -> Result<Response, String> {
        let limit = limit.min(MAX_BODY).min(self.remaining);
        let result = network.resource_limited(url, document, limit);
        match &result {
            Ok(response) => self.remaining = self.remaining.saturating_sub(response.body.len()),
            Err(_) => self.remaining = self.remaining.saturating_sub(limit),
        }
        result
    }
    pub fn retain_image(&mut self, bytes: usize) -> Result<(), String> {
        if bytes > self.decoded_remaining {
            return Err("Decoded-image storage budget exhausted".into());
        }
        self.decoded_remaining -= bytes;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mime_is_exact_and_case_insensitive() {
        assert_eq!(mime(" Text/HTML ; charset=UTF-8"), "text/html");
        assert_ne!(mime("text/html-malicious"), "text/html");
    }
    #[test]
    fn chrome_text_removes_controls_and_direction_overrides() {
        assert_eq!(
            display_text("Title\n\u{202e}exe\u{2066}text\u{200f}"),
            "Titleexetext"
        );
        assert_eq!(display_text(&"a".repeat(4096)).len(), 2048);
    }
    #[test]
    fn decoded_images_have_cumulative_limit() {
        let mut budget = ResourceBudget::new(0);
        assert!(budget.retain_image(MAX_DECODED_IMAGES).is_ok());
        assert!(budget.retain_image(1).is_err());
    }
    #[test]
    fn exhausted_budget_does_not_connect() {
        let mut budget = ResourceBudget::new(MAX_PAGE_BYTES);
        let url = Url::parse("http://127.0.0.1:1/").unwrap();
        assert!(budget
            .fetch(&Network::new().unwrap(), &url, &url, MAX_BODY)
            .unwrap_err()
            .contains("budget"));
    }
    #[test]
    fn transfer_budget_accumulates_and_failed_fetch_reserves_quota() {
        use std::{
            io::{Read, Write},
            net::TcpListener,
            thread,
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = Url::parse(&format!("http://{}/", listener.local_addr().unwrap())).unwrap();
        let server = thread::spawn(move || {
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                let mut request = [0; 4096];
                assert!(stream.read(&mut request).unwrap() > 0);
                stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/css\r\nContent-Length: 4\r\nConnection: close\r\n\r\nbody").unwrap();
            }
        });
        let mut budget = ResourceBudget {
            remaining: 6,
            decoded_remaining: 0,
        };
        let network = Network::new().unwrap();
        assert_eq!(budget.fetch(&network, &url, &url, 4).unwrap().body, b"body");
        assert_eq!(budget.remaining, 2);
        assert!(budget
            .fetch(&network, &url, &url, 4)
            .unwrap_err()
            .contains("2-byte limit"));
        assert_eq!(budget.remaining, 0);
        assert!(budget
            .fetch(&network, &url, &url, 4)
            .unwrap_err()
            .contains("budget"));
        server.join().unwrap();
    }
}
