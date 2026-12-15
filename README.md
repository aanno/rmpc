# Rusty Music Player Client

Rmpc is a beautiful, modern and configurable terminal based Music Player Daemon client. It is
heavily inspired by [ncmpcpp](https://github.com/ncmpcpp/ncmpcpp) and
[ranger](https://github.com/ranger/ranger)/[lf](https://github.com/gokcehan/lf) file managers.

![preview](https://github.com/mierak/rmpc/raw/master/assets/preview.png)

## Get started

Description, configuration and installation methods can be found on [the rmpc website](https://rmpc.mierak.dev)

## Main Features

- Album cover art display if your terminal supports either of Kitty, Sixel, Iterm2 protocols, or via ueberzuggpp
- Cava integration for music visualisation
- Support for [synchronized lyrics](https://en.wikipedia.org/wiki/LRC_(file_format))
- Ability to play music from YouTube
- Configurable (T)UI
  - Configure what information(if any!) is displayed in the header
  - Configure what columns are displayed on the queue screen
  - Create any color theme you want
  - Every keybind can be changed, vim-like by default
- Ranger/LF-like three-column browser through your music library
- Basic playlist management
- Support scripting through basic CLI mode and script hooks

And more to come

## Local playback (this fork, branch `aanno/local-playback`)

Rmpc can play the current partition's audio on the machine it runs on: the stream an output
of the partition publishes in its `stream_uri` and `stream_mime` attributes (a Snapcast stream,
in sync with every other room; else, e.g., MPD's httpd output). It follows the partition: play
plays, stop stops, pause keeps a Snapcast stream joined and tears an HTTP stream down.

Build it with the cargo feature (it needs GStreamer; Snapcast streams also need the `snapsrc`
GStreamer plugin from gstreamer-snapcast-rs, found at runtime):

```bash
cargo build --release --features local_playback
```

Configure it in `config.ron` (every field is optional; these are the defaults, except that
without a `local_playback` section it starts off):

```ron
local_playback: (
    enabled: true,           // on when rmpc starts
    room: None,              // the Snapcast room's id (host-id); default "<hostname>-rmpc"
    name: None,              // the name controllers show for a new room; default the hostname
    sink: "autoaudiosink",   // the GStreamer audio sink, as a gst-launch-1.0 description
    latency_ms: 0,           // extra output latency of this machine (Snapcast)
    fallback_url: None,      // played when no output publishes a stream, e.g. an httpd output
),
```

The key `H` (action `ToggleLocalPlayback`) switches it on and off. The default header shows it
as `H` in the `[zxcvH]` box, highlighted while on; the status property `LocalPlayback` (with
`on_label`, `off_label`, `on_style`, `off_style`) shows it in your own header. Changes to the
`local_playback` section take effect when rmpc starts again.

## Discussion

* Open a discussion in the [repository](https://github.com/mierak/rmpc/discussions)
* Join the Discord server: https://discord.gg/9MAddPFqSF

## Status

Rmpc is still maturing. It is stable for daily use, although breaking changes, while rare, are sometimes unavoidable.

## Star History

<a href="https://star-history.dera.page/#mierak/rmpc&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://star-history.dera.page/svg?repos=mierak/rmpc&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://star-history.dera.page/svg?repos=mierak/rmpc&type=date&legend=top-left" />
   <img alt="Star History Chart" src="https://star-history.dera.page/svg?repos=mierak/rmpc&type=date&legend=top-left" />
 </picture>
</a>

## Packaging status
[![Packaging status](https://repology.org/badge/vertical-allrepos/rmpc.svg)](https://repology.org/project/rmpc/versions)
