use bridge_css::{Rule, Style};
use bridge_dom::Document;
use bridge_layout::{DisplayList, TextMeasure};
use bridge_networking::{resolve, Network, Url};
use bridge_rendering::decode_image;
use image::RgbaImage;
use std::collections::HashMap;

pub mod security;
use security::{mime, ResourceBudget, MAX_STYLESHEET_BYTES};

pub const WELCOME: &str = "bridge:welcome";
pub const JAVASCRIPT_DEMO: &str = "bridge:javascript";
pub const SECURITY: &str = "bridge:security";
pub const HOME_HTML: &str = include_str!("../assets/welcome.html");
pub const FONT: &[u8] = include_bytes!("../assets/BridgeSans.ttf");
pub const BOLD_FONT: &[u8] = include_bytes!("../assets/BridgeSans-Bold.ttf");

pub struct Page {
    pub url: String,
    pub title: String,
    pub document: Document,
    pub rules: Vec<Rule>,
    pub styles: Vec<Style>,
    pub images: HashMap<String, RgbaImage>,
    pub warnings: Vec<String>,
    scripts_ran: bool,
    script_runtime: Option<bridge_javascript::Runtime>,
    external_scripts: HashMap<usize, String>,
    scripts_blocked_by_policy: bool,
    navigation_failed: bool,
}
impl Page {
    pub fn from_html(url: &str, html: &str) -> Self {
        let document = bridge_html::parse(html);
        let title = document
            .elements("title")
            .first()
            .map(|&id| document.text_content(id))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Bridge".into());
        let mut rules = vec![];
        for id in document.elements("style") {
            rules.extend(bridge_css::parse(&document.text_content(id)));
        }
        let styles = bridge_css::compute(&document, &rules);
        let scripts_blocked_by_policy = document.elements("meta").into_iter().any(|id| {
            document
                .attr(id, "http-equiv")
                .is_some_and(|value| value.eq_ignore_ascii_case("content-security-policy"))
        });
        Self {
            url: url.into(),
            title,
            document,
            rules,
            styles,
            images: HashMap::new(),
            warnings: vec![],
            scripts_ran: false,
            script_runtime: None,
            external_scripts: HashMap::new(),
            scripts_blocked_by_policy,
            navigation_failed: false,
        }
    }
    pub fn welcome() -> Self {
        let mut page = Self::from_html(WELCOME, HOME_HTML);
        page.images.insert(
            "bridge-art.png".into(),
            decode_image(include_bytes!("../assets/bridge-art.png")).expect("bundled PNG"),
        );
        page
    }
    pub fn javascript_demo() -> Self {
        let mut page = Self::from_html(
            JAVASCRIPT_DEMO,
            include_str!("../../tests/fixtures/javascript.html"),
        );
        page.run_experimental_scripts();
        page
    }
    pub fn security() -> Self {
        Self::from_html(SECURITY, include_str!("../assets/security.html"))
    }
    pub fn security_status(&self, enable_scripts: bool) -> String {
        let transport = if self.navigation_failed {
            "NAVIGATION FAILED"
        } else if matches!(self.url.as_str(), WELCOME | JAVASCRIPT_DEMO | SECURITY) {
            "BUILT-IN PAGE"
        } else if self.url.starts_with("https://") {
            "HTTPS transport (not a safety guarantee)"
        } else if self.url.starts_with("http://") {
            "HTTP: UNENCRYPTED"
        } else {
            "DEVELOPER CONTENT"
        };
        let scripts = if self.scripts_blocked_by_policy {
            "Scripts blocked: CSP guard"
        } else if self.url == JAVASCRIPT_DEMO {
            "Trusted demo scripts"
        } else if enable_scripts && self.script_runtime.is_some() {
            "EXPERIMENTAL scripts on"
        } else {
            "Page scripts off"
        };
        format!(
            "NOT SANDBOXED | {transport} | {scripts} | {} warnings",
            self.warnings.len()
        )
    }
    pub fn run_experimental_scripts(&mut self) {
        if self.scripts_blocked_by_policy {
            if !self.scripts_ran {
                self.warnings.push(
                    "Scripts blocked by conservative CSP guard; full CSP is not implemented".into(),
                );
            }
            self.scripts_ran = true;
            return;
        }
        if self.scripts_ran {
            return;
        }
        self.scripts_ran = true;
        let scripts = self.document.elements("script");
        let mut runtime = bridge_javascript::Runtime::default();
        let mut source_bytes = 0;
        for (index, id) in scripts.into_iter().enumerate() {
            if index >= 16 {
                self.warnings
                    .push("JavaScript: script-count limit exceeded".into());
                break;
            }
            if self.document.attr(id, "src").is_some() && !self.external_scripts.contains_key(&id) {
                self.warnings
                    .push("JavaScript: external script was not loaded".into());
                continue;
            }
            let kind = self.document.attr(id, "type").unwrap_or("").trim();
            if !matches!(kind, "" | "text/javascript" | "application/javascript") {
                if kind == "module" {
                    self.warnings
                        .push("JavaScript: modules are not implemented".into());
                }
                continue;
            }
            let source = self
                .external_scripts
                .get(&id)
                .cloned()
                .unwrap_or_else(|| self.document.text_content(id));
            source_bytes += source.len();
            if source_bytes > 128 * 1024 {
                self.warnings
                    .push("JavaScript: page source budget exceeded".into());
                break;
            }
            match bridge_javascript::parse(&source)
                .and_then(|p| runtime.execute(&p, &mut self.document))
            {
                Ok(()) => {}
                Err(e) => self.warnings.push(format!("JavaScript: {e}")),
            }
        }
        for line in std::mem::take(&mut runtime.console) {
            self.warnings.push(format!("JavaScript console: {line}"));
        }
        self.script_runtime = Some(runtime);
        self.refresh_after_scripts();
    }
    pub fn click(&mut self, target: usize) -> bool {
        let Some(mut runtime) = self.script_runtime.take() else {
            return false;
        };
        let handled = match runtime.dispatch_click(target, &mut self.document) {
            Ok(handled) => handled,
            Err(e) => {
                self.warnings.push(format!("JavaScript click: {e}"));
                true
            }
        };
        for line in std::mem::take(&mut runtime.console) {
            self.warnings.push(format!("JavaScript console: {line}"));
        }
        if self.warnings.len() > 64 {
            self.warnings.truncate(64);
        }
        self.script_runtime = Some(runtime);
        if handled {
            self.refresh_after_scripts();
        }
        handled
    }
    fn refresh_after_scripts(&mut self) {
        self.title = self
            .document
            .elements("title")
            .first()
            .map(|&id| self.document.text_content(id))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Bridge".into());
        self.styles = bridge_css::compute(&self.document, &self.rules);
    }
    pub fn layout(&self, width: f32, measure: &impl TextMeasure) -> DisplayList {
        let sizes = self
            .images
            .iter()
            .map(|(s, i)| (s.clone(), (i.width(), i.height())))
            .collect();
        bridge_layout::layout(&self.document, &self.styles, width, measure, &sizes)
    }
    pub fn error(url: &str, error: &str) -> Self {
        let mut page = Self::from_html(url,&format!("<title>Navigation failed</title><style>body{{padding:40px}} h1{{color:#8c3146}}</style><h1>Navigation failed</h1><p>{}</p><p>Check the address or connection, then use Reload to try again.</p><p><a href='bridge:security'>Review security and limitations</a></p>",escape(error)));
        page.navigation_failed = true;
        page
    }
}
pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn load(network: &Network, address: &str) -> Result<Page, String> {
    load_with_scripts(network, address, false)
}
pub fn load_with_scripts(
    network: &Network,
    address: &str,
    enable_scripts: bool,
) -> Result<Page, String> {
    if address == WELCOME {
        return Ok(Page::welcome());
    }
    if address == JAVASCRIPT_DEMO {
        return Ok(Page::javascript_demo());
    }
    if address == SECURITY {
        return Ok(Page::security());
    }
    let url = Url::parse(address).map_err(|e| e.to_string())?;
    let response = network.get(&url)?;
    let document_mime = mime(&response.content_type);
    if !matches!(
        document_mime.as_str(),
        "text/html" | "application/xhtml+xml" | "text/plain"
    ) {
        return Err(format!(
            "Unsupported document type: {}",
            response.content_type
        ));
    }
    let mut budget = ResourceBudget::new(response.body.len());
    let html = String::from_utf8(response.body)
        .map_err(|_| "Only UTF-8 documents are currently supported")?;
    let source = if document_mime == "text/plain" {
        format!("<p>{}</p>", escape(&html))
    } else {
        html
    };
    let mut page = Page::from_html(response.url.as_str(), &source);
    page.scripts_blocked_by_policy |= response.enforcing_csp;
    let base = &response.url;
    page.rules.clear();
    let mut linked_sheets = 0;
    for id in 0..page.document.nodes.len() {
        if page.document.tag(id) == Some("style") {
            page.rules
                .extend(bridge_css::parse(&page.document.text_content(id)));
        } else if page.document.tag(id) == Some("link")
            && linked_sheets < 8
            && page.document.attr(id, "rel").is_some_and(|s| {
                s.split_whitespace()
                    .any(|v| v.eq_ignore_ascii_case("stylesheet"))
            })
        {
            let Some(sheet) = page.document.attr(id, "href") else {
                continue;
            };
            linked_sheets += 1;
            match resolve(base, sheet)
                .and_then(|u| budget.fetch(network, &u, base, MAX_STYLESHEET_BYTES))
            {
                Ok(response) => {
                    if mime(&response.content_type) != "text/css" {
                        page.warnings.push("Stylesheet MIME type rejected".into());
                        continue;
                    }
                    match String::from_utf8(response.body) {
                        Ok(css) => page.rules.extend(bridge_css::parse(&css)),
                        Err(_) => page.warnings.push("Non-UTF8 stylesheet skipped".into()),
                    }
                }
                Err(e) => page.warnings.push(format!("Stylesheet skipped: {e}")),
            }
        }
    }
    page.styles = bridge_css::compute(&page.document, &page.rules);
    let sources: Vec<String> = page
        .document
        .elements("img")
        .into_iter()
        .filter_map(|id| page.document.attr(id, "src").map(str::to_owned))
        .take(16)
        .collect();
    for source in sources {
        if page.images.contains_key(&source) {
            continue;
        }
        match resolve(base, &source)
            .and_then(|u| budget.fetch(network, &u, base, bridge_networking::MAX_BODY))
            .and_then(|r| {
                if !matches!(mime(&r.content_type).as_str(), "image/png" | "image/jpeg") {
                    return Err("Image MIME type rejected".into());
                }
                decode_image(&r.body)
            }) {
            Ok(image) => {
                if let Err(e) = budget.retain_image(image.as_raw().len()) {
                    page.warnings.push(e);
                    continue;
                }
                page.images.insert(source, image);
            }
            Err(e) => page.warnings.push(format!("Image skipped: {e}")),
        }
    }
    if enable_scripts && !page.scripts_blocked_by_policy {
        let mut total_bytes = 0;
        for id in page.document.elements("script").into_iter().take(16) {
            let kind = page.document.attr(id, "type").unwrap_or("").trim();
            if !matches!(kind, "" | "text/javascript" | "application/javascript") {
                continue;
            }
            let Some(src) = page.document.attr(id, "src") else {
                continue;
            };
            match resolve(base, src).and_then(|u| {
                budget.fetch(
                    network,
                    &u,
                    base,
                    (128 * 1024_usize).saturating_sub(total_bytes),
                )
            }) {
                Ok(response) => {
                    let script_mime = mime(&response.content_type);
                    if !matches!(
                        script_mime.as_str(),
                        "text/javascript"
                            | "application/javascript"
                            | "application/ecmascript"
                            | "text/ecmascript"
                    ) {
                        page.warnings
                            .push("JavaScript: external script MIME type rejected".into());
                        continue;
                    }
                    total_bytes += response.body.len();
                    if total_bytes > 128 * 1024 {
                        page.warnings
                            .push("JavaScript: external source budget exceeded".into());
                        break;
                    }
                    match String::from_utf8(response.body) {
                        Ok(source) => {
                            page.external_scripts.insert(id, source);
                        }
                        Err(_) => page
                            .warnings
                            .push("JavaScript: non-UTF8 external script rejected".into()),
                    }
                }
                Err(e) => page.warnings.push(format!("JavaScript resource: {e}")),
            }
        }
        page.run_experimental_scripts();
    }
    if enable_scripts && page.scripts_blocked_by_policy {
        page.run_experimental_scripts();
    }
    Ok(page)
}

#[derive(Default, Debug)]
pub struct History {
    entries: Vec<String>,
    index: usize,
}
impl History {
    pub fn current(&self) -> Option<&str> {
        self.entries.get(self.index).map(String::as_str)
    }
    pub fn can_back(&self) -> bool {
        !self.entries.is_empty() && self.index > 0
    }
    pub fn can_forward(&self) -> bool {
        self.index + 1 < self.entries.len()
    }
    pub fn visit(&mut self, url: String) {
        if self.current() == Some(&url) {
            return;
        }
        if !self.entries.is_empty() {
            self.entries.truncate(self.index + 1);
        }
        self.entries.push(url);
        self.index = self.entries.len() - 1;
    }
    pub fn back(&mut self) -> Option<String> {
        if self.can_back() {
            self.index -= 1;
            self.current().map(str::to_owned)
        } else {
            None
        }
    }
    pub fn forward(&mut self) -> Option<String> {
        if self.can_forward() {
            self.index += 1;
            self.current().map(str::to_owned)
        } else {
            None
        }
    }
}
pub fn normalize_address(input: &str) -> Result<String, String> {
    let input = input.trim();
    if input == WELCOME || input == JAVASCRIPT_DEMO || input == SECURITY {
        return Ok(input.into());
    }
    if input.is_empty() {
        return Err("Enter an HTTP or HTTPS address".into());
    }
    let candidate = if input.contains("://")
        || ["javascript:", "file:", "data:", "bridge:"]
            .iter()
            .any(|s| input.starts_with(s))
    {
        input.into()
    } else {
        format!("https://{input}")
    };
    let url = Url::parse(&candidate).map_err(|e| e.to_string())?;
    bridge_networking::validate(&url)?;
    Ok(url.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn history_truncates_forward() {
        let mut h = History::default();
        h.visit("a".into());
        h.visit("b".into());
        assert_eq!(h.back(), Some("a".into()));
        h.visit("c".into());
        assert!(!h.can_forward());
        assert_eq!(h.current(), Some("c"));
    }
    #[test]
    fn welcome_pipeline() {
        let p = Page::welcome();
        let painter = bridge_rendering::Painter::new(FONT, BOLD_FONT).unwrap();
        let list = p.layout(1000.0, &painter);
        assert!(list.height > 300.0);
        assert!(list
            .commands
            .iter()
            .any(|c| matches!(c, bridge_layout::Command::Image { .. })));
        assert!(list
            .commands
            .iter()
            .any(|c| matches!(c, bridge_layout::Command::Text { href: Some(_), .. })));
        assert_eq!(p.images.len(), 1);
    }
    #[test]
    fn navigation_validation() {
        assert_eq!(
            normalize_address("example.test").unwrap(),
            "https://example.test/"
        );
        assert!(normalize_address("javascript:alert(1)").is_err());
        assert!(normalize_address("file:///etc/passwd").is_err());
    }
    #[test]
    fn errors_do_not_inject_html() {
        let p = Page::error("x", "<script>bad</script>");
        assert!(p.document.elements("script").is_empty());
        assert!(p.document.text_content(0).contains("<script>bad</script>"));
    }
}
