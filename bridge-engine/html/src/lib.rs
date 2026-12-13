use bridge_dom::{Document, NodeKind};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    Start {
        tag: String,
        attrs: BTreeMap<String, String>,
        self_closing: bool,
    },
    End(String),
    Text(String),
}

pub fn decode_entities(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        if let Some(end) = rest.find(';').filter(|&n| n < 16) {
            let entity = &rest[1..end];
            let ch = match entity {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some('\u{a0}'),
                _ => entity
                    .strip_prefix("#x")
                    .or_else(|| entity.strip_prefix("#X"))
                    .and_then(|s| u32::from_str_radix(s, 16).ok())
                    .or_else(|| entity.strip_prefix('#').and_then(|s| s.parse().ok()))
                    .and_then(char::from_u32),
            };
            if let Some(ch) = ch {
                out.push(ch);
                rest = &rest[end + 1..];
                continue;
            }
        }
        out.push('&');
        rest = &rest[1..];
    }
    out.push_str(rest);
    out
}

pub struct Tokenizer<'a> {
    source: &'a str,
    pos: usize,
    raw: Option<String>,
}
impl<'a> Tokenizer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            pos: 0,
            raw: None,
        }
    }
}
impl Iterator for Tokenizer<'_> {
    type Item = Token;
    fn next(&mut self) -> Option<Token> {
        loop {
            let s = &self.source[self.pos..];
            if s.is_empty() {
                return None;
            }
            if let Some(tag) = self.raw.take() {
                let needle = format!("</{tag}");
                let lower = s.to_ascii_lowercase();
                let end = lower
                    .match_indices(&needle)
                    .find(|(i, _)| {
                        s.as_bytes()
                            .get(i + needle.len())
                            .is_none_or(|b| b.is_ascii_whitespace() || *b == b'>')
                    })
                    .map(|(i, _)| i)
                    .unwrap_or(s.len());
                if end > 0 {
                    self.pos += end;
                    return Some(Token::Text(if tag == "title" || tag == "textarea" {
                        decode_entities(&s[..end])
                    } else {
                        s[..end].into()
                    }));
                }
            }
            if s.starts_with("<!--") {
                self.pos += s.find("-->").map(|i| i + 3).unwrap_or(s.len());
                continue;
            }
            if s.starts_with("<!") || s.starts_with("<?") {
                self.pos += s.find('>').map(|i| i + 1).unwrap_or(s.len());
                continue;
            }
            if !s.starts_with('<') {
                let end = s.find('<').unwrap_or(s.len());
                self.pos += end;
                return Some(Token::Text(decode_entities(&s[..end])));
            }
            let bytes = s.as_bytes();
            let closing = bytes.get(1) == Some(&b'/');
            let start = if closing { 2 } else { 1 };
            if !bytes.get(start).is_some_and(u8::is_ascii_alphabetic) {
                self.pos += 1;
                return Some(Token::Text("<".into()));
            }
            let mut i = start;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() && !b"/>".contains(&bytes[i]) {
                i += 1;
            }
            let tag = s[start..i].to_ascii_lowercase();
            let mut attrs = BTreeMap::new();
            let mut self_closing = false;
            while i < bytes.len() {
                while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                if i >= bytes.len() {
                    break;
                }
                if bytes[i] == b'>' {
                    i += 1;
                    break;
                }
                if bytes[i] == b'/' {
                    self_closing = true;
                    i += 1;
                    continue;
                }
                let begin = i;
                while i < bytes.len()
                    && !bytes[i].is_ascii_whitespace()
                    && !b"=/>".contains(&bytes[i])
                {
                    i += 1;
                }
                if i == begin {
                    i += 1;
                    continue;
                }
                let name = s[begin..i].to_ascii_lowercase();
                while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                let mut value = String::new();
                if bytes.get(i) == Some(&b'=') {
                    i += 1;
                    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                        i += 1;
                    }
                    if let Some(&quote @ (b'\'' | b'"')) = bytes.get(i) {
                        i += 1;
                        let begin = i;
                        while i < bytes.len() && bytes[i] != quote {
                            i += 1;
                        }
                        value = decode_entities(&s[begin..i]);
                        if i < bytes.len() {
                            i += 1;
                        }
                    } else {
                        let begin = i;
                        while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>'
                        {
                            i += 1;
                        }
                        value = decode_entities(&s[begin..i]);
                    }
                }
                attrs.entry(name).or_insert(value);
            }
            self.pos += i;
            if closing {
                return Some(Token::End(tag));
            }
            if matches!(tag.as_str(), "style" | "script" | "title" | "textarea") {
                self.raw = Some(tag.clone());
            }
            return Some(Token::Start {
                tag,
                attrs,
                self_closing,
            });
        }
    }
}

pub fn parse(source: &str) -> Document {
    let mut doc = Document::default();
    let mut stack = vec![0];
    for token in Tokenizer::new(source) {
        if doc.nodes.len() >= 100_000 {
            break;
        }
        match token {
            Token::Start {
                tag,
                attrs,
                self_closing: _,
            } => {
                if stack.len() >= 256 {
                    continue;
                }
                let top = doc.tag(*stack.last().unwrap());
                let block = matches!(
                    tag.as_str(),
                    "div" | "p" | "h1" | "h2" | "h3" | "section" | "ul" | "ol" | "article"
                );
                if (top == Some("p") && block) || (top == Some("li") && tag == "li") {
                    stack.pop();
                }
                let void = matches!(
                    tag.as_str(),
                    "area"
                        | "base"
                        | "br"
                        | "col"
                        | "embed"
                        | "hr"
                        | "img"
                        | "input"
                        | "link"
                        | "meta"
                        | "param"
                        | "source"
                        | "track"
                        | "wbr"
                );
                let id = doc.append(*stack.last().unwrap(), NodeKind::Element { tag, attrs });
                if !void {
                    stack.push(id);
                }
            }
            Token::End(tag) => {
                if let Some(index) = stack.iter().rposition(|&id| doc.tag(id) == Some(&tag)) {
                    stack.truncate(index);
                }
            }
            Token::Text(text) => {
                doc.append(*stack.last().unwrap(), NodeKind::Text(text));
            }
        }
    }
    doc
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attributes_and_entities() {
        let d =
            parse("<DIV ID='first' id='second' title=hello><p>A &amp; &#x1f309; &lt;</p></DIV>");
        assert_eq!(d.attr(1, "id"), Some("first"));
        assert_eq!(d.text_content(0), "A & 🌉 <");
    }
    #[test]
    fn comments_rawtext_and_void() {
        let d = parse("<!--skip--><style>p > a { color:red }</style><script>x < 2</script><img src='x'><p>end");
        assert_eq!(
            d.text_content(d.elements("style")[0]),
            "p > a { color:red }"
        );
        assert_eq!(d.elements("img").len(), 1);
        assert_eq!(d.text_content(d.elements("p")[0]), "end");
    }
    #[test]
    fn recovery_and_unicode() {
        let d = parse("<p>one<p>two<img src='🌉'><div>three</wrong></div><");
        assert_eq!(d.elements("p").len(), 2);
        assert_eq!(d.nodes[d.elements("p")[1]].parent, Some(0));
        assert!(d.text_content(0).ends_with('<'));
    }
    #[test]
    fn depth_is_bounded() {
        let d = parse(&"<div>".repeat(1000));
        assert!(d.nodes.len() <= 256);
    }
    #[test]
    fn deterministic_malformed_unicode_corpus() {
        let alphabet = [
            '<', '>', '/', '=', '\"', '\'', '&', ';', ' ', 'a', 'p', '🌉', 'é', '\0',
        ];
        let mut seed = 9173u64;
        for _ in 0..512 {
            let mut input = String::new();
            for _ in 0..256 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                input.push(alphabet[(seed >> 32) as usize % alphabet.len()]);
            }
            let d = parse(&input);
            for (id, node) in d.nodes.iter().enumerate().skip(1) {
                let parent = node.parent.unwrap();
                assert!(parent < id);
                assert!(d.nodes[parent].children.contains(&id));
            }
        }
    }
    #[test]
    fn rawtext_end_boundary() {
        let d = parse("<script>a</scripture>b</script><p>c</p>");
        assert_eq!(d.text_content(d.elements("script")[0]), "a</scripture>b");
    }
}
