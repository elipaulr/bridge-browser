# Bridge Browser

**An independent Rust browser-engine prototype. Version 0.4.0.**

Bridge tokenizes HTML, constructs its own DOM, parses CSS, computes styles,
lays out text and images, builds a display list, and rasterizes that list into
pixels inside a native desktop window. It does **not** embed Chromium, Blink,
WebKit, Gecko, Servo, Electron, CEF, or a webview. Version 0.2 adds Bridge's own
bounded JavaScript AST interpreter; it is disabled by default and only enabled
with `--enable-experimental-js` for trusted test content.

This is an **interactive independent-engine prototype**, not a standards-complete browser or
a safe replacement for a production browser. Only use trusted test content.
There is no process isolation, sandbox, cookie jar, credential store, or persistent
storage. See [security](docs/SECURITY.md) before using network navigation.

## Implemented

### Guided welcome and security foundation

The welcome page walks through trusted content, native interaction and the new
offline `bridge:security` page. Browser chrome keeps a fixed NOT SANDBOXED label,
distinguishes HTTP/HTTPS/built-in/failed navigation, and removes title controls
and direction overrides. HTTPS describes transport, not website safety.

Documents require exact supported MIME types; stylesheets require text/css and
images require image/png or image/jpeg. Page loads account for at most 12 MiB of
body transfer, 256 KiB per linked stylesheet, and 64 MiB of retained decoded
images. Individual response and interpreter limits still apply. This is not a
global memory/CPU bound or a sandbox.

With experimental scripts enabled, any enforcing CSP response header or CSP
meta declaration blocks all inline/external scripts and click handlers. This is
a conservative fail-closed guard, not full CSP: source lists, nonces, hashes and
other directives are not implemented. Report-only policies do not enforce or
send reports. See [security configuration](docs/SECURITY-CONFIGURATION.md).

- HTML token stream, common/numeric entities, attributes, raw-text elements,
  comments, void elements and limited malformed-markup recovery.
- Arena DOM with parent/child relationships, text extraction, attribute mutation,
  and cycle-safe reparenting.
- CSS lexer/parser, type/class/ID/universal/descendant selectors, specificity,
  source order, inline declarations, `!important`, inherited text properties.
- Block boxes, simple inline word wrapping, measured font glyphs, margins,
  padding, explicit pixel/em/rem sizes, backgrounds and hidden elements.
- Independent display list, clipped software painting, glyph alpha blending,
  PNG/JPEG image decoding and scaling, link hit testing.
- Native resizable window, one tab, editable address bar, back/forward/reload/home,
  scrolling, keyboard navigation, asynchronous page loading and resource warnings.
- HTTP/HTTPS navigation with verified TLS, redirects, decompression and bounded
  responses. HTTP framing and TLS are currently general-purpose library services,
  **not independently implemented Bridge protocol stacks**.

### Bridge JavaScript and interactions

The independent `bridge-javascript` crate depends only on `bridge-dom`.
It implements its own lexer, recursive-descent/precedence parser, AST interpreter,
lexical scopes, functions/closures, `let`/`const`, arithmetic, comparisons,
short-circuit logic, `if`, `while`, strings and selected Math operations.
DOM bindings support text/attribute updates, element creation/append, basic
queries, title and constrained click listeners. The runtime now persists with
the page, so registered Bridge functions and onclick attributes can update the
DOM after native clicks. Opt-in external scripts load only from the same origin
with a JavaScript MIME type. Scripts run after document loading, not during HTML
parsing. Objects/arrays, promises, modules and the full DOM event model are not
implemented. This is **not** ECMAScript or modern-site compatibility.

The runtime has no filesystem, socket, timer, dynamic-evaluation or external
runtime bridge. Instruction, parser-depth, string, scope and node limits are
tested. There is still no OS sandbox. See [JavaScript scope and limits](docs/JAVASCRIPT.md).
Open the welcome page's **Open the trusted JavaScript counter demo**
link for the embedded trusted demo. No command-line switch is needed for that
fixed application-authored script; arbitrary website scripts remain disabled.
The demo's counter and reset buttons now dispatch actual native click callbacks.

### Full offline development kit

The release includes a separate 100 MB+ uncompressed TAR containing tracked
source, both native development executables, and actual locked Cargo dependency
sources with vendoring configuration. This is not padding or proof of browser
completeness. Vendored dependencies are for offline rebuilding and are **not
needed to launch the executable**. Rust, platform compilers and system runtime/
X11 libraries are not bundled; their prerequisites remain documented. The compact
Windows/Linux downloads are the appropriate packages for trying the browser.

## Development

Rust stable and Cargo are required. On Windows 11 x64 the native Rust MSVC
toolchain needs Visual Studio Build Tools with the C++ workload. On Linux,
the native window needs X11 development libraries. No Node.js or browser engine
is used. Fonts and the welcome-page artwork are embedded into the executable.

```sh
cargo test --workspace --locked
cargo run -p bridge-browser
cargo run -p bridge-browser -- --url https://example.com
cargo run -p bridge-browser -- --snapshot --output welcome.png
cargo run -p bridge-browser -- --render tests/fixtures/static.html --output fixture.png
cargo run -p bridge-browser -- --render tests/fixtures/javascript.html --enable-experimental-js --output javascript.png
cargo build --release -p bridge-browser
```

Commands here are maintainer instructions for a cloned repository, not a
requirement for viewing the delivered preview or downloading the packaged build.

### Controls

`Ctrl+L`: focus/select the address. `Enter`: navigate. `Escape`: cancel editing.
`F5`: reload. Mouse wheel / `PageUp` / `PageDown`: scroll. Click links to navigate.
Bare hostnames use HTTPS. Only HTTP/HTTPS and the built-in `bridge:welcome`,
`bridge:javascript` and `bridge:security` pages
are accepted. There is no search provider, clipboard editing, tab creation,
fragment scrolling, local-file navigation, or download execution.

### Windows x64 cross-build

For a Linux development host with MinGW-w64 installed:

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --release --locked -p bridge-browser --target x86_64-pc-windows-gnu
```

The produced executable is a Windows x64 development build. Successful
cross-linking is **not** evidence that it has been runtime-tested on Windows 11.
The CI configuration is retained as `docs/engine-ci.yml`. GitHub workflow
permission was not granted during publication, so CI is **not enabled** in the
published repository. An authorized maintainer can activate the configuration;
no active workflow is included or silently enabled by this release.

## Architecture and evidence

- [First run and platform requirements](docs/RUNNING.md)
- [Current security configuration](docs/SECURITY-CONFIGURATION.md)
- [Welcome and security milestone](docs/MILESTONE-004.md)

- [Architecture and technology decisions](docs/ARCHITECTURE.md)
- [Feature compatibility matrix](docs/COMPATIBILITY.md)
- [Security boundary and threat model](docs/SECURITY.md)
- [Specifications and deviations](docs/SPECIFICATIONS.md)
- [Roadmap and acceptance criteria](docs/ROADMAP.md)
- [Milestone test report](docs/MILESTONE-001.md)

The workspace contains no placeholder storage or platform crates. The JavaScript
crate contains real executable code and tests, not a third-party runtime wrapper.

## License

Bridge source: MIT. Bundled DejaVu fonts retain their original font license in
`bridge-browser/assets/FONT-LICENSE.txt`. Third-party infrastructure is disclosed
in [THIRD-PARTY.md](THIRD-PARTY.md). Artwork and the double-span Bridge mark were
created specifically for this prototype.
