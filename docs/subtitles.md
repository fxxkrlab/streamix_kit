# External subtitles

Use `GET /sxapi/v1/media/{id}/subtitles` with the selected version (and episode where needed) only when `features.subtitles=true`. Reading the ticket additionally requires `features.subtitle_ticket_header=true`; missing/false is unsupported, regardless of protocol version. Use the opaque subtitle identifier from that inventory; never accept arbitrary paths or provider addresses.

Request `POST /playback/sessions/{id}/subtitles/{subtitle_id}/tickets`. Keep the returned `ticket` private and resolve its credential-free `read_path` against the trusted origin. Send **both** the original `Authorization: Bearer` and `X-SXAPI-Subtitle-Ticket` on the read request. `header_name` must equal that subtitle header, including private transport. Do not fall back to a path-embedded ticket.

The response can be HEAD or GET and is bound to the selected source, original login, session, actual expiry, permissions and quotas. Text subtitles are at most 2 MiB; the SDK enforces that cap on every subtitle it reads. A ticket does not promise that the player can decode a subtitle format or authorize burned-in subtitles.

## More formats (server 0.9.0-rc.32 and later)

With `features.graphic_subtitles` the inventory lists every common sidecar format, not only `srt`, `vtt`, `ass` and `ssa`. The server recognizes a file and passes its bytes through unchanged; it never decodes, converts or renders one. Skip a `format` the player cannot render, and expect new values.

- `kind` is `graphic` for `pgs` and `vobsub`, bitmap subtitles that the player draws itself, and `text` for every other format.
- `language` is the BCP 47 language named by the file name, or null. It was always null before. `forced`, `hearing_impaired` and `default` come from the file name too.
- `delivery` is `external_original_binary` for `pgs`, `vobsub` and `ebu_stl`, and `external_original_utf8` otherwise. A text file that is not UTF-8 is 502.
- `parts` is `["idx","sub"]` for `vobsub` and null otherwise. A VobSub subtitle is two files: the read route answers the index by default and the data file with `?part=sub`. `part=sub` on another format is 400.
- A graphic file can be up to 256 MiB and is streamed with its exact `Content-Length`. The SDK's `Playback::subtitle` stops at 2 MiB and reads only the index of a `vobsub`; read graphic subtitles over HTTP with the same two headers.

**In Nimbus private mode only `srt`, `vtt`, `ass` and `ssa` can be played for now.** The inventory of such a server lists only these four, while `features.graphic_subtitles` is still true, so go by the list and not by the flag. A ticket for another format, for example with an ID kept from before, is 404 or 409 `subtitle_format_remote_unsupported`; show the subtitle as unavailable and keep playing. The limit is temporary: a later server release opens the other formats and refuses only by size.

Do not log text from subtitles as diagnostic data. A missing subtitle can be shown as unavailable without suppressing the valid video source. No automatic subtitle conversion is performed by this Kit.
