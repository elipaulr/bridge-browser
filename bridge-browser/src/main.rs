#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
use bridge_browser::{
    load_with_scripts, normalize_address, History, Page, BOLD_FONT, FONT, JAVASCRIPT_DEMO,
    SECURITY, WELCOME,
};
use bridge_css::Color;
use bridge_layout::Rect;
use bridge_networking::{resolve, Network, Url};
use bridge_rendering::{save_png, Painter};
use minifb::{InputCallback, Key, KeyRepeat, MouseButton, MouseMode, Window, WindowOptions};
use std::{cell::RefCell, path::PathBuf, rc::Rc, sync::mpsc, time::Instant};

const TOP: usize = 106;
const FOOT: usize = 26;
struct Input(Rc<RefCell<Vec<char>>>);
impl InputCallback for Input {
    fn add_char(&mut self, c: u32) {
        if let Some(c) = char::from_u32(c) {
            if !c.is_control() {
                self.0.borrow_mut().push(c);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn chrome(
    p: &mut Painter,
    b: &mut [u32],
    w: usize,
    h: usize,
    address: &str,
    title: &str,
    status: &str,
    security_status: &str,
    editing: bool,
    back: bool,
    forward: bool,
) {
    let ink = Color(35, 52, 70, 255);
    let muted = Color(116, 137, 153, 255);
    let teal = Color(0, 111, 126, 255);
    Painter::fill(
        b,
        w,
        h,
        Rect {
            x: 0.0,
            y: 0.0,
            width: w as f32,
            height: TOP as f32,
        },
        Color(228, 237, 243, 255),
        0,
    );
    Painter::fill(
        b,
        w,
        h,
        Rect {
            x: 18.0,
            y: 12.0,
            width: 30.0,
            height: 27.0,
        },
        teal,
        0,
    );
    p.text(
        b,
        w,
        h,
        24.0,
        12.0,
        "B",
        22.0,
        true,
        Color(255, 255, 255, 255),
        0,
    );
    p.text(b, w, h, 58.0, 15.0, "BRIDGE", 14.0, true, ink, 0);
    Painter::fill(
        b,
        w,
        h,
        Rect {
            x: 166.0,
            y: 10.0,
            width: (w as f32 - 330.0).clamp(120.0, 300.0),
            height: 35.0,
        },
        Color(255, 255, 255, 255),
        0,
    );
    let title: String = bridge_browser::security::display_text(title)
        .chars()
        .take(27)
        .collect();
    p.text(b, w, h, 180.0, 19.0, &title, 12.0, false, ink, 0);
    if w > 680 {
        p.text(
            b,
            w,
            h,
            w as f32 - 172.0,
            20.0,
            "ENGINE PREVIEW 0.4",
            10.0,
            true,
            muted,
            0,
        );
    }
    for (x, label, enabled) in [
        (20.0, "‹", back),
        (58.0, "›", forward),
        (96.0, "↻", true),
        (134.0, "⌂", true),
    ] {
        p.text(
            b,
            w,
            h,
            x,
            56.0,
            label,
            25.0,
            false,
            if enabled { ink } else { muted },
            0,
        );
    }
    Painter::fill(
        b,
        w,
        h,
        Rect {
            x: 175.0,
            y: 54.0,
            width: (w as f32 - 195.0).max(1.0),
            height: 35.0,
        },
        Color(255, 255, 255, 255),
        0,
    );
    if editing {
        Painter::fill(
            b,
            w,
            h,
            Rect {
                x: 175.0,
                y: 88.0,
                width: (w as f32 - 195.0).max(1.0),
                height: 2.0,
            },
            teal,
            0,
        );
    }
    let count = ((w as f32 - 227.0) / 7.6).max(1.0) as usize;
    let shown: String = if editing {
        address
            .chars()
            .rev()
            .take(count)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect()
    } else {
        address.chars().take(count).collect()
    };
    p.text(b, w, h, 188.0, 64.0, &shown, 13.0, false, ink, 0);
    Painter::fill(
        b,
        w,
        h,
        Rect {
            x: 0.0,
            y: (h - FOOT) as f32,
            width: w as f32,
            height: FOOT as f32,
        },
        Color(239, 244, 247, 255),
        0,
    );
    let count = w.saturating_sub(30) / 6;
    let status: String =
        bridge_browser::security::display_text(&format!("{security_status} | {status}"))
            .chars()
            .take(count)
            .collect();
    p.text(
        b,
        w,
        h,
        14.0,
        (h - FOOT + 7) as f32,
        &status,
        10.0,
        false,
        muted,
        0,
    );
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help") {
        println!("Bridge 0.4 engine preview: [--url HTTP_URL] [--render HTML_FILE --output PNG] [--snapshot --output PNG] [--smoke --frames N --output PNG] [--enable-experimental-js (TRUSTED CONTENT ONLY; NOT SANDBOXED)]");
        return Ok(());
    }
    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let output = value("--output").map(PathBuf::from);
    let experimental_js = args.iter().any(|a| a == "--enable-experimental-js");
    let js_label = if experimental_js {
        "Experimental page scripts on"
    } else {
        "External page scripts off"
    };
    let mut painter = Painter::new(FONT, BOLD_FONT)?;
    let network = Network::new()?;
    let mut page = if let Some(path) = value("--render") {
        let html = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let mut p = Page::from_html("bridge:fixture", &html);
        p.images = Page::welcome().images;
        p
    } else if let Some(url) = value("--url") {
        load_with_scripts(&network, &normalize_address(&url)?, experimental_js)?
    } else {
        Page::welcome()
    };
    if experimental_js {
        page.run_experimental_scripts();
    }
    let headless = args.iter().any(|a| a == "--snapshot" || a == "--render")
        || (output.is_some() && !args.iter().any(|a| a == "--smoke"));
    if headless {
        let (w, h) = (1100, 850);
        let mut b = vec![0xffffff; w * h];
        let l = page.layout(w as f32, &painter);
        painter.paint(&l, &page.images, &mut b, (w, h - FOOT), 0.0, TOP);
        chrome(
            &mut painter,
            &mut b,
            w,
            h,
            &page.url,
            &page.title,
            &format!("Independent engine | {js_label} | NOT SANDBOXED — trusted content only"),
            &page.security_status(experimental_js),
            false,
            false,
            false,
        );
        if let Some(path) = output {
            save_png(&path, &b, w, h)?;
        } else {
            return Err("Headless rendering requires --output PNG".into());
        }
        println!("Rendered {} nodes, {} display commands, {} images; document height {:.0}px; {} resource warnings",page.document.nodes.len(),l.commands.len(),page.images.len(),l.height,page.warnings.len());
        return Ok(());
    }
    let mut window = Window::new(
        "Bridge Browser — independent engine preview",
        1100,
        850,
        WindowOptions {
            resize: true,
            ..WindowOptions::default()
        },
    )
    .map_err(|e| e.to_string())?;
    window.set_target_fps(30);
    let input = Rc::new(RefCell::new(vec![]));
    window.set_input_callback(Box::new(Input(input.clone())));
    let (requests, receiver) = mpsc::sync_channel::<String>(1);
    let (results, completed) = mpsc::channel();
    std::thread::spawn(move || {
        while let Ok(address) = receiver.recv() {
            let result = load_with_scripts(&network, &address, experimental_js);
            if results.send((address, result)).is_err() {
                break;
            }
        }
    });
    let mut address = page.url.clone();
    let mut history = History::default();
    history.visit(address.clone());
    let mut editing = false;
    let mut select_all = false;
    let mut scroll = 0.0;
    let mut last_mouse = false;
    let mut busy = false;
    let mut status = format!("Engine preview · {js_label} · Not sandboxed · Ctrl+L to navigate");
    let mut size = (0, 0);
    let mut buffer = vec![];
    let mut list = page.layout(1100.0, &painter);
    let frames = value("--frames")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(12);
    let smoke = args.iter().any(|a| a == "--smoke");
    let mut frame = 0;
    let mut commit_history = true;
    let start = Instant::now();
    while window.is_open() {
        let (w, h) = window.get_size();
        if w < 240 || h < TOP + FOOT + 20 {
            window.update();
            continue;
        }
        if size != (w, h) {
            size = (w, h);
            buffer.resize(w * h, 0xffffff);
            list = page.layout(w as f32, &painter);
        }
        if let Ok((requested, result)) = completed.try_recv() {
            busy = false;
            page = match result {
                Ok(p) => p,
                Err(e) => Page::error(&requested, &e),
            };
            address = page.url.clone();
            if commit_history {
                history.visit(address.clone());
            }
            list = page.layout(w as f32, &painter);
            scroll = 0.0;
            status = format!(
                "{} · {} nodes · {} paint commands · {} warnings · {js_label} · Not sandboxed",
                page.title,
                page.document.nodes.len(),
                list.commands.len(),
                page.warnings.len()
            );
            window.set_title(&format!(
                "{} — Bridge",
                bridge_browser::security::display_text(&page.title)
            ));
        }
        let ctrl = window.is_key_down(Key::LeftCtrl) || window.is_key_down(Key::RightCtrl);
        if ctrl && window.is_key_pressed(Key::L, KeyRepeat::No) {
            editing = true;
            select_all = true;
        }
        if window.is_key_pressed(Key::Escape, KeyRepeat::No) {
            editing = false;
            address = page.url.clone();
        }
        let mut target = None;
        if window.is_key_pressed(Key::F5, KeyRepeat::No) && !busy {
            target = Some(page.url.clone());
            commit_history = false;
        }
        let chars = std::mem::take(&mut *input.borrow_mut());
        if editing && !ctrl {
            if !chars.is_empty() && select_all {
                address.clear();
                select_all = false;
            }
            for ch in chars {
                if address.len() < 4096 {
                    address.push(ch);
                }
            }
            if window.is_key_pressed(Key::Backspace, KeyRepeat::Yes) {
                if select_all {
                    address.clear();
                    select_all = false;
                } else {
                    address.pop();
                }
            }
            if window.is_key_pressed(Key::Enter, KeyRepeat::No) && !busy {
                match normalize_address(&address) {
                    Ok(url) => {
                        target = Some(url);
                        commit_history = true;
                        editing = false;
                    }
                    Err(e) => status = e,
                }
            }
        }
        if let Some((_, dy)) = window.get_scroll_wheel() {
            scroll =
                (scroll - dy * 42.0).clamp(0.0, (list.height - (h - TOP - FOOT) as f32).max(0.0));
        }
        if !editing {
            let step = (h - TOP - FOOT) as f32 * 0.85;
            if window.is_key_pressed(Key::PageDown, KeyRepeat::Yes) {
                scroll = (scroll + step).min((list.height - (h - TOP - FOOT) as f32).max(0.0));
            }
            if window.is_key_pressed(Key::PageUp, KeyRepeat::Yes) {
                scroll = (scroll - step).max(0.0);
            }
        }
        let mouse = window.get_mouse_down(MouseButton::Left);
        if let Some((x, y)) = window.get_mouse_pos(MouseMode::Discard) {
            if y >= TOP as f32 && y < (h - FOOT) as f32 {
                if mouse && !last_mouse && !busy {
                    if let Some(node) = list.node_at(x, y - TOP as f32 + scroll) {
                        if page.click(node) {
                            list = page.layout(w as f32, &painter);
                            window.set_title(&format!(
                                "{} — Bridge",
                                bridge_browser::security::display_text(&page.title)
                            ));
                            status = format!(
                                "{} · {} script/resource warnings · NOT SANDBOXED",
                                page.title,
                                page.warnings.len()
                            );
                        }
                    }
                }
                if let Some(link) = list.link_at(x, y - TOP as f32 + scroll) {
                    if !busy {
                        status = format!("Link: {link}");
                    }
                    if mouse && !last_mouse && !busy {
                        if link == WELCOME || link == JAVASCRIPT_DEMO || link == SECURITY {
                            target = Some(link.into());
                            commit_history = true;
                        } else if link.starts_with('#') {
                            status = "Fragment navigation is not yet implemented".into();
                        } else if let Ok(base) = Url::parse(&page.url) {
                            match resolve(&base, link) {
                                Ok(url) => {
                                    target = Some(url.into());
                                    commit_history = true;
                                }
                                Err(e) => status = e,
                            }
                        } else {
                            status = "This built-in page has no HTTP base URL".into();
                        }
                    }
                }
            }
            if mouse && !last_mouse {
                if (54.0..91.0).contains(&y) && x >= 175.0 {
                    editing = true;
                    select_all = true;
                } else if (50.0..94.0).contains(&y) && !busy {
                    editing = false;
                    if x < 50.0 {
                        target = history.back();
                        commit_history = false;
                    } else if x < 88.0 {
                        target = history.forward();
                        commit_history = false;
                    } else if x < 126.0 {
                        target = Some(page.url.clone());
                        commit_history = false;
                    } else if x < 166.0 {
                        target = Some(WELCOME.into());
                        commit_history = true;
                    }
                } else if y >= TOP as f32 {
                    editing = false;
                }
            }
        }
        last_mouse = mouse;
        if let Some(url) = target {
            if !busy {
                match requests.try_send(url.clone()) {
                    Ok(()) => {
                        busy = true;
                        address = url;
                        status = "Loading document and same-origin resources…".into();
                    }
                    Err(_) => status = "Navigation queue is busy".into(),
                }
            }
        }
        buffer.fill(0xffffff);
        painter.paint(&list, &page.images, &mut buffer, (w, h - FOOT), scroll, TOP);
        chrome(
            &mut painter,
            &mut buffer,
            w,
            h,
            &address,
            &page.title,
            &status,
            &page.security_status(experimental_js),
            editing,
            history.can_back(),
            history.can_forward(),
        );
        window
            .update_with_buffer(&buffer, w, h)
            .map_err(|e| e.to_string())?;
        frame += 1;
        if smoke && frame >= frames {
            if let Some(path) = &output {
                save_png(path, &buffer, w, h)?;
            }
            println!(
                "Native window smoke passed: {frame} frames in {:.2}s",
                start.elapsed().as_secs_f32()
            );
            break;
        }
    }
    Ok(())
}
fn main() {
    if let Err(error) = run() {
        eprintln!("Bridge: {error}");
        std::process::exit(1);
    }
}
