# Changelog

## 0.4.0 — 2026-12-14

- Guide welcome-page users through trusted demo and offline security guidance.
- Fix document MIME-prefix acceptance; require stylesheet and image MIME types.
- Add per-resource fetch limits, aggregate page-body and retained-image quotas.
- Block all scripts/handlers when enforcing CSP header/meta is present.
- Keep security status in chrome independent of page titles and hover text.
- Distinguish HTTP, HTTPS, built-in and failed loads; filter chrome title controls.
- Add security regressions and document limits without claiming browser readiness.

## 0.3.0 — 2026-12-14

- Retain Bridge interpreter state for bounded native click interactions.
- Implement click listeners and onclick source, DOM hit regions and reflow.
- Fetch explicitly enabled external scripts with same-origin/MIME/source limits.
- Add interactive counter/reset demo and native click regression tooling.
- Expand to 56 tests, including network/script order, disabled-fetch and click limits.
- Package a real offline source/dependency kit, not artificial binary padding.

## 0.2.0 — 2026-12-14

- Implement Bridge's own JavaScript tokenizer, parser and bounded AST interpreter.
- Add lexical functions/closures, primitive expressions and bounded control flow.
- Add DOM text/attribute/query/create/append/title bindings and scripted fixture.
- Wire explicit trusted-content execution into native and headless navigation.
- Keep scripts disabled by default; document missing events, language semantics,
  GC and sandboxing rather than claiming modern web compatibility.
- Expand unit/integration tests and rebuild native Linux/Windows x64 previews.

## 0.1.0 — 2026-12-14

- Introduce independent HTML, DOM, CSS, layout and software-rendering crates.
- Add verified HTTP/HTTPS loading using disclosed infrastructure libraries.
- Add a native, single-tab desktop prototype with history and scrolling.
- Embed the welcome page, fonts, original mark and artwork.
- Add deterministic tests, source fixtures and Linux/Windows CI configuration.
- Document unsupported features and the lack of sandboxing.

This is a development milestone, not a production or compatibility release.
