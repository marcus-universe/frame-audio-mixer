[English](install-pc.md) · [日本語](install-pc.ja.md) · [简体中文](install-pc.sc.md) · **Deutsch** · [Français](install-pc.fr.md) · [Español](install-pc.es.md) · [Italiano](install-pc.it.md)

[← README](../README.de.md)

# PC-Audiogeräte installieren

**Frame Audio Link** ist ein SteamVR-Add-on für den PC, von dem du streamst. Es fügt dem PC bis zu acht Audiogeräte hinzu. Du bestimmst, welche es sind und wie sie heißen:

| Am PC | Was es ist |
|---|---|
| **B1 Steam Streaming Mic** … **B4 Steam Streaming Mic** | Mikrofone. Sie führen B1–B4 des Mixers auf dem Headset. |
| **PC1 Steam Streaming Out** … **PC4 Steam Streaming Out** | Ausgänge. Was darauf spielt, lässt sich im Mixer als Kanal PC1–PC4 hinzufügen. |

Der Teil hinter B1 oder PC1 ist frei wählbar, zum Beispiel **B1 Discord** oder **PC1 Spiel**. Der Mixer auf dem Headset zeigt dieselben Namen.

Steams eigenes **Steam Streaming Microphone** und die **Steam Streaming Speakers** bleiben, wie sie sind.

## Voraussetzungen

- Frame Audio Mixer 2.3 oder neuer auf dem Headset (siehe [Installation](../README.de.md#-installation)).
- SteamVR am PC, und kabelloses Streaming zur Steam Frame funktioniert.

## Windows

1. **Frame Audio Link Setup** (`frame-audio-link-setup-<version>-windows-x86_64.exe`) von der [Download-Seite](https://frame-audio-mixer.marcus-universe.com/download.html) oder aus dem [neuesten Release](https://github.com/marcus-universe/frame-audio-mixer/releases/latest) laden und starten. Die Datei ist nicht signiert, deshalb warnt Windows SmartScreen eventuell: **Weitere Informationen**, dann **Trotzdem ausführen** wählen.
2. Auswählen, wie viele Mikrofone und Ausgänge du willst, und die Namen eintippen. Ein ausgeschaltetes Gerät taucht in Windows nicht auf.
3. **Installieren** drücken. Windows fragt einmal nach Administratorrechten. Dieser Schritt legt die Geräte an.

**Später ändern:** **Frame Audio Link Setup** aus dem Startmenü öffnen. Es zeigt die vorhandenen Geräte, auch die einer älteren Version. Umbenennen, aus- oder einschalten, dann **Änderungen übernehmen** drücken. Ein ausgeschaltetes Gerät wird deaktiviert, nicht gelöscht. Apps finden es wieder, sobald du es einschaltest.

Ohne Setup, in PowerShell (alle acht Geräte oder die zuvor gewählten):

```powershell
irm https://frame-audio-mixer.marcus-universe.com/get-windows | iex
```

Das Programm landet in `%LOCALAPPDATA%\Programs\FrameAudioLink`.

- Die Geräte sind weitere Instanzen der beiden Audiotreiber, die Steam schon installiert hat. Es wird kein neuer Treiber installiert.
- Steam installiert seine Treiber, wenn Remote Play oder kabelloses VR-Streaming zum ersten Mal benutzt wird. Meldet der Installer, dass sie fehlen: einmal streamen und erneut ausführen.
- Macht Windows eines der neuen Geräte zum Standard, stellt der Installer dein bisheriges Standardgerät wieder her.

Die Geräte bleiben installiert, auch wenn SteamVR geschlossen ist.

## Linux

Läuft auf Ubuntu 22.10 oder neuer, Fedora und Arch. PipeWire muss der Soundserver sein. Prüfen mit:

```sh
pactl info | grep "Server Name"
```

Dort sollte `PulseAudio (on PipeWire …)` stehen. Ubuntu 22.04 nutzt noch PulseAudio und wird nicht unterstützt. Unter Arch vorher `pipewire-pulse` und `wireplumber` installieren, falls sie fehlen.

Als normaler Benutzer installieren, ohne `sudo`:

```sh
curl -fsSL https://frame-audio-mixer.marcus-universe.com/get-linux | sh
```

Das Programm landet in `~/.local/bin/frame-audio-link`. Unter Linux sind die acht Geräte PipeWire-Knoten: Es gibt sie, solange das Add-on läuft, also solange SteamVR läuft. Am Soundsystem wird nichts installiert.

Wie du die Geräte unter Linux benennst oder weglässt, steht unter [PC-Audio-Link](pc-link.de.md#namen-unter-linux).

## In SteamVR einschalten

Der Installer trägt das Add-on als Startanwendung ein. Prüfen, ob es eingeschaltet ist: **SteamVR → Einstellungen → Starten/Beenden → Startanwendungen für Overlay auswählen → Frame Audio Link**.

Im Dashboard gibt es dann den Tab **Audio Link**. Er zeigt, ob das Headset gefunden wurde, und hat für jeden der acht Streams einen Schalter. Ein ausgeschalteter Stream belegt keine Bandbreite.

## Benutzen

- **Vom Headset zum PC**: Im Mixer das Mikrofon oder einen Kanal auf B1–B4 legen. Am PC in einer beliebigen App (Discord, OBS, ein Spiel) **B1 Steam Streaming Mic** … **B4 Steam Streaming Mic** als Mikrofon wählen.
- **Vom PC zum Headset**: Am PC eine App auf **PC1 Steam Streaming Out** … **PC4 Steam Streaming Out** ausgeben lassen. Im Mixer **+** drücken und unter „Läuft“ **PC1** … **PC4** wählen.

## Prüfen

- **Windows**: Die Geräte stehen in der Sound-Systemsteuerung (`mmsys.cpl`). `frame-audio-link devices status` in einem Terminal listet sie ebenfalls auf.
- **Linux**: Solange das Add-on läuft, zeigen `pactl list short sources` und `pactl list short sinks` die Einträge `frame_link_b1` … und `frame_link_pc1` ….
- **Overlay zeigt „Headset wird gesucht“**: Kabelloses Streaming an der Steam Frame starten und dort Frame Audio Mixer öffnen. Das Headset antwortet nur dem PC, von dem es streamt.
- **Overlay meldet ein fehlendes Audiogerät**: Unter Windows **Frame Audio Link Setup** öffnen und **Änderungen übernehmen** drücken.

Das Protokoll liegt unter Windows in `%APPDATA%\frame-audio-link\frame-audio-link.log`, unter Linux in `~/.config/frame-audio-link/frame-audio-link.log`.

## Deinstallieren

- **Windows**: **Frame Audio Link Setup** öffnen und **Deinstallieren** drücken, oder **Einstellungen → Apps → Installierte Apps** benutzen. Das entfernt die Audiogeräte, den SteamVR-Eintrag und das Programm. **uninstall.cmd** aus dem Zip-Archiv macht dasselbe.
- **Linux**: `./install-linux.sh --uninstall` aus dem Archiv ausführen.

Wie der Link funktioniert, steht unter [PC-Audio-Link](pc-link.de.md).
