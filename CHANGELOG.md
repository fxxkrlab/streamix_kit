# Changelog

## 0.1.0-rc.29 — 2027-01-01

- Build 20270101.002 把播放器子集改绑到服务器 master 提交 `924d328e7fc4468106cbd9808a3a6213ffe481b0`，在服务器标签 `v0.9.0-rc.34` 之后，不是发布版本；规范的 `info.version` 仍是 0.9.0-rc.34。完整规范只用来核对，不公开。相对上次绑定的 `9f410c58d59121a43fc4f31f9d1b7f3b8ca902b3`（Build 20270101.001），播放器子集仍是 200 个操作、284 个结构，没有删除操作、结构或字段，原有的默认值不变：
  - 名字和简介可以按请求的语言返回（`features.localized_titles`）：`Accept-Language` 的第一个语言在 `limits.localized_languages` 里、服务器又存有译名时才换，否则和以前一样。
  - 换过的字段 `x` 旁边多一个可选的 `x_language`，写文字实际的语言，不知道时是 null；没换就没有这个键。涉及 17 个结构，包括 `Media`、`Episode`、`SeriesMetadata`、`PersonalResumeItem`、`PersonalNextUpItem`、`PersonalFavorite`、`PlaylistEntry` 和 `AllHistoryItem`；推荐理由的 `params` 里是 `title_name_language`。
  - 排序、搜索、字母索引和翻页仍按库里的名字。
- 新增的必有能力项：`features.localized_titles`、`limits.localized_languages`。
- SDK 版本 0.1.0-rc.28 → 0.1.0-rc.29：只换版本号，源码、公开的类型和 Cargo 依赖声明都不变。它本来就能发 `Accept-Language`，名字会照样换；`*_language` 没有单独的字段，在 `Media` 这类类型的 `extra` 里。
- 文档：`docs/browsing.md` 新增一节，`docs/client-request-headers.md` 加一句；说明里的标签名单改成现状（0.1.0-rc.15 到 0.1.0-rc.28 都打了 Git 标签）；其余是版本和绑定记录。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；同步工具没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 本机只跑了 Python 检查，没有编译 Rust；Rust 检查由本仓库 PR 的 GitHub 托管 CI 运行。指定服务器检查、真实播放器验收和发包都未执行；没有 GitHub Release，有没有打 Git 标签 `v0.1.0-rc.29`，以仓库的标签列表为准。

## 0.1.0-rc.28 — 2027-01-01

- Build 20270101.001 把播放器子集改绑到服务器 0.9.0-rc.34 的发布候选提交 `9f410c58d59121a43fc4f31f9d1b7f3b8ca902b3`，规范的 `info.version` 是 0.9.0-rc.34。完整规范只用来核对，不公开。相对上次绑定的 `b024b400728ff8e5af9a1c787645c71103ea2e68`（Build 20261231.001），播放器子集除了 `info.version` 没有变化，仍是 200 个操作、284 个结构，没有删除操作、结构或字段，原有的默认值不变。
- 没有新增的必有能力项。
- SDK 版本 0.1.0-rc.27 → 0.1.0-rc.28：只换版本号，源码、公开的类型和 Cargo 依赖声明都不变。
- 文档：说明里的「0.9.0-rc.33 之后的服务器」改成「0.9.0-rc.34 起的服务器」；其余是版本和绑定记录。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；同步工具没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 本机只跑了 Python 检查，没有编译 Rust；Rust 检查由本仓库 PR 的 GitHub 托管 CI 运行。指定服务器检查、真实播放器验收和发包都未执行；没有 GitHub Release，有没有打 Git 标签 `v0.1.0-rc.28`，以仓库的标签列表为准。

## 0.1.0-rc.27 — 2026-12-31

- Build 20261231.001 把播放器子集改绑到服务器 master 提交 `b024b400728ff8e5af9a1c787645c71103ea2e68`，在服务器标签 `v0.9.0-rc.33` 之后，不是发布版本；规范的 `info.version` 仍是 0.9.0-rc.33。完整规范只用来核对，不公开。相对上次绑定的 `4877fc468c523b3a5c1084384a2dc505f82a95ef`（Build 20261227.003），播放器子集从 199 个操作增加到 200 个，从 282 个结构增加到 284 个，没有删除操作、结构或字段，原有的默认值不变：
  - 新增 `GET /users/me/history/all`（`features.history_all`）：把本账号在 Emby 兼容客户端里的播放和 `GET /users/me/history` 的记录排在一起，从新到旧，一起分页，`total` 一起计数；可以用 `media_id`、`episode_id` 筛选。原来的 `GET /users/me/history` 不变。旧服务器没有这个路径，回 404。
  - 新增结构 `AllHistoryPage`、`AllHistoryItem`。`availability` 说明还能不能播，`watched_measured` 说明观看时间是实报还是估计，`removable` 说明能不能单条移除。
- 新增的必有能力项：`features.history_all`。
- SDK 版本 0.1.0-rc.26 → 0.1.0-rc.27：只换版本号，源码、公开的类型和 Cargo 依赖声明都不变；SDK 没有封装观看记录。
- 文档：`docs/browsing.md` 新增一段；README、README_en 和 SDK README 里的标签名单改成现状（0.1.0-rc.15 到 0.1.0-rc.26 都打了 Git 标签）；另改 `docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md` 和 spec README。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；同步工具没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 本机只跑了 Python 检查，没有编译 Rust；Rust 检查由本仓库 PR 的 GitHub 托管 CI 运行。指定服务器检查、真实播放器验收和发包都未执行；没有 GitHub Release，有没有打 Git 标签 `v0.1.0-rc.27`，以仓库的标签列表为准。

## 0.1.0-rc.26 — 2026-12-27

- Build 20261227.003 把播放器子集改绑到服务器 master 提交 `4877fc468c523b3a5c1084384a2dc505f82a95ef`，在服务器标签 `v0.9.0-rc.33` 之后，不是发布版本；规范的 `info.version` 仍是 0.9.0-rc.33。完整规范只用来核对，不公开。相对上次绑定的 `eab02c974409671cc4b9ca42d82331ed79d50ab7`（Build 20261227.002），播放器子集仍是 199 个操作、282 个结构，没有删除操作、结构或字段，有一个默认值变了：
  - `GET /media/{id}/subtitles/search` 的 `include_machine_translated` 不再有固定的默认值。以前不带等于 false；现在不带就用管理员的默认值，所以结果里可能出现机器翻译。带 `true` 或 `false` 都照请求，`true` 不再需要管理员允许。
  - 能力文档的 `subtitle_search` 多了可选的 `machine_translated_default`：管理员的默认值，播放器的开关从这个值开始。旧服务器没有这个字段，当作 false。
  - 结果里的 `machine_translated` 只改了说明，机器翻译仍然都标出来。
- 没有新增的必有能力项。
- SDK 版本 0.1.0-rc.25 → 0.1.0-rc.26：只换版本号，源码、公开的类型和 Cargo 依赖声明都不变；SDK 不调用字幕搜索。
- 文档：`docs/subtitles.md` 新增一段；另改 `docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、README、README_en、SDK README 和 spec README。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；同步工具没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 本机只跑了 Python 检查，没有编译 Rust；Rust 检查由本仓库 PR 的 GitHub 托管 CI 运行。指定服务器检查、真实播放器验收和发包都未执行；没有 GitHub Release，有没有打 Git 标签 `v0.1.0-rc.26`，以仓库的标签列表为准。

## 0.1.0-rc.25 — 2026-12-27

- Build 20261227.002 把播放器子集改绑到服务器 master 提交 `eab02c974409671cc4b9ca42d82331ed79d50ab7`，在服务器标签 `v0.9.0-rc.33` 之后，不是发布版本；规范的 `info.version` 仍是 0.9.0-rc.33。完整规范只用来核对，不公开。相对上次绑定的 `f4e76758be95efe7efb5c85c54347a8c42c014fc`（Build 20261227.001），播放器子集仍是 199 个操作、282 个结构，没有删除操作、结构或字段，原有的默认值不变：
  - 看到哪一集（`features.last_watched_episode`）：`GET /media/{id}` 的剧集，`user_state` 多了 `last_watched_episode`（看过的单集里季号、集号最大的）和 `episode_after_last_watched`（它后面第一集能播的）。列表里没有这两个键，没有键不等于 null。`next_episode` 的规则不变。
  - `next_episode` 在各处都多了必有、可以为 null 的 `last_played_at`。
  - 旧规范不允许这些对象带别的字段，按旧规范严格校验的客户端会拒绝以上三个新字段。
  - 只改说明：`DolbyVisionFacts` 和 `Version.hdr_type_source` 写明，杜比视界结论也可能来自元数据服务，这时来源是 `provider`，`version_major` 和 `version_minor` 是 null。
- 新增的必有能力项：`features.last_watched_episode`。
- SDK 版本 0.1.0-rc.24 → 0.1.0-rc.25：只换版本号，源码、公开的类型和 Cargo 依赖声明都不变；SDK 不解析这几个字段。
- 文档：`docs/browsing.md` 新增一段；另改 `docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、README、README_en、SDK README 和 spec README。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；同步工具没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 本机只跑了 Python 检查，没有编译 Rust；Rust 检查由本仓库 PR 的 GitHub 托管 CI 运行。指定服务器检查、真实播放器验收和发包都未执行；没有 GitHub Release，有没有打 Git 标签 `v0.1.0-rc.25`，以仓库的标签列表为准。

## 0.1.0-rc.24 — 2026-12-27

- Build 20261227.001 把播放器子集改绑到服务器 master 提交 `f4e76758be95efe7efb5c85c54347a8c42c014fc`，在服务器标签 `v0.9.0-rc.33` 之后，不是发布版本；规范的 `info.version` 仍是 0.9.0-rc.33。完整规范只用来核对，不公开。相对上次绑定的 `75cddeabff13526f9238e4490cc1d4afb167964b`（Build 20261226.001），播放器子集从 198 个操作增加到 199 个，没有删除操作、结构或字段，原有的默认值不变：
  - 图片版本标签（`features.image_tags`）：作品、季、单集、人物和个人列表多了 `image_tags`，图集和 `Media.logos` 的每一项多了 `tag`。取图时用 `v` 带回标签，来自 TMDB 的图可以存 30 天不用再问；其他的图可以存，每次用之前用 `If-None-Match` 核对。以前所有图片都是 `no-store`，媒体库的封面和背景图现在还是。没有这个标志的服务器对 `v` 回 400。
  - 电视直播能转发 HLS：`GET /iptv/streams/{id}/open` 可能返回播放列表，里面的内容用新接口 `GET /iptv/streams/{id}/r/{name}` 读。
  - 电视直播的结束原因：`kicked` 去掉，换成 `stopped_by_admin`、`stopped_by_owner`；被账号新开的一路顶掉时是 `replaced`。收到这三种都不要自己重新开始。服务器仍然不会读取频道列表，现在没有频道可看。
- 新增的必有能力项：`features.image_tags`。
- SDK 版本 0.1.0-rc.23 → 0.1.0-rc.24：只换版本号，源码、公开的类型和 Cargo 依赖声明都不变；SDK 取图时不带标签，只返回图片内容，也不调用直播接口。
- 文档：`docs/images.md` 新增一节讲怎么存图片，`docs/television.md` 补上 HLS 和新的结束原因，`docs/credentials-in-headers.md` 改一行；另改 `docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、README、README_en、SDK README 和 spec README。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；同步工具没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 本机只跑了 Python 检查，没有编译 Rust；Rust 检查由本仓库 PR 的 GitHub 托管 CI 运行。指定服务器检查、真实播放器验收和发包都未执行；没有 GitHub Release，有没有打 Git 标签 `v0.1.0-rc.24`，以仓库的标签列表为准。

## 0.1.0-rc.23 — 2026-12-26

- Build 20261226.001 把播放器子集改绑到服务器 master 提交 `75cddeabff13526f9238e4490cc1d4afb167964b`，在服务器标签 `v0.9.0-rc.33` 之后，不是发布版本；规范的 `info.version` 仍是 0.9.0-rc.33。完整规范只用来核对，不公开。相对上次绑定的 `82d1773421f824e8cbee6e37d9baf6d99c8ff096`（Build 20261225.004），播放器子集从 179 个操作增加到 198 个，没有删除操作、结构或字段，原有的默认值不变：
  - 电视直播，19 个操作：频道、分组、收藏频道、首选线路，以及开始播放、取流、换线路、心跳、结束。**服务器还不会读取频道列表，现在没有频道可看**，节目单、台标和回看也还没有，能力项里没有直播。
  - 只改说明的两处：`community_rating_count` 什么时候是 0、什么时候是 null；离线补报和 `PUT /users/me/media/{id}/state` 都要写时，必须先补报。
- 能力项没有变化。
- 改正 `docs/playback.md`：上一版说同一次播放还要写 `PUT …/state` 时，不带 `position_ms`、`played_count`、`played_at` 就行，这是错的。现在写明要先补报。
- SDK 版本 0.1.0-rc.22 → 0.1.0-rc.23：只换版本号，源码、公开的类型和 Cargo 依赖声明都不变；SDK 不调用直播接口。
- 文档：新增 `docs/television.md`，`docs/playback.md`、`docs/errors.md`、`docs/browsing.md` 各改一处或两处；另改 `docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、README、README_en、SDK README 和 spec README。
- 检查：`tools/contract.py` 允许的播放器路径加上 `/iptv`，检查测试加一条。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；同步工具没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 本机只跑了 Python 检查，没有编译 Rust；Rust 检查由本仓库 PR 的 GitHub 托管 CI 运行。指定服务器检查、真实播放器验收和发包都未执行；没有 GitHub Release，有没有打 Git 标签 `v0.1.0-rc.23`，以仓库的标签列表为准。

## 0.1.0-rc.22 — 2026-12-25

- Build 20261225.004 把播放器子集改绑到服务器 master 提交 `82d1773421f824e8cbee6e37d9baf6d99c8ff096`，在服务器标签 `v0.9.0-rc.33` 之后，不是发布版本；规范的 `info.version` 仍是 0.9.0-rc.33。完整规范只用来核对，不公开。相对上次绑定的 `029f59c467270ffd4bc2fdc859fc35d534a89255`（Build 20261225.003），播放器子集从 178 个操作增加到 179 个，没有删除操作、结构或字段，原有的默认值不变：
  - 离线播放补报（`features.play_records_progress`）：`POST /users/me/play-records` 除了计入观看统计，还更新续播位置和已看状态。服务器按 `ended_at` 排先后，和什么时候补报无关；回包多一个 `states_updated`。没有这个标志的服务器照旧只计入统计，也不回这个字段。
  - 按月读观看统计（`features.viewing_stats_months`）：新接口 `GET /users/me/viewing-stats/months`，超出保留期的月份也有。
  - 当前用户的 `library_ids` 不再包含策略禁止的媒体库。
- 新增的必有能力项：`features.play_records_progress`、`features.viewing_stats_months`。
- SDK 版本 0.1.0-rc.21 → 0.1.0-rc.22：只换版本号，源码、公开的类型和 Cargo 依赖声明都不变；SDK 不调用上面两个接口。
- 文档：`docs/playback.md` 补上按月统计和离线补报的规则，`docs/downloads.md`、`docs/browsing.md` 各改一句；另改 `docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、README、README_en、SDK README 和 spec README。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；工具本身没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 本机只跑了 Python 检查，没有编译 Rust；Rust 检查由本仓库 PR 的 GitHub 托管 CI 运行。指定服务器检查、真实播放器验收和发包都未执行；没有 GitHub Release，有没有打 Git 标签 `v0.1.0-rc.22`，以仓库的标签列表为准。

## 0.1.0-rc.21 — 2026-12-25

- Build 20261225.003 把播放器子集改绑到服务器 master 提交 `029f59c467270ffd4bc2fdc859fc35d534a89255`，在服务器标签 `v0.9.0-rc.33` 之后，不是发布版本；规范的 `info.version` 仍是 0.9.0-rc.33。完整规范只用来核对，不公开。相对上次绑定的 `bf6da300fa92f602182c98ed1927600dca09a470`（Build 20261225.002），播放器子集从 170 个操作增加到 178 个，没有删除操作、结构或字段，原有的默认值不变：
  - 服务器自己存的字幕（`features.subtitle_search`）：`GET /media/{id}/subtitles` 带 `include_stored=true` 时，在网盘字幕后面列出这个版本存的字幕，最多 20 份；取票和读取的办法不变。
  - 上传：`POST /media/{id}/subtitles/uploads`，`srt`、`ass`、`ssa`、`vtt` 或 zip、7z 压缩包，最多 2 MiB。
  - 在线搜索和下载：`GET /media/{id}/subtitles/search`、`POST /media/{id}/subtitles/downloads`；没有马上下完时用 `GET /subtitle-downloads/{id}` 查进度，要人填验证码时用 `GET`、`POST /subtitle-downloads/{id}/challenge`。现在有没有字幕站可用，看顶层的 `subtitle_search.enabled`。
  - 删除：`DELETE /media/{id}/subtitles/{subtitle_id}`，以及给不放行 DELETE 的网络用的 POST 写法。
  - `error.reason` 新增 `no_provider`、`no_provider_for_media`、`media_unclassified`、`attempts_exhausted`、`expired`。
  - 流量包的 `remaining_bytes` 写明最多显示 2^53 − 1；收窄条件的筛选计数同时要算的太多时，会回 503 并带 `Retry-After`。
- 新增的必有能力项：`features.subtitle_search` 和顶层的 `subtitle_search` 对象，以及和播放器无关的 `features.administration_condition_groups`。规范写明 `features` 里只放布尔值。
- SDK 版本 0.1.0-rc.20 → 0.1.0-rc.21：只换版本号，并在一项测试核对的 `error.reason` 清单里加上新的五个值；公开的类型和 Cargo 依赖声明不变，SDK 还不调用新的字幕接口。
- 文档：`docs/subtitles.md` 新增一节，写列表、上传、搜索、下载、验证码、删除和限制；另改 `docs/browsing.md`、`docs/playback.md`、`docs/errors.md`、`docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、README、README_en、SDK README 和 spec README。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入。`tools/contract.py` 允许的播放器路径加了 `subtitle-downloads`，对应的检查测试也加了一条。`spec/SOURCE.json` 的扩展字段保留并更新。
- 本机只跑了 Python 检查，没有编译 Rust；Rust 检查由本仓库 PR 的 GitHub 托管 CI 运行。指定服务器检查、真实播放器验收和发包都未执行；没有 GitHub Release，有没有打 Git 标签 `v0.1.0-rc.21`，以仓库的标签列表为准。

## 0.1.0-rc.20 — 2026-12-25

- Build 20261225.002 把播放器子集改绑到服务器 master 提交 `bf6da300fa92f602182c98ed1927600dca09a470`，在服务器标签 `v0.9.0-rc.33` 之后，不是发布版本；规范的 `info.version` 仍是 0.9.0-rc.33。完整规范只用来核对，不公开。相对上次绑定的 `38299529035448dcb384a0d343b7093a63ff5ee4`（Build 20261225.001），播放器子集从 169 个操作增加到 170 个，没有删除操作、结构或字段。原有的默认值和已发出的游标不变，新能力都有能力标志：
  - 作品和合集放在同一个列表里（`features.media_with_collections`）：新接口 `GET /media/with-collections`，参数同 `GET /media`，一个顺序、一个总数、一个游标。不能按相关度排，不写 `sort` 时一律按片名排。
  - 作品列表：`sort_then` 再加最多三个排序（`features.media_sort_multi`）；按收藏时间排 `favorited_desc`、`favorited_asc`（`features.media_sort_favorited`）；`person_ids` 几个人物中的任一个，`GET /episodes` 也收（`features.media_person_ids`）；`name_from`、`name_before` 片名范围（`features.media_name_range`）。
  - `GET /media/facets/{kind}` 可用 `years`、`official_ratings`、`resolutions`、`min_rating`、`collection_id` 收窄计数（`features.media_facet_filters`）；`next_cursor` 最长从 4096 变成 8192 个字符。
  - `GET /collections` 可按成员的类型、年份、分类、人物、分级、画质、评分筛，也可按合集自己的收藏和改动时间筛（`features.collection_filters`）。
  - `GET /persons` 带 `sort` 时不用搜索词，`media_type` 只算某一类作品（`features.person_browse`）。
  - `GET /media/counts` 和 `GET /media/ids` 的参数表补上了 `network_ids`、`networks`、`company_ids`、`companies`，0.1.0-rc.19 记的已知问题到此解决。
  - 服务器修复：`GET /media` 用这四个参数筛选、又没有别的列表筛选时，第二页不再回 400；0.9.0-rc.33 和更早的服务器仍然会，见 `docs/browsing.md`。
- 新增的必有能力项：上面八个标志，加上和播放器无关的 `features.administration_pmms_conditions`；`limits.media_sort_keys_max`（4）、`limits.media_person_ids_max`（20）。
- `spec/OPERATIONS.json`：多了 `GET /media/with-collections` 一个操作，结构摘要都不变。
- SDK 版本 0.1.0-rc.19 → 0.1.0-rc.20：`features` 里不是布尔值的项当作没有这个能力。以前只要有一项不是布尔值，整份能力表都读不出来，登录和播放都做不了。到这次绑定的提交为止，服务器没有发过这样的项，但以后的版本可能会，连接前请先升级 SDK。新增一项测试。公开的类型和 Cargo 依赖声明不变。
- 文档：`docs/browsing.md` 新增这一批的说明；另改 `docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、README、README_en、SDK README 和 spec README。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；工具本身没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 本机只跑了 Python 检查，没有编译 Rust；Rust 检查由本仓库 PR 的 GitHub 托管 CI 运行。指定服务器检查、真实播放器验收和发包都未执行；没有 GitHub Release，有没有打 Git 标签 `v0.1.0-rc.20`，以仓库的标签列表为准。

## 0.1.0-rc.19 — 2026-12-25

- Build 20261225.001 把播放器子集改绑到服务器 master 提交 `38299529035448dcb384a0d343b7093a63ff5ee4`，在服务器标签 `v0.9.0-rc.33` 之后，不是发布版本；规范的 `info.version` 仍是 0.9.0-rc.33。完整规范只用来核对，不公开。相对上次绑定的 `3ed0549edb36b036d9a5b6ec0205a67d48df4d58`（Build 20261224.003），播放器子集仍是 169 个操作，没有删除操作、结构或字段：
  - 被顶掉时说得清楚：账号同时播放数满了、由新的播放顶掉旧的时，旧会话续票、查询、上报进度和申请字幕票据都回 409 `session_ended`，`error.reason` 是新的 `replaced`，不需要声明过 `stop`。视频流请求本身的回答不变，续一次票就能知道原因。没有能力标志；更早的服务器在 Nimbus 私有模式下回 401，其他情况续票照常成功。收到后停止播放，提示账号正在别处播放，不要自动新建会话。
  - 会话只认准备它的那次登录：换成别的登录的令牌（包括 `POST /sessions/refresh` 发出的新令牌）回 404 `not_found`，私有模式以前回 401。401 现在只表示令牌或登录本身失效。
  - 外挂字幕（`features.progress_subtitle_source`）：进度上报新增可选的 `subtitle_source`（`external` 或 `local`）和 `external_subtitle_id`，回包 `ProgressAck` 新增同名的两个必有字段（可为 null）。更早的服务器不认识，会回 400，也不返回，解码时要允许缺少。
  - `GET /media` 的 `sort` 不再有默认值：带搜索词又不写 `sort` 时按相关度排，以前按片名排；不带搜索词仍按片名排。`features.media_search_relevance` 分不出新旧服务器，所以搜索时请写明 `sort`。
  - 用 `admission` 域结束自己的一路 SXAPI 播放，现在会话也一起结束。
  - Nimbus 私有模式下，会话没有正在播的流时续票也算开始播放，会查管理员的 IP 规则，可能回 403 `ip_restricted`。
- 已知问题，原样照抄：`GET /media/counts` 和 `GET /media/ids` 的参数表仍然漏了 `network_ids`、`networks`、`company_ids`、`companies`，服务器实际接受。
- `spec/OPERATIONS.json`：操作不变，只有 `StreamTicket`、`PlaybackProgress`、`ProgressAck` 三个结构的摘要变了（`StreamTicket` 只是说明文字变化）。
- SDK 版本 0.1.0-rc.18 → 0.1.0-rc.19：`Progress` 新增可选的 `subtitle_source`（新类型 `SubtitleSource`）和 `external_subtitle_id`，用结构体字面量构造 `Progress` 的代码要补上这两项。服务器不会接受的组合在发请求前就返回 `Error::InvalidInput`，服务器没有这个能力时返回 `Error::UnsupportedFeature`。新增一项测试。Cargo 依赖声明不变。
- 文档：`docs/playback.md` 新增「Which subtitles are on」一节，「When playback is cut off」的表按新旧服务器分开写；另改 `docs/browsing.md`、`docs/authentication.md`、`docs/errors.md`、`docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、README、README_en、SDK README 和 spec README。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；工具本身没有改。`tools/check_sdk_contract.py` 的核对表加上两个新字段。`spec/SOURCE.json` 的扩展字段保留并更新。
- 本机只跑了 Python 检查，没有编译 Rust；Rust 检查由本仓库 PR 的 GitHub 托管 CI 运行。指定服务器检查、真实播放器验收和发包都未执行；没有 GitHub Release，有没有打 Git 标签 `v0.1.0-rc.19`，以仓库的标签列表为准。

## 0.1.0-rc.18 — 2026-12-24

- Build 20261224.003 把播放器子集改绑到服务器 master 提交 `3ed0549edb36b036d9a5b6ec0205a67d48df4d58`，在服务器标签 `v0.9.0-rc.33` 之后，不是发布版本；规范的 `info.version` 仍是 0.9.0-rc.33。完整规范只用来核对，不公开。相对上次绑定的 `2304ad7f7595da8ea83d72517aab098146c22081`（Build 20261224.002），播放器子集仍是 169 个操作，没有删除操作、结构或字段：
  - 流量包：管理员可以给用户加额外流量，月额度用完后先扣流量包。`GET /users/me/traffic` 新增必有的 `extra_traffic`（`used_bytes`、`remaining_bytes`、`active_packs`、`next_expires_at`），更早的服务器不返回，也没有能力标志，解码时要允许缺少。
  - 流量包有剩时照常播放，`state` 仍是 `within_quota`，即使 `used_bytes` 已经达到 `quota_bytes`。判断「用完了」只看 `state`，不要自己拿两个数比。
  - 403 `monthly_traffic_exhausted` 现在表示月额度用完、也没有还能用的流量包（过期或被收回的不算），错误对象新增可选的 `extra_remaining_bytes`，总是 0。
  - `features.integrations_library_events`、`limits.library_events_page_size_max` 和 `limits.library_events_retention_days` 是给服务对接用的，播放器不用管。
- 已知问题，原样照抄：`GET /media/counts` 和 `GET /media/ids` 的参数表仍然漏了 `network_ids`、`networks`、`company_ids`、`companies`，服务器实际接受。
- `spec/OPERATIONS.json` 不变。
- SDK 版本 0.1.0-rc.17 → 0.1.0-rc.18：源码和 Cargo 依赖声明都不变。SDK 没有给流量接口写类型，用 HTTP 读。
- 文档：`docs/playback.md` 的流量一节写明流量包；另改 `docs/errors.md`、`docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、README、README_en、SDK README 和 spec README。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；工具本身没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 本机只跑了 Python 检查，没有编译 Rust；Rust 检查由本仓库 PR 的 GitHub 托管 CI 运行。指定服务器检查、真实播放器验收和发包都未执行；没有 GitHub Release，有没有打 Git 标签 `v0.1.0-rc.18`，以仓库的标签列表为准。

## 0.1.0-rc.17 — 2026-12-24

- Build 20261224.002 把播放器子集改绑到服务器 master 提交 `2304ad7f7595da8ea83d72517aab098146c22081`，在服务器标签 `v0.9.0-rc.33` 之后，不是发布版本；规范的 `info.version` 仍是 0.9.0-rc.33，所以要看能力标志，不要看版本号。完整规范只用来核对，不公开。相对上次绑定的 `22cd840ab8610463715c76099dbe65b8ada074b1`（Build 20261224.001），播放器子集从 168 个操作增加到 169 个，没有删除操作、结构或字段：
  - 昵称和头像（`features.profile_editing`）：新操作 `PATCH /users/me/profile` 改自己的昵称，传 null 或空字符串就清掉。`User`、`OwnAccount` 新增必有的 `display_name` 和 `avatar`（都可为 null），更早的服务器不返回，解码时要允许缺少。`display_name` 不为 null 时显示它，否则显示用户名；登录仍用用户名。
  - 错误：新增 400 `display_name_invalid`，`error.reason` 是 `empty`、`too_long` 或 `forbidden_characters`；新增 409 `display_name_taken`，昵称和别人的用户名相同。
  - 暂停时的进度上报：同一个会话里位置没变、两次都没有标 `completed` 的上报只更新会话，不改作品的最近播放时间和 `state_revision`，所以暂停着没关的片子不会一直排在「继续观看」最前面。请求和响应的结构不变，播放器照常上报。
  - `features.integrations_history_deletions` 和 `limits.history_deletions_retention_days` 是给服务对接用的，播放器不用管。
- 已知问题，原样照抄：`GET /media/counts` 和 `GET /media/ids` 的参数表仍然漏了 `network_ids`、`networks`、`company_ids`、`companies`，服务器实际接受。
- `spec/OPERATIONS.json` 新增 1 个操作；`User` 的哈希变了。
- SDK 版本 0.1.0-rc.16 → 0.1.0-rc.17：库代码和 Cargo 依赖声明都不变，只有一项测试跟着 `error.reason` 的新取值改。`display_name` 和 `avatar` 留在 `User.extra`，改昵称用 HTTP 调用。
- 文档：`docs/authentication.md` 新增「Display name and avatar」一节；`docs/playback.md` 写明暂停时怎么上报；另改 `docs/errors.md`、`docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、README、README_en、SDK README 和 spec README。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；工具本身没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 本机只跑了 Python 检查，没有编译 Rust；Rust 检查由本仓库 PR 的 GitHub 托管 CI 运行。指定服务器检查、真实播放器验收和发包都未执行；没有 GitHub Release，有没有打 Git 标签 `v0.1.0-rc.17`，以仓库的标签列表为准。

## 0.1.0-rc.16 — 2026-12-24

- Build 20261224.001 把播放器子集改绑到服务器提交 `22cd840ab8610463715c76099dbe65b8ada074b1`，也就是服务器 0.9.0-rc.33 的发布候选；规范的 `info.version` 是 0.9.0-rc.33。新能力看能力标志，不要看版本号。完整规范只用来核对，不公开。相对上次绑定的 `05509636ab918530e9327117a73956dd7c324c7e`（Build 20261223.001），播放器子集从 159 个操作增加到 168 个，没有删除操作：
  - 合并搜索（`features.search_hints`）：新操作 `GET /search`，一次搜作品、人物和单集，每组就是它自己那个接口的第一页，翻页回原接口接着翻。
  - 作品搜索（`features.media_search_relevance`）：`search` 除了片名，还能按原名、去掉标点的片名、拼音、TMDB 和 IMDb 编号、TMDB 上的片名、演职人员和相近写法找到；新排序 `relevance` 把最相符的排在前面，必须带 `search`。默认排序不变，搜索框请自己带上 `sort=relevance`。
  - 单集列表（`features.episode_list`）：`GET /episodes` 不带 `q` 时列出所有剧里有文件的单集，可以按编号、剧、季、收藏、已看、标签等筛选，有 5 种排序；带 `q` 时也能用这些筛选（`ids` 和 `sort` 除外）。返回的行改用 `Episode`，原来 `SearchEpisode` 的字段都还在；`SearchEpisode`、`SearchEpisodePage` 两个结构随之删除。`Episode` 新增必有的 `series_name`、`added_at`（都可为 null）和 `tags`。
  - 一个文件包含几集（`features.multi_episode_files`）：`Episode` 新增必有的 `episode_number_start`（可为 null），和 `episode_number_end` 一起给出这个文件的集数范围；继续观看、下一集和 `user_state.next_episode` 也带这一对字段。播放其中任何一集都从文件开头放，看完后每一集都算已看。
  - 列表筛选（`features.media_format_filters`）：`resolutions` 可以用 `1080p`、`720p`，`audio_formats` 可以用 `dts_hd_ma`、`surround_7_1`、`surround_5_1`、`stereo`；新筛选 `video_codecs`、`audio_codecs` 和对应的两个分面，可以做「只看本机能播的」。
  - `Media` 新增必有的 `library_ids`（`features.media_library_ids`）；播放列表详情改用 `PlaylistDetail`，多了可播条数、总时长、时长未知条数和已看条数（`features.playlist_totals`）。
  - 观看历史（`features.history_delete`、`features.history_purge`、`features.history_remove_summary`）：可以删除整部作品或一集的历史；账号设置 `history.delete_mode` 决定是隐藏还是真正删除；可以清掉以前隐藏的记录。`HistoryVisibility` 新增必有的 `deleted`、`last`。
  - 观看统计（`features.viewing_stats`、`features.viewing_stats_reports`）：读取和清空本人的观看统计；进度上报可以带 `played_ms`（实际播放时长）和 `rate`（倍速）；离线播放用 `POST /users/me/play-records` 补报。
  - 外挂字幕：文本字幕上限从 2 MiB 提高到 16 MiB，`limits.subtitle_bytes_max` 是 2097152 或 16777216。Nimbus 私有模式的服务器现在也能播 `pgs`、`vobsub` 等更多格式；还不能播的服务器把 `features.graphic_subtitles` 设成 false，这个标志以前总是 true。`vobsub` 要申请两次票，一次不带 `part`，一次带 `part=sub`；文件太大时回 413 `subtitle_too_large`。
  - `watched=` 筛选和显示的已看状态一致：逐集看完的剧算已看，又来新的一集后回到未看。没有能力标志。
  - 错误：作品列表的 400 可以带 `error.details`，说明是哪个参数不对；取流可能回 503 `credential_pool_exhausted`，按 `available_at` 决定什么时候再试；远端已经没有的图片从 502 改成 404。
- 这些「必有」字段旧服务器不会返回，解码时要允许缺少。
- 已知问题，原样照抄：`GET /media/counts` 和 `GET /media/ids` 的参数表仍然漏了 `network_ids`、`networks`、`company_ids`、`companies`，服务器实际接受。
- `spec/OPERATIONS.json` 新增 9 个操作；`Media`、`PlaybackProgress` 的哈希变了。
- SDK 版本 0.1.0-rc.15 → 0.1.0-rc.16，Cargo 依赖声明不变：
  - `Progress` 新增可选的 `played_ms` 和 `rate`：不填就不发送；超出范围是 `Error::InvalidInput`，服务器没有这个能力是 `Error::UnsupportedFeature`，都在发请求之前。
  - `Playback::subtitle` 的上限从 2 MiB 提高到 16 MiB。
  - 不兼容的地方（预发布版本上的变化）：用结构体字面量构造 `Progress` 的代码要加 `played_ms: None, rate: None`。
  - 其他新接口没有封装，用 HTTP 调用；新响应字段照旧留在 `extra`。新增 2 项测试。
- 检查工具：`tools/check_sdk_contract.py` 加上这两个字段；`tools/contract.py` 的播放器路径名单加上 `search`。
- 文档：`docs/browsing.md` 新增合并搜索、搜索相关度、单集列表、多集文件、列表筛选和历史删除的说明；`docs/playback.md` 新增「Viewing statistics and offline plays」一节；`docs/subtitles.md` 分开写 0.9.0-rc.32 和 0.9.0-rc.33；另改 `docs/errors.md`、`docs/images.md`、`docs/downloads.md`、`docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、README、README_en、SDK README 和 spec README。`docs/browsing.md` 里带 `ETag` 的读取接口数是 79。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；工具本身没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 本机只跑了 Python 检查，没有编译 Rust；Rust 检查由本仓库 PR 的 GitHub 托管 CI 运行。指定服务器检查、真实播放器验收和发包都未执行；这个版本只用 Git 标签 `v0.1.0-rc.16` 发布，没有 GitHub Release。

## 0.1.0-rc.15 — 2026-12-23

- Build 20261223.001 把播放器子集改绑到服务器提交 `05509636ab918530e9327117a73956dd7c324c7e`，也就是服务器 0.9.0-rc.32 的发布候选；规范的 `info.version` 是 0.9.0-rc.32。完整规范只用来核对，不公开。相对上次绑定的 `90227002830562f0ae679f72e45cb06f30f304fd`（Build 20261222.001），播放器子集从 147 个操作增加到 159 个，没有删除操作、结构或字段：
  - 遥控（`features.playback_controls`）：准备播放时用 `controls` 声明播放器能执行的命令（`pause`、`stop`）；命令从三处送到：进度回包新增的 `commands`、`GET /events` 的 `control` 事件、新操作 `GET /playback/sessions/{id}/commands`；执行后用新操作 `POST /playback/sessions/{id}/commands/{command_id}/ack` 确认。新操作 `POST /users/me/streams/{domain}/{id}/pause` 暂停本人在别的设备上的播放。声明过 `stop` 的会话被遥控停止后，409 `session_ended` 的错误体带 `reason`（`stopped_by_admin` 或 `stopped_by_owner`）；没声明的不带，播放器要按 `code` 停下来。停止后服务器不拦新会话，播放器不要自动重建，等观众自己点。
  - 外挂字幕（`features.graphic_subtitles`）：`format` 从 4 种增加到 21 种，包括图形字幕 `pgs` 和 `vobsub`；每条字幕新增必有的 `kind`、`forced`、`hearing_impaired`、`default` 和 `parts`（可为 null）；`language` 不再总是 null；`delivery` 多一个值 `external_original_binary`；读取时可带 `part=sub` 取 VobSub 数据文件。服务器只透传，不解码。**Nimbus 私有模式目前只能播 `srt`、`vtt`、`ass`、`ssa`**，字幕列表也只列这四种，但能力标志仍是 true，要以列表为准。
  - 电视网和制作公司分开（`features.networks_companies`）：`Media` 新增必有的 `networks`、`companies`（可为 null，服务器还没读过的剧集就是 null）；`/media`、`/media/initials` 新增筛选 `network_ids`、`networks`、`company_ids`、`companies`；`/media/facets/{kind}` 新增 `networks`、`companies`；`POST /media/studio-counts` 可带 `kind`。`studios`、`studio_ids` 的含义不变。
  - 版本列表新增必有的 `default_version_id`（可为 null）：不指定版本、不带限制时会播放的那个版本。
  - 合集（`features.collection_details`、`features.favorite_collections`）：列表和详情新增必有的 `has_poster`、`has_backdrop`、`is_favorite`，列表另有必有的 `overview`（可为 null）；新操作 `GET`、`HEAD /collections/{id}/images/{kind}`；收藏合集的 5 个新操作在 `/users/me/favorites/collections` 下，和 Emby 客户端的合集收藏是同一份。
  - 成人片厂 logo（`features.pmms_studio_logos`）：新操作 `GET`、`HEAD /media/pmms/studios/{id}/images/logo`，片厂行新增可选的 `has_logo`。
  - 播放策略：账号没有任何播放策略时，准备播放和续票回 403 `playback_not_enabled`；策略拒绝的仍是 `playback_forbidden`。
  - 改密码：不管开没开两步验证，当前密码 15 分钟内错 10 次就回 429 `second_factor_rate_limited`（`Retry-After: 900`）。这不是登录失效，请提示「试错太多，15 分钟后再试」。服务器没有配好两步验证时回 503 `two_factor_unavailable`，不带 `Retry-After`，不要重试。
  - 创建个人凭据：没开两步验证的账号现在必须带 `current_password`，否则 403 `current_password_required`；密码错是 401 `current_password_incorrect`，登录仍然有效。
  - `POST /sessions/refresh`：请求格式补上了旧的 `stx_rt_`（最长 512 字节）。上一版记录的这个已知问题已在服务器侧修好。
- 已知问题，原样照抄：`GET /media/counts` 和 `GET /media/ids` 的参数表漏了 `network_ids`、`networks`、`company_ids`、`companies`，服务器实际接受。下次同步时补上。
- `spec/OPERATIONS.json` 新增 12 个操作和 4 个遥控结构的哈希；`OwnCredentialRefresh`、`Media`、`VersionPage`、`PlaybackRequest`、`ProgressAck`、`SubtitleInventory` 的哈希变了。
- SDK 版本 0.1.0-rc.14 → 0.1.0-rc.15，Cargo 依赖声明不变：
  - 遥控：`PlaybackRequest` 新增 `controls`（空的不发送；重复是 `Error::InvalidInput`，服务器没有这个能力是 `Error::UnsupportedFeature`）；`ProgressAck` 新增 `commands`，旧服务器没有这个字段时是空的；新增 `Playback::commands` 和 `Playback::acknowledge`，后者在发请求前拒绝和命令不符的 `Applied`。
  - `Error::Http` 新增 `reason`，规则和 `code` 一样：只留有长度限制、不像凭据的短标识。
  - `Client::refresh` 接受旧的 `stx_rt_`；`AuthenticatedClient::image` 接受合集的海报和背景图。
  - 不兼容的地方（预发布版本上的变化）：用结构体字面量构造 `PlaybackRequest` 的代码要加 `controls: Vec::new()`；匹配 `Error::Http` 时逐个列出字段的代码要加 `reason` 或 `..`。
  - 其他新响应字段照旧留在 `extra`。`Playback::subtitle` 仍只读 2 MiB 以内，VobSub 只读到索引。新增 3 项测试。
- 检查工具：`tools/check_sdk_contract.py` 和 `tools/contract.py` 加上遥控结构；`tools/check_credentials.py` 把 `stx_rt_` 也当作凭据。
- 文档：`docs/playback.md` 新增「Remote control」和「When playback is cut off」两节，后一节说明播放中途断掉时怎么分辨到期、被停止、被同账号的另一路播放挤掉、播放名额占满和登录失效，只有到期才可以自动新建一次会话；`docs/subtitles.md` 新增「More formats」一节；`docs/authentication.md` 写明播放会话的请求一直用打开它的那个登录令牌；另改 `docs/browsing.md`、`docs/images.md`、`docs/errors.md`、`docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、README、README_en、SDK README 和 spec README。上一版写成「0.9.0-rc.31 之后的服务器」的能力，现在都写明是 0.9.0-rc.32。`docs/browsing.md` 里带 `ETag` 的读取接口数是 77。
- 上一个版本 0.1.0-rc.14 只合入、没有打标签。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；工具本身没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 本机只跑了 Python 检查，没有编译 Rust；Rust 检查由本仓库 PR 的 GitHub 托管 CI 运行。指定服务器检查、真实播放器验收和发包都未执行；这个版本只用 Git 标签 `v0.1.0-rc.15` 发布，没有 GitHub Release。

## 0.1.0-rc.14 — 2026-12-22

- Build 20261222.001 把播放器子集改绑到服务器 master 提交 `90227002830562f0ae679f72e45cb06f30f304fd`，在服务器标签 `v0.9.0-rc.31` 之后，没有打标签；规范的 `info.version` 仍是 0.9.0-rc.31。完整规范只用来核对，不公开。在绑定提交上重新跑规范生成脚本，除 Windows 换行外没有变化。相对上次绑定的 `452379b967e3edf91e1312929003fa71c4c31be6`（Build 20261221.002），播放器子集从 146 个操作增加到 147 个，没有删除操作、结构或字段：
  - 新操作 `GET /media/counts`（`features.media_counts`）：用和作品列表一样的筛选条件，一次返回作品、电影、剧集、成人作品、单集和合集的数量。
  - `/media`、`/media/initials`、`/media/ids` 新增筛选 `ids`（`features.media_ids_filter`）、`person_id`（`features.media_person_filter`）、`years` 和 `name_prefix`（`features.media_sort_filters_2`）；`/media` 和 `/media/initials` 新增排序 `created_asc`、`last_played_asc`、`play_count_asc`、`favorite_first`。
  - 新增必有的响应字段（`features.media_list_fields`）：`Media.added_at`、`Media.sort_name`（可为 null），作品和单集 `user_state` 的 `played_count`、`last_played_at`（可为 null），`Episode.version_count`。
  - 季（`features.season_list_state`）：`GET /media/{id}/seasons` 每季带 `user_state`；`GET /users/me/favorites` 会列出收藏的季，`PersonalFavorite` 新增必有的 `season_number`（可为 null）。同一部剧可能同时有整剧和季两种行，要用 `item_id` 加 `season_number` 区分。
  - 人物作品（`features.person_work_credits`）：`GET /persons/{id}/media` 每项带 `credits`，可用 `kind=cast` 或 `kind=crew` 筛选。
  - 播放进度（`features.progress_play_state`）：可以带 `paused`、`audio_track_index`、`subtitle_track_index`；`ProgressAck` 和 `OwnStream` 多了对应的必有字段（可为 null）。
  - 写观看状态（`features.state_history_write`）：`PUT /users/me/media/{id}/state` 可以写 `position_ms`、`played_count`、`played_at`，用于补记离线播放。
  - 外部播放器链接（`features.external_link_labels`）：签发时可带 `open_with`、`player`；列表新增必有的 `title`、`open_with`、`player`（都可为 null）。
  - 登录安全：`PUT /users/me/password` 新增可选的 `second_factor`，账号开了两步验证时必须带，否则 403 `second_factor_required`；验证码错是 400 `invalid_second_factor`，错太多次是 429 `second_factor_rate_limited`。登录、刷新和开始播放可能返回 403 `ip_restricted`（前台 IP 规则）。密码登录的失败次数限制写进了说明；播放器用密码登录从不要求两步验证。
  - `CreateOwnCredential` 的 `second_factor` 和 `current_password` 只改了说明，服务器现在仍只校验格式。
- 仍然原样照抄的已知问题：`OwnCredentialRefresh.refresh_token` 的 pattern 没有包含说明里写的旧 `stx_rt_`；两处 400 响应说明重复同一句话。都要在服务器侧修。
- `spec/OPERATIONS.json` 新增 `GET /media/counts` 这一项。
- SDK 版本 0.1.0-rc.13 → 0.1.0-rc.14。Rust SDK 的 `Progress` 新增 `paused`、`audio_track_index`、`subtitle_track_index`（为 `None` 时不发送）；`Playback::progress` 在发请求前拒绝超出范围的轨道序号（`Error::InvalidInput`），服务器没有 `features.progress_play_state` 时带了任何一个就返回 `Error::UnsupportedFeature`（用准备播放时读到的能力表判断，不多发请求）。不兼容的地方：用结构体字面量构造 `Progress` 的代码要加这三个字段（预发布版本上的变化）。`ProgressAck` 的新字段和其他新响应字段照旧留在 `extra`。新增 1 项测试，Cargo 依赖声明不变。
- 检查工具：`tools/check_sdk_contract.py` 把这三个字段加进 `PlaybackProgress`。
- 文档：README、README_en、`docs/browsing.md`、`docs/playback.md`、`docs/authentication.md`、`docs/errors.md`、`docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、SDK README 和 spec README。`docs/browsing.md` 里带 `ETag` 的读取接口数改为 74，补上 0.9.0-rc.31 的 73。
- 上一个版本 0.1.0-rc.13 只合入、没有打标签。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；工具本身没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 本机只跑了 Python 检查，没有编译 Rust；Rust 检查由本仓库 PR 的 GitHub 托管 CI 运行。指定服务器检查、真实播放器验收和发包都未执行；这个版本还没有 Git 标签和 GitHub Release。

## 0.1.0-rc.13 — 2026-12-21

- Build 20261221.002 把播放器子集改绑到服务器 master 提交 `452379b967e3edf91e1312929003fa71c4c31be6`。这是 #724 的合并提交，对应 streamix_server#581 二期（个人凭据统一），在服务器标签 `v0.9.0-rc.31` 之后，没有打标签；规范的 `info.version` 仍是 0.9.0-rc.31。完整规范只用来核对，不公开，这次的变化与播放器子集相同。在绑定提交上重新跑 `docs/api/sxapi/generate.py`，除 Windows 换行外没有变化。相对上次绑定的 `c37ba7f10c0150192de217723ff238b3f0eab661`（Build 20261221.001），播放器子集仍是 146 个操作，没有删除操作、结构或字段：
  - `CreateOwnCredential`（`POST /account/credentials`）新增三个可选字段：
    - `purposes`：这把凭据能用在哪些接口，取 `user.sxapi`、`user.native`、`user.ecal`，1 到 3 个、不重复；省略等于三个都选。
    - `second_factor`：`code` 或 `recovery_code` 二选一。
    - `current_password`：没开两步验证的账号再输一次当前密码。
    - 后两个字段服务器目前只校验格式，不强制；登录安全线合入后才会按说明返回 403 `second_factor_required`、`current_password_required` 等错误。
  - `OwnCredential` 新增必有的 `token_prefix`（可为 null，仅供显示）、`kind`（`current`、`legacy_native`、`ecal_session`）和 `purposes`。
  - `OwnCredentialCreated` 的 `access_expires_at` 和 `created_login_id` 改为可为 null（`access_token` 本来就可以）：不含 `user.sxapi` 的凭据创建时不发首个登录。按必有非空解析这两个字段的客户端要改。
  - `POST /sessions/refresh`：凭据要带 `user.sxapi`，否则 403 `scope_required`；说明里写明也接受旧的 `stx_rt_`。
  - 创建和刷新两个操作的 403 说明补全；其余凭据操作只改了说明。
- 已知问题，原样照抄：`OwnCredentialRefresh.refresh_token` 的 pattern 还是 `^stx_sx(rt|ls)_[0-9a-f]{64}$`，没有包含说明里写的 `stx_rt_`；两处 400 响应说明重复同一句话。都要在服务器侧修。
- `spec/OPERATIONS.json` 没有变化：SDK 的类型化结构不含个人凭据管理。
- SDK 版本 0.1.0-rc.12 → 0.1.0-rc.13：只改版本号。源码、类型契约检查和 Cargo 依赖声明都不变；`Client::refresh` 仍只收 `stx_sxrt_` 和 `stx_sxls_`，旧的 `stx_rt_` 在发请求前就拒绝。
- 上一个版本 0.1.0-rc.12 只合入、没有打标签。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；工具本身没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 文档：README、README_en、`docs/versioning.md`、`docs/quickstart.md`、`docs/authentication.md`、`docs/client-request-headers.md`、SDK README 和 spec README。
- 本机只跑了 Python 检查，没有编译 Rust。本仓库的 GitHub 托管 runner 运行 50714279586 在提交 `b71dc0b6` 上全部通过：Rust 1.98.0 的 `cargo check`、严格 Clippy（`-D warnings`）和 33 项 Rust 测试（文档测试 0 项），以及 Python 检查和 OpenAPI 3.1 校验。指定服务器检查、真实播放器验收和发包都未执行；这个版本还没有 Git 标签和 GitHub Release。

## 0.1.0-rc.12 — 2026-12-21

- Build 20261221.001 把播放器子集改绑到服务器 master 提交 `c37ba7f10c0150192de217723ff238b3f0eab661`。这是 #718 的合并提交，对应 streamix_server#717 安全修复，排在 #716（streamix_server#612 插件热加载，`2a2200f1`）之后，都在服务器标签 `v0.9.0-rc.31` 之后，没有打标签；规范的 `info.version` 仍是 0.9.0-rc.31。完整规范只用来核对，不公开。在绑定提交上重新跑 `docs/api/sxapi/generate.py`，除 Windows 换行外没有变化。相对上次绑定的 `ea182800c6d40fa93f3dfc1403b88cb529a6e856`（Build 20261220.001），播放器子集仍是 146 个操作，结构没有变化，只改了一处说明：
  - `POST /sessions/refresh`（#718）：每客户端限流用的地址改为服务器 `[network]` 配置的客户端地址，即可信代理给的 X-Real-IP 或 TCP 对端，从不读 X-Forwarded-For；不知道时用 TCP 对端，没有对端仍是 503。原来的「对端」预算改称「客户端地址」预算，额度不变（1000/300s，单个密钥 10/300s）。
- 完整规范（不公开）里另有两单的变化，播放器子集不受影响：
  - #716：`AdminPlugin` 和 `AdminPluginDetail` 新增必有、可为 null 的 `runtime_state`、`runtime_generation`、`active_streams`、`draining_streams`、`runtime_failure_code`；`AdminSetPluginEnabled` 新增可选的 `drain`（默认 `graceful`，`immediate` 只在停用 nimbus 时可用）；七个 `/admin/plugins` 操作改了说明。
  - #718：三个设备链接操作（`POST /device-links`、`/device-links/token`、`/device-links/renew`）的限流地址说明同样改了。
- `spec/OPERATIONS.json` 没有变化。
- SDK 版本 0.1.0-rc.11 → 0.1.0-rc.12：只改版本号。源码、类型契约检查和 Cargo 依赖声明都不变。
- 上一个版本 0.1.0-rc.11 只合入、没有打标签。
- 服务器输出里两处 400 响应说明重复同一句话的问题还在（服务器接口线会在后续合并单里修），这里原样照抄。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；工具本身没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 文档：README、README_en、`docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、SDK README 和 spec README。
- 本机只跑了 Python 检查，没有编译 Rust。本仓库的 GitHub 托管 runner 运行 50660165199 在提交 `64a59033` 上全部通过：Rust 1.98.0 的 `cargo check`、严格 Clippy（`-D warnings`）和 33 项 Rust 测试（文档测试 0 项），以及 Python 检查和 OpenAPI 3.1 校验。指定服务器检查、真实播放器验收和发包都未执行；这个版本还没有 Git 标签和 GitHub Release。

## 0.1.0-rc.11 — 2026-12-20

- Build 20261220.001 把播放器子集改绑到服务器 master 提交 `ea182800c6d40fa93f3dfc1403b88cb529a6e856`（#713 的合并提交，对应 streamix_server#700，在服务器标签 `v0.9.0-rc.31` 之后，没有打标签；规范的 `info.version` 仍是 0.9.0-rc.31），完整规范只用来核对，不公开。在绑定提交上重新跑 `docs/api/sxapi/generate.py`，除 Windows 换行外没有变化。相对上次绑定的 `9fb428be8b3edba33db62cb36e50bee169c902df`（Build 20261219.002），播放器子集仍是 146 个操作，没有删除任何东西，只新增 #700 的单集文件状态：
  - `Episode` 和 `SeriesMetadataEpisode` 新增必有的 `has_file`：单集有没有当前文件（未被取代、文件存在、在启用来源的有效路径上），ECAL 的 `IsMissing` 取反；它只说明库存，不保证客户端能播。`SeriesMetadataEpisode.has_file` 与 `record_available` 同值。要区分「还没播出」和「缺集」，拿 `air_date` 跟今天比：为 null 或在今天之后就是还没播出。
  - 同两个结构新增必有、可为 null 的 `episode_number_end`：一个文件含多集时的末集号（Emby/Jellyfin 的 `IndexNumberEnd`），用来显示「第 3-4 集」。目前总是 null（入库拒收多集文件名），为 null 时显示单个 `episode_number`。
  - `GET /media/{id}/children` 和 `GET /episodes/{id}` 新增可选布尔查询参数 `include_missing`，默认 false，结果和以前一样；true 时也返回只有元数据的单集（`has_file=false`，`duration_ms` 为 null）。列表的签名游标绑定这个参数，换了设置再用旧游标是 400；不是布尔值也是 400。`GET /episodes/{id}` 不带它时，只有元数据的单集仍是 404。
  - `features` 新增必有的 `episode_has_file`（常量 true）。
  - `PUT /users/me/password` 只改了说明：422 `password_policy` 后改好密码照样重发，这个接口不带 Idempotency-Key。README、README_en 和 `docs/versioning.md` 里 rc.9 那段「用同一个 Idempotency-Key 重发」的说法随之改正。
  - 服务器输出里有两处 400 响应说明把同一句话写了两遍，这里原样照抄。
- `spec/OPERATIONS.json` 没有变化：`Episode` 不在 SDK 的类型化结构里。
- SDK 版本 0.1.0-rc.10 → 0.1.0-rc.11：只改版本号。源码、类型契约检查和 Cargo 依赖声明都不变。
- 上一个版本 0.1.0-rc.10 只合入、没有打标签。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；工具本身没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 文档：README、README_en、`docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、SDK README 和 spec README。
- 本机只跑了 Python 检查，没有编译 Rust。本仓库的 GitHub 托管 runner 运行 50588089953 在提交 `5ede19cf` 上全部通过：Rust 1.98.0 的 `cargo check`、严格 Clippy（`-D warnings`）和 33 项 Rust 测试（文档测试 0 项），以及 Python 检查和 OpenAPI 3.1 校验。指定服务器检查、真实播放器验收和发包都未执行；这个版本还没有 Git 标签和 GitHub Release。

## 0.1.0-rc.10 — 2026-12-19

- Build 20261219.002 把播放器子集改绑到服务器 master 提交 `9fb428be8b3edba33db62cb36e50bee169c902df`（#689 的合并提交，在服务器标签 `v0.9.0-rc.31` 之后，没有打标签；规范的 `info.version` 仍是 0.9.0-rc.31），完整规范只用来核对，不公开。在绑定提交上重新跑 `docs/api/sxapi/generate.py`，除 Windows 换行外没有变化。相对上次绑定的 `34bef303889731e110b8be702a7207594a73acb3`（Build 20261219.001），播放器子集仍是 146 个操作，没有删除任何东西，只新增 #563 的分发提示（只在 Nimbus 私有模式出现）：
  - `StreamTicket` 新增可选的 `delivery`，新结构 `DeliveryHint`：`state`（`hot`：读取起点的第一个窗口全在 Node 缓存；`warm`：第一个字节在缓存、窗口没全在；`cold`：第一个字节来自源站；续票时没有）、`first_byte_ms`（新单连接源站请求到响应头的估计毫秒数，取整到 10 ms，最大 60000）和 `throughput_bytes_per_second`（单连接源站读取速度，字节每秒）。每个字段都可缺省，缺省表示未知、不是 0；不认识的 `state` 当作没有状态，数字照用。
  - 私有 Nimbus 取流（`/nimbus-play/v1/sxapi`，GET 200 / 206）响应新增头 `X-Streamix-Delivery`：RFC 8941 Item，例如 `cold; first-byte-ms=850; throughput-bytes-per-second=1800000`。它比票据里的提示新，以它为准；不是合法 Item 就整个忽略，参数按名字读、不认识的忽略。浏览器可读（已加入 `Access-Control-Expose-Headers`）。
  - `features` 新增必有的布尔 `delivery_hint`：只有 Nimbus 私有模式且运行时给提示时为 true；为 true 也不保证每张票、每次读取都有提示。
  - 提示只帮播放器估算起播缓冲：直放、授权、配额、准入和错误都不变，实测速度仍是最终依据，服务器不转码。
- `spec/OPERATIONS.json` 只有 `typed_sdk_schema_sha256` 里 `StreamTicket` 的哈希变了。
- SDK 版本 0.1.0-rc.9 → 0.1.0-rc.10：只改版本号。Rust SDK 读视频票据时不拒收不认识的字段，`delivery` 被忽略；源码、类型契约检查和 Cargo 依赖声明都不变。
- 上一个版本 0.1.0-rc.9 已打注释标签 `v0.1.0-rc.9`（服务器 0.9.0-rc.31 契约，2026-12-19 经用户确认），README、README_en、SDK README、`docs/versioning.md` 和 CHANGELOG 里「还没有 Git 标签」的说法随之改正。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；工具本身没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 文档：README、README_en、`docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、SDK README 和 spec README。
- 本机只跑了 Python 检查，没有编译 Rust。本仓库的 GitHub 托管 runner 运行 50453066753 在提交 `4df5aa15` 上全部通过：Rust 1.98.0 的 `cargo check`、严格 Clippy（`-D warnings`）和 33 项 Rust 测试（文档测试 0 项），以及 Python 检查和 OpenAPI 3.1 校验。指定服务器检查、真实播放器验收和发包都未执行；这个版本还没有 Git 标签和 GitHub Release。

## 0.1.0-rc.9 — 2026-12-19

- Build 20261219.001 把播放器子集改绑到服务器 master 提交 `34bef303889731e110b8be702a7207594a73acb3`（服务器 RC31 版本号 PR #693 的合并提交；规范的 `info.version` 是 0.9.0-rc.31，两份规范文件和服务器标签 `v0.9.0-rc.31` 所在提交 `8c8c8ffe` 逐字节相同；服务器标签是私有的，所以来源记录里不写发布引用，仍标 UNRELEASED），完整规范只用来核对，不公开。在绑定提交上重新跑 `docs/api/sxapi/generate.py`，除 Windows 换行外没有变化。相对上次绑定的 `c4b92940f08caf0c5cea05ebddf0c5a3614520e3`（Build 20261216.001），播放器子集只有新增、没有删除，`spec/OPERATIONS.json` 从 144 个操作增至 146 个，`typed_sdk_schema_sha256` 不变：
  - **播放器要处理**（streamix_server#582）：改密码 `PUT /users/me/password` 新增 422 `password_policy`，结构 `ServicePasswordPolicyError`（`error.code`、`message`、`violations`、`policy`）。新密码少于 12 个 Unicode 字符是 `too_short`，超过 72 字节是 `too_long_bytes`，不认识的值按一般的「密码不符合规则」处理；服务器什么都没写，改好后可以用同一个 Idempotency-Key 重发。能力对象顶层新增必有的 `password_policy`（`ServicePasswordPolicy`：`min_chars` 12、`max_bytes` 72、`counts` 为 `unicode_chars`），不登录也能读，可以先在本地校验。`features.password_policy` 和改密码接口的说明随之改写。
  - **可选接入**（streamix_server#296）：新增 `GET` 和 `PUT /users/me/preferences/interface`。`InterfacePreferences` 的 `ui_language` 取 `zh-CN`、`zh-TW`、`en`、`ja` 或 null（null 表示没设置，跟随设备语言），带 `revision`；`InterfacePreferencesPatch` 要带 `expected_revision`，不一致回 409，重读后再提交。和 Web 端「界面语言」是同一份数据。`features.user_preferences` 和偏好、账号接口的说明随之改写。
  - **只需容忍**（streamix_server#581、#576、#585）：能力对象顶层新增必有的 `integrations`（`base_path`、`legacy_base_paths`）；`features` 新增必有的 `integrations_external`、`integrations_console_options`、`integrations_account_changes`；`limits` 新增必有的 `account_changes_page_size_max`、`account_changes_retention_days`、`account_tombstones_retention_days`。这些都给服务集成方用，对应接口不在播放器子集里；严格校验能力对象、拒收不认识字段的客户端要改成忽略。
  - `Capabilities.required` 由 5 项变成 7 项：`protocol`、`version`、`accepted_client_versions`、`features`、`limits`、`integrations`、`password_policy`。
- 0.1.0-rc.8（Build 20261216.001）只合入、没有打标签；RC31 对应的 Kit 标签打在 0.1.0-rc.9 上（`v0.1.0-rc.9`），不补打 rc.8。
- SDK 版本 0.1.0-rc.8 → 0.1.0-rc.9：只改版本号。Rust SDK 源码、类型契约检查和 Cargo 依赖声明都不变；能力对象的新顶层字段留在 `Capabilities` 的 `extra`，`features` 和 `limits` 本来就是映射。SDK 不封装改密码。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；工具本身没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 文档：README、README_en、`docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、SDK README 和 spec README。
- 本机只跑了 Python 检查，没有编译 Rust。本仓库的 GitHub 托管 runner 运行 50437454451 在提交 `a30dee99` 上全部通过：Rust 1.98.0 的 `cargo check`、严格 Clippy（`-D warnings`）和 33 项 Rust 测试（文档测试 0 项），以及 Python 检查和 OpenAPI 3.1 校验。指定服务器检查、真实播放器验收和发包都未执行；这个版本后来只打了 Git 标签 `v0.1.0-rc.9`，没有 GitHub Release。

## 0.1.0-rc.8 — 2026-12-16

- 这个版本只合入 main（合并提交 `31a9d281`），没有打 Git 标签；RC31 对应的 Kit 标签改打在 0.1.0-rc.9 上。
- Build 20261216.001 把播放器子集改绑到服务器 master 提交 `c4b92940f08caf0c5cea05ebddf0c5a3614520e3`（在服务器标签 `v0.9.0-rc.30` 之后，没有打标签；规范的 `info.version` 仍是 0.9.0-rc.30），完整规范只用来核对，不公开。相对上次绑定的 `70f1b7d61af5f56101ea48297dfe873a2350dbe1`（Build 20261214.002），播放器子集的操作和结构都没变，没有删除任何东西，播放器不用改：
  - 能力对象 `features` 新增三个必有、恒为 true 的标志。对应的接口都给服务集成方用，不在播放器子集里：`password_policy`（FXX-2854：console/health 公布密码规则，服务开号或改密码不合规时返回 422 `password_policy`）、`playback_endpoints`（#584：console/health 可带管理员公布的播放地址，匿名能力里永远没有地址）、`account_precheck`（#628：服务开号前可先检查用户名、邮箱和密码，不创建账号）。
  - 推荐和口味相关接口的说明补充 #575：所有账号播完的记录都会记入观看事件，供运营统计；关闭推荐时这些记录标为 `recommend_excluded`，以后也永远不用于推荐；关闭推荐不再删除观看事件。账号自己删除口味数据时仍会删除观看事件。
- `spec/OPERATIONS.json` 不变。完整规范在播放器子集之外另有服务集成的改动（账号预检、播放地址、密码规则等），不公开。
- SDK 版本 0.1.0-rc.7 → 0.1.0-rc.8：只改版本号，Rust SDK 源码、类型契约检查和 Cargo 依赖声明都不变。
- 上一个版本 0.1.0-rc.7 已打注释标签 `v0.1.0-rc.7`，README、README_en、SDK README 和 CHANGELOG 里「还没有 Git 标签」的说法随之改正。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；工具本身没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 文档：README、README_en、`docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、SDK README 和 spec README。
- 本机只跑了 Python 检查，没有编译 Rust。本仓库的 GitHub 托管 runner 运行 49578571144 在提交 `8d1d610a` 上全部通过：Rust 1.98.0 的 `cargo check`、严格 Clippy（`-D warnings`）和 33 项 Rust 测试（文档测试 0 项），以及 Python 检查和 OpenAPI 3.1 校验。指定服务器检查、真实播放器验收和发包都未执行；这个版本还没有 Git 标签和 GitHub Release。

## 0.1.0-rc.7 — 2026-12-14

- Build 20261214.002 把播放器子集改绑到服务器 master 提交 `70f1b7d61af5f56101ea48297dfe873a2350dbe1`（在服务器标签 `v0.9.0-rc.30` 之后，没有打标签；规范的 `info.version` 仍是 0.9.0-rc.30），完整规范只用来核对，不公开。相对上次绑定的 `90c34cc2c040ef213f20ea7e5c77e63fb1e35ed1`（Build 20261214.001），播放器子集仍是 144 个操作，没有删除任何操作、结构或字段，改了三处：
  - `Version` 新增必有、可为 null 的 `duration_ms`：整数毫秒（int64，最小 1），是 `duration_secs` 四舍五入的结果，来自扫描时读到的容器时长；未知时为 null。`duration_secs` 不变。
  - `SkipMarker.source`（`VersionDetail.markers` 的 `intro`、`recap`、`credits`、`preview`）从只有 `chapter_title` 的枚举改为开放取值：小写字母开头，只含小写字母、数字和下划线，1 到 32 字节。服务器现在只写 `chapter_title`；`detected`（音频检测）和 `manual`（管理员手动标注）已预留。不认识的值当作来源未知，区间照用。
  - 进度条缩略图的两个读取接口和 `features.trickplay` 的说明改为：服务器不解码视频，永远不生成缩略图，由客户端自己取帧；接口保留，每个可见版本都回答 404 `trickplay_unavailable`，`features.trickplay` 一直是 false。
- `spec/OPERATIONS.json` 只有 `Version` 结构的摘要变了。完整规范的改动和播放器子集相同，没有别的变化。
- SDK 版本 0.1.0-rc.6 → 0.1.0-rc.7：Rust SDK 的 `Version` 新增 `duration_ms: Option<i64>`，`tools/check_sdk_contract.py` 同步核对这一项；Cargo 依赖声明不变。
- 上一个版本 0.1.0-rc.6 已打注释标签 `v0.1.0-rc.6`，README、README_en、SDK README 和 `docs/versioning.md` 里「还没有 Git 标签」的说法随之改正。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；工具本身没有改。`spec/SOURCE.json` 的扩展字段保留并更新。
- 文档：README、README_en、`docs/versioning.md`、`docs/playback.md`、`docs/errors.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、SDK README 和 spec README。
- 本机只跑了 Python 检查，没有编译 Rust。本仓库的 GitHub 托管 runner 运行 49212742366 在提交 `6d695038` 上全部通过：Rust 1.98.0 的 `cargo check`、严格 Clippy（`-D warnings`）和 33 项 Rust 测试（文档测试 0 项），以及 Python 检查和 OpenAPI 3.1 校验。指定服务器检查、真实播放器验收和发包都未执行；这个版本后来只打了 Git 标签 `v0.1.0-rc.7`，没有 GitHub Release。

## 0.1.0-rc.6 — 2026-12-14

- Build 20261214.001 把播放器子集改绑到服务器 master 提交 `90c34cc2c040ef213f20ea7e5c77e63fb1e35ed1`（在服务器标签 `v0.9.0-rc.30` 之后，没有打标签；规范的 `info.version` 仍是 0.9.0-rc.30），完整规范只用来核对，不公开。相对上次绑定的 `ab9fd358e2c2e58c569b1ac07e61fff9dde4df72`（0.9.0-rc.30，Build 20261208.001），播放器子集只新增一个必有能力 `features.integrations_console_accounts`（恒为 true）：服务器向服务集成方提供按租户的账号管理，这些接口不在播放器子集里。播放器子集仍是 144 个操作，没有删除或改动别的操作、结构或字段，播放器不用改；完整规范在播放器子集之外另有改动（服务集成的账号管理和权限登记，不公开）。
- SDK 版本 0.1.0-rc.5 → 0.1.0-rc.6，只改版本号：Rust SDK 的源码、类型契约和 Cargo 依赖声明都不变，新能力留在 `Capabilities` 的 `extra`。
- `spec/OPERATIONS.json` 不变。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成直接写入；工具本身没有改。`spec/SOURCE.json` 的来源记录随之更新。
- 文档：README、README_en、`docs/versioning.md`、`docs/quickstart.md`、`docs/client-request-headers.md`、SDK README 和 spec README 更新绑定和版本。
- 本机只跑了 Python 检查，没有编译 Rust。本仓库的 GitHub 托管 runner 运行 49183269292 在提交 `daa0dba0` 上全部通过：Rust 1.98.0 的 `cargo check`、严格 Clippy（`-D warnings`）和 33 项 Rust 测试（文档测试 0 项），以及 Python 检查和 OpenAPI 3.1 校验。指定服务器检查、真实播放器验收和发包都未执行；这个版本后来只打了 Git 标签 `v0.1.0-rc.6`，没有 GitHub Release。

## 0.1.0-rc.5 — 2026-12-08

- Build 20261208.001 按服务器提交 `ab9fd358e2c2e58c569b1ac07e61fff9dde4df72`（0.9.0-rc.30，Build 20261208.001，即服务器标签 `v0.9.0-rc.30` 的提交，也是服务器 RC30 版本号 PR #568 的头提交）同步播放器子集（完整规范只用来核对，不公开）。服务器 PR 已合入 master（合并提交 `c9fba52ece2c2d80374e1ca1fe750858f5c4a6b3`，树和绑定的提交相同）；服务器 PR 那一轮 CI 和标签触发的 CI 都已通过，运行编号记在 `spec/SOURCE.json`。RC30 规范相对上次绑定的 0.9.0-rc.29（`31e0acbf5cdc84814dc0332b0a5d48957a306e75`）没有删除任何操作、结构或字段：播放器子集从 134 个操作增至 144 个，完整规范从 416 个增至 435 个；除 `info.version` 外播放器子集改了 163 处，完整规范另有 64 处不在播放器子集里（不公开：管理端的作品合并和剧集分类接口、策略和账号的外部链接设置、任务类型，以及外部播放器取流用的 `/external/...` 路由）。播放器子集里新增和改动的是：
  - 外部播放器链接（streamix_server#298）：新接口 `POST /playback/external-links`（请求体 `ExternalLinkRequest`：`media_id`，剧集要带 `episode_id`，可选 `version_id` 和 `expires_in_seconds` 300 到 86400；返回 201 `IssuedExternalLink`：`link` 和 `stream_path`）、`GET /playback/external-links`（`ExternalLinkList`：本账号未过期、未吊销的链接 `ExternalLink`，最多 100 个，`active_count` 和这个账号能不能签发链接的 `permission`，即 `ExternalLinkDecision`）、`DELETE /playback/external-links/{id}`（吊销，重复也是 204），以及 `GET` / `PUT` / `DELETE /playback/external-links/network`（`ExternalLinkNetwork`：服务器现在看到的地址、账号自己的网络绑定 `ExternalLinkBinding` 和策略的网络设置；`PUT` 的请求体是 `ExternalLinkNetworkRequest`）。`stream_path` 把 `stx_sxext_` 票据放在路径里，是规范里唯一明写的「URL 里带凭据」的例外，给只能接收 URL、又没和本地助手配对的外部播放器用，只在签发响应里出现一次。它默认关闭（策略默认不允许，`403 external_links_disabled`），绑定账号、签发它的登录链和确切的作品、单集、版本与文件内容，最长活策略的 `max_seconds`（默认 12 小时），不续期；退出登录、改密码、吊销、策略或文件变化都会让它失效，每次读取都重新检查。其他错误：`429 external_link_limit`（每个账号最多 `max_active` 个，默认 20）、`403 external_link_network` 和 `503 external_link_network_unknown`（网络绑定）、`409 external_links_unavailable`（服务器不能提供这类链接，例如 Nimbus 私有模式）、`409 disc_folder`；网络设置是 `400 external_link_network_too_wide` 和 `409 client_address_unavailable`。外部播放器读取的 `/external/...` 字节路由不在播放器子集里。`features.external_links` 表示服务器能不能提供这类链接（布尔值），`features.external_link_network` 恒为 true。
  - 月流量（streamix_server#347）：新接口 `GET /users/me/traffic`（`TrafficUsage`：`used_bytes`、`quota_bytes`（不限量或没有有效策略时为 null）、`period_start`、`resets_at`、`scope`（恒为 `user`）、`limit_source`（`policy`、`override` 或 null）和 `state`（`within_quota`、`exhausted`、`unlimited`、`policy_unavailable`）；共用字段在新结构 `TrafficQuota` 里）。只有原始视频和音频字节计入月流量：在线播放、预加载和离线下载；图片、元数据、字幕、播放列表和弹幕不计也不拒。月流量用完时，`POST /playback/sessions`、`POST /playback/sessions/{id}/tickets`、取流 `GET` / `HEAD /playback/sessions/{id}/stream`、光盘文件读取、`POST /prefetch/grants`（作为错误，不是 200 拒绝体）和 `POST /playback/external-links` 返回 403 `monthly_traffic_exhausted`，这几个 403 的结构改为 `Error` 和新结构 `TrafficExhaustedError` 的 `anyOf`（错误对象另带 `used_bytes`、`quota_bytes`、`period_start`、`resets_at` 和 `scope`；`message` 只是按 Accept-Language 写的备用文字）。正在发送的响应在额度边界被截断、连接结束，下一个请求回 403；在 `resets_at` 或账号限额变化之前不要重试。其他策略拒绝仍是 403 `playback_forbidden`。读会话、读字幕和上报进度不传视频字节，不因月流量被拒（Nimbus 私有模式下签发字幕票据例外，也回 403 `monthly_traffic_exhausted`）。
  - 观看历史（streamix_server#297）：新接口 `DELETE /users/me/history/{session_id}`（和它的 POST 形式 `.../delete`）隐藏一行历史，`POST /users/me/history/{session_id}/restore` 恢复，都返回新结构 `HistoryVisibility`（`session_id`、`hidden`、`hidden_at`），可重复调用。只认本账号上报过进度的会话，其他是 404。隐藏的行不出现在 `GET /users/me/history`（也不计入 `total`）；一个作品的历史行都被隐藏后，`GET /users/me/resume` 也不再列它，直到隐藏之后再播放。统计和推荐照旧读取所有行，什么都不删除。`features.history_remove` 恒为 true。
  - 下一集隐藏和清除进度（streamix_server#487）：`PUT /users/me/media/{id}/state` 的 `StateFlags` 新增可选的 `hide_from_next_up`（只用于剧集本身，不带 `episode_id`；电影或单集是 400）和 `clear_progress`（只能是 true；把保存的位置清零，作品离开继续观看；和 `is_played: false` 一起发就是恢复成从没看过；剧集本身是 400）；`ItemState` 新增必有的 `hide_from_next_up`，读取时计算：这部剧任何一集之后有了观看进度（位置大于零、看完或标记已看）隐藏就结束，`GET /users/me/next-up` 在那之前不列这部剧。剧集本身的 `revision` 也覆盖这个值，所以没人写它也可能变，`PUT` 回 409 `state_conflict` 时重读再写。`PUT /playback/sessions/{id}/progress` 上报大于零的位置（未看完）时同时结束这个条目的 `hide_from_resume`，只上报看完不结束。能力新增 `features.next_up_hide`、`resume_hide_clears_on_play`、`state_clear_progress`（都恒为 true）。
  - 版本容器和轨道细节（streamix_server#298、#449）：`Version` 和 `BestVersion` 新增必有、可为 null 的 `container`（`mkv`、`webm`、`mp4`、`mov`、`ts`、`m2ts`、`avi`、`flv`、`asf`、`mpeg_ps`、`ogg`、`rm`、`iso`）和 `container_source`（`probe` 或 `filename`；未知和文件夹光盘为 null）。`GET /media/{id}/versions/{version_id}` 的 `TechnicalTrack` 新增必有、可为 null 的 `profile`、`level`、`bit_depth`、`video_range`、`pixel_format`、`color_primaries`、`color_transfer`、`color_space`、`is_interlaced`、`codec_long` 和 `title`；`GET /media/{id}/tracks` 的 `CompleteInternalTrack` 新增必有、可为 null 的 `pixel_format`、三个颜色字段和 `is_interlaced`。DTS 音轨经服务器重新读取后，`profile` 写明 DTS-HD MA、DTS-HD HRA、DTS Express、DTS-ES、DTS 96/24 或 DTS（带 DTS:X 时加上 `+ DTS:X`），`channels`、`channel_layout`、`sample_rate_hz` 和 `bit_depth` 按音轨码流自己的声明给出（例如有损档的 `bit_depth` 为 null），这几个字段的说明随之改写。能力新增 `features.version_container` 和 `technical_track_details`（恒为 true）。
  - 播放记录的客户端标签（streamix_server#377）：`HistoryItem` 新增必有、可为 null 的 `client_name`、`app_version`、`device_name`、`device_id`，是准备这个会话的请求自己带的 `X-Streamix-Client`（或第一个带版本的 User-Agent 产品）、`X-Streamix-Device-Name` 和 `X-Streamix-Device-Id`，不用登录时的标签代替；`GET /users/me/streams` 的 `OwnStream` 新增 24 个必有、可为 null 的会话卡片字段（作品、季集、技术标签、文件名、位置和时长、上报流量、客户端和设备标签、播放方式，旧遥测记录还有 IP、User-Agent 和白名单内的请求头，只给本人看）。这些都是自报的标签，不是身份。
  - 搜索长度（streamix_server#534）：`GET /media`、`/media/initials`、`/media/ids` 的 `search` 和 `GET /episodes`、`GET /persons` 的 `q` 按发送的原文计，超过 200 个 Unicode 字符或 800 个 UTF-8 字节返回 400 `query_too_long`（`search` 以前的上限是 200 字节，错误码是 `invalid_request`）；控制字符等其他问题仍是 400 `invalid_request`。
  - 本地图片（streamix_server#522）：`Media.has_poster`、`has_poster` 筛选和图片接口（作品图片、样张、人物头像）认可的引用改为：单段的 TMDB 文件名、服务器本地图片目录下的文件（例如本地 NFO 旁的海报），或符合原规则的 http/https 地址。本地文件由服务器直接读取，以前这类引用都去 TMDB 取、回 502；其他多段相对路径不再算图片（404）。本地文件读不到是 502 `image_upstream_failed`，读取出错是 503，`ETag` 随文件修改时间和长度变化。
  - 事件流（streamix_server#539）：有 `features.event_stream_revoked` 时，`GET /events` 在登录失效时先发 `revoked`（`{reason, user_id, at}`，`reason` 是 `account_disabled`、`account_deleted`、`auth_changed`、`signed_out`、`login_expired`、`access_ended` 或 `unauthorized`，不认识的按吊销处理），再发 `shutdown`（`reconnect: false`）；账号或登录变化时服务器立即重新检查，约一秒内发出。只是访问令牌到期时仍只有 `shutdown`：刷新后重连。
  - 其他说明：服务器自带的 Web 客户端改走原生登录接口建立 Web 会话，退出这类会话的 SXAPI 登录会结束整个 Web 会话，Web 会话的 `stx_sxls_` 令牌在 `POST /sessions/refresh` 是 401（streamix_server#297，第三方播放器不受影响）；`/users/me/settings` 新增账号设置 `default_quality`（`highest`、`playable` 或 `data_saver`，null 删除；只保存，版本仍由客户端自己选）；`PUT /users/me/preferences/libraries` 不再改 Emby 兼容的隐藏列表（它由 `PUT /users/me/settings` 的 `my_media_excludes` 设置）。
  - 能力：`features` 新增必有的 `administration_media_merge`、`administration_series_classification`、`event_stream_revoked`、`external_link_network`、`history_remove`、`next_up_hide`、`resume_hide_clears_on_play`、`state_clear_progress`、`technical_track_details`、`version_container`（都恒为 true）和 `external_links`（布尔值）；两个 `administration_*` 说的管理接口不在播放器子集里。带 `ETag` 的 JSON 读取从 69 个增至 72 个（新增 `GET /playback/external-links`、`GET /playback/external-links/network` 和 `GET /users/me/traffic`）。
  - 连接 0.9.0-rc.29 或更早的服务器时没有这些能力、字段和接口；按旧规范严格校验 `Version`、`BestVersion`、`ItemState`、`HistoryItem`、`OwnStream`、`TechnicalTrack`、`CompleteInternalTrack` 或上面六个接口的 403 响应的客户端要更新规范。
- SDK 版本 0.1.0-rc.4 → 0.1.0-rc.5，只改版本号：Rust SDK 的源码和类型契约不变，SDK 读取的请求结构都没变。`Version` 的新字段照旧留在 `extra`。月流量用完时 SDK 返回 `Error::Http { status: 403, code: Some("monthly_traffic_exhausted"), .. }`，不带用量数字，要显示时读 `GET /users/me/traffic`。外部链接、月流量、历史隐藏、下一集隐藏和清除进度都不做类型封装，按规范直接用 HTTP 调用；SDK 仍要求 `features.credentials_in_urls=false`，不签发也不使用外部链接。Rust 测试仍是 33 项。
- 检查工具：`tools/check_credentials.py` 把外部链接票据前缀 `stx_sxext_` 加进路径凭据和真实令牌规则；检查测试断言它，也断言规范里 `stream_path` 的 pattern 模板不算票据。检查测试仍是 13 项。
- `spec/OPERATIONS.json` 新增 10 个操作；`typed_sdk_schema_sha256` 里 `Media` 和 `Version` 的哈希变了。
- 同步做法同上次：原样运行 `tools/sync_spec.py` 的 `main()`，只把它在 Windows 上替换文件失败的那一步换成先关闭临时文件再替换；工具本身没有改。
- 文档：`docs/playback.md`（外部播放器链接、月流量）、`docs/browsing.md`（历史隐藏、下一集隐藏和清除进度、版本容器和轨道细节、客户端标签、搜索长度、`revoked` 事件、带 `ETag` 的 JSON 读取 72 个）、`docs/credentials-in-headers.md`（外部链接这个例外）、`docs/errors.md`、`docs/images.md`、`docs/quickstart.md`、`docs/versioning.md`、`docs/client-request-headers.md`、README、README_en、SDK README 和 spec README 更新。
- 本机工作站：规范、类型契约、版本、凭据和链接检查、13 项检查测试和 OpenAPI 3.1 校验（openapi-spec-validator 0.7.2，与 CI 同一版本）通过，没有编译 Rust。本仓库的 GitHub 托管 runner 运行 49070873273 在提交 `c6f83cdd` 上全部通过：Rust 1.98.0 的 `cargo check`、严格 Clippy（`-D warnings`）、33 项 Rust 测试（文档测试 0 项），以及同样的 Python 检查和 OpenAPI 3.1 校验。之后 `Cargo.lock` 里的 `serde`、`serde_core`、`serde_derive` 从上游已撤回的 1.0.229 换成 1.0.230（依赖声明不变，只换版本和校验和），PR 的第 2 轮托管 CI 在新锁上重新编译和测试。指定服务器检查、真实播放器验收和发包都未执行。合并后在 main 的合并提交上打注释标签 `v0.1.0-rc.5`（2026-12-13 获授权）；不建 GitHub Release，也不发包。

## 0.1.0-rc.4 — 2026-12-03

- Build 20261203.001 按服务器标签 `v0.9.0-rc.29`（提交 `31e0acbf5cdc84814dc0332b0a5d48957a306e75`，0.9.0-rc.29，Build 20261202.001）同步播放器子集（完整规范只用来核对，不公开）。这是第一个打 Git 标签的 Kit 版本：合并到 main 的提交打注释标签 `v0.1.0-rc.4`，不建 GitHub Release，也不发包。RC29 规范相对上次绑定的 0.9.0-rc.28 补丁构建（`d13db85d25502d79906381e30b1631e5f5392fd6`）只增不删：播放器子集从 130 个操作增至 134 个，完整规范从 406 个增至 416 个；除 `info.version` 外播放器子集改了 40 处，完整规范另有 27 处不在播放器子集里（不公开）。播放器子集里新增和改动的是：
  - 片前预告（streamix_server#280）：新接口 `GET /media/{id}/prerolls` 列出电影开播前要播的本地预告片和管理员片头，新结构 `PrerollList`（`data` 最多 31 项、`total`、`account_settings`）、`Preroll`（`source` 为 `trailer` 或 `intro`，`media_id` 是版本所属的作品，资料库预告片属于别的电影；`media_name`；`title` 取自文件名，可为 null；`version` 与版本列表的 `Version` 相同）和 `PrerollAccountSettings`（`enabled`、`trailers`、`trailer_source`）。先列预告片：`source` 为 `both`（默认）时是最多 `trailers` 部本账号没播过的其他可见普通电影的第一个本地预告片（每次请求重新随机挑选，成人作品没有），再加这部电影自己的第一个预告片；`library` 只要其他电影的，`own` 是这部电影自己的最多 `trailers` 个。再列适用于这部电影、本账号看得到的管理员片头，按管理员设定的顺序。查询参数 `trailers`（0 到 10，默认账号设置 `preroll.trailers`）和 `source`（默认账号设置 `preroll.trailer_source`）只对这次请求有效，其他值或其他参数是 400；剧集返回空列表。
  - 片前预告的会话：`PlaybackRequest` 新增可选、可为 null 的 `preroll_for`，写明这个会话是哪部电影的片前预告；必须带 `version_id`、不能带 `episode_id`（否则 400），剧集是 400，版本不是这部电影的片前预告是 404。通过检查的会话和普通会话一样取流，但取流字节记为片前预告用量，不计入账号的月流量；同时播放路数、吊销和期限不变，月流量已用完的账号照样被拒。`PUT /playback/sessions/{id}/progress` 对本地花絮、预告片和管理员片头的会话照常校验并确认（`state_revision` 是条目不变的状态），但什么都不记：没有状态、进度、历史、观看事件、统计，也不会序号冲突。
  - 账号设置：`/users/me/settings` 校验并保存 `preroll.enabled`（JSON 布尔值，默认 false，只同步客户端自己的开关，服务器从不按它过滤）、`preroll.trailers`（0 到 10 的整数，默认 2）和 `preroll.trailer_source`（`both`、`library` 或 `own`，默认 `both`），值不合法（包括 null）是 400。片前预告默认关闭：管理员打开之前 `features.prerolls` 为 false，每部电影的列表都是空的，`preroll_for` 返回 403 `prerolls_disabled`，这时不要显示片前预告设置。
  - 进度条缩略图（streamix_server#281）：新接口 `GET /media/{id}/versions/{version_id}/trickplay`（新结构 `Trickplay`：`version_id`、`content_revision`、`generated_at`、`interval_ms`、`duration_ms` 和按宽度升序的 1 到 8 条 `tracks`）和 `GET` / `HEAD /media/{id}/versions/{version_id}/trickplay/{width}/{sheet}`（一张 JPEG 拼图，`sheet` 写成 `<序号>.jpg`，带 `ETag`，图片接口的缓存规则，`If-None-Match` 回 304）。新结构 `TrickplayTrack`：`width`、`height`、`columns`、`rows`、`thumbnail_count`、`sheet_count`、`format`（`jpeg`）和 `sheet_path`（把 `{sheet}` 换成从 0 开始的序号）。第 i 张缩略图覆盖 `[i*interval_ms, (i+1)*interval_ms)`。没有缩略图、宽度不在列表里或序号超出范围都是 404 `trickplay_unavailable`；服务器还不生成缩略图，0.9.0-rc.29 上每个可见版本都这样回答，`features.trickplay` 恒为 false。
  - 季数（fxxkrlab/streamix#3213 G1）：`Media` 新增必有、可为 null 的 `season_count`：普通剧集里有当前文件的单集的不同季号数（含第 0 季），等于 `GET /media/{id}/seasons` 的总数；电影、其他作品和 PMMS 作品为 null，不是资料源的总季数。
  - 继续观看和下一集（fxxkrlab/streamix#3213 G2）：`PersonalResumeItem` 和 `PersonalNextUpItem` 新增必有的 `external_ids`（可为 null）、`has_logo`、`episode_count`（可为 null）和 `season_count`（可为 null），是所属作品 `Media` 上的同名值，同一快照读出，合并多台服务器的行时不用再逐行请求；`GET /users/me/resume` 和 `/users/me/next-up` 的说明同步改写。
  - 能力和限制：`features` 新增必有的 `device_links`（恒为 true）、`media_season_count`（恒为 true）、`prerolls`（布尔值）、`trickplay`（恒为 false）和 `watch_queue_work_facts`（恒为 true）；`limits` 新增必有的 `device_link_ttl_seconds`（600）、`device_link_poll_interval_seconds`（2）、`device_link_validity_days_default`（90）、`device_link_validity_days_min`（30）和 `device_link_validity_days_max`（365）。`device_links` 说明里提到的设备关联接口不在播放器子集里。`OwnCredential.scopes` 新增说明（存的是元数据，不是权限；设备关联签发的助手凭据带 `["sxapi.client","streamix.helper"]`）。带 `ETag` 的 JSON 读取从 67 个增至 69 个。
  - 连接 0.9.0-rc.28 或更早的服务器时没有这些能力、字段和接口；按旧规范严格校验 `PlaybackRequest`、`Media` 或继续观看和下一集的行的客户端要更新规范。
- SDK 版本 0.1.0-rc.3 → 0.1.0-rc.4。Rust SDK 的 `PlaybackRequest` 新增 `preroll_for: Option<Uuid>`（为 `None` 时不发送）；`AuthenticatedClient::prepare` 在发请求前拒绝带 `preroll_for` 但没有 `version_id` 或带了 `episode_id` 的请求（`Error::InvalidInput`），服务器没有 `features.prerolls` 时返回 `Error::UnsupportedFeature`。不兼容的地方：用结构体字面量构造 `PlaybackRequest` 的代码要加 `preroll_for: None`（预发布版本上的变化）。片前预告列表、缩略图、季数和继续观看、下一集行的新字段不做类型封装，按规范直接用 HTTP 调用，`Media` 的新字段照旧留在 `extra`。新增 1 项 Rust 测试（片前预告会话的输入检查、能力检查、请求体和规范字段），共 33 项。
- 检查工具：`tools/check_sdk_contract.py` 把 `preroll_for` 加进 `PlaybackRequest` 的字段。新增 `tools/check_version.py`，CI 检查 `VERSION`、`BUILD`、`spec/SOURCE.json` 的 `kit_build`、`Cargo.toml` 和 `Cargo.lock` 的版本以及 CHANGELOG 里这个版本的段落（要写明这个 Build）是否一致，Build 要是有效日期加从 001 起的序号（`YYYYMMDD.NNN`）。检查测试从 11 项增至 13 项。
- Build 编号改为日本时间当天日期加当天序号（用户 2026-12-02 决定），所以这次是 20261203.001，不再接着 025 往下排。
- `spec/OPERATIONS.json` 新增 4 个操作；`typed_sdk_schema_sha256` 里 `Media` 和 `PlaybackRequest` 的哈希变了。
- 同步做法：原样运行 `tools/sync_spec.py` 的 `main()`（摘要核对、`contract.validate_pair`、版本核对，写出子集、`OPERATIONS.json` 和 `SOURCE.json`），只把它在 Windows 上替换文件失败的那一步换成先关闭临时文件再替换；工具本身没有改。
- 文档：`docs/playback.md`（片前预告、进度条缩略图）、`docs/browsing.md`（季数、继续观看和下一集行的作品字段；带 `ETag` 的 JSON 读取 69 个）、`docs/errors.md`（403 `prerolls_disabled`、404 `trickplay_unavailable`）、`docs/versioning.md`（RC29 变化、Build 规则、版本检查和标签）、`docs/quickstart.md`、`docs/client-request-headers.md`、README、README_en、SDK README、spec README、`AGENTS.md` 和 `CONTRIBUTING.md` 更新。
- 本机工作站：规范、类型契约、版本、凭据和链接检查、13 项检查测试通过，没有编译 Rust，也没有在本机跑 OpenAPI 3.1 校验。本仓库的 GitHub 托管 runner 运行 46913461941 在提交 `b2e80f61` 上全部通过：Rust 1.98.0 的 `cargo check`、严格 Clippy（`-D warnings`）、33 项 Rust 测试（文档测试 0 项），以及同样的 Python 检查和 OpenAPI 3.1 校验。指定服务器检查、真实播放器验收和发包都未执行。
- 先前列在 Unreleased、随这个标签一起发布的仓库变化：
  - CI 改用 GitHub 托管 runner（用户 2026-11-26 决定：公开仓库可以免费用托管 runner，同步规范不用再占本机编译）。`.github/workflows/ci.yml` 在每个 PR、推送到 main 和手动触发时运行，`ubuntu-24.04` 上跑凭据、链接、规范、类型契约检查、检查测试、OpenAPI 3.1 校验，以及 Rust 1.98.0 的 `cargo check`、严格 Clippy、测试和文档测试；权限只有 `contents: read`，`actions/checkout` 钉在完整的提交 SHA。删掉了从未登记 runner 的 self-hosted job。`AGENTS.md` 和 `CONTRIBUTING.md` 改为：CI 用托管 runner，由 PR 自动触发，合并前必须全绿。
  - 公开仓库只保留播放器子集 `spec/sxapi-v1-client.openapi.json`（2026-11-15 负责人决定）：删掉完整规范 `spec/sxapi-v1.openapi.json`（含 194 个管理接口路径）。`tools/sync_spec.py` 仍然用服务器导出的完整规范核对子集逐字节一致，但只写子集；`SOURCE.json` 在 `upstream_full_export` 里记完整规范的 SHA256 和大小（`published: false`）。`tools/check_spec.py` 只校验子集，CI 不再校验完整规范。SDK 和播放器子集没有变化。
  - `tools/check_credentials.py` 改为按 DNS 标签的 SHA-256 识别私有生产主机，规则里不再写出被保护的主机名；同时重写了仓库历史，清掉旧规则带出的主机名片段。

## 0.1.0-rc.3 — unreleased

- Build 20261201.025 按服务器提交 `d13db85d25502d79906381e30b1631e5f5392fd6`（0.9.0-rc.28 的补丁构建 Build 20261201.001，分支 `hotfix/0.9.0-rc.28-b20261201.001`，尚未正式发布）同步播放器子集（完整规范只用来核对，不公开）。补丁构建的版本号仍是 0.9.0-rc.28，相对 RC28 原构建（`40e5dfbf4d3f783e45aaa94a0fa3800fee0502ff`，Build 20261129.001）只多 streamix_server#343 一期，只增不删：
  - 没有新操作：播放器子集仍是 130 个，完整规范仍是 406 个；两份规范都是同样的 24 处变化，没有只在完整规范里的管理接口变化。
  - 新结构 `EpisodeExternalIds`：单集自己的 `tmdb`、`tvdb`、`imdb`（字符串），三个键总是都在，没有的为 null，绝不拿剧的编号填；一期只有普通作品的 `tmdb` 有值，`tvdb`、`imdb` 等服务器以后回填。
  - `Episode`、`SeriesMetadataEpisode`、`ScheduledEpisode`、`SearchEpisode` 新增必有的 `external_ids`；继续观看的行 `PersonalResumeItem` 新增必有、可为 null（电影行）的 `episode_external_ids`，下一集的行 `PersonalNextUpItem` 新增必有的 `episode_external_ids`。涉及 `GET /episodes`（单集搜索）、`/episodes/missing`、`/episodes/upcoming`、`/episodes/{id}`、`/media/{id}/children`、`/series/{id}`、`/series/{id}/seasons/{season}`、`/users/me/next-up` 和 `/users/me/resume`，这 9 个操作的说明同步改写。
  - 能力：`features` 新增必有的 `episode_external_ids`（恒为 true）。补丁前后版本号相同，客户端要看这个能力标志，不要比版本号。
- `spec/OPERATIONS.json` 不变（没有新操作，SDK 读取的结构哈希也没变）；子集检查、凭据检查、Rust SDK、SDK 类型契约和 Cargo 输入都不变，SDK 版本仍是 0.1.0-rc.3。
- 同步做法：用 `tools/sync_spec.py` 同一套校验（`contract.validate_pair`、版本和摘要核对）写出子集、`OPERATIONS.json` 和 `SOURCE.json`。工具本身在 Windows 上替换文件时失败（临时文件的句柄还开着就去替换），这次没有改工具，留作后续修正。
- 文档：`docs/browsing.md` 补单集自己的外部编号；`docs/quickstart.md`、`docs/versioning.md`、`spec/README.md`、两份 README 和 Rust SDK README 的版本与来源行。
- 本机工作站：规范、类型契约、凭据和链接检查、11 项检查测试通过，没有编译 Rust。本仓库的 GitHub 托管 runner 运行 46726287155 在提交 `cbe1164e` 上全部通过：Rust 1.98.0 的 `cargo check`、严格 Clippy（`-D warnings`）、32 项 Rust 测试（文档测试 0 项），以及同样的 Python 检查和 OpenAPI 3.1 校验。指定服务器检查、真实播放器验收和发布都未执行。
- Build 20261129.024 按服务器提交 `40e5dfbf4d3f783e45aaa94a0fa3800fee0502ff`（目标版本 0.9.0-rc.28，尚未正式发布）同步播放器子集（完整规范只用来核对，不公开）。RC28 规范相对 RC27 只增不删：播放器子集从 121 个操作增至 130 个，完整规范从 390 个增至 406 个；除 `info.version` 外，播放器子集改了 60 处，完整规范另有 36 处是管理接口（新增 7 个管理端统计接口，以及管理权限范围、任务类型和几处管理说明，不公开）。新增和改动的是：
  - 事件流（streamix_server#266）：新接口 `GET /events` 以 `text/event-stream` 推送本账号可见的目录变化和个人状态变化，客户端不用轮询。事件有 `ready`（第一条，`id` 是续传位置）、`catalog`（`media.added` / `updated` / `removed` 是作品编号，`episodes.added` / `updated` 是 `{id, media_id}`）、`user_state`（本账号保存的状态行 `{id, season}`）、`resync`（`reason` 为 `overflow`、`lagged`、`history` 或 `unavailable`：列不出编号，要从上次位置用 `GET /media/removed` 和 `GET /media?updated_since=` 补齐，`GET /media/removed` 回 410 时用 `GET /media/ids` 对账）和 `shutdown`（`reason` 为 `server`、`lifetime`、`unavailable` 时 `reconnect` 为 true，带最后的 `id` 重连；`unauthorized` 时为 false，先重新登录）。`catalog`、`user_state`、`resync` 都带 `id`；重连时用 `Last-Event-ID`（或查询参数 `since`，格式同 `updated_since`）先补回之后保存的变化，最多补 `limits.event_stream_catch_up_days`（30）天，更早的给 `resync`（`history`）。变化在保存后约 10 到 20 秒出现；每 `limits.event_stream_keepalive_seconds`（30）秒一条注释行；一条流最长 `limits.event_stream_lifetime_seconds`（3300）秒；每个账号在每个服务器实例上最多 `limits.event_streams_per_account_max`（10）条，超出是 429 `event_stream_limit`。凭据只放在 `Authorization` 头。能力新增 `features.event_stream`。
  - 成人编号和标签搜索（streamix_server#256）：`GET /media`、`GET /media/initials`、`GET /media/ids` 新增 `adult_tags`（逗号分隔 1 到 8 个：`zh_sub`、`en_sub`、`uncensored`、`leak`、`decensor`、`ai_decensor`、`vr`、`3d`，取自文件名）、`adult_tags_mode`（`any` 默认，或 `all`；只能和 `adult_tags` 一起用）和 `adult_code`（1 到 64 个字符；番号的各种写法都按规范化后的番号匹配，结尾 `*` 按前缀列出），都会绑定进翻页游标（`adult_tags_mode` 只在 `all` 时绑定）；`search` 新增说明：也匹配番号和标签的同义写法（和名称匹配是「或」）。`GET /media/facets/{kind}` 新增 `adult_tags`（`CatalogFacetPage.kind` 的枚举同步新增；`key` 是标签的机器名，可直接用作 `/media?adult_tags=`，`name` 是显示名）。看不到成人媒体库的账号什么也搜不到。能力新增 `features.adult_tag_search`。
  - 个性化推荐（streamix_server#242）：`GET /users/me/recommendations` 新增 `scope`（`all`、`class:<movie|tv|anime|documentary|variety>`、`library:<id>`、`cluster:<id>`）；带 `scope` 时 200 是新结构 `TasteRecommendations`（和原来的 `PersonalRecommendations` 组成 `oneOf`，算法 `taste_profile_v1`，每项带 `recommendation.reasons` 和 `cluster_id`，第一页带 `clusters`），看不到的媒体库是 404；不带 `scope` 时原来的算法和结构不变。新接口：`GET` / `PUT /users/me/recommendation-settings`（推荐开关 `recommend.enabled`，`RecommendationSettings` / `RecommendationSettingsPatch`；`expected_revision` 不是当前值时 409 `settings_changed`；关掉时立即删除派生的口味数据）、`POST /users/me/recommendation-feedback`（不感兴趣、看过或撤销，`RecommendationFeedback` / `RecommendationFeedbackResult`；开关关闭时 409 `recommendations_disabled`）、`POST /users/me/recommendation-events`（一次 1 到 200 条推荐卡片的曝光、点击和播放，`RecommendationEvents` / `RecommendationEventsResult`）、`GET /users/me/taste-profile`（`TasteProfile`）、`DELETE /users/me/taste-profile` 和 `POST /users/me/taste-profile/delete`（清除口味数据，`TasteProfileClear` / `TasteProfileCleared`；不删已看、进度和收藏）、`GET /users/me/taste-profile/export`（`TasteProfileExport`）。新增结构共 17 个，另有 `RecommendationEvent`、`TasteCluster`、`TasteClusterPart`、`TasteHidden`、`TasteReason`、`TasteRecommendationItem`。`/users/me/settings` 的说明写明账号设置 `recommend.enabled`（JSON 布尔值）。能力新增 `features.taste_profiles`。管理端的统计接口只在完整规范里，播放器子集没有。
  - 私有模式下的文件夹光盘（streamix_server#250，只改说明）：Nimbus 私有模式下私有运行时提供光盘成员文件时（`features.disc_folder_files` 为 true），准备文件夹光盘不再返回 409 `disc_folder`，会话拿到服务器签发的 `stx_sxdisc_` 票据，只用于光盘路由（`StreamTicket.ticket` 的说明写明这个前缀，`POST /playback/sessions/{id}/tickets` 续取的也是它，取流路由不接受）；光盘文件读取在成员没有 MD5 或大小时回 409 `source_unavailable`，会话已持有 512 张成员票据时回 429，没有成员通道时仍是 503。
  - 其他说明：`DolbyVisionFacts` 写明 MP4 只读到 moov box 为止，ASF/WMV、AVI、M2TS 记为 `unsupported`（`reason` 为 `container_unsupported`）。
  - 能力和限制：`features` 新增必有的 `adult_tag_search`、`event_stream`、`taste_profiles`（都恒为 true），`limits` 新增必有的 `event_streams_per_account_max`（10）、`event_stream_keepalive_seconds`（30）、`event_stream_lifetime_seconds`（3300）和 `event_stream_catch_up_days`（30）。带 `ETag` 的 JSON 读取从 64 个增至 67 个。
- 子集检查：`tools/contract.py` 的播放器根路径加入 `events`（服务器把事件流放在 `/events`，不加的话同步工具会拒绝这个子集）；`tools/check_credentials.py` 把 `stx_sxdisc_` 列为凭据前缀。检查测试仍是 11 项，根路径和凭据两项加了断言。
- `spec/OPERATIONS.json` 新增 9 个操作；`typed_sdk_schema_sha256` 里只有 `StreamTicket` 的哈希变了（`ticket` 的说明改写），SDK 读取的字段没变，`check_sdk_contract` 通过。SDK 类型契约、Rust 源码和 Cargo 输入都不变，SDK 版本仍是 0.1.0-rc.3；SDK 的类型化接口不封装这些新接口和新参数，按规范直接用 HTTP 调用。
- 文档：`docs/browsing.md`（事件流、成人编号和标签搜索、按范围推荐和口味数据；带 `ETag` 的 JSON 读取从 64 个增至 67 个）、`docs/playback.md`（私有模式下的文件夹光盘）、`docs/credentials-in-headers.md`（`stx_sxdisc_` 和事件流的凭据位置）、`docs/errors.md`（429 `event_stream_limit`、409 `recommendations_disabled`）、`docs/quickstart.md`、`docs/versioning.md`、README、README_en、SDK README 和 spec README 更新。
- 本机工作站：规范、类型契约、凭据和链接检查、11 项检查测试通过，没有编译 Rust。本仓库的 GitHub 托管 runner 运行 46235956678 在提交 `04d174d0` 上全部通过：Rust 1.98.0 的 `cargo check`、严格 Clippy（`-D warnings`）、32 项 Rust 测试（文档测试 0 项），以及同样的 Python 检查和 OpenAPI 3.1 校验。指定服务器检查、真实播放器验收和发布都未执行。
- Build 20261126.023 按服务器提交 `c959a381528b30aaa8499d53e419c10ca56f9fcf`（目标版本 0.9.0-rc.27，尚未正式发布）同步播放器子集（完整规范只用来核对，不公开）。RC27 规范相对 RC26 只增不删：播放器子集从 120 个操作增至 121 个，完整规范从 389 个增至 390 个；除 `info.version` 外两份规范改的是同样 38 处，没有管理接口变化。新增登录刷新（`POST /sessions` 新增 `expires_at`、`refresh_token`、`refresh_expires_at`，`POST /sessions/refresh` 也接受 `stx_sxls_` 登录刷新令牌，200 响应改为 `OwnCredentialRefreshed` 或新结构 `SessionRefreshed` 的 `oneOf`）、删除列表（新接口 `GET /media/removed`，新结构 `MediaRemovalPage`、`MediaRemoval`、`MediaRemovalHistoryUnavailable`，410 `removed_history_unavailable`）和多语言台标（`Media.logos`，图片接口的 `language` 参数和 `Vary` / `Content-Language` 响应头）；能力声明新增 `features.logo_languages`、`session_refresh`、`media_removed`，限制新增 `limits.media_removed_page_size_max`（5000）和 `media_removed_retention_days`（30）。细节见 README 和 `docs/versioning.md`。
- SDK 版本 0.1.0-rc.2 → 0.1.0-rc.3，Rust SDK 补上这三项：
  - 登录刷新：`Client::login` 保留 `expires_at`（`AuthenticatedClient::expires_at`）和轮换令牌（`AuthenticatedClient::renewal`，`LoginRenewal` 含 `refresh_token` 和 `refresh_expires_at`）；两者要同时出现、令牌要是 `stx_sxls_` 格式，否则按无效响应处理；旧服务器没有这些字段时为 `None`。`Client::refresh` 同时接受 `stx_sxrt_`（个人凭据，不轮换）和 `stx_sxls_`（登录刷新，要求 `features.session_refresh`），格式不对的在发请求前就拒绝（`InvalidCredential`）；按 `oneOf` 区分两种响应，回来的形状必须和交出的令牌对得上。返回类型从 `AuthenticatedClient` 改为 `RefreshedLogin`：`renewal()` 先给出链上的下一个令牌，调用方存好后再 `activate()`，这时才用新的访问令牌读 `/users/me`。新增 `Secret::expose_secret`，只用来把令牌放进平台的受保护存储。
  - 删除列表：`AuthenticatedClient::removed_media(since, cursor, limit)` 读 `GET /media/removed`（要求 `features.media_removed`，`limit` 1 到 5000，`since` 按微秒截断），返回 `MediaRemovalPage` / `MediaRemoval`；410 `removed_history_unavailable` 映射为新的 `Error::RemovedHistoryUnavailable { tracked_since }`，其他 410 仍是 `Error::Http`。
  - 台标：`Media.logos`（`MediaLogo`：`lang`、`w`、`h`；旧服务器为空列表）；`AuthenticatedClient::logo(media, language, cap)` 读 `/media/{id}/images/logo`，`language` 只在 `features.logo_languages` 时发送，按规范限制为 1 到 35 字节的字母、数字和 `-`。
  - 不兼容的地方：`refresh` 的返回类型变了；`Error` 新增一项，穷尽匹配 `Error` 的代码要加分支；`Media` 新增 `logos` 字段。这是预发布版本上的变化。
  - 测试：新增 10 项 Rust 测试（登录保留到期时间和轮换令牌、不成对的令牌被拒、登录刷新在用新令牌之前交出下一个令牌、个人凭据不轮换、令牌格式、能力和响应形状检查、删除列表的分页和游标、410 映射、台标反序列化、按语言取台标、规范里的参数和形状），共 32 项；mock 服务器可以按步骤校验编码后的查询串。
- 检查工具：`tools/check_sdk_contract.py` 加入 `Session` 的三个新字段、`OwnCredentialRefreshed` 的 `expires_at` 和 `credential_id`、`SessionRefreshed`、`MediaRemoval`、`MediaRemovalPage`、`MediaRemovalHistoryUnavailable` 和 `Media.logos`（含每项的 `lang`、`w`、`h`）；`tools/contract.py` 把这四个新结构加进 `typed_sdk_schema_sha256`；`tools/check_credentials.py` 把 `stx_sxls_` 列为凭据前缀。检查测试仍是 11 项，扩充了凭据和类型形状两项的断言。
- `spec/OPERATIONS.json`：新增 `GET /media/removed`；`Session`、`OwnCredentialRefresh`、`Media` 的哈希变化，新增四个结构的哈希。
- 文档：`docs/authentication.md`（登录刷新）、`docs/browsing.md`（删除列表；带 `ETag` 的 JSON 读取从 63 个增至 64 个）、`docs/images.md`（多语言台标）、`docs/errors.md`（410，刷新令牌的 401）、`docs/quickstart.md`、`docs/versioning.md`、`docs/client-request-headers.md`、README、README_en、SDK README 和 spec README 更新。
- 本机工作站：规范、类型契约、凭据和链接检查、11 项检查测试通过，没有编译 Rust。本仓库的 GitHub 托管 runner 运行 45764679206 在提交 `b4479a3b` 上全部通过：Rust 1.98.0 的 `cargo check`、严格 Clippy（`-D warnings`）、32 项 Rust 测试，以及同样的 Python 检查和 OpenAPI 3.1 校验。指定服务器检查、真实播放器验收和发布都未执行。

## 0.1.0-rc.2 — unreleased

- Build 20261125.022 按服务器提交 `6629d3b777f4cd3624f6c42bd256cd89b978e0e9`（目标版本 0.9.0-rc.26，尚未正式发布）同步播放器子集（完整规范只用来核对，不公开）。RC26 规范相对 RC25 只改了 `info.version`（0.9.0-rc.25 → 0.9.0-rc.26）：播放器子集仍是 120 个操作，完整规范仍是 389 个，两份规范除这一处外和 RC25 逐字节相同，没有增删或改动操作、参数、请求或响应字段、状态码、能力、限制和说明文字。这一版服务端只改内部实现，没有 HTTP 接口变化，客户端不用改。
- `spec/OPERATIONS.json` 不变（操作清单和 `typed_sdk_schema_sha256` 都没变），`check_sdk_contract` 通过；SDK 类型契约、Rust 源码、Cargo 输入、检查工具和各篇用法文档都不变。
- 本机工作站：22 项 Rust 测试、严格 Clippy、规范、类型契约、凭据和链接检查、11 项检查测试、OpenAPI 3.1 校验通过（Rust 1.98）。指定服务器检查、真实播放器验收和发布都未执行。
- Build 20261123.021 按服务器提交 `184bf68d686c5f9553808b636541c9149beb6e68`（目标版本 0.9.0-rc.25，尚未正式发布）同步播放器子集（完整规范只用来核对，不公开）。RC25 规范相对 RC24 只增不删：播放器子集从 118 个操作增至 120 个，完整规范从 387 个增至 389 个；除 `info.version` 外，播放器子集改了 28 处，完整规范另有 27 处是管理接口（媒体库和用户的下载设置，不公开）。新增的是下载权限和预加载许可。新接口 `POST /prefetch/grants` 在预加载、整片缓存或下载之前申请许可：请求体 `PrefetchGrantRequest` 有 `media_id`（作品或单集）、`version_id`（它的一个当前有文件的版本）、`category`（`detail` 详情页或单集页预加载、`next_episode` 下一集预加载、`cache` 边播边整片缓存、`download` 离线下载）和 `network`（`lan` / `wan`，本版只记录，不参与判定），不接受多余字段。同意和拒绝都返回 200（`PrefetchGrantDecision`，用 `granted` 区分）。同意（`PrefetchGrantApproved`）带 `grant_id`、`max_bytes`（`detail` / `next_episode` 能读的字节数，默认 256 MiB，范围 1 MiB 到 10 GiB；`cache` / `download` 为 null，不计数）、`max_seconds`（恒为 null）和 `expires_at`（签发后 10 分钟内要开始第一次取流），`download` 另带离线有效期 `license_expires_at`（默认 30 天）和建议续期时间 `renew_after`（有效期的一半）。拒绝（`PrefetchGrantRefused`）带 `reason`：`cache` / `download` 是三层下载权限（站点、媒体库、用户）的结果 `disabled_globally`、`not_opted_in`、`library_not_allowed`、`user_not_allowed`；`detail` / `next_episode` 是 `prefetch_disabled`（预加载已关）和 `server_busy`（预加载容量已满）；任何类别都可能是 `rate_limited`（每个用户每分钟最多 30 个许可）；`server_busy`、`rate_limited` 带 `retry_after_seconds`。条目不可见或版本不属于它是 404 `not_found`，请求体不合规是 400，都不算拒绝。申请要按普通请求发：User-Agent 不带用途产品，也不带 `Sec-Purpose: prefetch`，否则先被预加载开关和并发槽拦下（403 `prefetch_disabled` / 429 `prefetch_busy`）。`POST /prefetch/grants/{grant_id}/renew` 给本人的 `download` 许可续期离线有效期，并重新判定下载权限：能续是 200 同意体（新的 `license_expires_at` 和 `renew_after`，`grant_id`、`expires_at` 不变），不能续是 200 拒绝体；别人的或不存在的许可、条目已不可见是 404，非下载许可是 409 `grant_not_renewable`。不续期时客户端到期停止这份副本的离线播放并说明原因，服务器不远程删除。取流 `GET` / `HEAD` `/playback/sessions/{id}/stream` 和光盘文件读取新增可选请求头 `STREAMIX-Grant: <grant_id>`（恰好一个值），许可必须属于这个会话的用户和版本：带了但无效是 403 `grant_invalid`（不会退回成普通播放），第一次取流晚于 `expires_at` 或离线有效期已过是 403 `grant_expired`。`detail` / `next_episode` 每次取流从 `max_bytes` 里预占要给出的字节：带 Range 的请求超出剩余额度时截短，回更短的 206（以 `Content-Range` 为准）；不带 Range 只在整个文件放得下时才给；额度用尽是 403 `grant_exhausted`，不带 `Content-Range`（416 仍只表示范围超出文件）；这类取流不论 User-Agent 用途都走预加载租约，不占同时播放路数；预加载关掉后是 403 `prefetch_disabled`。`cache` / `download` 每次取流都重新判定下载权限，被拒时 403 的错误码就是原因，不计字节。User-Agent 新增用途产品 `Streamix-Download/1`，用于整片磁盘缓存和下载（不带 `Sec-Purpose`），永远不算预加载，带它的取流即使不带许可头也会重新判定下载权限；几个用途产品同时出现时依次是 `Streamix-Play`、`Streamix-Preload`、`Streamix-Download`。能力声明新增必有的 `features.download_permissions`（恒为 true）和 `features.prefetch_grants`（服务器检查许可时为 true；Nimbus 私有模式下私有运行时还不检查许可时为 false，这时私有通道取流不看 `STREAMIX-Grant`、不复查下载权限，`cache` / `download` 只在签发和续期时判定），限制新增必有的 `limits.prefetch_max_bytes_ceiling`（10737418240，即 10 GiB）；新增结构 `PrefetchGrantRequest`、`PrefetchGrantDecision`、`PrefetchGrantApproved`、`PrefetchGrantRefused`。正常播放、它的缓冲和只存看过片段的缓存都不需要许可。客户端先看 `features.prefetch_grants`；连接 RC24 或更早的服务器时没有这两项能力和这两个接口，照旧按原来的预加载规则。
- 文档：新增 `docs/downloads.md`（预加载许可与下载），按客户端的步骤写：先看 `features.prefetch_grants`、`features.download_permissions` 和 `limits.prefetch_max_bytes_ceiling`；申请许可的请求体、按普通请求发、同意和拒绝的字段、各拒绝原因的含义和处理、下载权限的判定顺序；取流时把 `grant_id` 放进 `STREAMIX-Grant`、更短的 206 和各种 403 怎么处理、预加载租约和同时播放路数、整片缓存和下载的 `Streamix-Download/1`；续期离线许可和到期后的处理；Nimbus 私有模式下 `prefetch_grants` 为 false 时和旧服务器的做法。`docs/playback.md`、`docs/client-request-headers.md`、`docs/credentials-in-headers.md`、`docs/errors.md` 和 `docs/quickstart.md` 加上对应说明和链接，README 的文档列表加入新页面。
- 子集检查：`tools/contract.py` 的播放器根路径加入 `prefetch`，和服务器生成播放器子集用的根路径一致（否则同步工具拒绝新的 `/prefetch/grants`）；现有的根路径检查测试加入 `/prefetch/grants`，管理路径照样拒绝，检查测试仍是 11 项。
- `spec/OPERATIONS.json` 只新增两个操作，`typed_sdk_schema_sha256` 不变。SDK 读取的字段都没变，`check_sdk_contract` 通过；SDK 类型契约、Rust 源码和 Cargo 输入都不变。SDK 的类型化接口不封装许可接口、不发 `STREAMIX-Grant`，按规范直接用 HTTP 调用。
- 本机工作站：22 项 Rust 测试、严格 Clippy、规范、类型契约、凭据和链接检查、11 项检查测试、OpenAPI 3.1 校验通过（Rust 1.98）。指定服务器检查、真实播放器验收和发布都未执行。
- Build 20261123.020 按服务器提交 `ff41e3ac49b3def59d59a66e8c01c5a97056bef0`（目标版本 0.9.0-rc.24，尚未正式发布）同步播放器子集（完整规范只用来核对，不公开）。RC24 规范相对 RC23 只增不删：播放器子集仍是 118 个操作，完整规范仍是 387 个，没有增删操作或参数；两份规范除 `info.version` 外改的是同样 9 处。新增结构 `VersionDisplay`；`Version` 和 `BestVersion` 新增必有、可为 null 的字段 `display`，是服务器生成的版本短显示名。服务器记为成人来源的版本，用文件名里的番号（规范化后如 `ABCD-123`）、标签（中字、无码、流出、破解、AI去码、VR、4K/8K、帧率、HDR、分段 CDn）以及同一作品同一集各版本之间用来区分的技术差异拼出名称；没有番号时依次用从文件名归纳的短标题、技术信息、「版本 N」，绝不返回整个文件名。`display` 的字段：`text` 是要显示的名称，已在同一作品同一集的版本之间区分开，最多 40 个字符、40 列（东亚字符算两列）；`basis` 是名称来源（`code`、`title`、`technical`、`ordinal`）；`code`、`family` 是规范化番号和番号族，只在 `basis` 为 `code` 时有值；`tags` 是 `text` 里各标签的机器名，按显示顺序（如 `zh_sub`、`uncensored`、`leak`、`4k`、`cd<N>`）；`rules_version` 是生成名称的规则文件版本（`YYYY.MM.patch`）。普通版本的 `display` 为 null，客户端照旧用版本信息自己拼标签。成人作品的版本改按成人顺序列出：中文字幕优先，然后流出 > 无码 > 破解 > AI 去码，再按分辨率、码率（权重在服务器带版本号的规则文件里）；同一变体的各分段按分段顺序排在一起，剧集分组保持第一项的位置；成人作品的分页从这个顺序里切（游标记的是位置），版本超过 2000 个的作品仍按画质顺序。`best_version` 取成人顺序的第一项，`BestVersion.display` 就是那个版本的 `Version.display`。能力声明新增必有的 `features.version_display`（RC24 起恒为 true）。有这项能力时直接显示 `display.text`，不用自己拼；连接 RC23 或更早的服务器时没有这项能力和这个字段，版本仍按画质排序。`BestVersion` 不允许额外字段，按 RC23 或更早的规范严格校验的客户端会拒绝 RC24 的响应，要更新规范；反过来，旧服务器的响应里没有 `display`。
- 文档：`docs/browsing.md` 新增版本显示名两段：有 `features.version_display` 时直接用 `Version.display.text` 显示版本名、不再自己拼，`display` 各字段的含义，普通版本为 null 时照旧自己拼标签；成人作品的版本顺序、分页和 `best_version` 的关系，以及严格校验的客户端要更新规范。
- `spec/OPERATIONS.json` 的操作清单不变；`typed_sdk_schema_sha256` 里只有 `Version` 的哈希变了（新增 `display` 字段并列入必有字段）。SDK 读取的 `Version` 字段没变，`check_sdk_contract` 通过，`display` 由 SDK 原样留在 `Version.extra` 里。SDK 类型契约、Rust 源码、Cargo 输入和检查工具都不变。
- 本机工作站：22 项 Rust 测试、严格 Clippy、规范、类型契约、凭据和链接检查、11 项检查测试、OpenAPI 3.1 校验通过（Rust 1.98）。指定服务器检查、真实播放器验收和发布都未执行。
- Build 20261122.019 按服务器提交 `f6a074fac5140f593edd337d7339aaf62e6c1df3`（目标版本 0.9.0-rc.23，尚未正式发布）同步播放器子集（完整规范只用来核对，不公开）。RC23 规范相对 RC22 只改说明：播放器子集仍是 118 个操作，完整规范仍是 387 个，没有增删操作、参数、请求或响应字段、状态码、能力或限制，只改了 50 处说明文字和 `info.version`。改动的说明写明了三项服务端行为。一是准备播放 `POST /playback/sessions`：会话写入之后，如果最后的复查或签发票据失败（例如私有签发被拒），服务器先结束这个会话再返回错误，这个会话不占每个用户最多 32 个已准备会话的名额。二是 Nimbus 私有模式下的文件夹光盘：用文件夹光盘版本的 `version_id` 准备播放，会在写入会话、签发私有票据之前返回 409 `disc_folder`（私有运行时每个会话只供一个文件）；已绑定文件夹光盘的会话续签票据 `POST /playback/sessions/{id}/tickets` 也返回 409 `disc_folder`，不签发私有票据；这两个接口的 409 说明都加上了 `disc_folder`。光盘镜像和普通文件不受影响。三是预加载豁免：`features.prefetch_stream_limit_exempt` 以及取流、光盘文件读取的说明改为，Nimbus 私有模式下只有组合起来的私有运行时声明预加载不占名额时，预加载才不占同时播放路数，否则私有主机仍让预加载和正常播放共用一个名额（RC22 及以前私有模式下一律共用）。其余说明只是把表名、列名、索引和迁移编号这类数据库内部名称换成对外的说法，意思不变。客户端不用改代码：准备失败照旧按错误处理，私有模式下预加载是否占名额以 `/capabilities` 的 `prefetch_stream_limit_exempt` 为准。
- 文档：`docs/playback.md` 写明准备失败时服务器会结束这个会话（服务器 0.9.0-rc.23 起），以及 Nimbus 私有模式下文件夹光盘在准备时就返回 409 `disc_folder`；`docs/client-request-headers.md` 把「私有模式下 `prefetch_stream_limit_exempt` 为 false」改为以私有运行时的声明为准。
- `spec/OPERATIONS.json` 的操作清单不变；`typed_sdk_schema_sha256` 里只有 `Media` 的哈希变了，因为 `Media.updated_at` 的说明改写了，SDK 读取的 `id`、`name`、`media_type` 没变。SDK 类型契约、Rust 源码、Cargo 输入和检查工具都不变。
- 本机工作站：22 项 Rust 测试、严格 Clippy、规范、类型契约、凭据和链接检查、11 项检查测试、OpenAPI 3.1 校验通过（Rust 1.98）。指定服务器检查、真实播放器验收和发布都未执行。
- Build 20261118.018 按服务器提交 `460af58814d1d3e3fe83b924db057365dfcabe34`（目标版本 0.9.0-rc.22，尚未正式发布）同步播放器子集（完整规范只用来核对，不公开）。RC22 规范相对 RC21 只增不删：播放器子集从 117 个操作增至 118 个，完整规范从 386 个增至 387 个。新增两种按外部编号查找的方式，给按 TMDB 或 IMDb 编号列出人物、作品的页面（榜单、人物作品表）标出本服务器有的条目并直接打开。`GET /persons?external_ids=` 按人物编号查人物：1 到 50 项，逗号分隔，整个参数不超过 2048 字节，每项是 `tmdb:<TMDB 人物编号>` 或 `imdb:nm<数字>`（不分大小写，前后空白忽略，其他写法返回 400）；只能再带 `library_id`，和 `q`、`limit`、`cursor`、`include_total` 一起用返回 400；不带 `external_ids` 时仍是原来的人物搜索。返回 `PersonLookupPage`（只有 `data`，没有 `total` 和 `next_cursor`），每人有人物搜索的字段（`id`、`name`、`known_for_department`、`image`、`external_ids`），加上 `media_count`（当前账号能看到的、署名这个人的作品数，等于同一时刻同一 `library_id` 下 `GET /persons/{id}/media` 的 `total`）、`movie_count`、`series_count` 和 `matched`（请求里命中这个人的项，按原样、按请求顺序、每项只列一次）；没有可见作品的人和不认识的编号不返回，按命中的第一项在请求里的位置排序。`POST /media/lookup` 一次查 1 到 500 个作品编号，请求体 `{"ids": [...], "library_id": ...}`，每个编号 1 到 64 字节：带类型的 TMDB 编号 `tmdb:movie:<n>`、`tmdb:tv:<n>`（最多对应一部作品），或 `GET /media` 的 `external_ids` 写法 `tmdb:<n>`（同编号的电影和剧集各一行）、`imdb:tt<数字>`、`tvdb:<数字>`。只返回命中的：每个编号和它命中的每部可见作品一行 `{id, media_id, media_type, version_count}`，`id` 原样带回，按请求顺序，另有 `observed_at`；一个编号的行就是同一时刻 `GET /media?external_ids=<这个编号>`（带类型时再加 `media_type`）列出的作品，打开作品用 `GET /media/{media_id}`。请求体最大 131072 字节，未知字段、格式错误、缺少或不是 JSON 的 Content-Type、带查询串都返回 400，看不到的 `library_id` 返回 404；这个接口只读，用 POST 是因为 500 个编号放不进 URL。`GET /media/ids` 的每行（`MediaStamp`）和 `GET /persons/{id}/media` 的每个条目（`RelationshipPersonMedia`）新增必有字段 `external_ids`，和这部作品的 `Media.external_ids` 同值同形状（普通电影、剧集有编号时是 `{tmdb, imdb, tvdb}` 对象，否则为 null），不用逐部取详情就能把外部编号对到作品上。能力声明新增 `features.person_lookup_by_external_id`、`features.media_lookup_batch`，限制新增 `limits.person_external_ids_max`（50）、`limits.media_lookup_ids_max`（500）；新增结构 `PersonLookupPage`、`PersonLookupItem`、`MediaLookupRequest`、`MediaLookup`、`MediaLookupRow`。客户端用之前要先看 `/capabilities` 的对应能力：连接 RC21 或更早的服务器时这两个接口不存在，那两处列表也没有 `external_ids`；没有 `media_lookup_batch` 时作品可退回 `GET /media?external_ids=`，每次最多 `limits.media_external_ids_max`（50）个编号。
- 文档：`docs/browsing.md` 写明按外部编号查人物和作品的用法：先看能力标志，人物一次最多 50 个编号、作品最多 500 个，知道类型时用带类型的 TMDB 编号，没有能力时作品退回 `GET /media?external_ids=`；`GET /media/ids` 和人物作品列表的 `external_ids` 可直接用来对编号。
- `spec/OPERATIONS.json` 新增 `POST /media/lookup`（`sxapi_lookup_media_post`）；SDK 类型契约、Rust 源码、Cargo 输入和检查工具都不变。
- 本机工作站：22 项 Rust 测试、严格 Clippy、规范、类型契约、凭据和链接检查、11 项检查测试、OpenAPI 3.1 校验通过（Rust 1.98）。指定服务器检查、真实播放器验收和发布都未执行。
- Build 20261118.017 按服务器提交 `32cb299941762df3004f971dae47dae5e08105b3`（目标版本 0.9.0-rc.21，尚未正式发布）同步播放器子集（完整规范只用来核对，不公开）。RC21 规范相对 RC20 没有增删操作：播放器子集仍是 117 个操作，完整规范仍是 386 个；只有 63 个 JSON 读取接口在 200 和 304 响应里 `ETag` 头的说明变了，没有新参数、新响应字段或新能力。顶层带 `observed_at`（读取时刻）的 JSON 对象响应，`ETag` 不再计入 `observed_at`：个人列表（如 `/users/me/resume`、`/users/me/next-up`、`/users/me/favorites`）、分面等响应内容没变时，用 `If-None-Match` 带回上次的 `ETag` 就能拿到 304，即使每次的 `observed_at` 都不同；嵌套的 `observed_at` 仍然计入，其他响应的标签和以前逐字相同。收到 304 时沿用上次的正文和 `observed_at`。304 省的是传输和客户端解析，服务器照常执行这次读取。客户端不用改代码，只要正确回传 `ETag` 就会受益；连接 RC20 或更早的服务器时，这些响应每次读取标签都会变。
- 文档：`docs/browsing.md` 写明 JSON 读取的 `ETag` 用法：原样带回 `If-None-Match`（边缘压缩加的 `W/` 照样匹配），收到 304 沿用上次的正文和 `observed_at`，服务器升级后第一次重新验证会拿到新标签，首页行在打开页面或回到页面时刷新、不要循环重拉。
- 本机工作站：22 项 Rust 测试、严格 Clippy、规范、类型契约、凭据和链接检查、11 项检查测试、OpenAPI 3.1 校验通过（Rust 1.98）。指定服务器检查、真实播放器验收和发布都未执行。
- Build 20261117.016 按服务器提交 `c161465ae5a1fbfc41bca38aa6b615e7b0f7b309`（目标版本 0.9.0-rc.20，尚未正式发布）同步播放器子集（完整规范只用来核对，不公开）。RC20 规范相对 RC19 没有增删操作：播放器子集仍是 117 个操作，完整规范仍是 386 个。`GET /media/facets/{kind}` 改为整份答案缓存：同一账号可见范围、分面类别、`media_type` 和类型名称语言对应的整份答案只算一次，在服务器里最多保留 600 秒（`capabilities.limits.media_facet_max_age_seconds`）；分页、`q` 和游标都从这份答案里切，规则不变，结果和重新计算一致。权限每次请求都会重新检查，账号、媒体库授权或媒体库定义变化后不会复用旧答案；只有内容变化（新增或删除文件、元数据、音轨和字幕）最多晚 600 秒可见，`observed_at` 是所返回答案的计算时间，最多比请求早这么久。最近 30 分钟内用过的答案会在 7 分钟后于后台重算，常规浏览直接从内存返回。能力新增 `features.media_facet_cache`，限制新增 `limits.media_facet_max_age_seconds`；没有新参数或新响应字段，客户端不用改。
- 文档：`docs/browsing.md` 写明分面结果最多晚 600 秒、按 `observed_at` 判断新旧，以及打开筛选面板时取一次、翻页时不要重取。
- 本机工作站：22 项 Rust 测试、严格 Clippy、规范、类型契约、凭据和链接检查、11 项检查测试、OpenAPI 3.1 校验通过（Rust 1.98）。指定服务器检查、真实播放器验收和发布都未执行。
- Build 20261117.015 按服务器提交 `0393726a3de8d2aef528ad2199c1aa1e13848238`（目标版本 0.9.0-rc.19，尚未正式发布）同步播放器子集（完整规范只用来核对，不公开）。RC19 规范相对 RC18 只增不删：播放器子集从 116 个操作增至 117 个，完整规范从 385 个增至 386 个。新增 `POST /media/studio-counts`：一次请求统计出品公司或电视网名称的可见作品数，给按平台、电视网或出品公司分行的页面用（可先隐藏空行）。请求体是 JSON，只认 `names`（最多 200 个名称，逐个统计）、`groups`（最多 200 组，每组 `id` 1 到 64 字节、`names` 1 到 20 个；同一品牌的几种写法放一组，一部作品在组内只算一次）、`library_id` 和 `media_type`；至少一个名称，合计最多 1000 个，请求体最大 524288 字节。返回 `data`（每个名称一行）和 `groups`（每组一行），都按请求顺序，名称和组编号原样带回，每行有 `media_count`、`movie_count`、`series_count`，另有 `observed_at` 和 `catalog_only`。名称一行等于 `GET /media?studios=<该名称>` 的总数，组一行等于 `GET /media?studios=<组内全部名称>` 的总数，`library_id`、`media_type` 和权限规则都相同。未知字段、格式错误、缺少或不是 JSON 的 Content-Type、带查询串都返回 400。只给数量不给作品，打开某一行仍用 `GET /media?studios=<同样的名称>`。`GET /media`、`GET /media/initials` 和 `GET /media/ids` 的 `studios` 现在支持转义：名称里的逗号写 `\,`，反斜杠写 `\\`，其他反斜杠照原样（例如 `Daylight Entertainment Co.\, Ltd.`），带逗号的名称不必再改用 `studio_ids`。能力声明新增 `features.media_studio_counts`；新增结构 `StudioCountsRequest`、`StudioCountsGroup`、`StudioCount`、`StudioCountsGroupResult`、`StudioCounts`，没有新限制。连接 RC18 或更早的服务器时没有这项能力，可退回每行一次 `GET /media?studios=<名称>&limit=1`。
- 文档：`docs/browsing.md` 写明一次取齐各行数量的用法和 `studios` 的转义写法。
- 本机工作站：22 项 Rust 测试、严格 Clippy、规范、类型契约、凭据和链接检查、11 项检查测试、OpenAPI 3.1 校验通过（Rust 1.98）。指定服务器检查、真实播放器验收和发布都未执行。
- Build 20261115.014 按服务器提交 `c80602d58c0d7b509b3fe2eb282c3e6f65b4ae7a`（目标版本 0.9.0-rc.18，尚未正式发布）同步播放器子集（完整规范只用来核对，不公开）。RC18 规范相对 RC17 只增不删：播放器子集仍是 116 个操作，完整规范仍是 385 个。`GET /media`、`GET /media/initials` 和 `GET /media/ids` 新增两个筛选参数：`studios`（出品公司或电视网名称，逗号分隔，整名匹配、不区分大小写，不做子串或通配）和 `studio_ids`（TMDB 公司或电视网编号，逗号分隔），各 1 到 20 个值，同一参数内任一命中即可，和 `studio_id` 及其他筛选同时生效，所有排序都能用，旧游标照样有效。作品的出品公司就是 `Media.studios`：电影是出品公司，剧集是出品公司加电视网，所以 Netflix、HBO、爱奇艺这类平台也按出品公司筛，没有单独的电视网筛选。一个平台有几种写法（爱奇艺、iQiyi、iQIYI）时在一次请求里全部传上；`GET /media/facets/studios` 列出的名称和编号都能原样传回；名称本身带逗号时改用 `studio_ids`。没有字符串名称的条目（旧数据里的纯数字、只有 `id` 的对象）不会按名称命中。空值、空白、控制字符或超过 20 个值返回 400。能力声明新增 `features.media_studio_filters`，没有新限制；连接 RC17 或更早的服务器时没有这项能力，要先看 `/capabilities` 再用。
- 文档：`docs/browsing.md` 写明按出品公司或电视网筛选的用法（平台行一次请求取齐）。
- SDK：错误码过滤条件按 Clippy 1.98 新增的 `nonminimal_bool` 规则重写（`sdks/rust/src/lib.rs`），行为不变；SDK 类型契约和 Cargo 输入不变。
- 本机工作站（Rust 1.98）：22 项 Rust 测试、严格 Clippy、规范、类型契约、凭据和链接检查、11 项检查测试、OpenAPI 3.1 校验通过。指定服务器检查、真实播放器验收和发布都未执行。
- Build 20261114.013 按服务器提交 `fc979d3b95bb1ebbd408a55243be3cc35c34a7a6`（目标版本 0.9.0-rc.17，尚未正式发布）同步完整规范和播放器子集。RC17 规范相对 RC16 只增不删：播放器子集仍是 116 个操作。`Media` 新增必有字段 `best_version`（可为 null 的 `BestVersion`：作品最佳版本的 `id`、`resolution`、`width`、`height`、`hdr_type`、`bitrate_bps`、`dolby_vision_profile`，与 `GET /media/{id}/versions` 的第一项相同，只给测量过的事实，没测量时为 null；作品没有当前主版本时整个字段为 null）和 `version_count`（版本总数），作品列表、搜索、作品详情、相似作品和「因为你看过」分组都带，不用再逐个读版本列表。`PreparedPlayback` 新增必有字段 `technical_probe`（`not_needed`、`started`、`busy`、`unsupported`）：准备播放一个还没有 MediaInfo 的版本时，服务器在后台补探测这个文件，`started` 时稍后重读版本即可拿到音轨和字幕。预加载判定：User-Agent 末尾带用途产品 `Streamix-Play` 是正常播放，`Streamix-Preload` 是预加载；没有用途产品时仍按 `Sec-Purpose: prefetch` 判定。预加载取流不占同时播放路数、不算正在播放；预加载请求上报进度返回 409 `prefetch_not_recorded`；管理员关闭预加载后，所有预加载返回 403 `prefetch_disabled`，客户端停止预加载、不要重试。能力声明新增 `features.media_best_version`、`playback_technical_probe`、`prefetch`（当前是否允许预加载）、`prefetch_user_agent_purpose`、`prefetch_stream_limit_exempt` 和 `administration_processing_probe_commands`，没有新限制。完整规范另有 3 个管理接口（单版本立即探测、探测任务重试、按来源重置探测任务），播放器子集不受影响。新功能都要先看 `/capabilities` 的对应能力再用，连接 RC16 或更早的服务器时这些能力不存在。
- 文档：`docs/client-request-headers.md` 写明 RC17 服务器认的 User-Agent 用途产品和预加载规则（SDK 继续只用 `Sec-Purpose` 标记预加载，行为不变）；`docs/playback.md` 新增「缺少 MediaInfo 和预加载」一节；`docs/browsing.md` 写明列表里的 `best_version` 和 `version_count`。
- 本机工作站：22 项 Rust 测试、严格 Clippy、规范、类型契约、凭据和链接检查、11 项检查测试、OpenAPI 3.1 校验通过。指定服务器检查、真实播放器验收和发布都未执行。
- Build 20261113.012 按服务器提交 `026b5b38757d1924b6774678dbb56636c5e3972d`（目标版本 0.9.0-rc.16，尚未正式发布）同步完整规范和播放器子集。RC16 规范相对 RC15 只增不删：播放器子集从 113 个操作增至 116 个，新增光盘读取 `GET /playback/sessions/{id}/disc`（`DiscListing`：文件夹光盘会话的文件列表，每项是 `id`、相对光盘根目录的 `path`、`size` 和 `content_revision`，最多 10000 个，超出时 `truncated` 为 true）和 `GET|HEAD /playback/sessions/{id}/disc/files/{file_id}`（按 HTTP Range 读取光盘里的一个文件，请求头和视频流相同）。`Version` 和 `PlaybackSession` 新增必有字段 `disc`（可为 null 的 `Disc`：蓝光 `BDMV` 或 DVD `VIDEO_TS` 文件夹是 `layout` = `folder`，`format` 为 `bluray` 或 `dvd`；`.iso` 镜像是 `layout` = `image`，`format` 为 null）；文件夹光盘的 `file_size` 为 null。行为变化：默认播放不会选光盘版本，要播放光盘需在创建会话时传该版本的 `version_id` 并设置 `profile.allow_unverified=true`；镜像会话照常用 `stream_path` 读取 `.iso` 原始字节，文件夹光盘会话的 `stream_path` 返回 409 `disc_folder`，改用上面的光盘接口逐个文件读取。服务器不转码、不解密光盘。能力声明新增 `features.disc_versions` 和 `disc_folder_files`，没有新限制。完整规范另外更新了管理端任务说明（杜比视界回填的默认值和失败原因码、TMDB 季信息读取失败后的退避），播放器子集不受影响。新功能都要先看 `/capabilities` 的对应能力再用。SDK 类型、Rust 源码和 Cargo 输入不变（类型化的 `Version` 只取用原有字段，`disc` 作为未知字段保留）。
- 本机工作站：22 项 Rust 测试、严格 Clippy、规范、类型契约、凭据和链接检查、11 项检查测试、OpenAPI 3.1 校验通过。指定服务器检查、真实播放器验收和发布都未执行。
- Build 20261112.011 按服务器提交 `454e2e791bf838dd5caf13f75ad8e579d7608819`（目标版本 0.9.0-rc.15，尚未正式发布）同步完整规范和播放器子集。RC15 规范相对 RC14 只增不删：播放器子集从 108 个操作增至 113 个，新增 `GET /episodes/{id}`（按单集编号读一集，字段与 `/media/{id}/children` 的列表项相同）、`GET /persons/{id}`（`PersonDetail`：简介、生日、去世日期、出生地，`details_state` 为 `pending` 时稍后再读）、`GET /media/{id}/images`（`MediaGallery`：背景和海报图集，每项带 `index`、`url`、`width`、`height`、`language`；`index` 可能不连续，取图直接用 `url`）、`GET /media/{id}/videos`（`MediaVideoList`：YouTube 和 Vimeo 的预告、花絮链接，服务器不下载也不代理视频）和 `GET /media/{id}/extras`（`MediaExtraPage`：服务器上的本地花絮和预告，每项是 `kind`、`title` 和与版本列表相同的 `Version` 对象）。图片接口 `GET /media/{id}/images/{kind}` 新增 `index`（取图集里的某一张），海报接受 `season`（季海报）。`Media` 新增必有字段 `tagline`、`tmdb_status`、`status`、`premiere_date`、`studios`、`collection`、`has_backdrop`；`Episode` 新增 `runtime_minutes`、`duration_ms`、`still`、`rating`；`Season` 新增 `has_poster`；`VersionDetail` 新增 `chapters`（可为 null 的 `VersionChapters`）、`markers`（由章节标题得出的片头、前情回顾、片尾、下集预告 `SkipMarkers`）和 `extra`。行为变化：本地花絮和预告不再作为作品的版本出现在版本列表里，改由 `GET /media/{id}/extras` 列出。能力声明新增 `features.episode_by_id`、`media_detail_facts`、`person_details`、`media_image_gallery`、`media_videos`、`season_posters`、`episode_ratings`、`version_chapters`、`media_extras`，没有新限制。新功能都要先看 `/capabilities` 的对应能力再用，连接 RC14 或更早的服务器时这些能力不存在。 SDK 类型契约、Rust 源码和 Cargo 输入都没有变化（类型化的 `Media` 只取用原有字段，新字段作为未知字段保留），检查工具不变，SDK 版本仍为 0.1.0-rc.2，最低服务器候选版本仍为 **0.9.0-rc.9**。
- 本机工作站：22 项 Rust 测试、严格 Clippy、规范、类型契约、凭据和链接检查、11 项检查测试、OpenAPI 3.1 校验通过。指定服务器检查、真实播放器验收和发布都未执行。
- Build 20261112.010 按服务器提交 `1af0be9505dc5aa930d2b37973188de7b6d23fde`（目标版本 0.9.0-rc.14，尚未正式发布）同步完整规范和播放器子集。RC14 规范相对 RC13 只增不删：播放器子集从 107 个操作增至 108 个，新增 `GET /media/ids`（与 `GET /media` 同样的筛选，只返回作品编号和 `updated_at`，按编号升序，用于增量同步时找出被删除或需要重新拉取的作品）；`GET /media` 和 `GET /media/initials` 新增 `updated_since`（只返回 `Media.updated_at` 不早于该时刻的作品，RFC 3339 带时区）。`Version` 新增必有字段 `hdr_type_source`（`hdr_type` 的来源：`probe`、`provider`、`filename`，`hdr_type` 为 null 时也为 null）和 `dolby_vision`（可为 null 的 `DolbyVisionFacts`：检测状态、profile、level、层结构、FEL/MEL、`base_layer_compatibility` 等）；技术信息里的视频轨（`TechnicalTrack`、`CompleteInternalTrack`）新增必有字段 `dolby_vision_layer`（`base` 或 `enhancement`）。选版本时可按 `dolby_vision.profile` 和 `base_layer_compatibility` 排序：设备支持杜比视界时杜比视界优先；不支持时 `base_layer_compatibility` 为 `none` 的版本（如 profile 5）排在后面。`OwnCredential` 的 `last_used_at`、`use_count` 说明改为包含 RC14 起的限频用量记录。能力声明新增 `features.media_lookup_by_external_id`、`media_updated_since`、`media_ids`，限制新增 `limits.media_external_ids_max`、`media_ids_page_size_max`。新功能都要先看 `/capabilities` 的对应能力再用，连接 RC13 或更早的服务器时这些能力不存在。 SDK 类型契约、Rust 源码和 Cargo 输入都没有变化（类型化的 `Version` 只取用原有字段，新字段作为未知字段保留），检查工具不变，SDK 版本仍为 0.1.0-rc.2，最低服务器候选版本仍为 **0.9.0-rc.9**。
- 本机工作站：22 项 Rust 测试、严格 Clippy、规范、类型契约、凭据和链接检查、11 项检查测试、OpenAPI 3.1 校验通过。指定服务器检查、真实播放器验收和发布都未执行。
- Build 20261112.009 按服务器提交 `21b270068757d33cffcd9f02fde3f759f2d55706`（目标版本 0.9.0-rc.13，尚未正式发布）同步完整规范和播放器子集。RC13 规范相对 RC12 只增不删：播放器子集从 79 个操作增至 107 个，新增文件夹统计 `GET /folders`、播放列表 `/users/me/playlists`（列表、新建、读取、改名或改可见性、删除，条目列表、追加、移除、移动）、收藏人物 `/users/me/favorites/persons`、相似作品 `GET /media/{id}/similar`、「因为你看过」分组 `GET /users/me/recommendations/recent-plays`、待播与缺集 `GET /episodes/upcoming`、`GET /episodes/missing`、整剧或整季标记已看 `PUT /users/me/media/{id}/played`、季收藏 `/users/me/media/{id}/seasons/{season}/state`、头像 `/users/me/avatar`，以及新 DELETE 操作的 POST `.../delete` 等价形式。`Media` 新增必有字段 `tags` 和 `has_poster`，`PlaybackSession` 新增必有字段 `file_size`、`bitrate_bps`、`content_revision`；`GET /media` 和 `GET /media/initials` 新增 `has_poster`、`tag_ids`、`tag_exclude_ids`，排序新增 `last_added_desc`，分面新增 `tags`。能力声明新增 `features.user_playlists`、`folder_statistics`、`favorite_persons`、`media_has_poster`、`similar_media`、`recent_play_recommendations`、`episode_schedule`、`series_played_state`、`season_state`、`user_avatar`、`media_last_added_sort`、`media_tags`、`administration_media_tags`，限制新增 13 项。 SDK 类型契约、Rust 源码和 Cargo 输入都没有变化（类型化的 `Media`、`PlaybackSession` 只取用原有字段，新字段作为未知字段忽略），SDK 版本仍为 0.1.0-rc.2，最低服务器候选版本仍为 **0.9.0-rc.9**。
- 检查：`tools/contract.py` 的播放器根路径加入 `folders`；`tools/check_credentials.py` 的私有路径规则不再把 OpenAPI 路径模板（如说明里提到的 ECAL 路由 `/Users/{Id}/Images/Primary`）当成本机主目录，真实的主目录和 root 目录路径照样拒绝。新增一项检查测试，管理路径照样拒绝。
- 本机工作站：22 项 Rust 测试、严格 Clippy、规范、类型契约、凭据和链接检查、11 项检查测试通过。指定服务器检查、真实播放器验收和发布都未执行。
- Build 20261111.008 按服务器提交 `39ef59f62d4f2a0bdeb477cac885c4764f04fbd6`（目标版本 0.9.0-rc.12，尚未正式发布）同步完整规范和播放器子集。RC12 规范相对 RC11 只增不删：播放器子集从 77 个操作增至 79 个（新增 `GET /persons` 人物搜索和 `GET /episodes` 单集搜索），能力声明新增 `features.media_quality_filters`、`features.collection_quality_summary`、`features.person_search`、`features.episode_search`，限制新增 `limits.search_candidates_max`、`limits.search_page_size_max`；`GET /media` 和 `GET /media/initials` 新增 `official_ratings`、`resolutions`、`dynamic_ranges`、`audio_formats`、`audio_languages`、`subtitle_languages` 筛选，分面新增这六类和年份；合集成员的 `resource` 新增 `quality_summary`。SDK 类型契约、Rust 源码和 Cargo 输入都没有变化，SDK 版本仍为 0.1.0-rc.2，最低服务器候选版本仍为 **0.9.0-rc.9**。
- 子集检查：`tools/contract.py` 的播放器根路径加入 `episodes`（服务器把单集搜索放在 `/episodes`），新增一项检查测试，管理路径照样拒绝。
- 本机工作站：22 项 Rust 测试、严格 Clippy、规范、类型契约、凭据和链接检查、10 项检查测试通过。指定服务器检查、真实播放器验收和发布都未执行。
- 流程：用户在 2026-11-11 统一批准合并到默认分支，CI 通过后可以直接合并，有冲突先解决，不再逐次申请授权（`AGENTS.md`）。打 tag、发布、发布软件包和生产变更仍要单独授权。SDK、规范和版本号都没有变化。
- Build 20261111.007 按服务器提交 `205a05937ea19b390e62770f87e126b3fec4578a`（目标版本 0.9.0-rc.11，尚未正式发布）同步完整规范和播放器子集。RC11 规范相对 RC10 只增不删：播放器子集从 70 个操作增至 77 个（新增 `GET /users/me/resume`、`GET /users/me/next-up`、`GET /media/initials`，以及 `POST /sessions/current/logout`、`POST /playback/sessions/{id}/end`、`POST /account/credentials/{id}/revoke`、`POST /users/me/streams/{domain}/{id}/terminate` 四个 POST 写法），能力声明新增 `features.list_user_state`、`features.watch_queues`、`features.media_initials`、`features.subtitle_match`，列表和详情新增 `user_state`、`external_ids.tvdb`、`has_logo`，字幕新增 `match`、`other_version`，`/media` 新增外部编号、首字母、类型多选、继续观看筛选、更多排序和 `include_total`，JSON 读取支持 ETag/304。唯一影响 SDK 类型的是 `GET /media` 可带 `include_total=false`，此时 `total` 为 null，所以 `Page.total` 改为 `Option<i64>`；SDK 自己的请求不带这个参数，服务器仍返回数字。SDK 不依赖其他新接口，最低服务器候选版本仍为 **0.9.0-rc.9**。
- SDK 版本 0.1.0-rc.1 → 0.1.0-rc.2：`Page.total` 从 `i64` 改为 `Option<i64>`（类型契约检查同步改为 `integer:int64|null`），新增反序列化测试。这是预发布版本上的类型变化，使用 `page.total` 的调用方需要处理 `None`。
- 本机工作站：22 项 Rust 测试、严格 Clippy、规范、类型契约、凭据和链接检查通过。指定服务器检查、真实播放器验收和发布都未执行。

## 0.1.0-rc.1 — unreleased

- Build 20261110.006 按服务器提交 `b39a328f245471d7746542619d024c3ce768266a`（目标版本 0.9.0-rc.10，尚未正式发布）同步完整规范和播放器子集。相对 RC9 只有 `info.version` 和两个操作的说明变化：`PUT /users/me/media/{id}/state` 写明显式修改已看/进度会挡住同一用户、同一条目更早的播放上报，只改收藏不影响播放归属；`PUT /playback/sessions/{id}/progress` 写明服务器按条目归属给跨会话的上报排序，被取代或未绑定的旧上报只留诊断审计，不覆盖更新的会话或手动修改。路径、参数、字段、能力声明和 SDK 类型指纹都没有变化，`OPERATIONS.json` 字节不变。
- 最低服务器版本保持 0.9.0-rc.9：线上契约没有变化，SDK 也不依赖新的排序语义。需要 RC10 进度行为的播放器应连接 RC10 服务器。
- Rust 源码、Cargo 输入和 SDK 版本 0.1.0-rc.1 不变，没有编译新的 SDK 二进制；21 项 Rust 测试和 1 MiB mock CLI 证据仍属 `c8ee971b6660418bd4cb2836be0286fab76d29b6` / Build 20261029.004。本机通过规范、类型契约、凭据、链接和两份 OpenAPI 3.1 静态检查；指定服务器检查、真实播放器验收和发布都未执行。

- Build 20261030.005 synchronizes the reviewed full/client specifications from server `2b069a969f6e0ba8c45bc404671b740c1f057565`, the review-manifest-only child of API-validated `2db3276aa025f78145324e5e4b75a07c6033cd6f`. Add the server capability aliases `stream_ticket_header=true` and `stream_query_ticket=false`; retain `playback_ticket_header=true` and `credentials_in_urls=false`. No URL credential fallback is introduced.
- Rust sources, Cargo inputs and generated operation/typed-schema inventory are unchanged. Retain the original designated-server 21-test and 1 MiB mock CLI results under `c8ee971b6660418bd4cb2836be0286fab76d29b6` / Build 20261029.004. No Build 20261030.005 SDK binary was compiled; its six specification checks await the designated server. Historical build notes below describe their stage at that time, not the current validation status.

- Build 20261029.004 uses eq_ignore_ascii_case for the mock server's required-header comparison, preserving ASCII case-insensitive matching and addressing the designated-server strict Clippy diagnostic without a lint allowance. This is a source-only correction; strict Clippy and downstream checks require the designated-server rerun.
- Build 20261029.003 groups the login fixture's concatenation expression for `json!`; its synthetic token value is unchanged. This addresses the first designated-server cargo-check macro error. The subsequent designated-server cargo check passed for that build.
- Freeze Cargo.lock exactly as produced by the first designated-server dependency resolver (exit 0), with Cargo manifests unchanged. Resolver success is not compilation or test success.
- Prepare the public repository, proprietary integration license, protocol guides, header-only curl example and spec synchronization checks.
- Add a Rust SDK and CLI source candidate for login, browsing, original-file playback, bounded Range reads, ticket renewal, progress and session cleanup.
- Require the new header-only ticket server contract. Build 20261029.002 binds the exact full/client pair to server source `29f600eb47f0f2f893039b654e3b9f7d782576d7`, with minimum candidate 0.9.0-rc.9 and no published release reference.
- Add build/client/device headers, per-install UUIDs, tracing, separate prefetch labels, explicit protocol/port parsing and public-server identity models. Document the RC.9 discovery target; UDP client networking is not included.
- TypeScript, Swift and Kotlin are deferred. Server CI, real test-server acceptance, Draft PR review and publication are not complete.
- Preserve validated Retry-After errors, carry prefetch purpose through short-ticket renewal, and enforce the complete client-label length bound. Regression sources are added; execution remains pending server CI.
- Synchronize SOURCE.json and the operation/schema inventory using the existing sync tool on the designated server. Source synchronization succeeded; this is not SDK compilation, tests, CI, integration or real-player acceptance.
