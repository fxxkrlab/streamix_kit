//! Typed player models. Unknown response fields are retained for additive changes.

use std::collections::BTreeMap;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

/// Additional wire response fields retained without assuming their semantics.
pub type Extra = BTreeMap<String, Value>;

/// Current server discovery; protocol version alone does not authorize transport.
#[derive(Debug, Deserialize)]
pub struct Capabilities {
    pub protocol: String,
    pub version: String,
    /// The boolean features. A member with any other value is left out, so it reads as
    /// unsupported.
    #[serde(deserialize_with = "boolean_features")]
    pub features: BTreeMap<String, bool>,
    pub server: Option<ServerIdentity>,
    #[serde(default)]
    pub limits: BTreeMap<String, Value>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// One feature described by something else than a boolean must not make the whole document
/// unreadable: without it there is no login and no playback.
fn boolean_features<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<BTreeMap<String, bool>, D::Error> {
    let members = BTreeMap::<String, Value>::deserialize(deserializer)?;
    Ok(members.into_iter().filter_map(|(name, value)| value.as_bool().map(|on| (name, on))).collect())
}

/// Persistent public server identity. This is distinct from any private issuer ID.
#[derive(Debug, Deserialize)]
pub struct ServerIdentity {
    pub id: Uuid,
    pub name: String,
    pub product: String,
    pub version: String,
    #[serde(flatten)]
    pub extra: Extra,
}

/// Current account identity, without any login credential.
#[derive(Debug, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub library_ids: Vec<Uuid>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// A library visible under the current account's live grants.
#[derive(Debug, Deserialize)]
pub struct Library {
    pub id: Uuid,
    pub name: String,
    pub library_type: String,
    pub library_kind: String,
    #[serde(flatten)]
    pub extra: Extra,
}

/// A file-backed media catalog item, not proof of client decoding.
#[derive(Debug, Deserialize)]
pub struct Media {
    pub id: Uuid,
    pub name: String,
    pub media_type: Option<String>,
    /// Stored TMDB logos, one per language (server 0.9.0-rc.27, `features.logo_languages`).
    ///
    /// In the order the server would choose them for this request's Accept-Language. Empty
    /// when there is none or only one of unknown language, and from earlier servers.
    #[serde(default)]
    pub logos: Vec<MediaLogo>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// One stored logo language of a work; read it with `AuthenticatedClient::logo`.
#[derive(Debug, Clone, Deserialize)]
pub struct MediaLogo {
    /// `xx` (a logo without text), `zh`, `zh-<REGION>` or an ISO 639-1 code such as `en`.
    pub lang: String,
    /// Original width as TMDB reported it, when known.
    pub w: Option<u64>,
    /// Original height as TMDB reported it, when known.
    pub h: Option<u64>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// One work that left the catalogue (`GET /media/removed`, server 0.9.0-rc.27).
#[derive(Debug, Deserialize)]
pub struct MediaRemoval {
    pub id: Uuid,
    /// When the server noticed the removal: never earlier, usually within minutes.
    pub removed_at: DateTime<Utc>,
    /// `deleted` (deleted or merged into another work) or `unavailable` (no current file).
    pub reason: String,
    #[serde(flatten)]
    pub extra: Extra,
}

/// A page of removals, oldest first. The cursor is bound to the login and `since`.
#[derive(Debug, Deserialize)]
pub struct MediaRemovalPage {
    pub data: Vec<MediaRemoval>,
    pub next_cursor: Option<String>,
    /// The list is complete from this instant (the first sweep or the retention boundary).
    pub tracked_since: DateTime<Utc>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// A keyset page; the opaque cursor is not an authorization credential.
#[derive(Debug, Deserialize)]
pub struct Page<T> {
    pub data: Vec<T>,
    /// Exact total, or `None` when the request skipped counting (`GET /media` with
    /// `include_total=false`, server 0.9.0-rc.11). The SDK never asks for that, so a server
    /// answering its own requests always sends a number; the type follows the contract.
    pub total: Option<i64>,
    pub next_cursor: Option<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// Selected actual file version and its observed technical status.
#[derive(Debug, Deserialize)]
pub struct Version {
    pub id: Uuid,
    pub media_id: Uuid,
    pub episode_id: Option<Uuid>,
    pub technical_status: String,
    pub duration_secs: Option<f64>,
    /// The container duration in whole milliseconds (`duration_secs` rounded), `None` when
    /// unknown (server master after 0.9.0-rc.30).
    pub duration_ms: Option<i64>,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// Truthful player constraints. Missing facts require an explicit opt-in.
#[derive(Debug, Default, Serialize)]
pub struct PlaybackProfile {
    pub containers: Vec<String>,
    pub video_codecs: Vec<String>,
    pub audio_codecs: Vec<String>,
    pub max_bitrate_bps: Option<i64>,
    pub allow_unverified: bool,
}

/// Prepare an original-file session for one movie or exact episode/version.
#[derive(Debug, Serialize)]
pub struct PlaybackRequest {
    pub media_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub episode_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_id: Option<Uuid>,
    pub profile: PlaybackProfile,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,
    /// The movie this session plays a pre-roll for (server 0.9.0-rc.29, `features.prerolls`).
    ///
    /// Set it only for an entry of `GET /media/{id}/prerolls` of that movie: `media_id` and
    /// `version_id` are then the trailer's or intro's work and version, and `episode_id` stays
    /// `None`. The server checks that the version is one of the movie's pre-rolls and does not
    /// charge the stream to the account's monthly traffic; `None` for every ordinary session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preroll_for: Option<Uuid>,
    /// Remote-control commands this player carries out (server 0.9.0-rc.32,
    /// `features.playback_controls`).
    ///
    /// Declare a command only when the player executes and acknowledges it. Empty is not sent:
    /// the session can then only be stopped on the server side.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub controls: Vec<PlaybackControl>,
}

/// A remote-control command that a player can declare in `PlaybackRequest.controls`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackControl {
    /// Pause and stay in the session.
    Pause,
    /// Close the player; the server has already ended the session.
    Stop,
}

/// One remote-control command for a session of this login (`features.playback_controls`).
///
/// The same command can arrive in several progress answers and `Playback::commands` reads:
/// execute each `command_id` once, then answer it with `Playback::acknowledge`.
#[derive(Debug, Clone, Deserialize)]
pub struct PlaybackCommand {
    pub command_id: Uuid,
    /// `pause` or `stop`. Acknowledge any other value as `CommandResult::Unsupported`.
    pub command: String,
    /// Text for the viewer (at most 200 characters), when the sender gave one.
    pub reason: Option<String>,
    /// `pause` only: whether the viewer may resume by themself.
    pub resume_allowed: Option<bool>,
    /// `admin`, or `user` for the account itself on another device.
    pub issuer: String,
    pub issued_at: DateTime<Utc>,
    /// The command is neither delivered nor acknowledged after this instant.
    pub expires_at: DateTime<Utc>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// What the player did with a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CommandResult {
    /// Carried out; the observed state must then be the one the command asks for.
    Applied,
    /// The viewer or the player refused it.
    Rejected,
    /// The player cannot carry it out.
    Unsupported,
}

/// The state the player is really in when it acknowledges a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ObservedState { Paused, Playing, Stopped }

/// The one answer to a command; repeating it unchanged is safe.
#[derive(Debug, Serialize)]
pub struct PlaybackCommandAck {
    pub result: CommandResult,
    pub observed_state: ObservedState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position_ms: Option<i64>,
}

/// The stored acknowledgement of a command.
#[derive(Debug, Deserialize)]
pub struct PlaybackCommandAckResult {
    pub command_id: Uuid,
    pub command: String,
    pub result: String,
    pub observed_state: String,
    pub position_ms: Option<i64>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// Bound playback session. No transport credential is exposed by this model.
#[derive(Debug, Deserialize)]
pub struct PlaybackSession {
    pub session_id: Uuid,
    pub media_id: Uuid,
    pub episode_id: Option<Uuid>,
    pub version_id: Uuid,
    pub mode: String,
    pub compatibility: String,
    pub expires_at: DateTime<Utc>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// Explicit, ordered client playback report; never infer completion from a read.
#[derive(Debug, Serialize)]
pub struct Progress {
    pub sequence: i64,
    pub position_ms: i64,
    pub completed: bool,
    /// Whether playback was paused at this report (server 0.9.0-rc.32 and later,
    /// `features.progress_play_state`).
    ///
    /// Like the two track members below, `None` means the player does not say and is not sent.
    /// Repeating a `sequence` must repeat them unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paused: Option<bool>,
    /// The `index` of the selected audio track in `GET /media/{id}/tracks` (0 to 65535).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_track_index: Option<i32>,
    /// The `index` of the selected subtitle track (0 to 65535), or -1 for subtitles off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle_track_index: Option<i32>,
    /// Subtitles from outside the file (servers after 0.9.0-rc.33,
    /// `features.progress_subtitle_source`), never together with `subtitle_track_index`.
    ///
    /// Every report replaces the choice of the one before: `None` clears it. Repeating a
    /// `sequence` must repeat this and `external_subtitle_id` unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle_source: Option<SubtitleSource>,
    /// The `Subtitle::id` of the inventory; required with `SubtitleSource::External` only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_subtitle_id: Option<String>,
    /// Time really played in this session so far, in milliseconds (0 to 86400000): without
    /// pauses, buffering and time in the background, and at double speed 10 minutes of film are 5
    /// (server 0.9.0-rc.33, `features.viewing_stats_reports`).
    ///
    /// `None` is not sent. Once a session reports it, send it with every report. This member and
    /// `rate` may change when a `sequence` is repeated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub played_ms: Option<i64>,
    /// The playback rate at this report (0.25 to 4), under the same feature.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<f64>,
}

/// Where subtitles come from when they are not a track of the played file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleSource {
    /// A subtitle file on the server, named by `Progress::external_subtitle_id`.
    External,
    /// A file the viewer loaded on their own device; the server does not know it.
    Local,
}

/// Actual acknowledgement of one ordered report; not a current-state snapshot.
#[derive(Debug, Deserialize)]
pub struct ProgressAck {
    pub session_id: Uuid,
    pub sequence: i64,
    pub position_ms: i64,
    pub completed: bool,
    pub state_revision: String,
    pub recorded_at: DateTime<Utc>,
    /// Remote-control commands waiting for this login's acknowledgement, oldest first.
    ///
    /// Always empty from servers before 0.9.0-rc.32 and for a session without `controls`.
    #[serde(default)]
    pub commands: Vec<PlaybackCommand>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// Selected external subtitle inventory, without provider paths or credentials.
#[derive(Debug, Deserialize)]
pub struct SubtitleInventory {
    pub media_id: Uuid,
    pub episode_id: Option<Uuid>,
    pub version_id: Uuid,
    pub revision: String,
    pub embedded_status: String,
    pub data: Vec<Subtitle>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// An opaque selected subtitle identifier; language can truthfully be unknown.
///
/// Servers with `features.graphic_subtitles` (0.9.0-rc.32) list many more formats: skip a
/// `format` the player cannot render. Their `kind`, `parts` and flags stay in `extra`.
#[derive(Debug, Deserialize)]
pub struct Subtitle {
    pub id: String,
    pub format: String,
    pub language: Option<String>,
    pub delivery: String,
    #[serde(flatten)]
    pub extra: Extra,
}

/// Returned bytes from one validated range, never a decoded playback result.
#[derive(Debug)]
pub struct RangeData {
    pub bytes: Vec<u8>,
    pub start: u64,
    pub end: u64,
    pub total_length: u64,
    pub strong_etag: Option<String>,
}
