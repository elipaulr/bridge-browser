# Bridge 0.1 — Static-page engine preview

This prerelease establishes an independent Rust HTML/DOM/CSS/layout/display-list/
software-rendering pipeline inside a native desktop window. No existing browser
engine or JavaScript engine is embedded. The welcome page is rendered by Bridge.

27 automated tests pass, strict Clippy and formatting checks pass, and native
Linux controls, HTTP/HTTPS rendering and certificate rejection have been tested.
The attached Windows x64 executable is cross-compiled and unsigned. It has **not**
been runtime-tested on Windows 11. The source archive includes the Cargo
workspace, architecture, test evidence, fixtures, CI configuration and third-party
notices. GitHub CI is not enabled: workflow permission is pending. The published
repository retains the configuration at docs/engine-ci.yml for later activation.

**Trusted static test pages only.** JavaScript, forms, flex/grid, persistent
storage, cookies, sandboxing and site/process isolation are not implemented.
HTTP/TLS transport uses disclosed general-purpose libraries. Complex websites
will render incompletely and arbitrary untrusted browsing is unsafe.

Controls: Ctrl+L to edit the address, Enter to navigate, F5 to reload; toolbar
back/forward/home, clickable links, mouse-wheel and PageUp/PageDown scrolling.
Only HTTP/HTTPS and bridge:welcome are accepted. There is one tab and no search
provider, download manager, clipboard editing or fragment-anchor navigation.

Next work: Windows-native validation, HTML tree-construction correctness,
whitespace/shaping, global resource budgets/cancellation, and OS isolation before
the independently implemented JavaScript runtime.

See MILESTONE-001.md, COMPATIBILITY.md and SECURITY.md in the source archive.
