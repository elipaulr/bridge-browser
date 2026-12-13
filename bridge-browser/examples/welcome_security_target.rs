use bridge_browser::{Page, BOLD_FONT, FONT, SECURITY};
use bridge_layout::Command;
use bridge_rendering::Painter;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let width: f32 = args[0].parse().unwrap();
    let height: f32 = args[1].parse().unwrap();
    let list = Page::welcome().layout(width, &Painter::new(FONT, BOLD_FONT).unwrap());
    let scroll = (list.height - (height - 106.0 - 26.0)).max(0.0);
    for command in &list.commands {
        if let Command::Text {
            rect,
            href: Some(href),
            ..
        } = command
        {
            if href == SECURITY {
                println!(
                    "{} {}",
                    rect.x + rect.width / 2.0,
                    rect.y + rect.height / 2.0 + 106.0 - scroll
                );
                return;
            }
        }
    }
    panic!("welcome security link missing");
}
