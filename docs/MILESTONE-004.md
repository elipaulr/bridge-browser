# Milestone 004 — welcome and security foundation

This delivered build milestone is not completion of the roadmap's broader
standards/security gates. It extends Bridge's own engine without importing an
incumbent rendering engine or JavaScript runtime.

## Delivered behavior

The embedded welcome page now guides users through trusted-content testing,
native counter/reset interaction, and offline security guidance. bridge:security
describes implemented defenses and missing protections. The native shell keeps
security state separate from page titles and hover/status messages.

Main documents use exact supported MIME types. Linked sheets and images are MIME
checked before interpretation. Resource fetches accept a per-request allowance;
the page accounts for 12 MiB of body transfer and 64 MiB of retained decoded
images. CSS fetches are capped at 256 KiB. Existing candidate, response, node,
depth and interpreter limits remain in effect. Failed requests reserve their
allowance conservatively. These limits are not a process sandbox or global
memory/CPU/wall-clock deadline.

Any enforcing CSP header/meta declaration blocks all scripts and click handlers,
including external requests and re-execution attempts. This guard does not parse
CSP source lists, nonces or hashes, and does not enforce non-script directives.
Report-only headers do not enforce or send reports. It intentionally sacrifices
compatibility instead of treating an unsupported CSP policy as unrestricted.

## Validation

Raw build, automated test, strict Clippy, formatting, native-window and TLS logs
accompany the source and runtime distributions under docs/evidence/0.4. Tests
exercise MIME prefix tricks/missing types/case normalization, inert plain text,
CSP header/meta/click and nonfetch behavior, report-only distinction, stylesheet
and image checks, per-response/chunked limits, cumulative transfer/image quotas,
redirect origin policy and independent browser/engine functionality.

Windows is only cross-compiled, not runtime-tested on Windows 11. Package hashes,
relative offline Cargo configuration and archive extraction must also validate
before publishing. No dependency vulnerability/security audit is claimed.

## Next readiness gates — still open

- Process split and target-specific OS sandbox with hostile-content tests.
- Cancellable brokered networking, DNS/private-network and origin permissions.
- Full CSP/Fetch/CORS policy semantics and overall CPU/memory accounting.
- Standards fixtures/WPT coverage for HTML, CSS, layout and browser APIs.
- Full independent JavaScript runtime, GC, event loop and language semantics.
- Forms, storage, tabs, accessibility, Windows runtime testing and signed delivery.

Until these are implemented and reviewed, Bridge is up and running as a trusted
development preview, not ready for arbitrary, sensitive or perfectly compatible
browsing. See SECURITY.md and COMPATIBILITY.md for current scope.
