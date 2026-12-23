**English** · [Deutsch](pc-link.de.md)

[← README](../README.md)

# PC audio link

**Frame Audio Link** is an add-on for SteamVR on the PC. With it:

- the mixer's virtual microphones **B1–B4** are also four microphones on the PC, next to the Steam Streaming Microphone,
- four PC outputs, **PC1–PC4**, can be added to the mixer as channels.

The stock PC streaming microphone keeps working as before. The link is a second connection beside it.

```mermaid
flowchart LR
  subgraph Headset["Steam Frame · Frame Audio Mixer"]
    strips["Mic and channels"] --> b["B1 to B4"]
    pcch["Channels PC1 to PC4"] --> mix["Outputs"]
  end
  subgraph PC["PC · Frame Audio Link"]
    mics["Microphones, such as B1 Discord"]
    outs["Outputs, such as PC1 Game"]
  end
  b -- "Opus over UDP" --> mics
  outs -- "Opus over UDP" --> pcch
```

## Install on the PC

How to install the add-on and its sound devices on Windows and Linux is in [Install on the PC](install-pc.md).

## Use it

- **Headset to PC.** In the mixer, route the microphone or a channel to B1–B4 with the route buttons. On the PC, pick the device that starts with **B1** … **B4** as the microphone in any app.
- **PC to headset.** On the PC, let an app play on the device that starts with **PC1** … **PC4**. In the mixer, press **+** and pick it. The new channel has a fader, mute, routes and effects like any other.
- **Names.** The names come from the PC. On Windows you set them in **Frame Audio Link Setup**: B1–B4 and PC1–PC4 stay in front, the rest is yours, for example **B1 Discord**. The mixer takes over the names as soon as the PC is linked and keeps them afterwards. PC channels cannot be renamed in the mixer, and neither can B1–B4 once a PC has sent names.
- **Leave devices out.** A device switched off in the setup is disabled in Windows, so no app lists it, and the mixer does not offer it either.
- **Switch streams off.** Open **Audio Link** in the SteamVR dashboard. Every microphone and output has its own switch. A stream that is off uses no network bandwidth.
- **See it in the mixer.** While a PC is linked, each B output and each PC channel shows the PC icon. The icon is struck through when that stream is switched off on the PC, or, for a PC channel, when no PC is linked.
- **Change the overlay's language.** The overlay starts in the PC's language. The language button next to its title offers the mixer's seven: English, 日本語, 简体中文, Deutsch, Français, Español and Italiano.
- **Switch the link off** on the headset in **App settings → PC audio link**.

## How it behaves

- **Quality.** Every stream is stereo, 48 kHz, Opus at 128 kbit/s in 10 ms frames. Opus is also what the stock streaming microphone uses.
- **Bandwidth.** A stream is sent only while both ends want it and it carries sound. Silence costs nothing. An active stream takes about 0.3 Mbit/s, because every frame is sent twice so that a single lost packet is not heard.
- **Delay.** Around 60 ms from one sound device to the other on a good link. The receiving end buffers 20 ms, and up to 120 ms after the network stalled; it gives the extra back once the network has been steady for a while.
- **Clocks.** The PC's and the headset's sound devices run at slightly different speeds. The receiver follows the sender by resampling by a fraction of a percent, so no frame is ever dropped or repeated to keep up.
- **Who may connect.** The headset only answers the PC it is streaming VR from, and one PC at a time. Other devices on the network are refused. The audio is not encrypted on its way; it stays on your local network.
- **Network.** UDP port 47811 on the headset. The PC finds the headset by itself and uses the faster path when there are two (the direct wireless adapter or the home network).
- **Cost on the headset.** With all eight streams carrying music at once, coding takes about 15 % of one of its eight cores. Streams that are off or silent cost nothing.

## Names on Linux

There is no setup window on Linux. The same settings are in `~/.config/frame-audio-link/config.json`; the add-on picks up a change while it runs:

```json
{
  "mic_names": ["Discord", "OBS", "", ""],
  "output_names": ["Game", "Music", "", ""],
  "mics_installed": [true, true, false, false],
  "outputs_installed": [true, true, true, true]
}
```

Each list goes from B1 to B4, or from PC1 to PC4. An empty name means the default. `false` leaves a device out. Leave the other entries of the file as they are.

## Other virtual cables on Windows

To use another virtual cable (VB-CABLE and the like) for a stream, install with `install.cmd -NoDevices` and name the devices in `%APPDATA%\frame-audio-link\config.json`:

- `mic_devices`: for each of B1–B4, the recording device apps pick, or the playback device that feeds it when the two ends of the cable are separate devices.
- `output_devices`: for each of PC1–PC4, the playback device to send.

A device is used when its name starts with the entry.

## When something is off

- The overlay says what is missing: no headset found, the headset refused (it is linked to another PC, it is not streaming from this PC, or the two ends need an update), or a sound device is not installed.
- `frame-audio-link status` in a terminal prints the link and the devices for ten seconds. `frame-audio-link devices status` (Windows) lists the devices.
- The log is `%APPDATA%\frame-audio-link\frame-audio-link.log` on Windows and `~/.config/frame-audio-link/frame-audio-link.log` on Linux.

## Uninstall

Windows: open **Frame Audio Link Setup** and press **Uninstall** (it removes the sound devices, the SteamVR entry and the program). `uninstall.cmd` from the zip archive does the same. Linux: `~/.local/bin/frame-audio-link uninstall`, then delete `~/.local/bin/frame-audio-link`, or run `install-linux.sh --uninstall` from the archive.

## Build

`link/core` is the link itself (protocol, codec, jitter buffer), shared by the mixer and the add-on. `link/addon` is the add-on. `link/setup` is its Windows setup, with the add-on inside.

```sh
cd link/core  && cargo test
cd link/addon && cargo test && cargo build --release
cd link/setup && cargo test && cargo build --release   # Windows, after the add-on
```

`link/addon/scripts/package-windows.ps1` and `package-linux.sh` write the setup, the release archives and `SHA256SUMS` into `link/addon/dist/`. `cargo run --release --example peer` in `link/core` is a stand-in for the other end, for testing one end by itself.
