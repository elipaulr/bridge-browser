# Bridge Engine architecture — ADR baseline 0.1

The baseline below records the original 0.1 decisions. Version 0.2 adds a real
independent JavaScript lexer/parser/interpreter and explicit opt-in DOM bindings;
see JAVASCRIPT.md and MILESTONE-002.md. Process isolation and traced GC are still
unimplemented. Statements about JavaScript absence below describe the 0.1 baseline.

Version 0.3 retains the independent interpreter in each loaded Page. Native mouse
coordinates enter Bridge layout hit testing, then bounded click dispatch, DOM
mutation, style recomputation and framebuffer reflow. Same-origin external script
loading is explicitly opt-in. See MILESTONE-003.md for validation and limitations.

Version 0.4 adds page-resource accounting, exact MIME checks and conservative
script blocking on enforcing CSP header/meta declarations. Built-in security
guidance and fixed chrome status describe current restrictions without implying
OS sandboxing. See SECURITY-CONFIGURATION.md and MILESTONE-004.md.

## Scope and trust boundary

Build an independent engine ecosystem incrementally. The delivered milestone
is a static-page renderer and native desktop browser. The execution path is:

```text
Native input → navigation worker → HTTP/TLS infrastructure → UTF-8 source
  → Bridge tokenizer → arena DOM → Bridge CSS parser/matcher/cascade
  → computed style array → measured block/inline layout → display list
  → Bridge software compositor → framebuffer → native window
```

The welcome page takes exactly the same parser/style/layout/painting path as
downloaded HTML. It is not an HTML page rendered by the host browser. Headless
snapshots use the same framebuffer pipeline as the desktop window.

## Workspace contracts

| Crate | Owns | Output / boundary |
| --- | --- | --- |
| bridge-dom | Arena nodes, attributes, relationships and safe tree mutation | Document / NodeId |
| bridge-html | Stateful tokenization, entities and initial tree building | Document |
| bridge-css | CSS tokens, rules, declarations, selector matching and cascade | One Style per DOM node |
| bridge-layout | Block/inline cursor layout, box geometry and hit testing | DisplayList / Command |
| bridge-rendering | Glyph/image pixels, clipping, blending and PNG export | RGB framebuffer |
| bridge-networking | URL policy, bounded requests, redirects and TLS client | Response / bytes / final URL |
| bridge-browser | Page assembly, embedded assets, worker and native controls | Native app / snapshots |

Dependencies flow toward lower-level contracts. Layout receives an abstract
`TextMeasure` service; it does not import the painter. Rendering consumes layout
commands and supplies the font-backed measure implementation. DOM has no network
or presentation dependency. No dependency cycle is permitted.

## Technology decisions

**ADR-001: Rust and Cargo workspace.** Rust provides memory-safe engine code,
cross-target compilation, reproducible lockfiles and small testable libraries.
No Bridge crate contains an `unsafe` block. Transitive native libraries remain
outside this guarantee and must still be audited.

**ADR-002: Native framebuffer shell, not a TypeScript/webview shell.** `minifb`
creates a platform window and handles input. Bridge draws every content and
chrome pixel. This avoids a hidden incumbent engine and a bootstrap dependency
on the not-yet-built JavaScript runtime. The 0.1 shell is intentionally one tab.

**ADR-003: Independent software renderer first.** A readable display list and
software framebuffer establish deterministic visual fixtures. `fontdue` supplies
general-purpose glyph rasterization, `image` decodes PNG/JPEG; neither supplies
HTML layout. GPU compositing is a later backend, not a prerequisite.

**ADR-004: Infrastructure HTTP/TLS first.** `reqwest`, `rustls` and `url` supply
well-maintained transport, certificate validation, compression and URL handling.
Bridge owns request policy and navigation. HTTP/1.1 framing, HTTP/2 transport,
DNS, TLS and pooling are library implementations in 0.1. An independent protocol
adapter can replace these behind `Network` later; there is no HTTP/3 claim.

**ADR-005: Arena DOM and parallel style array.** Node indices simplify ownership
and deterministic traversal. Reparenting rejects cycles. Detached nodes and
stable generations are deferred. Style computation traverses parents before
children independently of arena indices, including after valid reparenting.

**ADR-006: No executable content or persistence.** Script elements are parsed as
raw text and are not executed. No JS engine, event dispatch, cookie store,
IndexedDB, password handling, storage crate or extension host is faked. These
will be introduced only with tested implementation and security boundaries.

**ADR-007: One bounded navigation worker.** The UI uses a bounded request channel
and permits one in-flight navigation. The worker fetches the document and bounded
same-origin resources; painting/input stay on the native thread. There is no
progressive document delivery, cancellation or parallel subresource scheduling.

## Pipeline mechanics

HTML tokenization advances by UTF-8-safe boundaries and understands quoted and
unquoted attributes, comments, common/numeric entities and raw text. The tree
builder maintains an open-element stack and limited paragraph/list recovery.
It stops at 100,000 nodes and bounds stack depth to 256. It is not the HTML5
insertion-mode algorithm; malformed documents can produce a different tree.

CSS parsing preserves quoted semicolons/braces and skips unsupported at-rules.
Matching supports compound type/ID/class selectors and descendant chains.
Cascade priority is importance, inline status, specificity and source order.
Supported text properties inherit. Unsupported values are ignored.

Layout flows blocks vertically and words horizontally with font advance metrics.
Background boxes precede children in the display list. Image dimensions can
come from attributes, CSS or decoded pixels. Layout re-runs when the window
size changes; scrolling translates the display list without reparsing.

Painting blends glyph/image alpha into RGB pixels, clips to the content viewport,
scales images with nearest-neighbor sampling and draws link underlines. Browser
chrome is painted separately. The bundled original mark uses two bridge spans;
the shell uses slate/white and muted cyan with DejaVu Sans regular/bold.

## Future process architecture

Before untrusted-content support, split the application into a browser supervisor,
a restricted network broker and per-site renderer workers. A renderer must
receive data through typed IPC and must not access sockets, credentials or files.
Windows restricted tokens/job objects and Linux namespaces/seccomp require
target-specific enforcement tests. Native input and address/security indicators
must stay outside the renderer process. This design is planned, not implemented.

Future JavaScript uses an independently authored lexer, parser, AST/interpreter
and traced heap; no V8, JavaScriptCore or SpiderMonkey. DOM bindings and task/
microtask queues follow only after same-origin and permissions enforcement.
GPU backends consume existing display-list contracts. Storage uses partitioned
per-origin quotas behind a separate broker rather than direct renderer file IO.
