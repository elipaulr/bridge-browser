# Bridge 0.3 — Interactive independent-engine preview

This release adds real interaction to Bridge's own JavaScript/DOM/rendering
pipeline. It does **not** complete the browser or make arbitrary websites safe.

## New functionality

- Retained interpreter state and lexical closures across native clicks.
- `addEventListener('click', function)` and bounded `onclick` source handlers.
- DOM hit testing, ancestor-path dispatch, text/title mutation and reflow.
- Opt-in same-origin external scripts with MIME/UTF-8/source-budget checks.
- Built-in trusted demo with clickable counter/reset buttons. Open the welcome
  page's JavaScript demo link; arbitrary website scripts remain disabled.

## Downloads

- Windows x64 executable package: unsigned cross-build, **not tested on Windows 11**.
- Linux x64 executable package: tested in the native X11 development environment;
  requires glibc 2.34+ and libX11/libXcursor.
- Source archive: exact tracked source, tests, evidence and documentation.
- Full offline development kit: 100 MB+ TAR of actual dependency sources, source
  and platform binaries, without padding. Vendor content is for offline rebuilding,
  not required to run the executable. Rust/toolchains/system libraries are not
  included. This large kit does **not** establish feature or security completeness.
- SHA-256 checksums for all archives.

## Evidence and limitations

56 automated tests pass; formatting and strict Clippy pass. Tests cover click
state, listener/depth/instruction limits, external/inline order, JavaScript MIME,
disabled-script nonfetch, cross-origin rejection, and existing engine behavior.
Native click, window and offline-kit validation evidence is included in the
release packages. Windows remains a cross-compile, not runtime validation.

No existing browser engine or JavaScript runtime is used. HTTP/TLS infrastructure
remains disclosed general-purpose libraries. Full ECMAScript, objects/arrays,
promises/modules, forms, flex/grid, cookies/storage, tabs, accessibility and
OS sandbox/site isolation remain unfinished. The click implementation is not
the full DOM event model; it has no event object, capture or cancellation.

**Trusted test content only.** No perfect-browsing or production-security claim.
GitHub CI remains inactive pending workflow permission. See JAVASCRIPT.md,
COMPATIBILITY.md and SECURITY.md for exact scope and remaining risks.
