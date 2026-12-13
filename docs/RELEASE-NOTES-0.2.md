# Bridge 0.2 — Independent JavaScript foundation

Bridge now has a genuinely Bridge-authored JavaScript tokenizer, parser and
bounded AST interpreter. The interpreter crate depends only on Bridge DOM; no
existing browser engine or JavaScript runtime is used.

This continues development toward an independent browser. It is **not a complete
browser or modern-site-compatible release**. Security isolation is not implemented.

## Try the new engine

Launch the platform executable and click **See Bridge's own JavaScript interpreter
in action** on the welcome page. The embedded application-authored demo computes
three rows using functions, closures and a loop, changes text/class/title through
Bridge DOM, then renders the changed tree through Bridge's own pipeline.
This fixed trusted demo does not enable arbitrary website scripts.

For trusted developer fixtures only, `--enable-experimental-js` enables initial
inline page scripts. They remain disabled by default for external websites.
No event handlers, external scripts, modules, arrays/objects, promises, GC or
full ECMAScript APIs are implemented. The interpreter does not expose file or
network APIs and has tested execution/source/scope/text/node limits; it is not
an OS sandbox.

## Evidence and platform status

- 46 automated tests pass; strict Clippy and formatting checks pass.
- Script-driven DOM changes reach actual Bridge layout and software painting.
- Linux native window smoke: 12 frames pass; TLS certificate rejection passes.
- Linux x64 release executable is runtime-tested in an X11 development environment.
- Windows x64 executable cross-compiles successfully, is unsigned, and has **not**
  been runtime-tested on Windows 11. There is no installer/updater.
- Source, Linux/Windows development packages, build manifests, evidence, licenses
  and SHA-256 checksums accompany the release.
- GitHub CI remains inactive pending workflow permission; configuration retained
  in docs/engine-ci.yml. No Test262/WPT or security-audit score is claimed.

**Trusted test content only.** Forms, flex/grid, persistent storage, cookies,
modern browser APIs, process isolation and sandboxing remain absent. HTTP/TLS
transport still uses disclosed general-purpose infrastructure libraries, not an
existing rendering or JavaScript engine.

Next: origin-aware process isolation and resource brokering, correct script/event
scheduling, traced heap/object model, and selected conformance tests while
continuing HTML/layout correctness work.
