# Five-minute integration path

This source candidate is bound to server commit `38299529035448dcb384a0d343b7093a63ff5ee4`, after the 0.9.0-rc.33 tag and not a tagged release (its specification still states 0.9.0-rc.33; Kit Build 20261225.001), with minimum server candidate 0.9.0-rc.9. [SOURCE.json](../spec/SOURCE.json) records exact provenance; designated-server SDK validation and integration acceptance remain pending.

1. Choose the trusted **origin**, normally HTTPS such as `https://streamix.example`. Trusted-local HTTP is an explicit opt-in, not a TLS fallback; see [connecting](connecting.md). API paths begin with `/sxapi/v1`. Resolve returned root-relative video paths against the origin, not the API prefix.
2. Read `GET /sxapi/v1/capabilities`. Require `features.playback_ticket_header=true`, `features.credentials_in_urls=false` and the relevant feature such as `playback=true`. Do not infer support from protocol version alone.
3. Create a session with `POST /sxapi/v1/sessions` and JSON `username`/`password`. Keep `access_token` private and send it only as `Authorization: Bearer` on authenticated API calls. The login JSON is the unavoidable credential exchange; never put it in an address or log it. Since 0.9.0-rc.27 the response also carries `expires_at` and a rotating `refresh_token`: keep the token in protected storage and renew the login with `POST /sxapi/v1/sessions/refresh` instead of asking for the password again; see [authentication](authentication.md).
4. Read `/libraries`, then page `/media?library_id=…&limit=20`. Follow `next_cursor`; do not fetch an entire catalog for the home screen. For a movie, choose a real version from `/media/{id}/versions`. For television choose an actual episode first.
5. Prepare `POST /playback/sessions` with the media/episode/version IDs and a truthful `profile`. It returns a session plus a short ticket. This grants an original-file attempt; it does not prove decoding.
6. Resolve the returned `stream_path` against the trusted origin and send the ticket only in `X-SXAPI-Stream-Ticket`. A single bounded `Range: bytes=0-1048575` tests the first 1 MiB. Require 206 and validate Content-Range before treating it as a fragment.
7. Before new requests near ticket expiry, use `POST /playback/sessions/{id}/tickets`. A renewed ticket cannot revive an expired login or ended session. Send sequential progress reports based on actual playback, then `DELETE /playback/sessions/{id}` and revoke `/sessions/current` when done.

See the [curl example](../examples/curl/README.md) for a bounded command-line flow and [Rust CLI](../examples/rust-cli/README.md) for the typed SDK flow. Never enable shell tracing, HTTP verbose dumps or logging of request/response bodies during these flows.

Background preloads, whole-file caches and downloads ask the server first on 0.9.0-rc.25 and later; see [preload grants and downloads](downloads.md).

To keep a library current without polling, 0.9.0-rc.28 and later stream catalogue and state changes from `GET /sxapi/v1/events`; see [browsing](browsing.md).

On 0.9.0-rc.29 and later, trailers and administrator intros before a movie (`features.prerolls`) are ordinary sessions prepared with `preroll_for`; see [playback](playback.md).

On 0.9.0-rc.30 and later, a used-up monthly video quota answers 403 `monthly_traffic_exhausted`, and `GET /sxapi/v1/users/me/traffic` shows the account's usage before that happens. An account with traffic packs (servers after 0.9.0-rc.33) goes on after its monthly quota until the packs are used up too. External player links are the one place where a credential travels in a URL; they are off by default and the SDK does not use them. See [playback](playback.md).
