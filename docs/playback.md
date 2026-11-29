# Original-file playback

Current SXAPI playback is `direct_play`: no remuxing, audio conversion or video transcoding. Future modes are not part of this SDK candidate. A client profile describes what that player can consume; do not copy another player's profile or declare unsupported codecs to obtain a stream.

1. Prepare `/sxapi/v1/playback/sessions` with media ID, optional episode/version IDs and `profile`. A user has at most 32 active prepared sessions. Since server 0.9.0-rc.23 a prepare that fails after the session was stored (the final recheck or the ticket) ends that session before returning the error, so it does not count toward that limit.
2. Retain the returned `session_id`. The session is bounded by the original login and server policy.
3. Validate the video grant: exact header name, credential-free root-relative `stream_path`, nonempty private ticket and actual `expires_at`. Tickets last at most 120 seconds and can be shorter. They permit new request admission; the current output authorization still governs an open body.
4. Send video GET or HEAD to that path on the trusted origin with `X-SXAPI-Stream-Ticket`. For a seek, request one valid byte range. Never replace credentials with a query string.
5. Before a new Range/HEAD when the ticket is near expiry, request `/playback/sessions/{id}/tickets` with the original Bearer and atomically replace the current header credential. Do not replay a failed POST automatically; the SDK performs no blind mutation retries.
6. Report progress through PUT `/playback/sessions/{id}/progress` using a monotonically increasing `sequence` and actual `position_ms`. `completed=true` means a real explicit completion report, not a duration estimate.
7. End via DELETE `/playback/sessions/{id}` on success, stop, cancellation and error. Rust Drop cannot perform async cleanup; the caller must await `Playback::end`. Then log out when appropriate. A cleanup failure remains a reported failure, not a successful close.

The SDK's bounded range helper requires HTTP 206 and validates the starting offset, Content-Range and actual body length. If `If-Range` is stale, a server may send 200 with a whole representation: the SDK returns `RepresentationChanged` and reads no body. **Discard/reset the partial output; never append a 200 body to an old fragment.** A 416 requires rechecking the current representation and range, not retrying indefinitely.

## Disc versions (server 0.9.0-rc.16 and later)

A Blu-ray or DVD folder, or an `.iso` image, is catalogued as one version with `Version.disc` set; check `features.disc_versions` first. Default playback never picks a disc, so a player that does not handle discs needs no change.

1. Prepare the session with that version's `version_id` and `profile.allow_unverified=true` (disc versions have no technical facts). The returned `PlaybackSession.disc` repeats the layout.
2. `layout` `image`: read the raw `.iso` bytes through `stream_path` exactly as above; the player opens the image itself.
3. `layout` `folder` (`format` `bluray` or `dvd`): `stream_path` answers 409 `disc_folder`. Require `features.disc_folder_files`, list the files with GET `/playback/sessions/{id}/disc` (original Bearer, never the ticket) and read each file with GET or HEAD `/playback/sessions/{id}/disc/files/{file_id}` using the same `X-SXAPI-Stream-Ticket` header and Range rules as the video stream. Paths start with `BDMV/` or `VIDEO_TS/`; compare them case-insensitively. `file_size` is null for a folder disc; use each listed file's `size`. On a server in Nimbus private mode (0.9.0-rc.23 and later) whose private runtime does not serve disc members (`features.disc_folder_files` false), preparing a folder disc already returns 409 `disc_folder` without creating a session, and renewing the ticket of a folder-disc session returns 409 `disc_folder`; offer another version instead. From server 0.9.0-rc.28, when the private runtime serves disc members (`features.disc_folder_files` true), a folder disc prepares there too and its ticket is the server's `stx_sxdisc_` ticket: send it in the same `X-SXAPI-Stream-Ticket` header to the disc file routes only (the stream route refuses it) and renew it with `POST /playback/sessions/{id}/tickets` as usual. A member without a recorded MD5 or size answers 409 `source_unavailable`, and a session that already holds 512 member tickets gets 429.

The server never remuxes, transcodes or decrypts a disc. Emby/ECAL clients do not see disc versions.

## Missing MediaInfo and preloads (server 0.9.0-rc.17 and later)

Check `features.playback_technical_probe` first. The prepared session then carries `technical_probe`:

- `not_needed`: the version already has current, complete technical facts.
- `started`: the server started a background probe of the file. Play as usual; read GET `/media/{id}/versions/{version_id}` again a few seconds later to get the audio and subtitle tracks. The probe can still be skipped or fail, so treat the tracks as optional until they appear.
- `busy`: the server already has its maximum of pending probes; none was started.
- `unsupported`: a disc version, which is never probed.

A version still marked `technical_status=unknown` needs `profile.allow_unverified=true` to play, as before; the probe never changes what this session streams.

Preloading (background requests before the user presses play) follows the rules in [client request headers](client-request-headers.md#request-purpose): a preload stream takes no concurrent-stream slot, a progress report sent as a preload returns 409 `prefetch_not_recorded`, and while `features.prefetch` is false every preload returns 403 `prefetch_disabled`.

From server 0.9.0-rc.25, with `features.prefetch_grants`, ask `POST /prefetch/grants` before a preload, a whole-file disk cache or a download, and send the returned `grant_id` as `STREAMIX-Grant` on those stream reads next to the ticket. A `detail` or `next_episode` grant can answer a range with a shorter 206 and ends with 403 `grant_exhausted`; a `download` grant carries an offline licence to renew. Normal playback needs no grant. See [preload grants and downloads](downloads.md).

The CLI reads at most 1 MiB and does not render video. A successful CLI read proves neither hardware decoding nor a visible first frame. Real-player acceptance is a separate result.
