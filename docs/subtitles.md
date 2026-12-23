# External subtitles

Use `GET /sxapi/v1/media/{id}/subtitles` with the selected version (and episode where needed) only when `features.subtitles=true`. Reading the ticket additionally requires `features.subtitle_ticket_header=true`; missing/false is unsupported, regardless of protocol version. Use the opaque subtitle identifier from that inventory; never accept arbitrary paths or provider addresses.

Request `POST /playback/sessions/{id}/subtitles/{subtitle_id}/tickets`. Keep the returned `ticket` private and resolve its credential-free `read_path` against the trusted origin. Send **both** the original `Authorization: Bearer` and `X-SXAPI-Subtitle-Ticket` on the read request. `header_name` must equal that subtitle header, including private transport. Do not fall back to a path-embedded ticket.

The response can be HEAD or GET and is bound to the selected source, original login, session, actual expiry, permissions and quotas. Text subtitles are at most `limits.subtitle_bytes_max`: 2 MiB up to server 0.9.0-rc.32, and 16 MiB since server 0.9.0-rc.33 (2 MiB where `features.graphic_subtitles` is false). The SDK stops at 16 MiB for every subtitle it reads. A ticket does not promise that the player can decode a subtitle format or authorize burned-in subtitles.

## More formats (server 0.9.0-rc.32 and later)

With `features.graphic_subtitles` the inventory lists every common sidecar format, not only `srt`, `vtt`, `ass` and `ssa`. The server recognizes a file and passes its bytes through unchanged; it never decodes, converts or renders one. Skip a `format` the player cannot render, and expect new values.

- `kind` is `graphic` for `pgs` and `vobsub`, bitmap subtitles that the player draws itself, and `text` for every other format.
- `language` is the BCP 47 language named by the file name, or null. It was always null before. `forced`, `hearing_impaired` and `default` come from the file name too.
- `delivery` is `external_original_binary` for `pgs`, `vobsub` and `ebu_stl`, and `external_original_utf8` otherwise. A text file that is not UTF-8 is 502.
- `parts` is `["idx","sub"]` for `vobsub` and null otherwise. A VobSub subtitle is two files: the read route answers the index by default and the data file with `?part=sub`. `part=sub` on another format is 400.
- A graphic file can be up to 256 MiB and is streamed with its exact `Content-Length`. The SDK's `Playback::subtitle` stops at 16 MiB and reads only the index of a `vobsub`; read graphic subtitles over HTTP with the same two headers.

**In Nimbus private mode server 0.9.0-rc.32 plays only `srt`, `vtt`, `ass` and `ssa`.** Its inventory lists only these four, while `features.graphic_subtitles` is still true, so go by the list and not by the flag. A ticket for another format, for example with an ID kept from before, is 404 or 409 `subtitle_format_remote_unsupported`; show the subtitle as unavailable and keep playing.

On server 0.9.0-rc.33 and later private mode delivers most of the other formats too, `pgs` and `vobsub` included, and `features.graphic_subtitles` is false where the private runtime cannot deliver them yet. Still go by the list: formats that need a look into the file (`.txt`, `.xml`, `.stl` and a lone `.sub`) are never listed there. These servers also change the ticket request:

- Read exactly the returned `read_path` with the returned header; build neither yourself.
- A `vobsub` needs two ticket requests, one without `part` and one with `?part=sub`. In private mode a ticket reads one file, so the two differ. `part=sub` for another format is 400. An earlier server knows no `part` here: add `part=sub` to the read request as described above.
- 413 `subtitle_too_large` means that the file is over the limit of its class (16 MiB for text, 256 MiB for graphics), and 503 that the private runtime cannot take it at the moment. Keep playing without the subtitle in both cases.

Do not log text from subtitles as diagnostic data. A missing subtitle can be shown as unavailable without suppressing the valid video source. No automatic subtitle conversion is performed by this Kit.
