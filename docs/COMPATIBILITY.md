# Compatibility matrix — 0.4

Status means tested subset, not conformance to an entire standard.

| Area | Status | Important gaps |
| --- | --- | --- |
| HTML tokens and attributes | Partial | Full tokenizer states, all named entities, namespaces |
| Tree construction | Partial | Insertion modes, implied html/head/body, tables, adoption agency |
| DOM arena and mutation | Partial | Standard DOM bindings, events, detached subtrees |
| CSS lexer/parser | Partial | Escapes, functions, shorthand completeness and error recovery |
| Type / class / ID / descendant selectors | Subset | Child/sibling, attributes, pseudo-classes/elements |
| Specificity / importance / inline / inheritance | Subset | Cascade layers, origins, custom properties |
| Block / inline layout | Partial | Margin collapse, shaping, bidi, inline fragmentation |
| Font glyphs | Partial | No kerning, font fallback, complex shaping or downloaded fonts |
| PNG / JPEG images | Subset | GIF, SVG, WebP, animation, srcset and external CDN images |
| CSS colors and sizes | Subset | Only listed names/hex and px/em/rem; no percentages/calc |
| Flexbox / grid / positioning | Not implemented | All |
| Forms / media / canvas | Not implemented | All |
| HTTP/HTTPS loading | Working subset | Library transport; no cookie jar, cache or HTTP/3 |
| Same-origin resource restriction | Prototype policy | Not Fetch/CORS/CSP conformance |
| Strict MIME and page-resource quotas | Implemented subset | Restrictive; missing/wrong MIME blocked; not global CPU/memory bounds |
| CSP script guard | Fail-closed guard | Blocks all scripts for any enforcing header/meta; not full CSP or other directives |
| Welcome / security guidance | Built-in offline pages | No certificate management, sandbox or audited phishing protection |
| History / address / scrolling | Working subset | One tab; no fragments, download UI or session restore |
| Independent JavaScript AST interpreter | Experimental opt-in subset | No objects/arrays, var, hoisting, modules, promises or Test262 score |
| External scripts | Same-origin opt-in subset | JavaScript MIME required; after document load; no async/defer/module scheduling |
| JavaScript DOM bindings | Experimental subset | Text/attribute/query/create/append/title/click; no full event objects, live collections or layout reads |
| Other browser APIs / WASM | Not implemented | All |
| Storage / profiles / extensions | Not implemented | All |
| Isolation / sandbox / phishing protection | Not implemented | All; trusted content only |
| Windows x64 | Cross-build target | Native runtime validation must be reported separately |

The tests are Bridge unit/integration tests, **not WPT conformance results**.
No WPT or Test262 pass percentage is claimed. Unsupported constructs may be
ignored and complex sites can render poorly. No incumbent-engine comparison
or unmeasured startup/battery/memory performance claim is made.
