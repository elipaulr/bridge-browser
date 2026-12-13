# M001 — First usable static-page Bridge prototype

Date: 2026-12-14. Version: 0.1.0. This is a development milestone.

## Delivered implementation

Seven Rust crates contain functional code: DOM, HTML, CSS, layout, rendering,
networking and the native browser. The browser renders its embedded page and
trusted HTTP/HTTPS pages with headings, text, links, backgrounds and PNG/JPEG
images through its own parsing/style/layout/display-list/software-pixel pipeline.
Native controls support address entry, back/forward/reload/home and scrolling.
No incumbent browser engine or browser JavaScript runtime is embedded.

Architecture, decision records, security policy, roadmap, compatibility matrix,
specification references, contribution guide, changelog and CI configuration are
included. Fonts, original artwork, mark and third-party notices are packaged.

## Tests performed and results

| Verification | Result | Notes |
| --- | --- | --- |
| Cargo workspace tests | PASS — 27 tests | 0 failures, ignored or filtered cases |
| DOM tests | PASS — 1 | Cycle-safe reparenting and text traversal |
| HTML tests | PASS — 6 | Attributes/entities/raw text/recovery/depth/512-input malformed Unicode corpus |
| CSS tests | PASS — 5 | Parsing, selectors/cascade/inheritance and reparented-DOM ordering |
| Layout tests | PASS — 2 | Wrapping, hidden content and link bounds |
| Rendering tests | PASS — 2 | Clipping/alpha blending and invalid-image rejection |
| Networking tests | PASS — 3 | Local HTTP redirect/body, URL policy and oversized response |
| Browser library tests | PASS — 4 | Welcome pipeline, address policy, history and safe error text |
| Integration tests | PASS — 4 | HTTP→CSS/image→pixels, cross-origin redirect denial, malformed pages, deterministic reflow/pixels |
| rustfmt check | PASS | Whole workspace |
| Strict Clippy | PASS | All workspace targets, warnings denied |
| Native Linux window smoke | PASS | 12 rendered/presented frames |
| Native UI controls | PASS | X11 input: Ctrl+L, address, link click, back, forward, F5, home |
| Real HTTPS document | PASS | Certificate-verified example.com page rendered to PNG |
| Untrusted TLS certificate | PASS — rejected | Local self-signed HTTPS fixture produces no rendered page |
| Windows x64 release cross-build | PASS | x86_64-pc-windows-gnu PE executable, no non-system DLL imports observed |
| Windows 11 native runtime | NOT RUN | Linux build host; cross-linking is not runtime validation |
| GitHub CI | NOT RUN | Configuration retained; workflow permission is pending, so CI is not enabled |
| WPT / Test262 | NOT RUN | No standards conformance score claimed |
| Security audit / fuzzing campaign | NOT RUN | Small deterministic corpus is not full fuzzing |

Raw command evidence is included in `docs/evidence/`. The initial UI harness
needed visible-window discovery and key-hold timing adjustments; the corrected
harness passes. There is no claim that this replaces comprehensive GUI testing.

## Reproducible microbenchmarks

`bridge-browser/examples/benchmark.rs` measures the embedded 1,616-byte welcome
page in a shared Linux environment, release profile, viewport 1100×850, warm
glyph-cache painting. These single-run mean times are **not** peer comparisons,
production performance guarantees, cold startup timings or measured memory use.

| Stage | Iterations | Mean microseconds |
| --- | --- | --- |
| HTML parse | 200 | 14.58 |
| DOM text traversal | 1000 | 0.58 |
| CSS parse | 500 | 5.44 |
| CSS style computation | 200 | 14.44 |
| Layout | 200 | 14.98 |
| Software paint | 100 | 1952.07 |

See the raw benchmark log and toolchain evidence. No network, JavaScript,
startup, memory, energy or incumbent-browser benchmark is fabricated.

## Known bugs and limitations

- Tree construction is not the HTML5 insertion-mode algorithm; malformed tables,
  formatting elements and implied document structure are unsupported.
- Inline text-fragment whitespace is approximate, long unbroken words can
  overflow, margins do not collapse, and complex scripts/fonts are not shaped.
- CSS supports a limited selector/property/value subset. No flex/grid/media
  queries/positioning/transitions or external webfont loading.
- Only one tab, no fragment anchors, clipboard editing, forms, downloads manager,
  bookmarks, profiles, session restore or persistent history.
- JavaScript, storage, browser APIs, cookies, cache, sandboxing, site/process
  isolation, CSP/CORS conformance and phishing protection are not implemented.
- Only UTF-8 documents, PNG/JPEG images and conservative same-origin resources.
  At most eight stylesheet candidates and sixteen image candidates are loaded.
- HTTP/TLS framing and transport are disclosed infrastructure libraries, not
  independently authored Bridge implementations. There is no HTTP/3.
- Global CPU/memory budgets, navigation cancellation and full accessibility are
  absent. Arbitrary untrusted browsing is unsafe.
- Windows executable is unsigned and cross-compiled, not a tested installer,
  Windows-native validated release, updater or crash-reporting product.

## Files and next objectives

Source lives under `bridge-engine/{dom,html,css,layout,rendering,networking}` and
`bridge-browser/{src,assets,tests,examples}`. Additional deliverables are under
`docs/`, `tools/`, `tests/fixtures/` and `.cargo/`. The repository retains the
inactive CI configuration at `docs/engine-ci.yml`; the source archive also
includes its activatable `.github/workflows/ci.yml` copy.

Next: Windows-native validation, selected HTML/WPT tree-construction cases,
whitespace/shaping correctness, resource budgets and cancellation, then process
isolation and sandboxing before any independently implemented JavaScript runtime.
See ROADMAP.md for acceptance criteria.

## Repository provenance

The tested source is published at https://github.com/elipaulr/bridge-browser
on `main`, with `feature/milestone-evidence` used for final publication evidence.
`docs/PROVENANCE.json` records the tested-source baseline. The source-download
delivery manifest records the final published commit and release reference.
Repository creation and source push succeeded; GitHub refused active workflow
publication without its additional permission. The configuration is retained
without activation rather than silently claiming that CI has run.
