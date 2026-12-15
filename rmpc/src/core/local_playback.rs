//! Local playback (cargo feature `local_playback`): plays the stream an output
//! of the current partition publishes, following the partition's state, with
//! `mpd-stream-player`. Snapcast streams need the `snapsrc` `GStreamer` plugin,
//! which is found at runtime and never linked.

use std::time::Duration;

use mpd_stream_player::{
    Endpoint,
    Event,
    PlayState,
    Player,
    RoomSettings,
    Settings,
    Stream,
    choose,
};
use rmpc_mpd::{address::MpdAddress, commands::State};

use crate::{
    config::local_playback::LocalPlaybackConfig,
    ctx::Ctx,
    shared::{
        events::AppEvent,
        macros::{status_error, status_info, status_warn},
    },
};

const FIRST_RETRY: Duration = Duration::from_secs(1);
const MAX_RETRY: Duration = Duration::from_secs(30);

#[derive(Debug)]
pub(crate) enum LocalPlaybackEvent {
    /// From the player's pipeline, on a `GStreamer` thread.
    Player(Event),
    /// Time to build the pipeline of this generation again.
    Retry { generation: u64 },
    /// The user switches local playback on or off.
    Toggle,
}

pub(crate) struct LocalPlayback {
    /// Off: no pipeline, whatever the partition does.
    on: bool,
    player: Player,
    /// The host rmpc reached MPD at, for the placeholder `<MPD>`.
    host: String,
    fallback_url: Option<String>,
    retry_delay: Duration,
}

impl LocalPlayback {
    /// Local playback, on if it is configured (and `enabled`). Without a
    /// `local_playback` section it starts off, with the defaults, so that
    /// `ToggleLocalPlayback` still works.
    pub(crate) fn new(ctx: &mut Ctx) -> Option<Self> {
        let config = ctx.config.local_playback.clone().unwrap_or_else(|| LocalPlaybackConfig {
            enabled: false,
            ..LocalPlaybackConfig::default()
        });
        if let Err(err) = mpd_stream_player::init() {
            status_error!("Local playback is not available: {err}");
            return None;
        }
        let hostname = sysinfo::System::host_name().unwrap_or_else(|| "localhost".to_owned());
        let settings = Settings {
            room: RoomSettings {
                host_id: Some(config.room.clone().unwrap_or_else(|| format!("{hostname}-rmpc"))),
                display_name: Some(config.name.clone().unwrap_or(hostname)),
                client_name: "rmpc".to_owned(),
                latency_ms: config.latency_ms,
            },
            sink: config.sink.clone(),
        };
        let tx = ctx.app_event_sender.clone();
        let player = Player::new(settings, move |event| {
            let _ = tx.send(AppEvent::LocalPlayback(LocalPlaybackEvent::Player(event)));
        });
        let mut local_playback = Self {
            on: config.enabled,
            player,
            host: placeholder_host(&ctx.config.address),
            fallback_url: config.fallback_url,
            retry_delay: FIRST_RETRY,
        };
        ctx.local_playback_on = Some(local_playback.on);
        local_playback.update(ctx);
        Some(local_playback)
    }

    /// Applies the play rule to the partition's state and the streams its
    /// outputs publish. Call it whenever either may have changed.
    pub(crate) fn update(&mut self, ctx: &Ctx) {
        if !self.on {
            self.apply(PlayState::Stop, None);
            return;
        }
        let state = match ctx.status.state {
            State::Play => PlayState::Play,
            State::Pause => PlayState::Pause,
            State::Stop => PlayState::Stop,
        };
        let streams: Vec<Stream> = ctx
            .outputs
            .iter()
            .filter(|output| output.is_on_current_partition())
            .filter_map(|output| {
                Some(Stream {
                    uri: output.attributes.get("stream_uri")?.clone(),
                    mime: output.attributes.get("stream_mime").cloned(),
                    enabled: output.enabled,
                })
            })
            .collect();
        let endpoint = choose(&streams, &self.host, self.fallback_url.as_deref());
        self.apply(state, endpoint.as_ref());
    }

    fn apply(&mut self, state: PlayState, endpoint: Option<&Endpoint>) {
        let before = (self.player.generation(), self.player.endpoint().cloned());
        let result = self.player.update(state, endpoint);
        if before != (self.player.generation(), self.player.endpoint().cloned()) {
            // A new pipeline or none: a pending retry was for the old one.
            self.retry_delay = FIRST_RETRY;
            match self.player.endpoint() {
                Some(endpoint) => log::info!(uri = endpoint.uri.as_str(); "Local playback starts"),
                None => log::info!(state:?; "Local playback stops"),
            }
        }
        if let Err(err) = result {
            status_error!("Local playback failed: {err}");
        }
    }

    pub(crate) fn on_event(&mut self, event: LocalPlaybackEvent, ctx: &mut Ctx) {
        // Late events of a pipeline that was replaced.
        if let LocalPlaybackEvent::Player(event) = &event
            && event.generation() != self.player.generation()
        {
            return;
        }
        match event {
            LocalPlaybackEvent::Player(Event::Playing { endpoint, .. }) => {
                self.retry_delay = FIRST_RETRY;
                status_info!("Local playback: {}", endpoint.uri);
            }
            LocalPlaybackEvent::Player(Event::Ended { endpoint, error, .. }) => {
                if let Some(err) = error {
                    status_error!("Local playback of {} failed: {err}", endpoint.uri);
                } else {
                    status_warn!("Local playback: {} ended", endpoint.uri);
                }
                self.schedule_retry(ctx);
            }
            LocalPlaybackEvent::Player(Event::Session { details, .. }) => {
                log::debug!(details = details.as_str(); "Local playback: Snapcast session");
            }
            LocalPlaybackEvent::Retry { generation }
                if self.on && generation == self.player.generation() =>
            {
                log::info!("Local playback starts again");
                if let Err(err) = self.player.restart() {
                    status_error!("Local playback failed: {err}");
                    self.schedule_retry(ctx);
                }
            }
            LocalPlaybackEvent::Retry { .. } => {}
            LocalPlaybackEvent::Toggle => {
                self.on = !self.on;
                ctx.local_playback_on = Some(self.on);
                if self.on {
                    status_info!("Local playback on");
                } else {
                    status_info!("Local playback off");
                }
                self.update(ctx);
                ctx.render().ok();
            }
        }
    }

    fn schedule_retry(&mut self, ctx: &Ctx) {
        let delay = self.retry_delay;
        self.retry_delay = (delay * 2).min(MAX_RETRY);
        let generation = self.player.generation();
        log::info!(delay:?; "Local playback tries again");
        ctx.scheduler.schedule(delay, move |(tx, _)| {
            tx.send(AppEvent::LocalPlayback(LocalPlaybackEvent::Retry { generation }))?;
            Ok(())
        });
    }
}

/// The host part of rmpc's MPD address; `localhost` for a socket.
fn placeholder_host(address: &MpdAddress) -> String {
    match address {
        MpdAddress::IpAndPort(address) => match address.rsplit_once(':') {
            Some((host, port)) if !port.contains(']') => host.to_owned(),
            _ => address.clone(),
        },
        MpdAddress::SocketPath(_) | MpdAddress::AbstractSocket(_) => "localhost".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use rmpc_mpd::address::MpdAddress;

    use super::placeholder_host;

    #[test]
    fn the_host_of_the_mpd_address() {
        let host = |a: &str| placeholder_host(&MpdAddress::IpAndPort(a.to_owned()));
        assert_eq!(host("127.0.0.1:6600"), "127.0.0.1");
        assert_eq!(host("music.lan:6600"), "music.lan");
        assert_eq!(host("[::1]:6600"), "[::1]");
        assert_eq!(host("music.lan"), "music.lan");
        assert_eq!(placeholder_host(&MpdAddress::SocketPath("/run/mpd".into())), "localhost");
    }
}
