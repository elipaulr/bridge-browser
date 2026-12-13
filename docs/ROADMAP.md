# Roadmap and acceptance criteria

No dates or completion percentages are promised.

## Delivered build milestones

The build reports MILESTONE-001 through MILESTONE-004 record working increments,
not completion of every acceptance gate below. Builds 0.2/0.3 add the independent
interpreter and persistent click interactions. Build 0.4 adds guided welcome,
offline security information, strict MIME handling, resource quotas and a
conservative script-blocking CSP guard. OS sandboxing, full CSP, standards
conformance and production-readiness gates remain open.

## M001 — Static-page foundation

Independent parsing/DOM/CSS/layout/painting, native window, verified HTTP/HTTPS,
text/headings/links/images, history and scrolling. Unit/integration tests and
Windows x64 development cross-build. GitHub publishing requires secure account
authorization. Exact evidence is in MILESTONE-001.md.

## M002 — Parsing and layout correctness

Introduce HTML insertion modes, implied document structure, table handling,
better malformed-markup recovery and the full named-entity data set. Add CSS
value parsing, fuller cascade/shorthand correctness, inline
whitespace continuity, margin collapse, shaping/fallback and fragment anchors.

Acceptance: curated standards fixtures, tree assertions and stable pixel tests;
explicit selected WPT import with a machine-readable pass/fail inventory.

## M003 — Isolation and resource broker

Create site-worker IPC, restricted network access, global memory/CPU budgets,
resource cancellation and target-specific OS sandboxes. Define origin, Fetch,
mixed-content, CSP and permissions behavior before enabling executable content.

Acceptance: hostile-fixture tests, blocked-socket/file-access tests, worker crash
containment, certificate rejection tests and a security review.

## M004 — Independent JavaScript foundation

Introduce Bridge's own lexer, parser, AST interpreter, lexical scopes,
primitive values, objects, closures and traced garbage collection. Add an
event loop and origin-aware DOM bindings incrementally.

Acceptance: supported-language matrix, interpreter quota tests and selected
Test262 cases. No external browser JavaScript runtime may be substituted.

## M005 — Modern static web and browser state

Flexbox, grid, positioning, intrinsic sizing, image formats, forms, tab state,
partitioned cookies/cache/storage and bookmarks. Add HTTP/2 coverage; decide on
an HTTP/3 infrastructure adapter with documented licensing/security review.

Acceptance: curated real-site fixtures, persistent-state migration tests,
per-origin quota tests and meaningful benchmark measurements.

## M006 — APIs, optimization and beta

Promises, modules, Fetch, storage APIs and progressively selected browser APIs.
GPU composition behind the existing display-list contract. Profiling and
benchmarks only with published workloads, hardware and raw results.

Acceptance: expanded WPT/Test262 evidence, native Windows and Linux runtime
matrix, accessibility and input coverage, dependency audit and crash consent.

## M007 — Release engineering

Windows installer and portable package, signed updates, rollback, reproducible
release manifests, private vulnerability reporting, user-consented crash reports
and release notes. Future macOS/Android backends start with working slices, not
empty platform directories. Full web compatibility is not assumed at any stage.
