use bridge_browser::{Page, BOLD_FONT, FONT};
use bridge_rendering::Painter;

fn main() {
    let page = Page::javascript_demo();
    let list = page.layout(1100.0, &Painter::new(FONT, BOLD_FONT).unwrap());
    for node in page.document.elements("button") {
        let (rect, _) = list
            .hits
            .iter()
            .find(|(_, id)| *id == node)
            .expect("button box");
        println!(
            "{} {} {}",
            page.document.attr(node, "id").unwrap(),
            rect.x + rect.width / 2.0,
            rect.y + 106.0 + rect.height / 2.0
        );
    }
}
