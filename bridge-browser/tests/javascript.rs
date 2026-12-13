use bridge_browser::{Page, BOLD_FONT, FONT};
use bridge_layout::Command;
use bridge_rendering::Painter;

#[test]
fn script_mutations_reach_bridge_layout_and_pixels() {
    let mut page = Page::from_html(
        "bridge:fixture",
        include_str!("../../tests/fixtures/javascript.html"),
    );
    assert_eq!(page.title, "JavaScript not executed");
    let before = page.document.nodes.len();
    page.run_experimental_scripts();
    assert_eq!(page.title, "Bridge JavaScript — independent engine");
    assert!(page.document.nodes.len() > before);
    assert!(
        page.warnings
            .iter()
            .all(|s| s.starts_with("JavaScript console:")),
        "{:?}",
        page.warnings
    );
    let painter = Painter::new(FONT, BOLD_FONT).unwrap();
    let list = page.layout(900.0, &painter);
    assert!(list
        .commands
        .iter()
        .any(|c| matches!(c,Command::Text {text,..} if text == "Executed")));
    assert!(!list
        .commands
        .iter()
        .any(|c| matches!(c,Command::Text {text,..} if text == "disabled.")));
}

#[test]
fn default_does_not_execute_scripts() {
    let page = Page::from_html(
        "bridge:fixture",
        "<title>Safe default</title><script>document.title='bad';</script>",
    );
    assert_eq!(page.title, "Safe default");
}

#[test]
fn built_in_demo_runs_once_without_external_script_opt_in() {
    let mut page = Page::javascript_demo();
    assert_eq!(page.title, "Bridge JavaScript — independent engine");
    let nodes = page.document.nodes.len();
    page.run_experimental_scripts();
    assert_eq!(page.document.nodes.len(), nodes);
    assert_eq!(
        bridge_browser::normalize_address("bridge:javascript").unwrap(),
        "bridge:javascript"
    );
}

#[test]
fn page_reports_errors_and_stays_renderable() {
    let mut page = Page::from_html("bridge:fixture","<p>Visible</p><script>while(true){}</script><script src='/external.js'></script><script type='module'>bad</script>");
    page.run_experimental_scripts();
    assert!(page.warnings.iter().any(|s| s.contains("budget")));
    assert!(page.warnings.iter().any(|s| s.contains("external")));
    assert!(page.warnings.iter().any(|s| s.contains("modules")));
    assert!(page
        .layout(600.0, &Painter::new(FONT, BOLD_FONT).unwrap())
        .height
        .is_finite());
}
