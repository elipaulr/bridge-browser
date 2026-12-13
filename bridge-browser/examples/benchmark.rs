use bridge_browser::{Page, BOLD_FONT, FONT, HOME_HTML};
use bridge_rendering::Painter;
use std::{hint::black_box, time::Instant};

fn sample(name: &str, iterations: usize, mut run: impl FnMut()) {
    let start = Instant::now();
    for _ in 0..iterations {
        run();
    }
    let elapsed = start.elapsed();
    println!(
        "{name}: iterations={iterations}, total_us={}, mean_us={:.2}",
        elapsed.as_micros(),
        elapsed.as_secs_f64() * 1e6 / iterations as f64
    );
}

fn main() {
    println!("Bridge 0.1 microbench; embedded welcome page; source_bytes={}; viewport=1100x850; warm glyph-cache paint; no peer comparison", HOME_HTML.len());
    sample("html_parse", 200, || {
        black_box(bridge_html::parse(black_box(HOME_HTML)));
    });
    let page = Page::welcome();
    sample("dom_text_content", 1000, || {
        black_box(page.document.text_content(0));
    });
    let css = page
        .document
        .elements("style")
        .iter()
        .map(|&id| page.document.text_content(id))
        .collect::<Vec<_>>()
        .join("\n");
    sample("css_parse", 500, || {
        black_box(bridge_css::parse(black_box(&css)));
    });
    sample("css_compute", 200, || {
        black_box(bridge_css::compute(&page.document, &page.rules));
    });
    let mut painter = Painter::new(FONT, BOLD_FONT).unwrap();
    sample("layout", 200, || {
        black_box(page.layout(1100.0, &painter));
    });
    let list = page.layout(1100.0, &painter);
    let mut pixels = vec![0xffffff; 1100 * 850];
    painter.paint(&list, &page.images, &mut pixels, (1100, 850), 0.0, 0);
    sample("paint", 100, || {
        pixels.fill(0xffffff);
        painter.paint(&list, &page.images, &mut pixels, (1100, 850), 0.0, 0);
        black_box(&pixels);
    });
}
