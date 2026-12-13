use bridge_css::{Color, Style};
use bridge_dom::{Document, NodeId, NodeKind};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
impl Rect {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }
}
#[derive(Clone, Debug)]
pub enum Command {
    Fill {
        rect: Rect,
        color: Color,
    },
    Text {
        rect: Rect,
        text: String,
        size: f32,
        bold: bool,
        color: Color,
        href: Option<String>,
    },
    Image {
        rect: Rect,
        src: String,
        alt: String,
        href: Option<String>,
    },
}
pub trait TextMeasure {
    fn width(&self, text: &str, size: f32, bold: bool) -> f32;
}
#[derive(Clone, Debug, Default)]
pub struct DisplayList {
    pub commands: Vec<Command>,
    pub height: f32,
    pub hits: Vec<(Rect, NodeId)>,
}
impl DisplayList {
    pub fn node_at(&self, x: f32, y: f32) -> Option<NodeId> {
        self.hits
            .iter()
            .rev()
            .find(|(r, _)| r.contains(x, y))
            .map(|(_, id)| *id)
    }
    pub fn link_at(&self, x: f32, y: f32) -> Option<&str> {
        self.commands.iter().rev().find_map(|c| match c {
            Command::Text { rect, href, .. } | Command::Image { rect, href, .. }
                if rect.contains(x, y) =>
            {
                href.as_deref()
            }
            _ => None,
        })
    }
}
struct Cursor {
    left: f32,
    right: f32,
    x: f32,
    y: f32,
    line: f32,
}
impl Cursor {
    fn newline(&mut self) {
        self.y += self.line;
        self.x = self.left;
        self.line = 0.0;
    }
    fn flush(&mut self) {
        if self.line > 0.0 {
            self.newline();
        }
    }
}
struct Builder<'a, M> {
    doc: &'a Document,
    styles: &'a [Style],
    measure: &'a M,
    images: &'a HashMap<String, (u32, u32)>,
    commands: Vec<Command>,
    hits: Vec<(Rect, NodeId)>,
}
impl<M: TextMeasure> Builder<'_, M> {
    fn node(&mut self, id: NodeId, c: &mut Cursor, href: Option<&str>, depth: usize) {
        if depth > 256 || self.styles[id].display == "none" {
            return;
        }
        let s = self.styles[id].clone();
        let tag = self.doc.tag(id).unwrap_or("");
        let href = if tag == "a" {
            self.doc.attr(id, "href").or(href)
        } else {
            href
        };
        if let NodeKind::Text(text) = &self.doc.nodes[id].kind {
            for word in text.split_whitespace() {
                let width = self.measure.width(word, s.font_size, s.bold);
                let space = self.measure.width(" ", s.font_size, s.bold);
                if c.x + width > c.right && c.x > c.left {
                    c.newline();
                }
                let rect = Rect {
                    x: c.x,
                    y: c.y,
                    width,
                    height: s.font_size * s.line_height,
                };
                self.hits.push((rect, id));
                self.commands.push(Command::Text {
                    rect,
                    text: word.into(),
                    size: s.font_size,
                    bold: s.bold,
                    color: s.color,
                    href: href.map(str::to_owned),
                });
                c.x += width + space;
                c.line = c.line.max(rect.height);
            }
            return;
        }
        if tag == "br" {
            c.line = c.line.max(s.font_size * s.line_height);
            c.newline();
            return;
        }
        if tag == "img" {
            let src = self.doc.attr(id, "src").unwrap_or("");
            let (iw, ih) = self.images.get(src).copied().unwrap_or((180, 100));
            let dimension = |name| {
                self.doc
                    .attr(id, name)
                    .and_then(|v| v.parse::<f32>().ok())
                    .filter(|v| v.is_finite() && *v > 0.0)
                    .map(|v| v.min(4096.0))
            };
            let requested_width = s.width.or_else(|| dimension("width"));
            let requested_height = s.height.or_else(|| dimension("height"));
            let mut width = requested_width.unwrap_or_else(|| {
                requested_height
                    .map(|h| h * iw as f32 / ih.max(1) as f32)
                    .unwrap_or(iw as f32)
            });
            let mut height = requested_height.unwrap_or(width * ih as f32 / iw.max(1) as f32);
            if width > c.right - c.left {
                height *= (c.right - c.left) / width;
                width = c.right - c.left;
            }
            if c.x + width > c.right && c.x > c.left {
                c.newline();
            }
            self.hits.push((
                Rect {
                    x: c.x,
                    y: c.y,
                    width,
                    height,
                },
                id,
            ));
            self.commands.push(Command::Image {
                rect: Rect {
                    x: c.x,
                    y: c.y,
                    width,
                    height,
                },
                src: src.into(),
                alt: self
                    .doc
                    .attr(id, "alt")
                    .unwrap_or("Image unavailable")
                    .into(),
                href: href.map(str::to_owned),
            });
            c.x += width + 4.0;
            c.line = c.line.max(height);
            return;
        }
        if s.display == "block" {
            c.flush();
            c.y += s.margin[0];
            let x = c.left + s.margin[3];
            let outer_width = (c.right - x - s.margin[1]).max(1.0);
            let content_width = s
                .width
                .unwrap_or((outer_width - s.padding[1] - s.padding[3]).max(1.0))
                .min(outer_width)
                .max(1.0);
            let start_y = c.y;
            let hit_index = self.hits.len();
            self.hits.push((Rect::default(), id));
            let index = self.commands.len();
            self.commands.push(Command::Fill {
                rect: Rect::default(),
                color: s.background,
            });
            let left = x + s.padding[3];
            let mut inner = Cursor {
                left,
                right: left + content_width,
                x: left,
                y: c.y + s.padding[0],
                line: 0.0,
            };
            if tag == "li" {
                self.commands.push(Command::Text {
                    rect: Rect {
                        x: left - 16.0,
                        y: inner.y,
                        width: 10.0,
                        height: s.font_size * s.line_height,
                    },
                    text: "•".into(),
                    size: s.font_size,
                    bold: false,
                    color: s.color,
                    href: None,
                });
            }
            for &child in &self.doc.nodes[id].children {
                self.node(child, &mut inner, href, depth + 1);
            }
            inner.flush();
            let height = (inner.y - start_y + s.padding[2])
                .max(s.height.unwrap_or(0.0) + s.padding[0] + s.padding[2]);
            self.commands[index] = Command::Fill {
                rect: Rect {
                    x,
                    y: start_y,
                    width: content_width + s.padding[1] + s.padding[3],
                    height,
                },
                color: s.background,
            };
            c.y = start_y + height + s.margin[2];
            self.hits[hit_index] = (
                Rect {
                    x,
                    y: start_y,
                    width: content_width + s.padding[1] + s.padding[3],
                    height,
                },
                id,
            );
            c.x = c.left;
        } else {
            for &child in &self.doc.nodes[id].children {
                self.node(child, c, href, depth + 1);
            }
        }
    }
}

pub fn layout(
    doc: &Document,
    styles: &[Style],
    viewport: f32,
    measure: &impl TextMeasure,
    images: &HashMap<String, (u32, u32)>,
) -> DisplayList {
    let width = if viewport.is_finite() {
        viewport.clamp(1.0, 16384.0)
    } else {
        800.0
    };
    let mut builder = Builder {
        doc,
        styles,
        measure,
        images,
        commands: vec![],
        hits: vec![],
    };
    let mut c = Cursor {
        left: 0.0,
        right: width,
        x: 0.0,
        y: 0.0,
        line: 0.0,
    };
    builder.node(0, &mut c, None, 0);
    c.flush();
    DisplayList {
        commands: builder.commands,
        hits: builder.hits,
        height: c.y,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Mono;
    impl TextMeasure for Mono {
        fn width(&self, t: &str, s: f32, _: bool) -> f32 {
            t.chars().count() as f32 * s / 2.0
        }
    }
    #[test]
    fn hit_test() {
        let list = DisplayList {
            hits: vec![],
            commands: vec![Command::Text {
                rect: Rect {
                    x: 10.0,
                    y: 20.0,
                    width: 40.0,
                    height: 20.0,
                },
                text: "link".into(),
                size: 16.0,
                bold: false,
                color: Color(0, 0, 0, 255),
                href: Some("/next".into()),
            }],
            height: 40.0,
        };
        assert_eq!(list.link_at(20.0, 25.0), Some("/next"));
        assert_eq!(list.link_at(50.0, 25.0), None);
    }
    #[test]
    fn wraps_and_hides() {
        let mut d = Document::default();
        let a = d.append(0, NodeKind::Text("one two three four".into()));
        let mut styles = vec![Style::default(); 2];
        styles[0].display = "block".into();
        let l = layout(&d, &styles, 50.0, &Mono, &HashMap::new());
        assert!(l.height > 30.0);
        assert_eq!(l.node_at(1.0, 1.0), Some(a));
        assert_eq!(l.node_at(1000.0, 1000.0), None);
        styles[a].display = "none".into();
        assert!(layout(&d, &styles, 50.0, &Mono, &HashMap::new())
            .commands
            .iter()
            .all(|c| !matches!(c, Command::Text { .. })));
    }
}
