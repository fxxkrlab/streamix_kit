# Errors and retries

SXAPI errors use `{"error":{"code":"…","message":"…"}}`. The synchronized specification is authoritative. The SDK returns the HTTP status plus a bounded safe `error.code`; it deliberately omits raw bodies, request URLs, headers and network error strings. Do not treat a 200 JSON response as actual player playback.

| Status | Client action |
| --- | --- |
| 400 | Fix input, range or cursor; do not repeat the same invalid request. |
| 401 | Stop using the failed credential; sign in or obtain a new permitted ticket through the proper original login. A 401 from `POST /sessions/refresh` means the refresh token is spent, expired or revoked: ask for the password, do not retry it. |
| 403 | Current policy denies access; keep quota, adult/library access and concurrency checks intact. On a read with `STREAMIX-Grant` the `error.code` names the grant or download reason; see [preload grants and downloads](downloads.md). `prerolls_disabled` (server 0.9.0-rc.29): the administrator has pre-rolls off; check `features.prerolls` and play the movie without them. |
| 404 | Unknown or hidden resource; do not reveal another user's resource existence. `trickplay_unavailable` (server 0.9.0-rc.29): the version has no progress-bar thumbnails; use the player's own frames or show the time only. |
| 409 | Re-read current session/source or restart the catalog page; never invent progress or silently choose a different file. `recommendations_disabled` (server 0.9.0-rc.28): the account turned recommendations off; do not send feedback until it is on again. |
| 410 | `GET /media/removed` only: `removed_history_unavailable`, the `since` is before the complete history (`tracked_since` in the body). Reconcile with `GET /media/ids`, then continue from that response's time. The SDK returns `Error::RemovedHistoryUnavailable`. |
| 416 | Validate file representation and requested byte range. |
| 429 | Respect rate/concurrency limits; show an actionable state instead of repeatedly preparing sessions. `event_stream_limit` (server 0.9.0-rc.28): the account already holds `limits.event_streams_per_account_max` open `GET /events` streams; close one instead of opening more. |
| 503 | Temporary dependency/service failure, not a bad password or lack of library permission. |

The SDK does not blindly retry login, preparation, progress, ticket issue or session termination. The player must decide bounded retries for safe reads. A ticket renewal request may fail after logout, expiry, source change or revocation; none permits a permissive fallback.

For errors such as 429/503, `Error::retry_after` exposes a validated `RetryAfter::DelaySeconds` or normalized `RetryAfter::HttpDate`. The raw header is never retained or printed. Duplicate, oversized, malformed or numerically overflowing values produce no backoff metadata. The SDK neither shortens a valid delay nor automatically sleeps/replays a request; the caller applies its bounded cancellation-aware policy and respects the supplied minimum/deadline.

Local SDK errors distinguish invalid origin/path, unsupported header contract, malformed response, oversized body, range mismatch and changed representation. Display a safe summary; never print a token-bearing structure in a bug report.
