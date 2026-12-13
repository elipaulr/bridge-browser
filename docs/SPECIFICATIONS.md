# Specification references and deliberate deviations

Normative implementation targets:

- HTML Living Standard: https://html.spec.whatwg.org/
- DOM Standard: https://dom.spec.whatwg.org/
- CSS specifications: https://www.w3.org/Style/CSS/specs.en.html
- CSS cascade: https://www.w3.org/TR/css-cascade-5/
- Fetch Standard: https://fetch.spec.whatwg.org/
- URL Standard: https://url.spec.whatwg.org/
- ECMAScript: https://tc39.es/ecma262/
- Web Platform Tests: https://github.com/web-platform-tests/wpt
- Test262: https://github.com/tc39/test262

These are future conformance targets, not evidence of conformance.

The tokenizer/tree builder implements a small intentional subset rather than
the HTML insertion-mode/state-machine algorithms. Non-void self-closing tags
remain open, as in ordinary HTML. Raw `script`/`style` content does not decode
entities; `title`/`textarea` content does. Unrecognized entities remain literal.
Implied html/head/body, foster parenting, formatting adoption and namespaces are
not implemented. Malformed inputs may differ from the standard DOM.

CSS supports compound type/ID/class/universal selectors and descendant chains.
Unsupported pseudo/attribute/child/sibling selectors do not match. At-rules,
including media queries, are ignored. Only supported declarations affect styles.
Full token escapes, origins/layers/custom properties and exhaustive invalid-value
recovery are missing. Embedded and linked stylesheets are interleaved in document
order, with a regression test for a later embedded style overriding a link.

Layout is not a CSS formatting-context implementation: no margin collapsing,
bidi shaping, floats, true inline fragmentation, flex/grid or overflow contexts.
Whitespace collapses by word splitting and currently inserts spacing between
adjacent text fragments; long unbroken words may overflow. Fonts are embedded
DejaVu Sans rather than system/webfont selection. Only bounded PNG/JPEG decoding
is enabled. Nearest-neighbor image scaling trades quality for simple determinism.

Networking delegates HTTP/TLS to general-purpose infrastructure. Resource
restriction is a conservative same-origin policy, not the full Fetch/CORS model.
No JavaScript means no script-driven DOM or web APIs. There is no WPT runner
yet; tests assert only the explicitly implemented behavior. Future imports must
keep upstream test licenses and publish failing cases as well as passes.
