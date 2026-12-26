# Credentials stay out of addresses

| Request | Credential location |
| --- | --- |
| Password login | JSON body over the approved transport (HTTPS by default) |
| Personal credential exchange | JSON body over the approved transport (HTTPS by default) |
| Authenticated SXAPI JSON and images | `Authorization: Bearer …` |
| Video GET / HEAD, and [television](television.md) streams with everything their playlists name | `X-SXAPI-Stream-Ticket: …` |
| External subtitle GET / HEAD | `X-SXAPI-Subtitle-Ticket: …` **and** original Bearer |

The video grant contains `stream_path`, `ticket`, `header_name` and `expires_at`. The only accepted video header name is `X-SXAPI-Stream-Ticket`. The deprecated `stream_url` is a credential-free alias of `stream_path`; the SDK does not use it as a fallback. The subtitle grant contains `read_path` with the fixed subtitle header name. Missing or inconsistent fields are a contract error.

From server 0.9.0-rc.25 a preload, whole-file cache or download read may add `STREAMIX-Grant` with a `grant_id` from `POST /prefetch/grants` ([preload grants and downloads](downloads.md)). It narrows what that read may do and never replaces the ticket; like the ticket, it travels only in its header, never in a path or query string.

From server 0.9.0-rc.28 a folder-disc session on a Nimbus private-mode server can carry an `stx_sxdisc_` ticket for the disc file routes ([playback](playback.md)); it is a ticket like the others and travels only in `X-SXAPI-Stream-Ticket`. The event stream `GET /events` accepts the login only in `Authorization: Bearer`. Use an SSE client that can set that header; a client that cannot, such as a browser's built-in `EventSource`, must not fall back to a credential in the address.

From server 0.9.0-rc.30 the contract has one documented exception. An external player link (`POST /playback/external-links`, `features.external_links`) returns a `stream_path` whose path carries an `stx_sxext_` ticket, for an external player that accepts only a URL. It is off by default, issued only on an explicit user request, bound to the account, the issuing login chain and one exact file, short-lived, never renewed and revocable; see [playback](playback.md). The SDK never issues or uses such a link and still requires `features.credentials_in_urls=false`. Treat an issued URL as a secret: never log, share, sync or display it, and never add a URL credential to any other request.

Paths must be root-relative, same-origin and free of query strings, fragments and embedded credentials. Private transport can return a fixed `/nimbus-play/v1/sxapi` or `/nimbus-play/v1/sxapi-subtitle` path. Do not append an API prefix or extract a token from a path. UUIDs and the non-secret subtitle identifier are resource identifiers, not authorization.

Do not put access tokens, refresh secrets, tickets or API keys in query parameters, path segments, cookies or referrers. Query-credential requests and duplicate ticket headers are rejected. A login from one origin must never authorize a redirect to another origin. This SDK rejects all redirects; an application must establish a new trusted origin explicitly.

Trusted-local HTTP is a separate explicit user choice under [connecting](connecting.md); credentials remain cleartext on that transport. Keeping them in headers does not encrypt HTTP and never permits an automatic TLS downgrade.

`check_credentials.py` rejects credential-bearing URL patterns (including an `stx_sxext_` ticket in a path) and query/cookie security definitions in published content. It is a static safeguard, not a replacement for runtime authorization. Do not print raw HTTP errors, response bodies, token-bearing DTOs, curl verbose traces, environment dumps or session headers.
