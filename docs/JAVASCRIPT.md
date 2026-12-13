# Bridge JavaScript — independent implementation, 0.4

Version 0.4 adds a conservative CSP guard. Any enforcing CSP response header or
CSP meta declaration blocks all page script loading/execution and click handlers,
even with the developer flag enabled. No runtime is created for a guarded page.
This is intentionally stricter than CSP and is not full CSP support. Report-only
headers do not enforce or send reports. See SECURITY-CONFIGURATION.md.

This crate imports **only bridge-dom**. No V8, JavaScriptCore, SpiderMonkey, Boa,
QuickJS, Deno or another JavaScript runtime is involved. Rust's standard library
supplies strings, maps, numbers and reference-counted immutable AST function data.

## Implementation

Source passes through Bridge's own UTF-8-aware lexer, recursive-descent statement
parser and precedence-based expression parser to a Bridge AST. The interpreter
evaluates that AST using a lexical environment arena. Function values reference
an arena entry containing their immutable body and captured environment index.
This supports closures without reference-counted scope cycles. The entire arena
is released when the page is dropped. **There is no tracing garbage
collector or long-lived event-loop runtime yet.** Dead scopes accumulate only up
to the configured scope ceiling; reaching that ceiling stops execution.

Supported: decimal/exponent numbers, strings and selected escapes, booleans,
null/undefined, `let`/`const`, named function declarations, arguments/returns,
lexical closures, blocks, `if`/`else`, `while`, assignments, arithmetic,
strict equality, primitive comparisons and short-circuit `&&`/`||`.
`String`, `Number`, console logging and abs/floor/ceil/round/min/max are included.

DOM: `document.getElementById`, simple tag/#id/.class `querySelector`,
`createElement`, `body`, `title`, element `textContent`, `id`, `className`,
`tagName`, `getAttribute`, `setAttribute` and `appendChild`. Queries walk only
the connected tree. Append rejects cycles. Text assignment detaches old children;
arena nodes are retained until the page is dropped. New inline styles/attributes
participate in a fresh computed-style pass. Newly created style sheets or images
are not reloaded/reparsed automatically. The runtime remains attached to the
page for click dispatch. Immutable function bodies use thread-safe reference
counting so a loaded page can safely cross the navigation-worker channel.

## Execution policy

`--enable-experimental-js` explicitly enables trusted inline scripts for the
current native or headless browser run. Without it, scripts do not execute.
Exception: the application-authored embedded `bridge:javascript` demonstration
runs its own fixed script once. A welcome-page link opens it without enabling
external page scripts. This does not give websites an executable scheme or an
ability to replace the embedded source. Repeated execution requests are ignored
for the same page instance.
The same flag is honored by asynchronous navigation workers. A script error is
reported in page warnings and rendering continues; mutations before an error
are not rolled back. Console messages are included in the same warning stream.

Scripts run in DOM order **after** the complete document and original same-origin
resources have loaded. Enabled external scripts are fetched only from the same
origin, including redirects, and require a JavaScript MIME type and UTF-8 source.
Their source counts against the page budget. Disabled scripts are not downloaded.
This is not HTML parser-blocking script scheduling. Modules are skipped with
warnings. Non-JavaScript data script types are skipped. No timers, script network
APIs or JavaScript workers are exposed.

## Constrained click dispatch

Element `addEventListener('click', namedBridgeFunction)` and `onclick` source
attributes run using the same retained lexical environments as initial scripts.
Bridge's layout hit regions identify the clicked DOM node. Native click dispatch
snapshots its connected ancestor path, invokes handlers and callbacks, then
recomputes styles/layout and updates the native window title. Detached nodes do
not receive callbacks. The embedded demo counter uses a listener; reset uses
an onclick attribute.

There are at most 64 listeners per page; duplicate node/function registrations
are ignored. Only click is supported. No event object, capture, preventDefault,
stopPropagation, removeEventListener, event queue, pointer/keyboard events or
standard callback `this` semantics are implemented. Attribute handlers run before
listeners at each node, not standard registration ordering. Anchor navigation
cannot be cancelled. Handler errors stop the remaining path and are reported;
already-completed mutations remain visible. Handler source is limited to 16 KiB.
The instruction/scope/text budgets apply over the **entire page lifetime**, not
reset on every click. Eventually exhausting them disables useful execution;
this is conservative prototype behavior, not a production scheduling policy.

## Limits

- 128 KiB total page script source, at most 16 script elements.
- 20,000 tokens per parsed script; parser/evaluation depth and expression chains
  bounded at 64; 32 parameters/arguments maximum.
- 50,000 interpreter instruction ticks shared across the page's scripts.
- 2,048 scope arena entries, 100,000 total DOM arena nodes.
- 64 KiB per string; 1 MiB cumulative retained string accounting for bindings,
  argument storage, DOM mutations and retained console output. Reassignments
  consume the budget conservatively rather than reclaiming it.
- At most 32 retained console lines. Decode/token/temporary-value allocations
  remain separate; these limits are not a proven whole-process memory quota.

Limits stop loops, recursion and runaway retained-text growth in tests, but they
do not provide OS isolation or a security audit. Original document parsing,
networking, images and rendering still have the residual risks in SECURITY.md.

## Explicit deviations

No full identifier/Unicode grammar, automatic semicolon insertion, `var`,
hoisting/temporal-dead-zone semantics, prototypes/objects/arrays, computed member
access, arrow/function expressions, `this`, exceptions, classes, RegExp, BigInt,
modules, async/await, promises, event loop or the full browser event model.
Loose equality is rejected rather than approximated. Some numeric edge cases,
string ordering and negative-zero behavior differ from ECMAScript. Unicode
surrogate string escapes are rejected. Functions are declared sequentially,
not hoisted. Extra syntax produces explicit parser/runtime errors.

There is no Test262/WPT score. This is an independently written foundation for
future compatibility work, **not a complete JavaScript engine or everyday browser**.
