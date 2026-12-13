use bridge_browser::{load_with_scripts, normalize_address, Page, SECURITY};
use bridge_networking::{Network, Url};
use std::{
    io::{Read, Write},
    net::TcpListener,
    thread,
    time::{Duration, Instant},
};

fn serve(
    headers: &str,
    html: &str,
    resource: Option<(&str, &str)>,
) -> (String, thread::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    listener.set_nonblocking(true).unwrap();
    let headers = headers.to_owned();
    let html = html.to_owned();
    let resource = resource.map(|(headers, body)| (headers.to_owned(), body.to_owned()));
    let server = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut paths = vec![];
        while Instant::now() < deadline {
            let (mut stream, _) = match listener.accept() {
                Ok(connection) => connection,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                    continue;
                }
                Err(e) => panic!("{e}"),
            };
            stream
                .set_read_timeout(Some(Duration::from_secs(1)))
                .unwrap();
            let mut buffer = [0; 8192];
            let n = stream.read(&mut buffer).unwrap();
            let request = String::from_utf8_lossy(&buffer[..n]);
            paths.push(request.split_whitespace().nth(1).unwrap().to_owned());
            let (headers, body) = if paths.len() == 1 {
                (&headers, &html)
            } else {
                let (headers, body) = resource.as_ref().expect("unexpected resource fetch");
                (headers, body)
            };
            write!(stream, "HTTP/1.1 200 OK\r\n{headers}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
            if resource.is_some() && paths.len() == 2 {
                break;
            }
        }
        paths
    });
    (format!("http://{address}/"), server)
}

#[test]
fn built_in_security_is_offline_and_in_welcome() {
    let page = load_with_scripts(&Network::new().unwrap(), SECURITY, false).unwrap();
    assert_eq!(normalize_address(SECURITY).unwrap(), SECURITY);
    assert!(page.images.is_empty());
    assert!(page.document.elements("script").is_empty());
    assert!(page
        .security_status(false)
        .starts_with("NOT SANDBOXED | BUILT-IN PAGE"));
    let welcome = Page::welcome();
    assert!(welcome
        .document
        .elements("a")
        .iter()
        .any(|&id| welcome.document.attr(id, "href") == Some(SECURITY)));
}

#[test]
fn failed_https_is_never_labeled_verified() {
    let page = Page::error("https://example.test/", "certificate failed");
    let status = page.security_status(false);
    assert!(status.contains("NAVIGATION FAILED"));
    assert!(!status.contains("HTTPS transport"));
}

#[test]
fn unencrypted_transport_is_explicit_and_title_cannot_change_status() {
    let page = Page::from_html(
        "http://example.test/",
        "<title>VERIFIED SAFE SANDBOX</title>",
    );
    assert!(page.security_status(false).contains("HTTP: UNENCRYPTED"));
    assert!(page.security_status(false).starts_with("NOT SANDBOXED"));
    assert!(!page.security_status(false).contains("VERIFIED SAFE"));
}

#[test]
fn document_mime_prefix_trick_is_rejected() {
    let (url, server) = serve(
        "Content-Type: text/html-malicious",
        "<title>Bad</title>",
        None,
    );
    let error = load_with_scripts(&Network::new().unwrap(), &url, false)
        .err()
        .unwrap();
    assert!(error.contains("Unsupported document type"));
    assert_eq!(server.join().unwrap(), vec!["/"]);
}

#[test]
fn missing_document_mime_is_rejected() {
    let (url, server) = serve("X-Test: no-mime", "<title>Bad</title>", None);
    assert!(load_with_scripts(&Network::new().unwrap(), &url, false).is_err());
    assert_eq!(server.join().unwrap(), vec!["/"]);
}

#[test]
fn case_insensitive_document_mime_is_accepted() {
    let (url, server) = serve(
        "Content-Type: TEXT/HTML; charset=UTF-8",
        "<title>Accepted</title>",
        None,
    );
    let page = load_with_scripts(&Network::new().unwrap(), &url, false).unwrap();
    assert_eq!(page.title, "Accepted");
    server.join().unwrap();
}

#[test]
fn plain_text_markup_is_inert_even_with_scripts_enabled() {
    let (url, server) = serve(
        "Content-Type: text/plain",
        "<script>document.title='Bad';</script>",
        None,
    );
    let page = load_with_scripts(&Network::new().unwrap(), &url, true).unwrap();
    assert!(page.document.elements("script").is_empty());
    assert!(page.document.text_content(0).contains("<script>"));
    server.join().unwrap();
}

#[test]
fn enforcing_csp_blocks_external_inline_and_click_scripts() {
    let html = "<title>Before</title><button onclick=\"document.title='Bad'\">Click</button><script src='/blocked.js'></script><script>document.title='Bad';</script>";
    let (url, server) = serve(
        "Content-Type: text/html\r\nContent-Security-Policy: script-src 'self' 'unsafe-inline'",
        html,
        None,
    );
    let mut page = load_with_scripts(&Network::new().unwrap(), &url, true).unwrap();
    assert_eq!(page.title, "Before");
    assert!(!page.click(page.document.elements("button")[0]));
    page.run_experimental_scripts();
    assert_eq!(page.title, "Before");
    assert!(page.security_status(true).contains("CSP guard"));
    assert_eq!(server.join().unwrap(), vec!["/"]);
}

#[test]
fn meta_csp_blocks_scripts_regardless_of_position() {
    let html = "<title>Before</title><script src='/blocked.js'></script><script>document.title='Bad';</script><meta http-equiv='Content-Security-Policy' content=\"default-src 'self'\">";
    let (url, server) = serve("Content-Type: text/html", html, None);
    let page = load_with_scripts(&Network::new().unwrap(), &url, true).unwrap();
    assert_eq!(page.title, "Before");
    assert!(page.warnings.iter().any(|w| w.contains("CSP guard")));
    assert_eq!(server.join().unwrap(), vec!["/"]);
}

#[test]
fn report_only_csp_does_not_enable_or_block_scripts() {
    let (url, server) = serve(
        "Content-Type: text/html\r\nContent-Security-Policy-Report-Only: script-src 'none'",
        "<title>Before</title><script>document.title='Enabled';</script>",
        None,
    );
    let page = load_with_scripts(&Network::new().unwrap(), &url, true).unwrap();
    assert_eq!(page.title, "Enabled");
    assert!(!page.security_status(true).contains("CSP guard"));
    server.join().unwrap();
}

#[test]
fn stylesheet_mime_is_checked_before_css_parsing() {
    let (url, server) = serve(
        "Content-Type: text/html",
        "<link rel='stylesheet' href='/bad.css'><p>Plain</p>",
        Some(("Content-Type: text/html", "p {color:red}")),
    );
    let page = load_with_scripts(&Network::new().unwrap(), &url, false).unwrap();
    assert!(page.rules.is_empty());
    assert!(page.warnings.iter().any(|w| w.contains("Stylesheet MIME")));
    assert_eq!(server.join().unwrap(), vec!["/", "/bad.css"]);
}

#[test]
fn image_mime_is_checked_before_decoding() {
    let (url, server) = serve(
        "Content-Type: text/html",
        "<img src='/bad.png'>",
        Some(("Content-Type: text/html", "not image data")),
    );
    let page = load_with_scripts(&Network::new().unwrap(), &url, false).unwrap();
    assert!(page.images.is_empty());
    assert!(page.warnings.iter().any(|w| w.contains("Image MIME")));
    assert_eq!(server.join().unwrap(), vec!["/", "/bad.png"]);
}

#[test]
fn resource_limit_rejects_advertised_body_before_consuming_it() {
    let (url, server) = serve("Content-Type: text/css", "p { color: red }", None);
    let url = Url::parse(&url).unwrap();
    let error = Network::new()
        .unwrap()
        .resource_limited(&url, &url, 4)
        .unwrap_err();
    assert!(error.contains("4-byte limit"));
    server.join().unwrap();
}
