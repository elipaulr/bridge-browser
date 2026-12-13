# Contributing

Use a focused feature branch. Every engine feature must include unit tests,
an integration fixture where applicable, and an explicit compatibility-matrix
update. Never substitute a webview or an existing browser/JavaScript engine.

Before proposing a change, run `cargo fmt --all -- --check`,
`cargo test --workspace --locked`, and
`cargo clippy --workspace --all-targets --locked -- -D warnings`.
Native-window changes also require a smoke run and visual inspection.
Protocol changes require deterministic localhost tests and verified-TLS checks.

Use clear commits describing behavior, e.g. `html: recover nested paragraph tags`.
Prefer separate pull requests for HTML, CSS, layout, painting, and navigation
changes. Describe known deviations rather than advertising full HTML5 support.

Do not add empty modules, unsafe code without a documented safety argument,
credentials, build products, or claims of unmeasured benchmark superiority.
New dependencies need a license/security review and an architecture decision.
