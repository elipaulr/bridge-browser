# Milestone 003 — persistent interactions

Bridge 0.3 adds persistent script state and real native click dispatch without
using an incumbent browser or JavaScript engine. The trusted built-in demo runs
its counter/reset handlers through Bridge's interpreter and DOM implementation.

## Implemented

- Persistent lexical state and closures, shared immutable function ASTs.
- Bounded click listeners and inline onclick handlers; connected ancestor path.
- Layout node hit boxes, native mouse dispatch, DOM/title refresh and reflow.
- Opt-in same-origin external JavaScript, MIME/UTF-8/source-budget enforcement.
- Genuine vendored dependency distribution for registry-free development.

## Evidence

The release carries raw logs in docs/evidence/0.3. Automated tests cover persistent
state, click listener bounds, existing interpreter budgets, external-script order,
MIME rejection, no download when disabled and cross-origin script rejection.
Linux native-window tests exercise navigation and clickable counter/reset state.
TLS tests reject a self-signed certificate. Windows is only cross-compiled; it
has not been launched or validated on Windows 11.

## Not complete

This remains an independent-engine development preview, not a complete browser.
Full ECMAScript, the full DOM event model, forms, modern layout, cookies/storage,
tabs, accessibility, OS sandboxing and site isolation remain incomplete. Scripts
from arbitrary websites are disabled by default. Only use trusted test content.
The large offline kit contains real dependency sources rather than padding; its
size is not evidence of compatibility, security or perfect browsing.
