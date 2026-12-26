# Protected images

Image references are protected current-user resources. Send the original SXAPI Bearer in the Authorization header, including when using a player-specific image loader. A successful login, a copied image URL or a previous cache hit does not authorize a credential-free request.

Use image routes and bounds in the [client specification](../spec/README.md). Resolve root-relative references only on the trusted origin; never fetch provider URLs with user credentials. The SDK's `image` helper accepts media/library image routes, the exact person profile form `/sxapi/v1/persons/{uuid}/images/profile` and, from 0.1.0-rc.15, the exact collection forms `/sxapi/v1/collections/{uuid}/images/poster` and `/backdrop`, with a hard response cap, required current image capability, no redirects and checked content type. Person image availability depends on the matching RC.9 source and server acceptance; a contract path is not proof of a deployed photograph.

The SDK retains image-feature discovery from the login handshake instead of fetching capabilities again for every cover. That snapshot grants no access: each authenticated image request still checks live authorization on the server. A changed deployment may require refreshing the login/discovery; an HTTP denial is never bypassed through the snapshot.

With `features.logo_languages` (server 0.9.0-rc.27 and later), `Media.logos` lists a work's stored TMDB logos, one per language, at most 50, in the order the server would choose them for the request's Accept-Language (else the server's metadata language, simplified Chinese). `lang` is `xx` for a logo without text, `zh` or a regional Chinese such as `zh-CN` or `zh-TW` (TW, HK and MO are traditional, other regions simplified), or an ISO 639-1 code such as `en`; `w` and `h` are the original size, null when unknown. The list is empty when the work has no stored logo or only its single logo of unknown language, and outside ordinary movies and series; `has_logo` still says whether a logo can be read. `GET /media/{id}/images/logo?language=<tag>` reads a chosen logo: pass a `lang` from `logos` or any BCP 47 tag (`zh-Hans`, `zh-Hant`, `en`, `zxx` for no text). Without it the first usable Accept-Language range decides, then the server language. The server serves the first language it has (for Chinese the same script, then `zh` without a region, then the other script), then a logo without text, English, the single logo of unknown language, other Chinese, Japanese, Korean and the rest. The response carries `Vary: Accept-Language` and, when the language is stored, `Content-Language` (`zxx` for no text); key an image cache by the language too. `language` is for `kind=logo` only (400 elsewhere) and a malformed tag is 400. Since the same version a TMDB original over the source budget is served from a smaller TMDB size of the same image instead of 502. The SDK's `logo(media, language, cap)` sends `language` only when the login's discovery has `logo_languages`.

Since server 0.9.0-rc.30 a stored reference under the server's local artwork folders (for example the poster of a local NFO next to a file) is read from the server's disk by the work, sample and person image routes, where it used to answer 502; any other leading-slash reference counts only as a single-segment TMDB file name, and a deeper relative path is no image (404). `Media.has_poster` and the `has_poster` filter follow the same rule. A local file that cannot be read answers 502 `image_upstream_failed`, like an unreachable upstream, and an I/O error 503; its `ETag` follows the file's modification time and length.

Server 0.9.0-rc.32 adds two sources. With `features.collection_details`, `GET /collections/{id}/images/poster` and `/backdrop` read a collection's own artwork; `has_poster` and `has_backdrop` of the collection say whether there is one, and the server never substitutes a member's cover. With `features.pmms_studio_logos`, `GET /media/pmms/studios/{id}/images/logo` reads an adult studio's logo; `has_logo` of the studio rows in `GET /media/pmms/facets/studios` and of the `studios` in `GET /media/{id}/pmms` says whether there is one. Both take only the size parameters (`max_width`, `max_height`, `fill_width`, `fill_height`, `quality`), carry an `ETag`, and answer 404 when the account cannot see any work behind them.

On server 0.9.0-rc.33 and later an image whose remote source answers that it no longer exists is 404 `not_found`; before, it was 502. `has_poster` and the like still describe the stored reference, so a 404 can follow a `true`. Remember the 404 for a while instead of asking again on every scroll. For an adult work the server first tries the other addresses it stored.

## Keeping images (servers after 0.9.0-rc.33)

Older servers answer every image with `no-store`. Check `features.image_tags` first: a server without it answers 400 to `v`, so do not send it there.

An object that shows images has `image_tags`, with one key per kind of image. An entry of `GET /media/{id}/images` or of `Media.logos` is an image itself and has `tag`.

| What the server sends | Meaning | What to do |
| --- | --- | --- |
| A string | The image exists | Read it with `v=<tag>` |
| null | There is no such image | Do not ask for it |
| No such key, no `image_tags` or no `tag` | The server does not say | Read the image as before, without `v` |

A language that cannot tell null from a missing key treats both as missing; that costs a 404 at most. More keys may be added.

- Works have `poster` and `backdrop`. `Media` and the rows of resume and next-up also have `logo` and `logo_language`. A season has `poster`, an episode `still`, a person `profile`. Favorites, history and playlist entries have the images of the work, and `still` for an episode; a season favorite has `season_poster`.
- Recommendations, the calendar, the list of series, collections, sample images, studios and library covers have no tags yet.
- A tag is opaque. Never parse it, and never compare tags of different servers. All sizes of an image share one tag. A tag grants nothing: every read needs the Bearer and is authorized as before.
- A tag is no promise that the image can be read: 404 and 502 are still possible.

The answer says in `Cache-Control` how long to keep it. Follow that header, not the tag. When several values arrive, because a proxy added one, the strictest counts.

| `Cache-Control` | When | What to do |
| --- | --- | --- |
| `private, max-age=2592000, immutable` | `v` is the current tag and the image comes from TMDB | Keep it for 30 days without asking |
| `private, no-cache` | Every other image of these routes: without `v`, with an old tag, or from elsewhere | Keep it, but ask with `If-None-Match` before every use; 304 means unchanged |
| `no-store` | Errors, and the cover and backdrop of a library, which take no `v` | Do not keep it |

- An old tag is no error: the server sends the current image with 200. `X-Streamix-Image-Tag` is the current tag.
- Keep an image per account and full address, including the size and `v`, and respect `Vary`. Remove the kept images of an account when it is signed out or replaced. The server cannot take back an image that a client keeps: an account that loses a library can hold its TMDB images for up to 30 days.
- **Logos:** send `logo_language` unchanged as `language`, together with `v`. When it is null, send only `v`. For an entry of `Media.logos`, send its `lang` and its `tag`.
- **Gallery:** send `tag` as `v` together with `index`.
- An image can change without a new `updated_at` of the work. An application that reads only what changed (`updated_since`) should read the whole list now and then.

The SDK's `image` and `logo` helpers do not send `v` and return only the bytes, without the headers. An application that keeps images reads them itself.

## Missing images and accounts

A missing image can return 404. Show a placeholder; it does not mean that the media record or video file is missing. On temporary 429/503 apply a bounded, jittered retry policy in the UI and respect Retry-After when supplied. Do not create a retry storm, loosen authentication or cache one user's protected bytes for another user.

The application owns its authenticated image cache and invalidation when accounts change or access is revoked. No anonymous image compatibility path is added by StreamixKit.
