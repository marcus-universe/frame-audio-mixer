//! What the eight streams are called, everywhere.
//!
//! The user names the PC's sound devices in the setup. A device's full name
//! always starts with its stream's tag, "B1 Discord" or "PC2 Game", so the
//! same stream is recognized in Windows, in the overlay and in the headset
//! mixer. The setup, the add-on and the mixer share the rules through this
//! module.

use serde::{Deserialize, Serialize};

use crate::{Mask, STREAMS};

/// Longest full name, tag included. The mixer's own limit for a channel name.
pub const MAX_NAME: usize = 32;

/// The two kinds of stream, as the PC sees them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// B1–B4 of the headset mixer, arriving on the PC as microphones.
    Mic,
    /// PC1–PC4: PC outputs whose sound is sent to the headset mixer.
    Output,
}

impl Kind {
    pub const BOTH: [Kind; 2] = [Kind::Mic, Kind::Output];

    /// "B" or "PC": stream `index` of this kind is tagged `{prefix}{index + 1}`.
    #[must_use]
    pub fn prefix(self) -> &'static str {
        match self {
            Kind::Mic => "B",
            Kind::Output => "PC",
        }
    }

    /// "B1" or "PC3".
    #[must_use]
    pub fn tag(self, index: usize) -> String {
        format!("{}{}", self.prefix(), index + 1)
    }

    /// The name behind the tag while the user has not chosen one.
    #[must_use]
    pub fn default_name(self) -> &'static str {
        match self {
            Kind::Mic => "Steam Streaming Mic",
            Kind::Output => "Steam Streaming Out",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum NameError {
    #[error("the name is longer than {MAX_NAME} characters")]
    TooLong,
    #[error("the name holds a character that is not allowed")]
    BadCharacter,
}

/// The full name of a stream's device. An empty `name` is the default one.
#[must_use]
pub fn label(kind: Kind, index: usize, name: &str) -> String {
    let name = name.trim();
    format!("{} {}", kind.tag(index), if name.is_empty() { kind.default_name() } else { name })
}

/// Longest name a user can put behind the tag of `kind`.
#[must_use]
pub fn room(kind: Kind) -> usize {
    MAX_NAME - kind.tag(0).len() - 1
}

/// What the user typed as it is stored: without the tag, spaces collapsed.
/// Empty for the default name.
///
/// # Errors
/// When the name is too long, or holds a control character or one of `"`,
/// `\`, `{` and `}`, which PipeWire's and WirePlumber's formats give a meaning.
pub fn clean(kind: Kind, index: usize, typed: &str) -> Result<String, NameError> {
    if typed.chars().any(|ch| (ch.is_control() && !ch.is_whitespace()) || matches!(ch, '"' | '\\' | '{' | '}')) {
        return Err(NameError::BadCharacter);
    }
    let collapsed = typed.split_whitespace().collect::<Vec<_>>().join(" ");
    let name = without_tag(kind, index, &collapsed);
    if name.chars().count() > room(kind) {
        return Err(NameError::TooLong);
    }
    Ok(if name == kind.default_name() { String::new() } else { name.to_string() })
}

/// `label` without its tag.
#[must_use]
pub fn without_tag(kind: Kind, index: usize, label: &str) -> &str {
    let tag = kind.tag(index);
    match label.get(..tag.len()) {
        Some(head) if head.eq_ignore_ascii_case(&tag) => {
            let rest = &label[tag.len()..];
            if rest.is_empty() || rest.starts_with(' ') { rest.trim_start() } else { label }
        }
        _ => label,
    }
}

/// The stream a device with this full name belongs to. Knows the names of
/// earlier versions too: "Steam Streaming Mic B1" and "Frame B1".
#[must_use]
pub fn stream_of(kind: Kind, label: &str) -> Option<usize> {
    let first = label.split(' ').next().unwrap_or_default();
    (0..STREAMS).find(|index| {
        let tag = kind.tag(*index);
        first.eq_ignore_ascii_case(&tag) || is_old_label(kind, *index, label)
    })
}

/// Whether `label` is a name an earlier version gave the device of a stream.
#[must_use]
pub fn is_old_label(kind: Kind, index: usize, label: &str) -> bool {
    let tag = kind.tag(index);
    label == format!("{} {tag}", kind.default_name()) || label == format!("Frame {tag}")
}

/// The PC's sound devices as the headset is told about them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PcDevices {
    /// Full names, tag included.
    pub mics: Vec<String>,
    pub outputs: Vec<String>,
    /// Which of them are installed. The others do not show up on the PC.
    pub mics_installed: Mask,
    pub outputs_installed: Mask,
}

impl PcDevices {
    /// The checked full name of one stream, or `None` when the PC sent none
    /// that can be used. It came over the network, so the rules apply again.
    #[must_use]
    pub fn name(&self, kind: Kind, index: usize) -> Option<String> {
        let sent = match kind {
            Kind::Mic => self.mics.get(index),
            Kind::Output => self.outputs.get(index),
        }?;
        clean(kind, index, sent).ok().map(|name| label(kind, index, &name))
    }

    #[must_use]
    pub fn installed(&self, kind: Kind) -> Mask {
        match kind {
            Kind::Mic => self.mics_installed,
            Kind::Output => self.outputs_installed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_should_start_with_the_tag() {
        assert_eq!(label(Kind::Mic, 0, "Discord"), "B1 Discord");
    }

    #[test]
    fn unnamed_stream_should_carry_the_default_name() {
        assert_eq!(label(Kind::Output, 2, " "), "PC3 Steam Streaming Out");
    }

    #[test]
    fn typed_tag_should_not_be_doubled() {
        assert_eq!(clean(Kind::Mic, 0, " b1  Discord  Chat ").as_deref(), Ok("Discord Chat"));
    }

    #[test]
    fn name_that_only_looks_like_a_tag_should_stay() {
        assert_eq!(clean(Kind::Mic, 0, "B12 bomber").as_deref(), Ok("B12 bomber"));
    }

    #[test]
    fn default_name_should_be_stored_as_none() {
        assert_eq!(clean(Kind::Output, 1, "PC2 Steam Streaming Out").as_deref(), Ok(""));
    }

    #[test]
    fn longest_name_should_fit_and_one_more_should_not() {
        let longest = "x".repeat(room(Kind::Output));

        assert_eq!(label(Kind::Output, 0, &longest).chars().count(), MAX_NAME);
        assert_eq!(clean(Kind::Output, 0, &format!("{longest}x")), Err(NameError::TooLong));
    }

    #[test]
    fn quotes_and_braces_should_be_refused() {
        let refused = ["a\"b", "a\\b", "a{b", "a}b", "a\u{7}b"].map(|name| clean(Kind::Mic, 0, name));

        assert!(refused.iter().all(|result| *result == Err(NameError::BadCharacter)));
    }

    #[test]
    fn stream_should_be_found_by_new_and_old_names() {
        let found = ["B2 Discord", "B2", "Steam Streaming Mic B2", "Frame B2"].map(|name| stream_of(Kind::Mic, name));

        assert_eq!(found, [Some(1); 4]);
    }

    #[test]
    fn steams_own_device_should_belong_to_no_stream() {
        assert_eq!(stream_of(Kind::Mic, "Steam Streaming Microphone"), None);
    }

    #[test]
    fn broken_name_from_the_network_should_be_dropped() {
        let devices = PcDevices { mics: vec!["B1 a\"b".into(), "Chat".into()], ..PcDevices::default() };

        assert_eq!((devices.name(Kind::Mic, 0), devices.name(Kind::Mic, 1)), (None, Some("B2 Chat".to_string())));
    }
}
