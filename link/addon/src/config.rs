//! Settings, kept as JSON in the user's config folder.

use std::path::{Path, PathBuf};

use anyhow::Context;
use serde::{Deserialize, Serialize};

use frame_link_core::names::{self, PcDevices};
use frame_link_core::Mask;

use crate::model::{Kind, STREAMS};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// B1–B4: which of the headset's virtual microphones the PC takes.
    pub mics: [bool; STREAMS],
    /// PC1–PC4: which PC outputs are sent to the headset.
    pub outputs: [bool; STREAMS],
    /// The headset's address. Empty finds it on the local networks.
    pub address: String,
    /// Where the headset was last found. Asked directly besides the search,
    /// because Wi-Fi often drops the broadcast a search is made of.
    pub last_address: String,
    /// UDP port the headset mixer listens on.
    pub port: u16,
    /// Opus bit rate of one stereo stream, in kbit/s.
    pub bitrate_kbps: u32,
    /// Sends every frame twice, so a single lost packet is inaudible.
    pub redundancy: bool,
    /// What the user called the devices, without the "B1" or "PC1" in front.
    /// Empty for the default name. The setup writes these.
    pub mic_names: [String; STREAMS],
    pub output_names: [String; STREAMS],
    /// Which devices exist on this PC. The setup switches the others off, so
    /// they do not show up in Windows.
    pub mics_installed: [bool; STREAMS],
    pub outputs_installed: [bool; STREAMS],
    /// Other sound devices to use instead of the ones the setup creates:
    /// another virtual cable, by name. Empty for the setup's device. A
    /// microphone entry names the recording device applications pick, or the
    /// playback device that feeds it when the two ends of the cable are
    /// separate devices.
    pub mic_devices: [String; STREAMS],
    pub output_devices: [String; STREAMS],
    /// The overlay's language as chosen in its language menu: `en`, `ja`,
    /// `sc`, `de`, `fr`, `es` or `it`. Empty follows the system's language.
    pub language: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: String::new(),
            mics: [true; STREAMS],
            outputs: [true; STREAMS],
            address: String::new(),
            last_address: String::new(),
            port: frame_link_core::DEFAULT_PORT,
            bitrate_kbps: 128,
            redundancy: true,
            mic_names: Default::default(),
            output_names: Default::default(),
            mics_installed: [true; STREAMS],
            outputs_installed: [true; STREAMS],
            mic_devices: Default::default(),
            output_devices: Default::default(),
        }
    }
}

impl Config {
    /// The stored settings, or the defaults when there are none yet. A file
    /// that cannot be read is reported and left alone until the next save.
    #[must_use]
    pub fn load(path: &Path) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else { return Self::default() };
        match serde_json::from_str::<Self>(&text) {
            Ok(config) => config.sanitized(),
            Err(err) => {
                crate::log::line(&format!("ignoring unreadable settings in {}: {err}", path.display()));
                Self::default()
            }
        }
    }

    /// Writes the settings through a temporary file, so a crash mid-write
    /// cannot leave half a file behind.
    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        let text = serde_json::to_string_pretty(self).context("encoding the settings")?;
        let temp = path.with_extension("json.tmp");
        std::fs::write(&temp, text).with_context(|| format!("writing {}", temp.display()))?;
        std::fs::rename(&temp, path).with_context(|| format!("replacing {}", path.display()))
    }

    /// Values a hand-edited file may have pushed out of range are pulled back.
    fn sanitized(mut self) -> Self {
        self.bitrate_kbps = self.bitrate_kbps.clamp(32, 320);
        for (kind, devices) in [(Kind::Mic, &mut self.mic_devices), (Kind::Output, &mut self.output_devices)] {
            for (index, device) in devices.iter_mut().enumerate() {
                // Earlier versions wrote their own device's name here.
                if device.trim().is_empty() || names::is_old_label(kind, index, device) {
                    device.clear();
                }
            }
        }
        for (kind, chosen) in [(Kind::Mic, &mut self.mic_names), (Kind::Output, &mut self.output_names)] {
            for (index, name) in chosen.iter_mut().enumerate() {
                *name = names::clean(kind, index, name).unwrap_or_default();
            }
        }
        if self.port == 0 {
            self.port = frame_link_core::DEFAULT_PORT;
        }
        self
    }

    /// The full name of a stream's device: "B1 Discord".
    #[must_use]
    pub fn label(&self, kind: Kind, index: usize) -> String {
        let chosen = match kind {
            Kind::Mic => &self.mic_names[index],
            Kind::Output => &self.output_names[index],
        };
        names::label(kind, index, chosen)
    }

    #[must_use]
    pub fn installed(&self, kind: Kind) -> &[bool; STREAMS] {
        match kind {
            Kind::Mic => &self.mics_installed,
            Kind::Output => &self.outputs_installed,
        }
    }

    /// Another device the settings name for this stream. Empty for the one
    /// the setup creates.
    #[must_use]
    pub fn other_device(&self, kind: Kind, index: usize) -> &str {
        match kind {
            Kind::Mic => &self.mic_devices[index],
            Kind::Output => &self.output_devices[index],
        }
    }

    /// The devices as the headset is told about them.
    #[must_use]
    pub fn pc_devices(&self) -> PcDevices {
        let labels = |kind| (0..STREAMS).map(|index| self.label(kind, index)).collect();
        let mask = |installed: &[bool; STREAMS]| installed.iter().enumerate().fold(0, |mask: Mask, (index, on)| mask | (Mask::from(*on) << index));
        PcDevices {
            mics: labels(Kind::Mic),
            outputs: labels(Kind::Output),
            mics_installed: mask(&self.mics_installed),
            outputs_installed: mask(&self.outputs_installed),
        }
    }

    /// Whether going from `self` to `next` needs the sound devices opened again.
    #[must_use]
    pub fn other_devices_than(&self, next: &Self) -> bool {
        // Windows finds its devices by their tag, whatever comes after it. Linux
        // creates them, name included.
        let renamed = cfg!(not(windows)) && (&self.mic_names, &self.output_names) != (&next.mic_names, &next.output_names);
        renamed
            || (&self.mics_installed, &self.outputs_installed) != (&next.mics_installed, &next.outputs_installed)
            || (&self.mic_devices, &self.output_devices) != (&next.mic_devices, &next.output_devices)
    }

    pub fn switches_mut(&mut self, kind: Kind) -> &mut [bool; STREAMS] {
        match kind {
            Kind::Mic => &mut self.mics,
            Kind::Output => &mut self.outputs,
        }
    }
}

/// Overrides where the settings and the log are kept: for a portable copy,
/// and for tests that must not touch the real settings.
const DIR_OVERRIDE: &str = "FRAME_AUDIO_LINK_DIR";

/// The folder this app keeps its settings and log in.
#[must_use]
pub fn dir() -> PathBuf {
    if let Some(dir) = std::env::var_os(DIR_OVERRIDE).filter(|dir| !dir.is_empty()) {
        return PathBuf::from(dir);
    }
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(not(windows))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")));
    base.unwrap_or_else(std::env::temp_dir).join("frame-audio-link")
}

#[must_use]
pub fn path() -> PathBuf {
    dir().join("config.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_should_switch_every_stream_on() {
        let config = Config::default();

        assert_eq!((config.mics, config.outputs), ([true; STREAMS], [true; STREAMS]));
    }

    #[test]
    fn default_devices_should_be_named_after_their_stream() {
        let config = Config::default();

        assert_eq!((config.label(Kind::Mic, 0).as_str(), config.label(Kind::Output, 3).as_str()), ("B1 Steam Streaming Mic", "PC4 Steam Streaming Out"));
    }

    #[test]
    fn device_names_of_earlier_versions_should_be_forgotten() -> anyhow::Result<()> {
        let config: Config = serde_json::from_str(r#"{"mic_devices":["Frame B1","My cable","Steam Streaming Mic B3",""]}"#)?;

        assert_eq!(config.sanitized().mic_devices, ["", "My cable", "", ""]);
        Ok(())
    }

    #[test]
    fn broken_name_in_the_file_should_become_the_default() -> anyhow::Result<()> {
        let config: Config = serde_json::from_str(r#"{"mic_names":["B1 Discord","a{b","",""]}"#)?;
        let config = config.sanitized();

        assert_eq!((config.label(Kind::Mic, 0).as_str(), config.label(Kind::Mic, 1).as_str()), ("B1 Discord", "B2 Steam Streaming Mic"));
        Ok(())
    }

    #[test]
    fn headset_should_hear_which_devices_are_installed() {
        let config = Config { outputs_installed: [true, false, false, true], ..Config::default() };

        assert_eq!(config.pc_devices().outputs_installed, 0b1001);
    }

    #[test]
    fn older_file_should_keep_its_values_and_fill_in_the_rest() -> anyhow::Result<()> {
        let config: Config = serde_json::from_str(r#"{"mics":[true,false,false,false]}"#)?;

        assert_eq!((config.mics, config.bitrate_kbps), ([true, false, false, false], 128));
        Ok(())
    }

    #[test]
    fn out_of_range_bitrate_should_be_pulled_back() -> anyhow::Result<()> {
        let config: Config = serde_json::from_str(r#"{"bitrate_kbps":9000}"#)?;

        assert_eq!(config.sanitized().bitrate_kbps, 320);
        Ok(())
    }

    #[test]
    fn saved_settings_should_load_back_unchanged() -> anyhow::Result<()> {
        let path = std::env::temp_dir().join(format!("frame-audio-link-test-{}.json", std::process::id()));
        let mut config = Config::default();
        config.outputs[2] = false;
        config.address = "10.0.0.7".into();
        config.save(&path)?;
        let loaded = Config::load(&path);
        std::fs::remove_file(&path)?;

        assert_eq!(loaded, config);
        Ok(())
    }
}
