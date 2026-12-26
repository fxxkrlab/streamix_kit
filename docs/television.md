# Television (servers after 0.9.0-rc.33)

A server can offer the television channels that its administrator added. The Kit and the server bring no channel lists.

**There is nothing to watch yet.** The routes exist, but the server does not read channel lists so far: there are no channels, and `GET /capabilities` names no television. `logo`, `guide` and `guide_revision` are always null, and there is no programme guide, no catch-up and no television event in `GET /events`. Build against the contract, and do not show an entry for television while `channel_count` is 0. The Rust SDK does not call any of these routes.

## Whether the account may watch

Ask `GET /iptv` first. It answers 200 to every account: `access` is `allowed`, `denied` (this account may not watch) or `disabled` (television is off on this server), and all other fields are null with the last two. The other routes that find or play channels answer 403 `iptv_forbidden` or `iptv_disabled` then. A server without television has no such route and answers 404.

## Channels and groups

- `GET /iptv/channels` lists the channels, at most 500 a page. Filter by `group_id`, `ungrouped`, `favorite` or `q` (a part of the name, or the whole number), and sort by `list` (the administrator's order), `number`, `name` or `favorite`. A `next_cursor` belongs to the same filter and order.
- `GET /iptv/channels/{id}` adds the lines of one channel, in the order in which they are tried. `modes` says whether a line can be passed on by the server (`relay`), opened by the player (`direct`) or both. `quality`, `fps`, `hdr` and `codec_hint` are read from the name; only `stream_info` was measured.
- `GET /iptv/groups` returns all groups at once.
- `revision` (`channels_revision` in `GET /iptv`) is opaque. When it differs from the one you stored, read the whole list again; there is no list of changes. Favorites do not change it.
- A channel for adults is found only by accounts that see a library with adult content; for others it is 404, like one that does not exist.
- A channel keeps its `id` when the administrator renames or moves it, and when its source changes only the address, the number or the group. An `id` can still end, for example when channels are merged or when the source changes the name and the address together. If you store one, store the name too and look for it once when the `id` answers 404.

`GET /users/me/favorites/channels` lists the favorites, and `PUT` or `DELETE /users/me/favorites/channels/{id}` adds or removes one. They belong to the account and are the same on every device; 409 `favorite_channel_limit` at 1000. To arrange them, send every `id` of that list once to `PUT /users/me/favorites/channels/order`; 409 `favorite_channels_changed` means that the list changed meanwhile, so read it again. `PUT` or `DELETE /users/me/iptv/channels/{id}/line` chooses the line that is tried first, or leaves the choice to the server.

## Playing a channel

1. `POST /iptv/sessions` with `channel_id`. When the viewer changes the channel, put the old session in `replace_session_id`: it ends in the same step and does not count against the streams of the account. The answer has the `session` and the `delivery` and does not wait for the source.
2. With `delivery.mode` `relay`, `GET` the `stream_path` on the trusted origin with the ticket in `X-SXAPI-Stream-Ticket`, never in the address (401). The server tries the lines in turn for at most 12 seconds, then passes on what the source sends, as it is. Look at `Content-Type` then, because the server may have gone on to a line of another kind than `container_hint` said:
   - `video/mp2t`: an MPEG transport stream, without an end and without ranges.
   - `application/vnd.apple.mpegurl`: an HLS playlist. What it names is relative to that address and is read with `GET /iptv/streams/{id}/r/{name}`, with the same ticket header or a newer ticket of the session, and without ranges. After a 404 read the playlist again; after a 503 try again in a moment.

   Meanwhile `GET /iptv/sessions/{id}` says in `attempt` which line is tried and why the ones before it failed.
3. With `direct`, open `delivery.url` yourself and send `delivery.headers` along. Both can hold the account of the source: never store, log or show them. Never send Streamix credentials to that address. When it does not play, ask for another line as in step 6.
4. `program`, or the response header `X-SXAPI-IPTV-Program`, names the programme to play when the stream carries several. `clear_keys` are secrets as well.
5. Send `PUT /iptv/sessions/{id}/heartbeat` every `heartbeat_seconds`, in both modes and also while paused. Without a heartbeat and an open stream the session is over after 60 seconds. The answer brings a new ticket before the old one ends; a stream that is open goes on.
6. `POST /iptv/sessions/{id}/switch` turns to the line you name, or to the next one that was not tried. The open stream ends; open the one of the answer. Send `reason` when the line did not play, and leave it out when the viewer chose another one.
7. `DELETE /iptv/sessions/{id}` when the viewer stops. Only the login that created a session can use it.

The three `DELETE` routes also have a `POST` form for proxies that block `DELETE`: `POST /iptv/sessions/{id}/end`, `POST /users/me/favorites/channels/{id}/delete` and `POST /users/me/iptv/channels/{id}/line/delete`.

## When the stream breaks

A live stream has no regular end, so every end of the connection is a break. Send a heartbeat first and follow `notice.action`: `switch_line` (ask for another line), `wait` (open the same stream again after a moment) or `stop` (end the session). When `certain` is false, say that the cause is only possible. Show an unknown `code` as a general failure.

| Answer | Meaning |
| --- | --- |
| 409 `session_ended` | The session is over. The reason is in `error.details.reason`, not in `error.reason` as for a film: `ended`, `expired` (no heartbeat), `stopped_by_admin`, `stopped_by_owner` (the account itself, from another login), `access_removed` or `replaced` (a newer stream of the account took its place). After `stopped_by_admin`, `stopped_by_owner` and `replaced` do not start again by yourself, or two devices stop each other in turn: say why and wait for the viewer. With `direct` the server cannot cut the stream, so the player has to stop by itself |
| 503 `all_lines_failed` | No line played; `error.details.attempts` says why for each. The session goes on, and a line can still be named |
| 503 `iptv_capacity_exhausted` | The server passes on as much as it can or may. Respect `Retry-After`; another line changes nothing |
| 409 `delivery_unavailable` | The line cannot be played that way, or another request took over the stream |
| 409 `catchup_unavailable` | `catchup` was sent; there is none yet |
| 429 `stream_limit`, `session_limit` | All streams of the account are in use, or it has 32 television sessions |
| 403 `monthly_traffic_exhausted` | The [monthly video traffic](playback.md#monthly-video-traffic-server-090-rc30-and-later) is used up; see below |

Television and films share the streams of the account. What the server passes on counts against the monthly traffic; `direct` does not, but still takes a stream.
