# Security configuration — 0.4

## Recommended defaults

Launch the platform executable normally. Start at bridge:welcome, try the trusted
counter demo, and read bridge:security. Website scripts are disabled; no setting
or page request enables them. No cookie jar, persistent credentials, downloads
execution, extension loading or automatic updater is implemented. Do not use
this build for sensitive or untrusted browsing.

The developer flag --enable-experimental-js enables Bridge's limited interpreter
only for trusted testing. It does not disable URL, TLS, MIME, resource or CSP
guards. The fixed built-in demo uses application-authored scripts without changing
website defaults. Local fixture rendering is an explicit developer CLI operation,
not file-URL navigation.

## MIME and quotas

Network documents require text/html, application/xhtml+xml or text/plain. MIME
comparison is case-insensitive and exact after removing parameters. Missing and
unsupported types are rejected. Plain text is escaped, never treated as markup.
Linked CSS requires text/css; images require image/png or image/jpeg; scripts
require the documented JavaScript/ECMAScript types. MIME is not an authenticity
or malware check. XHTML still uses Bridge's HTML parser, not an XML engine.

Each response remains capped at 4 MiB after decompression. The page accounts for
12 MiB across its main body and subresources; stylesheet fetches are capped at
256 KiB and scripts at the remaining 128 KiB script-source allowance. Successful
fetches charge actual body bytes. Failed fetches charge their entire allowance,
even when no connection was made. Exhausted quotas reject requests before send.
At most 64 MiB of decoded RGBA images is retained; decoding can transiently use
additional memory. Existing node/depth/candidate/interpreter limits remain.
These are not a global memory/CPU ceiling, wall-clock load deadline or wire-byte
accounting. Requests and redirects remain bounded individually, not cancellable.

## Conservative CSP guard

Any enforcing Content-Security-Policy response header (including an empty one)
or case-insensitive CSP meta declaration blocks all page scripts and handlers.
Meta position and policy content do not relax this decision. Blocked external
scripts are never requested and no script runtime is created. Re-running scripts
or clicking an onclick element cannot bypass the guard. This intentionally breaks
pages whose CSP would normally permit scripts. It is NOT a standards-compliant
CSP parser; non-script directives, source lists, nonces, hashes and policy
reporting are not implemented. Report-only headers do not enforce or send reports.

## Trusted UI and remaining risks

Chrome's security prefix is generated from the loaded page's browser state, not
its title or hover link. It always starts NOT SANDBOXED. HTTP is labeled
unencrypted; HTTPS describes transport only. Failed navigation never claims a
verified connection. Title controls and bidi overrides are stripped in chrome
and native titles, not in document content. This is not a full spoofing defense.

No OS sandbox, worker isolation, global resource broker, DNS/private-network
policy, safe-browsing service, full CSP/CORS/HSTS, authentication or complete
modern-site support exists. Windows runtime validation and dependency security
audit remain outstanding. Never interpret successful compilation, archive size
or these guards as production readiness.
