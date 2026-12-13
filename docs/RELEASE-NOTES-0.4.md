# Bridge 0.4 — Welcome and security foundation

This is an independently implemented browser-engine development milestone,
not the complete, production-secure or perfectly browsing browser.

## Added

- Guided welcome: trusted content, native counter demo and security review.
- Built-in offline bridge:security page and startup/security documentation.
- Strict exact document MIME handling; linked CSS and image MIME checks.
- Bounded resource fetches, 12 MiB page-body accounting, 256 KiB sheets and
  64 MiB retained decoded-image storage.
- Conservative CSP guard: any enforcing response header/meta blocks every
  script and handler, even with experimental scripts requested.
- Fixed chrome security prefix, HTTP/HTTPS/failed-load distinction and
  control/direction-override filtering in titles.

## Evidence and packages

76 automated engine and security tests pass, alongside formatting and strict Clippy checks.
Linux native welcome/security/navigation/click checks, TLS certificate rejection,
and vendored offline checks are recorded under docs/evidence/0.4. Windows is an
unsigned cross-compiled executable, not runtime-tested on Windows 11.

Windows/Linux compact executable ZIPs, exact source, a genuine 100 MB+ offline
dependency/source kit and SHA-256 checksums accompany this release. Compiler
toolchains and OS libraries are prerequisites, not bundled. No padding is used.
GitHub CI remains inactive; workflow authorization is not available.

## Not ready for arbitrary browsing

No incumbent browser or JavaScript engine is used. HTTP/TLS, windows, fonts and
image libraries are disclosed infrastructure. CSP guarding is deliberately
restrictive, not full CSP. No OS sandbox, site isolation, full ECMAScript,
modern forms/layout/APIs, persistent storage, tabs or complete accessibility.
Resource quotas do not impose a global CPU/memory ceiling or isolate crashes.

Use trusted test content only. Do not use for sign-in, banking or email.
