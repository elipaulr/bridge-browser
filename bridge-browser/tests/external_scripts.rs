use bridge_browser::load_with_scripts;
use bridge_networking::Network;
use std::{
    io::{Read, Write},
    net::TcpListener,
    thread,
};

fn serve(
    html: String,
    script: Option<(&'static str, &'static str)>,
) -> (String, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        for index in 0..if script.is_some() { 2 } else { 1 } {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = [0; 8192];
            assert!(stream.read(&mut buffer).unwrap() > 0);
            let (mime, body) = if index == 0 {
                ("text/html", html.as_str())
            } else {
                script.unwrap()
            };
            write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        }
    });
    (format!("http://{address}/"), server)
}

#[test]
fn external_inline_order_and_click_callback_are_integrated() {
    let html="<title>Before</title><button id='go'>Click</button><script>let count=1;</script><script src='/app.js'></script><script>count=count+2;document.title=String(count);</script>";
    let script="function next(){count=count+1;document.title='Clicks: '+count;}document.getElementById('go').addEventListener('click',next);count=count+3;";
    let (url, server) = serve(
        html.into(),
        Some(("text/javascript; charset=utf-8", script)),
    );
    let mut page = load_with_scripts(&Network::new().unwrap(), &url, true).unwrap();
    server.join().unwrap();
    assert!(page.warnings.is_empty(), "{:?}", page.warnings);
    assert_eq!(page.title, "6");
    assert!(page.click(page.document.elements("button")[0]));
    assert_eq!(page.title, "Clicks: 7");
}

#[test]
fn disabled_scripts_are_not_downloaded_or_executed() {
    let(url,server)=serve("<title>Off</title><script src='/must-not-fetch.js'></script><script>document.title='Bad';</script>".into(),None);
    let page = load_with_scripts(&Network::new().unwrap(), &url, false).unwrap();
    server.join().unwrap();
    assert_eq!(page.title, "Off");
}

#[test]
fn non_javascript_mime_is_rejected() {
    let (url, server) = serve(
        "<title>Off</title><script src='/bad.js'></script>".into(),
        Some(("text/html", "document.title='Bad';")),
    );
    let page = load_with_scripts(&Network::new().unwrap(), &url, true).unwrap();
    server.join().unwrap();
    assert_eq!(page.title, "Off");
    assert!(page.warnings.iter().any(|s| s.contains("MIME")));
}

#[test]
fn cross_origin_script_is_not_fetched() {
    let (url, server) = serve(
        "<title>Off</title><script src='http://127.0.0.1:1/must-not-fetch.js'></script>".into(),
        None,
    );
    let page = load_with_scripts(&Network::new().unwrap(), &url, true).unwrap();
    server.join().unwrap();
    assert_eq!(page.title, "Off");
    assert!(page.warnings.iter().any(|s| s.contains("Cross-origin")));
}
