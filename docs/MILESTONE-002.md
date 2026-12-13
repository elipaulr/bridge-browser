# M002 — Independent JavaScript foundation

Version 0.2.0 adds a functional Bridge-authored JavaScript lexer, parser, AST
interpreter and constrained DOM bindings. No existing browser or JavaScript
engine is used. This is not a complete-browser release.

## Implemented

- Primitive expressions, lexical bindings, named functions and captured closures.
- Bounded branches/loops/recursion and tested syntax/resource error handling.
- DOM query, text/attribute mutation, element construction/append and title update.
- Explicit opt-in execution in the actual native and headless browser pipelines.
- Reflow and painting after script-driven DOM changes; visible scripted fixture.
- Per-page shared instruction/source/string/scope budgets and disabled defaults.

## Verification

46 automated tests pass: the original 27 plus 15 interpreter tests and four
script/browser integration tests. Strict Clippy and formatting checks pass.
Interpreter tests cover closure capture, arithmetic/branches/loops, short circuit,
Unicode strings, malformed syntax, infinite loops, recursion, token/parser depth,
scope/text/node budgets, detached queries, DOM creation and cycle rejection.
Browser tests verify the scripted DOM reaches layout and scripts stay off by default.
The embedded `bridge:javascript` demo is trusted application content; it executes
once without enabling arbitrary page scripts and can be opened from the welcome page.

The fixture `tests/fixtures/javascript.html` displays three computed rows and
changes paragraph text/class and title using Bridge's own interpreter. It can
be rendered with the explicit trusted-content flag. Compile and native runtime
evidence accompany the release archives; Windows remains a cross-build, not
a Windows 11 runtime validation. No WPT/Test262 or security audit is claimed.

## Changed source

`bridge-engine/javascript/{Cargo.toml,src/lib.rs}`, `bridge-browser/src/{lib.rs,main.rs}`,
browser dependencies, workspace version/lockfile, scripted integration tests,
fixture, README, compatibility/security docs, changelog and this milestone report.

## Limitations and next objectives

Scripts remain opt-in and the browser remains unsafe for arbitrary browsing.
External scripts, events, timers, objects/prototypes, arrays, garbage collection,
modern ECMAScript APIs, forms, flex/grid, storage and OS sandboxing are absent.
Inline scripts run after document/resource loading, not at HTML parser checkpoints.
The runtime does not survive initial scripts, so no click handlers are supported.

Next: process isolation and resource broker, correct script scheduling/events,
traced heap/object model, selected Test262 cases and continued HTML/layout
correctness. Do not substitute an incumbent engine to increase apparent compatibility.
