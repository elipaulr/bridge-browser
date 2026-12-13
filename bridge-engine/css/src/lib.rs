use bridge_dom::{Document, NodeId};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    Word(String),
    Symbol(char),
    Quoted(String),
}

pub fn tokenize(source: &str) -> Vec<Token> {
    let mut chars = source.chars().peekable();
    let mut out = vec![];
    while let Some(c) = chars.next() {
        if c.is_whitespace() {
            continue;
        }
        if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            let mut prev = ' ';
            for c in chars.by_ref() {
                if prev == '*' && c == '/' {
                    break;
                }
                prev = c;
            }
        } else if c == '\'' || c == '"' {
            let mut value = String::new();
            while let Some(next) = chars.next() {
                if next == c {
                    break;
                }
                if next == '\\' {
                    if let Some(escaped) = chars.next() {
                        value.push(escaped);
                    }
                } else {
                    value.push(next);
                }
            }
            out.push(Token::Quoted(value));
        } else if "{}:;,()[]>+~".contains(c) {
            out.push(Token::Symbol(c));
        } else {
            let mut word = String::from(c);
            while chars
                .peek()
                .is_some_and(|c| !c.is_whitespace() && !"{}:;,()[]>+~\"'".contains(*c))
            {
                word.push(chars.next().unwrap());
            }
            out.push(Token::Word(word));
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct Declaration {
    pub name: String,
    pub value: String,
    pub important: bool,
}
#[derive(Clone, Debug)]
pub struct Rule {
    pub selector: String,
    pub declarations: Vec<Declaration>,
}

fn split_top(source: &str, delimiter: char) -> Vec<&str> {
    let mut result = vec![];
    let mut start = 0;
    let mut depth = 0;
    let mut quote = None;
    let mut escaped = false;
    for (i, c) in source.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if c == '\\' {
            escaped = true;
            continue;
        }
        if let Some(q) = quote {
            if c == q {
                quote = None;
            }
            continue;
        }
        if c == '\'' || c == '"' {
            quote = Some(c);
        } else if c == '(' || c == '[' {
            depth += 1;
        } else if c == ')' || c == ']' {
            depth = (depth - 1).max(0);
        } else if c == delimiter && depth == 0 {
            result.push(&source[start..i]);
            start = i + c.len_utf8();
        }
    }
    result.push(&source[start..]);
    result
}

pub fn declarations(source: &str) -> Vec<Declaration> {
    split_top(source, ';')
        .into_iter()
        .filter_map(|part| {
            let (name, value) = part.split_once(':')?;
            let value = value.trim();
            let lower = value.to_ascii_lowercase();
            let important = lower.ends_with("!important");
            let value = if important {
                value[..value.len() - 10].trim()
            } else {
                value
            };
            Some(Declaration {
                name: name.trim().to_ascii_lowercase(),
                value: value.into(),
                important,
            })
        })
        .collect()
}

pub fn parse(source: &str) -> Vec<Rule> {
    let mut clean = String::new();
    let mut iter = source.chars().peekable();
    let mut quote = None;
    let mut escaped = false;
    while let Some(c) = iter.next() {
        if escaped {
            clean.push(c);
            escaped = false;
            continue;
        }
        if c == '\\' {
            clean.push(c);
            escaped = true;
            continue;
        }
        if let Some(q) = quote {
            clean.push(c);
            if c == q {
                quote = None;
            }
            continue;
        }
        if c == '\'' || c == '"' {
            quote = Some(c);
            clean.push(c);
        } else if c == '/' && iter.peek() == Some(&'*') {
            iter.next();
            let mut prev = ' ';
            for c in iter.by_ref() {
                if prev == '*' && c == '/' {
                    break;
                }
                prev = c;
            }
            clean.push(' ');
        } else {
            clean.push(c);
        }
    }
    let mut rules = vec![];
    let mut start = 0;
    let mut open = None;
    let mut depth = 0;
    quote = None;
    escaped = false;
    for (i, c) in clean.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if c == '\\' {
            escaped = true;
            continue;
        }
        if let Some(q) = quote {
            if c == q {
                quote = None;
            }
            continue;
        }
        if c == '\'' || c == '"' {
            quote = Some(c);
            continue;
        }
        if c == '{' {
            if depth == 0 {
                open = Some(i);
            }
            depth += 1;
        }
        if c == '}' {
            depth = (depth - 1).max(0);
            if depth == 0 {
                if let Some(o) = open.take() {
                    let selector = clean[start..o].trim();
                    if !selector.starts_with('@') {
                        for selector in split_top(selector, ',') {
                            rules.push(Rule {
                                selector: selector.trim().into(),
                                declarations: declarations(&clean[o + 1..i]),
                            });
                        }
                    }
                }
                start = i + 1;
            }
        }
    }
    rules
}

fn simple_matches(doc: &Document, id: NodeId, selector: &str) -> bool {
    let Some(tag) = doc.tag(id) else {
        return false;
    };
    if selector.is_empty() || selector.chars().any(|c| ":[]>+~".contains(c)) {
        return false;
    }
    let mut start = 0;
    let mut mode = 't';
    let matches_part = |part: &str, mode| match mode {
        't' => part == "*" || part.eq_ignore_ascii_case(tag),
        '#' => doc.attr(id, "id") == Some(part),
        '.' => doc
            .attr(id, "class")
            .is_some_and(|v| v.split_whitespace().any(|c| c == part)),
        _ => false,
    };
    for (i, c) in selector.char_indices() {
        if c == '.' || c == '#' {
            if i > start && !matches_part(&selector[start..i], mode) {
                return false;
            }
            mode = c;
            start = i + 1;
        }
    }
    start < selector.len() && matches_part(&selector[start..], mode)
}

pub fn matches(doc: &Document, id: NodeId, selector: &str) -> bool {
    let mut parts = selector.split_whitespace().rev();
    let Some(last) = parts.next() else {
        return false;
    };
    if !simple_matches(doc, id, last) {
        return false;
    }
    let mut ancestor = doc.nodes[id].parent;
    for part in parts {
        loop {
            let Some(p) = ancestor else {
                return false;
            };
            ancestor = doc.nodes[p].parent;
            if simple_matches(doc, p, part) {
                break;
            }
        }
    }
    true
}

pub fn specificity(selector: &str) -> (u32, u32, u32) {
    let ids = selector.matches('#').count() as u32;
    let classes = selector.matches('.').count() as u32;
    let tags = selector
        .split_whitespace()
        .filter(|s| !s.starts_with(['.', '#', '*']))
        .count() as u32;
    (ids, classes, tags)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color(pub u8, pub u8, pub u8, pub u8);
pub fn color(value: &str) -> Option<Color> {
    let value = value.trim().to_ascii_lowercase();
    let named = match value.as_str() {
        "black" => Some(Color(0, 0, 0, 255)),
        "white" => Some(Color(255, 255, 255, 255)),
        "red" => Some(Color(255, 0, 0, 255)),
        "green" => Some(Color(0, 128, 0, 255)),
        "blue" => Some(Color(0, 0, 255, 255)),
        "gray" | "grey" => Some(Color(128, 128, 128, 255)),
        "transparent" => Some(Color(0, 0, 0, 0)),
        _ => None,
    };
    if named.is_some() {
        return named;
    }
    let s = value.strip_prefix('#')?;
    if !s.is_ascii() {
        return None;
    }
    let byte = |i| u8::from_str_radix(&s[i..i + 2], 16).ok();
    match s.len() {
        3 => Some(Color(
            u8::from_str_radix(&s[0..1], 16).ok()? * 17,
            u8::from_str_radix(&s[1..2], 16).ok()? * 17,
            u8::from_str_radix(&s[2..3], 16).ok()? * 17,
            255,
        )),
        6 => Some(Color(byte(0)?, byte(2)?, byte(4)?, 255)),
        8 => Some(Color(byte(0)?, byte(2)?, byte(4)?, byte(6)?)),
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub struct Style {
    pub display: String,
    pub color: Color,
    pub background: Color,
    pub font_size: f32,
    pub line_height: f32,
    pub bold: bool,
    pub margin: [f32; 4],
    pub padding: [f32; 4],
    pub width: Option<f32>,
    pub height: Option<f32>,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            display: "inline".into(),
            color: Color(31, 43, 56, 255),
            background: Color(0, 0, 0, 0),
            font_size: 16.0,
            line_height: 1.5,
            bold: false,
            margin: [0.0; 4],
            padding: [0.0; 4],
            width: None,
            height: None,
        }
    }
}
fn length(value: &str, font: f32) -> Option<f32> {
    let v = value.trim();
    let n = if let Some(v) = v.strip_suffix("rem") {
        v.parse::<f32>().ok()? * 16.0
    } else if let Some(v) = v.strip_suffix("em") {
        v.parse::<f32>().ok()? * font
    } else {
        v.strip_suffix("px").unwrap_or(v).parse().ok()?
    };
    n.is_finite().then_some(n.clamp(0.0, 4096.0))
}
fn edges(value: &str, font: f32) -> Option<[f32; 4]> {
    let v: Vec<f32> = value
        .split_whitespace()
        .map(|s| length(s, font))
        .collect::<Option<_>>()?;
    match v.as_slice() {
        [a] => Some([*a; 4]),
        [a, b] => Some([*a, *b, *a, *b]),
        [a, b, c] => Some([*a, *b, *c, *b]),
        [a, b, c, d] => Some([*a, *b, *c, *d]),
        _ => None,
    }
}

pub fn compute(doc: &Document, rules: &[Rule]) -> Vec<Style> {
    let mut styles = vec![Style::default(); doc.nodes.len()];
    let mut order = vec![];
    let mut stack = vec![0];
    while let Some(id) = stack.pop() {
        order.push(id);
        stack.extend(doc.nodes[id].children.iter().rev());
    }
    for id in order {
        let mut style = Style::default();
        if let Some(parent) = doc.nodes[id].parent {
            let p = &styles[parent];
            style.color = p.color;
            style.font_size = p.font_size;
            style.bold = p.bold;
            style.line_height = p.line_height;
        }
        let tag = doc.tag(id).unwrap_or("");
        if matches!(
            tag,
            "html"
                | "body"
                | "div"
                | "p"
                | "section"
                | "article"
                | "header"
                | "footer"
                | "main"
                | "aside"
                | "ul"
                | "ol"
                | "li"
                | "h1"
                | "h2"
                | "h3"
                | "h4"
                | "blockquote"
                | "pre"
                | "hr"
        ) || id == 0
        {
            style.display = "block".into();
        }
        if matches!(
            tag,
            "head" | "style" | "script" | "title" | "meta" | "link" | "template"
        ) {
            style.display = "none".into();
        }
        if tag == "body" {
            style.margin = [8.0; 4];
        }
        if matches!(tag, "p" | "ul" | "ol" | "blockquote" | "pre") {
            style.margin = [12.0, 0.0, 12.0, 0.0];
        }
        if matches!(tag, "ul" | "ol") {
            style.padding[3] = 24.0;
        }
        if tag.starts_with('h') && matches!(tag, "h1" | "h2" | "h3" | "h4") {
            style.font_size = match tag {
                "h1" => 36.0,
                "h2" => 27.0,
                _ => 21.0,
            };
            style.bold = true;
            style.margin = [18.0, 0.0, 12.0, 0.0];
        }
        if matches!(tag, "b" | "strong") {
            style.bold = true;
        }
        if tag == "a" {
            style.color = Color(0, 102, 128, 255);
        }
        type Priority = (bool, u32, u32, u32, u32, usize);
        let mut winners: BTreeMap<String, (Priority, String)> = BTreeMap::new();
        for (order, rule) in rules.iter().enumerate() {
            if !matches(doc, id, &rule.selector) {
                continue;
            }
            let (a, b, c) = specificity(&rule.selector);
            for d in &rule.declarations {
                let key = (d.important, 0, a, b, c, order);
                if winners.get(&d.name).is_none_or(|(p, _)| key >= *p) {
                    winners.insert(d.name.clone(), (key, d.value.clone()));
                }
            }
        }
        if let Some(inline) = doc.attr(id, "style") {
            for d in declarations(inline) {
                let key = (d.important, 1, 0, 0, 0, rules.len());
                if winners.get(&d.name).is_none_or(|(p, _)| key >= *p) {
                    winners.insert(d.name, (key, d.value));
                }
            }
        }
        if let Some((_, v)) = winners.get("font-size") {
            if let Some(n) = length(v, style.font_size) {
                style.font_size = n.clamp(4.0, 128.0);
            }
        }
        for (name, (_, v)) in winners {
            match name.as_str() {
                "color" => {
                    if let Some(c) = color(&v) {
                        style.color = c;
                    }
                }
                "background" | "background-color" => {
                    if let Some(c) = color(&v) {
                        style.background = c;
                    }
                }
                "display" => {
                    if matches!(v.as_str(), "block" | "inline" | "none") {
                        style.display = v;
                    }
                }
                "font-weight" => {
                    style.bold = matches!(v.as_str(), "bold" | "600" | "700" | "800" | "900")
                }
                "line-height" => {
                    if let Ok(n) = v.parse::<f32>() {
                        if n.is_finite() {
                            style.line_height = n.clamp(0.5, 5.0);
                        }
                    }
                }
                "margin" => {
                    if let Some(e) = edges(&v, style.font_size) {
                        style.margin = e;
                    }
                }
                "padding" => {
                    if let Some(e) = edges(&v, style.font_size) {
                        style.padding = e;
                    }
                }
                "width" => style.width = length(&v, style.font_size),
                "height" => style.height = length(&v, style.font_size),
                _ => {
                    for (i, side) in ["top", "right", "bottom", "left"].iter().enumerate() {
                        if name == format!("margin-{side}") {
                            if let Some(n) = length(&v, style.font_size) {
                                style.margin[i] = n;
                            }
                        }
                        if name == format!("padding-{side}") {
                            if let Some(n) = length(&v, style.font_size) {
                                style.padding[i] = n;
                            }
                        }
                    }
                }
            }
        }
        styles[id] = style;
    }
    styles
}

#[cfg(test)]
mod tests {
    use super::*;
    fn doc() -> Document {
        let mut d = Document::default();
        d.append(
            0,
            bridge_dom::NodeKind::Element {
                tag: "div".into(),
                attrs: BTreeMap::from([("id".into(), "main".into())]),
            },
        );
        d.append(
            1,
            bridge_dom::NodeKind::Element {
                tag: "p".into(),
                attrs: BTreeMap::from([
                    ("class".into(), "note wide".into()),
                    ("style".into(), "color: blue".into()),
                ]),
            },
        );
        d
    }
    #[test]
    fn cascade_and_inheritance() {
        let d = doc();
        let rules =
            parse("#main {font-size:20px} p {color:red !important} #main .note {color:green}");
        let s = compute(&d, &rules);
        assert_eq!(s[2].color, Color(255, 0, 0, 255));
        assert_eq!(s[2].font_size, 20.0);
        assert!(matches(&d, 2, "div p.note.wide"));
        assert!(!matches(&d, 2, "div > p"));
    }
    #[test]
    fn source_order_and_inline() {
        let s = compute(&doc(), &parse("p {color:red} p{color:green}"));
        assert_eq!(s[2].color, Color(0, 0, 255, 255));
    }
    #[test]
    fn parser_quotes_and_at_rules() {
        let r = parse(
            "/* hi */ p,a {x:'; }';color:#abc} @media(x){ p {color:red} } div { padding:2px 4px }",
        );
        assert_eq!(r.len(), 3);
        assert_eq!(r[0].declarations[0].value, "'; }'");
        assert_eq!(r[2].selector, "div");
        assert_eq!(color("#abc"), Some(Color(170, 187, 204, 255)));
        assert_eq!(color("#🦀aa"), None);
    }
    #[test]
    fn reparented_nodes_inherit_from_newer_parent() {
        let mut d = doc();
        let parent = d.append(
            0,
            bridge_dom::NodeKind::Element {
                tag: "section".into(),
                attrs: BTreeMap::new(),
            },
        );
        d.reparent(1, parent).unwrap();
        let styles = compute(&d, &parse("section {color:red;font-size:24px}"));
        assert_eq!(styles[1].color, Color(255, 0, 0, 255));
        assert_eq!(styles[2].font_size, 24.0);
    }
    #[test]
    fn lexer_has_symbols() {
        assert!(tokenize("p {color:'red';}").contains(&Token::Symbol('{')));
    }
}
