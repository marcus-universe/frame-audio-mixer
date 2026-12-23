[English](install-pc.md) · [日本語](install-pc.ja.md) · [简体中文](install-pc.sc.md) · [Deutsch](install-pc.de.md) · **Français** · [Español](install-pc.es.md) · [Italiano](install-pc.it.md)

[← README](../README.fr.md)

# Installer les périphériques audio du PC

**Frame Audio Link** est un module SteamVR pour le PC depuis lequel vous streamez. Il ajoute au PC jusqu'à huit périphériques audio. Vous choisissez lesquels, et leur nom :

| Sur le PC | Ce que c'est |
|---|---|
| **B1 Steam Streaming Mic** … **B4 Steam Streaming Mic** | Des micros. Ils transportent B1–B4 du mixeur du casque. |
| **PC1 Steam Streaming Out** … **PC4 Steam Streaming Out** | Des sorties. Ce qui y joue peut être ajouté dans le mixeur comme canal PC1–PC4. |

La partie après B1 ou PC1 est libre, par exemple **B1 Discord** ou **PC1 Jeu**. Le mixeur du casque affiche les mêmes noms.

Le **Steam Streaming Microphone** et les **Steam Streaming Speakers** de Steam restent tels quels.

## Avant de commencer

- Frame Audio Mixer 2.3 ou plus récent sur le casque (voir [Installation](../README.fr.md#-installation)).
- SteamVR sur le PC, et le streaming sans fil vers le Steam Frame qui fonctionne.

## Windows

1. Téléchargez **Frame Audio Link Setup** (`frame-audio-link-setup-<version>-windows-x86_64.exe`) depuis la [page de téléchargement](https://frame-audio-mixer.marcus-universe.com/download.html) ou la [dernière version](https://github.com/marcus-universe/frame-audio-mixer/releases/latest) et lancez-le. Le fichier n'est pas signé, Windows SmartScreen peut donc avertir : choisissez **Informations complémentaires**, puis **Exécuter quand même**.
2. Choisissez combien de micros et de sorties vous voulez, et saisissez leurs noms. Un périphérique désactivé n'apparaît pas dans Windows.
3. Appuyez sur **Installer**. Windows demande une fois les droits d'administrateur. Cette étape crée les périphériques.

**Modifier plus tard :** ouvrez **Frame Audio Link Setup** depuis le menu Démarrer. Il montre les périphériques présents, y compris ceux d'une ancienne version. Renommez-les, désactivez-les ou réactivez-les, puis appuyez sur **Appliquer**. Un périphérique désactivé n'est pas supprimé : les applis le retrouvent quand vous le réactivez.

Sans le setup, dans PowerShell (les huit périphériques, ou ceux choisis auparavant) :

```powershell
irm https://frame-audio-mixer.marcus-universe.com/get-windows | iex
```

Le programme va dans `%LOCALAPPDATA%\Programs\FrameAudioLink`.

- Les périphériques sont d'autres instances des deux pilotes audio que Steam a déjà installés. Aucun nouveau pilote n'est installé.
- Steam installe ses pilotes la première fois que Remote Play ou le streaming VR sans fil est utilisé. Si l'installateur dit qu'ils manquent, streamez une fois et relancez-le.
- Si Windows fait d'un nouveau périphérique le périphérique par défaut, l'installateur remet votre ancien périphérique par défaut.

Les périphériques restent installés, même quand SteamVR est fermé.

## Linux

Fonctionne sous Ubuntu 22.10 ou plus récent, Fedora et Arch. PipeWire doit être le serveur son. Vérifiez avec :

```sh
pactl info | grep "Server Name"
```

Vous devez voir `PulseAudio (on PipeWire …)`. Ubuntu 22.04 utilise encore PulseAudio et n'est pas pris en charge. Sous Arch, installez d'abord `pipewire-pulse` et `wireplumber` s'ils manquent.

Installez en tant qu'utilisateur normal, sans `sudo` :

```sh
curl -fsSL https://frame-audio-mixer.marcus-universe.com/get-linux | sh
```

Le programme va dans `~/.local/bin/frame-audio-link`. Sous Linux, les huit périphériques sont des nœuds PipeWire : ils existent tant que le module tourne, donc tant que SteamVR tourne. Rien n'est installé dans le système son.

Pour nommer les périphériques sous Linux, ou en laisser de côté, voir [PC audio link](pc-link.md#names-on-linux) (en anglais).

## L'activer dans SteamVR

L'installateur enregistre le module comme application de démarrage. Vérifiez qu'il est activé : **SteamVR → Paramètres → Démarrage / Arrêt → Choisir les applications d'overlay au démarrage → Frame Audio Link**.

Le tableau de bord a alors un onglet **Audio Link**. Il indique si le casque est trouvé et a un interrupteur pour chacun des huit flux. Un flux coupé n'utilise pas de bande passante.

## Utilisation

- **Du casque vers le PC** : dans le mixeur, envoyez le micro ou un canal vers B1–B4. Sur le PC, choisissez **B1 Steam Streaming Mic** … **B4 Steam Streaming Mic** comme micro dans n'importe quelle appli (Discord, OBS, un jeu).
- **Du PC vers le casque** : sur le PC, faites jouer une appli sur **PC1 Steam Streaming Out** … **PC4 Steam Streaming Out**. Dans le mixeur, appuyez sur **+** et choisissez **PC1** … **PC4** sous « En cours ».

## Vérifier

- **Windows** : les périphériques apparaissent dans le panneau Son (`mmsys.cpl`). `frame-audio-link devices status` dans un terminal les liste aussi.
- **Linux** : tant que le module tourne, `pactl list short sources` et `pactl list short sinks` affichent `frame_link_b1` … et `frame_link_pc1` ….
- **L'overlay indique « Recherche »** : lancez le streaming sans fil sur le Steam Frame et ouvrez-y Frame Audio Mixer. Le casque ne répond qu'au PC depuis lequel il streame.
- **L'overlay indique qu'un périphérique n'est pas installé** : sous Windows, ouvrez **Frame Audio Link Setup** et appuyez sur **Appliquer**.

Le journal se trouve dans `%APPDATA%\frame-audio-link\frame-audio-link.log` sous Windows et dans `~/.config/frame-audio-link/frame-audio-link.log` sous Linux.

## Désinstaller

- **Windows** : ouvrez **Frame Audio Link Setup** et appuyez sur **Désinstaller**, ou passez par **Paramètres → Applications → Applications installées**. Cela supprime les périphériques audio, l'entrée SteamVR et le programme. **uninstall.cmd** de l'archive zip fait la même chose.
- **Linux** : lancez `./install-linux.sh --uninstall` depuis l'archive.

Le fonctionnement du lien est décrit dans [PC audio link](pc-link.md) (en anglais).
