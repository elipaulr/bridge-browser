# Security boundary and threat model

## Current posture

**Trusted test pages only.** The parser, network worker, image decoder and browser
chrome share one process. Rust memory safety does not create a security sandbox.
Malicious markup can cause denial of service or exploit infrastructure bugs.
Do not use this version for email, banking, authentication or arbitrary browsing.

## Implemented defenses

- Only HTTP/HTTPS network URLs; reject embedded URL credentials and executable
  schemes. Local files are accessible only through the explicit developer CLI.
- Standard TLS certificate validation is enabled; no insecure bypass exists.
- Five-redirect ceiling and no HTTPS-to-HTTP downgrade in document navigation.
- Same-origin-only subresources, including every resource redirect. This is a
  deliberately restrictive prototype policy, **not a CORS implementation**.
- Response/decompressed-body cap: 4 MiB; connect and request timeouts.
- Strict MIME checks before document, stylesheet and image interpretation.
- Per-page body accounting of 12 MiB; 256 KiB per linked stylesheet; 64 MiB
  retained decoded-image storage. Failed fetches conservatively reserve their
  request allowance. Limits cover retained bodies, not headers, TCP bytes or
  transient decoder allocations, and do not replace a global resource budget.
- Any enforcing CSP header or CSP meta declaration blocks all page scripts and
  click handlers, including when experimental JavaScript is requested. This is
  a restrictive guard, not a CSP implementation. No non-script CSP directives,
  source lists, nonce/hash semantics or policy reports are implemented.
- Offline built-in security page; fixed chrome security labels; control/bidi
  override filtering in chrome titles. This is not complete phishing protection.
- HTML arena cap: 100,000 nodes; parser and layout depth caps: 256.
- Image decoder caps: 4096×4096 and 64 MiB decoder allocation per image;
  at most 16 image candidates and eight linked stylesheet candidates.
- Bounded request queue and no parallel unbounded navigation spawning.
- Scripts are disabled by default. The opt-in Bridge interpreter has its own
  parser/instruction/string/scope/node/listener bounds and no socket/filesystem/timer APIs;
  it is **not a sandbox**. Enabled external scripts are same-origin only, bounded,
  UTF-8 and JavaScript-MIME checked. Click callbacks use the same lifetime budget.
  Only trusted test content should be used; default website scripts stay disabled.
- No native extensions, downloads execution, cookies, persistent
  credentials, permissions, or automatic update code.
- Error strings are escaped before being passed to the HTML parser.

## Important residual risks

- Limits are not a global memory or CPU budget. Combined resources, CSS matching,
  display-list size, glyph caches and decoded-image storage can consume substantial
  memory/time. A hostile page can still freeze, exhaust, or crash the application.
- Renderer code shares privileges with the desktop application. There is no
  OS sandbox, site isolation, IPC boundary or crash containment.
- User-entered URLs can access local/private network hosts. There is no DNS
  rebinding or private-network-access policy; local HTTP fixture tests use this.
- There is no full CSP, CORS, mixed-content standard implementation, safe-browsing
  service, HSTS database, permissions model or audited same-origin DOM policy.
- TLS is verified using the infrastructure library's trusted roots. Certificate
  UI, revocation guarantees and system enterprise-root support are not provided.
- No persistent history/cookies means session state is ephemeral, but this is
  **not** a private-browsing security promise. Network traffic is observable and
  the configured system proxy behavior follows the HTTP infrastructure defaults.
- Resources currently load sequentially; cancelling or interrupting a hung
  navigation is not implemented beyond request timeouts and closing the window.

## Promotion gates

Before any public beta: process split, real OS sandbox enforcement tests,
origin/permission policy, resource quotas and cancellation, adversarial/fuzz
coverage, dependency vulnerability audit, crash containment, Windows runtime
testing, and a private vulnerability-reporting channel. Before script support:
an origin-aware DOM, event-loop model and interpreter quotas must exist.

No production security guarantee is made by this milestone.
