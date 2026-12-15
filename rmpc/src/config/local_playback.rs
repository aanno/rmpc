use serde::{Deserialize, Serialize};

/// Plays the current partition's audio on this machine: the stream one of its
/// outputs publishes (the `stream_uri` and `stream_mime` attributes), following
/// the partition's state. A Snapcast stream plays in sync with every other
/// room, any other (MPD's httpd output) without. Needs rmpc built with the
/// cargo feature `local_playback`, `GStreamer`, and for Snapcast streams the
/// `snapsrc` `GStreamer` plugin.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct LocalPlaybackConfig {
    /// Whether local playback is on when rmpc starts. The action
    /// `ToggleLocalPlayback` switches it on and off.
    pub enabled: bool,
    /// The Snapcast room's identity (`host-id`). Default: `<hostname>-rmpc`.
    pub room: Option<String>,
    /// The name Snapcast controllers show for a new room. Default: the
    /// hostname.
    pub name: Option<String>,
    /// The `GStreamer` audio sink, as a `gst-launch-1.0` description.
    pub sink: String,
    /// Extra output latency of this machine to compensate, in milliseconds
    /// (Snapcast only).
    pub latency_ms: i32,
    /// Played when no output of the partition publishes a stream, e.g. the
    /// httpd output of an MPD without `stream_uri`.
    pub fallback_url: Option<String>,
}

impl Default for LocalPlaybackConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            room: None,
            name: None,
            sink: "autoaudiosink".to_owned(),
            latency_ms: 0,
            fallback_url: None,
        }
    }
}
