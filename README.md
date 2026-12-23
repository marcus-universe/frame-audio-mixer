<p align="center">
  <a href="https://frame-audio-mixer.marcus-universe.com/"><img src="assets/logo/logo_banner_blue.svg" alt="Frame Audio Mixer" width="640"></a>
</p>
<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/marcus-universe/frame-audio-mixer?style=flat-square&color=33C4FF" alt="License"></a>
  <a href="https://github.com/marcus-universe/frame-audio-mixer/releases"><img src="https://img.shields.io/github/downloads/marcus-universe/frame-audio-mixer/total?style=flat-square&color=33C4FF" alt="Downloads"></a>
  <a href="https://frame-audio-mixer.marcus-universe.com/"><img src="https://img.shields.io/badge/Website-33C4FF?style=flat-square" alt="Website"></a>
  <a href="https://github.com/marcus-universe/frame-audio-mixer/stargazers"><img src="https://img.shields.io/github/stars/marcus-universe/frame-audio-mixer?style=flat-square&color=33C4FF" alt="GitHub stars"></a>
</p>

**English** · [日本語](README.ja.md) · [简体中文](README.sc.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Italiano](README.it.md)

# 🎚️ Frame Audio Mixer

Frame Audio Mixer lets you create multiple audio channels and mixes on the Steam Frame. Combine app audio with the headset microphone, then send each mix where you need it: to the Frame speakers or headphones inside the headset, or over the wireless stream to your PC, where it arrives as the **Steam Streaming Microphone** that SteamVR already provides.

It sits after [Frame Mic Tuner](https://github.com/sasaken1102r/frame-mic-tuner), which still handles echo cancellation and noise suppression.

## 📥 Install

In Konsole on the Frame (**+** on the bar at the bottom, then the list of programs, then **Konsole**), run:

```sh
curl -fsSL https://frame-audio-mixer.marcus-universe.com/i | sh
```

- 🛠️ Turn on Developer Mode first: Steam Settings, then System, then **Enable Developer Mode**. Konsole is not in the list until you do.
- 💻 From a PC: [Install over SSH](docs/install-ssh.md).
- 🖥️ PC audio devices (B1–B4 and PC1–PC4, Windows and Linux): [Install on the PC](docs/install-pc.md).

## ✨ Features

- 🧩 **Software channels**: add up to 32 apps as inputs. Pick an app that is already running, or create a named virtual output that any app on the Steam Frame can select. Its sound then arrives in the mixer as its own channel.
- 🎤 **Virtual microphones**: B1 to B4, named, on top of the PC streaming microphone.
- 🔗 **PC audio link**: with the Frame Audio Link add-on for SteamVR, B1 to B4 are also four microphones on the PC, and four PC outputs (PC1 to PC4) can be added as channels. Each stream can be switched off to save bandwidth. On Windows, a setup lets you choose how many devices you get and what they are called, and the mixer shows the same names.
- 🎧 **Speakers, Bluetooth and USB**: the mix plays on the Frame speakers, Bluetooth headphones, or USB audio while one is connected.
- 🎛️ **Effect buses**: FX1 and FX2, each with reverb, compressor, EQ, pitch, flanger and phaser. Every strip can switch either one on, and the result replaces that strip's sound on its own outputs.
- 🗂️ **Projects**: save the current channels, routing, effects and levels under a name, and load a setup back anytime.
- 🗺️ **Signal flow**: a live routing map of the whole mix. Every route is checked against the real PipeWire links, so a broken link shows up as a dashed red line. Drag to pan, select a node for its PipeWire identity.
- 📊 **Meters, mute and snap**: the same peak scale on every fader, from +6 down to −48, a mute button under each one, and output faders that snap to the marks.
- ⏺️ **Mix Check**: at the top of Outputs. Pick an output, record up to 10 seconds, then play or pause the take.
- 🔄 **Orientation**: inputs and outputs each switch between upright faders and rows.
- 🎨 **Themes**: Blue, Pink, Catppuccin, Nord, Synthwave, Matrix, Nightcall, Dracula, Tokyo Night, Monokai and Rosé Pine, each dark and light.
- 🌐 Seven languages.

<table>
  <tr>
    <td width="50%"><img src="docs/assets/Preview-Frame-Audio-Mixer-1.jpg" alt="Mixer with a PC1 channel, blue theme" height="320"></td>
    <td width="50%"><img src="docs/assets/Preview-Frame-Audio-Mixer-2.jpg" alt="Mixer, pink theme" height="320"></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/assets/Preview-Frame-Audio-Mixer-3.jpg" alt="Signal flow, blue theme" height="320"></td>
    <td width="50%"><img src="docs/assets/Preview-Frame-Audio-Mixer-4.jpg" alt="Mixer below Mixxx in SteamVR" height="320"></td>
  </tr>
</table>

## ▶️ Usage

1. Open the SteamVR dashboard and choose **Frame Audio Mixer**.
2. Turn the mix on. The PC hears it as **Steam Streaming Microphone**.
3. Press **+** and add a channel. Give it a name, or pick an app that is already running.
4. In that app, choose the output with the same name.
5. **Inputs** on the left is what goes into the mix. **Outputs** on the right is where it goes: the PC, the Frame speakers, Bluetooth, USB, or a virtual microphone.

🎧 If you listen on the Frame speakers, turn echo cancellation on in Frame Mic Tuner. Otherwise the PC can hear that sound twice.

## 📚 Documentation

- 📖 [How it works](docs/how-it-works.md): the audio graph, and how VRLink and apps are routed.
- 🔧 [Technical details](docs/technical.md): what gets installed, microphone and level meter details, Apps and updates, uninstall, build.
- 🔗 [PC audio link](docs/pc-link.md): the SteamVR add-on for the PC, how to install and use it, and how the link behaves.

## 🙏 Credits

Frame Audio Mixer is inspired by [Frame Mic Tuner](https://github.com/sasaken1102r/frame-mic-tuner) by [sasaken1102r](https://github.com/sasaken1102r). More Steam Frame apps by sasaken@ are at [frame.sasaken1102s.net](https://frame.sasaken1102s.net/).

The panel, the OpenVR overlay and the Apps list are adapted from that project (MIT). See [`NOTICE`](NOTICE).

- 🎨 [Icons and their licenses](docs/icons.md)

## 📄 License

[MIT](LICENSE)
