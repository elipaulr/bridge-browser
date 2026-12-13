# Third-party infrastructure

No dependency provides an embedded webview, HTML/CSS layout engine, or JavaScript
runtime. `Cargo.lock` records the exact resolved versions.

| Dependency | Role | License family |
| --- | --- | --- |
| minifb | Native window, input and framebuffer presentation | MIT / Apache-2.0 |
| fontdue | Glyph metrics and glyph rasterization | MIT / Apache-2.0 |
| image | PNG/JPEG decoding, RGBA storage and snapshot encoding | MIT / Apache-2.0 |
| reqwest | General-purpose HTTP client infrastructure | MIT / Apache-2.0 |
| rustls (transitive) | Certificate-verified TLS | Apache-2.0 / ISC / MIT |
| ring (transitive) | Cryptographic primitives | Multiple permissive notices |
| url | WHATWG-style URL parsing and relative resolution | MIT / Apache-2.0 |
| DejaVu Sans | Embedded regular/bold typefaces | Bitstream Vera font license |

The fonts are unmodified; their filenames are project-local aliases, not claims
of a new typeface. The complete supplied font notice accompanies both source
and portable binaries. Bridge's own parser, DOM, CSS matching, cascade, layout,
display lists, frame composition and browser navigation logic are independent.

Published binary distributions must carry third-party license texts generated
from the locked dependency graph. The delivery includes the locally available
registry notices under `third-party-licenses/`; verify this inventory for any
new target, dependency update, or installer release.
