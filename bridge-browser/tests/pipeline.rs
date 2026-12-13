use bridge_browser::{load, Page, BOLD_FONT, FONT};
use bridge_css::Color;
use bridge_layout::Command;
use bridge_networking::{Network, Url};
use bridge_rendering::Painter;
use std::{
    io::{Read, Write},
    net::TcpListener,
    thread,
};

#[test]
fn http_page_styles_image_and_rendering() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        for _ in 0..3 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 8192];
            let n = stream.read(&mut request).unwrap();
            let request = String::from_utf8_lossy(&request[..n]);
            let (mime, body): (&str, Vec<u8>) = if request.starts_with("GET /style.css ") {
                ("text/css", b"p{color:red} h1{color:#007782}".to_vec())
            } else if request.starts_with("GET /art.png ") {
                (
                    "image/png",
                    include_bytes!("../assets/bridge-art.png").to_vec(),
                )
            } else {
                ("text/html",b"<title>Local integration</title><link rel='stylesheet' href='/style.css'><style>p{color:blue}</style><h1>Network to pixels</h1><p><a href='/next'>Continue</a></p><img src='/art.png' width='300'>".to_vec())
            };
            write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",body.len()).unwrap();
            stream.write_all(&body).unwrap();
        }
    });
    let page = load(&Network::new().unwrap(), &format!("http://{addr}/")).unwrap();
    server.join().unwrap();
    assert_eq!(page.title, "Local integration");
    assert_eq!(page.images.len(), 1);
    assert!(page.warnings.is_empty());
    assert_eq!(
        page.styles[page.document.elements("p")[0]].color,
        Color(0, 0, 255, 255)
    );
    let mut painter = Painter::new(FONT, BOLD_FONT).unwrap();
    let list = page.layout(640.0, &painter);
    let mut pixels = vec![0xffffff; 640 * 480];
    painter.paint(&list, &page.images, &mut pixels, (640, 480), 0.0, 0);
    assert!(pixels.iter().filter(|&&p| p != 0xffffff).count() > 20_000);
    assert!(list
        .commands
        .iter()
        .any(|c| matches!(c,Command::Text{href:Some(link),..} if link=="/next")));
}

#[test]
fn cross_origin_resource_redirect_is_blocked_before_fetch() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut b = [0; 4096];
        assert!(s.read(&mut b).unwrap() > 0);
        s.write_all(b"HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:1/forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
    });
    let base = Url::parse(&format!("http://{addr}/")).unwrap();
    assert!(Network::new().unwrap().resource(&base, &base).is_err());
    server.join().unwrap();
}

#[test]
fn malformed_inputs_remain_renderable() {
    let painter = Painter::new(FONT, BOLD_FONT).unwrap();
    for html in [
        "<p>A<p>B</wrong><img src=x>",
        "<div title='🌉'>Unicode &amp; entities",
        "<style>p{color:#fff</style><p>bad css",
        "<script>x < 3</script><h1>visible</h1>",
    ] {
        let page = Page::from_html("bridge:fixture", html);
        let list = page.layout(400.0, &painter);
        assert!(list.height.is_finite());
    }
}

#[test]
fn responsive_layout_reflows_and_pixels_are_deterministic() {
    let page = Page::welcome();
    let mut painter = Painter::new(FONT, BOLD_FONT).unwrap();
    assert!(page.layout(500.0, &painter).height > page.layout(1100.0, &painter).height);
    let list = page.layout(640.0, &painter);
    let mut a = vec![0xffffff; 640 * 480];
    let mut b = a.clone();
    painter.paint(&list, &page.images, &mut a, (640, 480), 0.0, 0);
    painter.paint(&list, &page.images, &mut b, (640, 480), 0.0, 0);
    assert_eq!(a, b);
}
