//! What the user sets in the window, and how it compares to the PC.

use frame_link_core::names::{self, NameError};
use frame_link_core::{Kind, STREAMS};
use serde::{Deserialize, Serialize};

/// One device as edited: the name is what the field holds, checked on use.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Row {
    pub on: bool,
    pub name: String,
}

/// The eight rows of the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Form {
    pub mics: [Row; STREAMS],
    pub outputs: [Row; STREAMS],
}

/// What `frame-audio-link devices status --json` prints.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Found {
    pub steam_microphone: bool,
    pub steam_speakers: bool,
    pub devices: Vec<FoundDevice>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FoundDevice {
    pub kind: Kind,
    pub index: usize,
    pub name: String,
    pub installed: bool,
}

/// What `frame-audio-link apply` reads.
#[derive(Debug, Serialize)]
pub struct Plan {
    mic_names: [String; STREAMS],
    output_names: [String; STREAMS],
    mics_installed: [bool; STREAMS],
    outputs_installed: [bool; STREAMS],
}

impl Form {
    /// The devices on this PC, or all eight with their default names on a PC
    /// that has none yet.
    pub fn from_pc(found: &Found) -> Self {
        let fresh = found.devices.is_empty();
        let rows = |kind: Kind| {
            std::array::from_fn(|index| match found.devices.iter().find(|device| device.kind == kind && device.index == index) {
                Some(device) => Row { on: device.installed, name: shown(kind, &device.name) },
                None => Row { on: fresh, name: shown(kind, "") },
            })
        };
        Self { mics: rows(Kind::Mic), outputs: rows(Kind::Output) }
    }

    pub fn rows(&self, kind: Kind) -> &[Row; STREAMS] {
        match kind {
            Kind::Mic => &self.mics,
            Kind::Output => &self.outputs,
        }
    }

    pub fn rows_mut(&mut self, kind: Kind) -> &mut [Row; STREAMS] {
        match kind {
            Kind::Mic => &mut self.mics,
            Kind::Output => &mut self.outputs,
        }
    }

    pub fn count(&self, kind: Kind) -> usize {
        self.rows(kind).iter().filter(|row| row.on).count()
    }

    /// Switches the first `count` devices of a kind on and the others off.
    pub fn set_count(&mut self, kind: Kind, count: usize) {
        for (index, row) in self.rows_mut(kind).iter_mut().enumerate() {
            row.on = index < count;
        }
    }

    /// The full name Windows will show, or what is wrong with the field.
    pub fn label(&self, kind: Kind, index: usize) -> Result<String, NameError> {
        names::clean(kind, index, &self.rows(kind)[index].name).map(|name| names::label(kind, index, &name))
    }

    /// The plan, or `None` while a device that is switched on has a name that
    /// cannot be used. A broken name of a switched-off device is dropped.
    pub fn plan(&self) -> Option<Plan> {
        let valid = Kind::BOTH.into_iter().all(|kind| (0..STREAMS).all(|index| !self.rows(kind)[index].on || self.label(kind, index).is_ok()));
        let names = |kind: Kind| std::array::from_fn(|index| names::clean(kind, index, &self.rows(kind)[index].name).unwrap_or_default());
        let on = |kind: Kind| std::array::from_fn(|index| self.rows(kind)[index].on);
        valid.then(|| Plan {
            mic_names: names(Kind::Mic),
            output_names: names(Kind::Output),
            mics_installed: on(Kind::Mic),
            outputs_installed: on(Kind::Output),
        })
    }

    /// Whether applying this form changes anything a form read from the PC
    /// does not already say. Spelling differences without effect do not count.
    pub fn differs(&self, from: &Self) -> bool {
        Kind::BOTH.into_iter().any(|kind| (0..STREAMS).any(|index| self.rows(kind)[index].on != from.rows(kind)[index].on || self.label(kind, index) != from.label(kind, index)))
    }
}

/// What the field shows for a stored name: the default one written out, so
/// there is something to read and to edit.
fn shown(kind: Kind, name: &str) -> String {
    if name.is_empty() { kind.default_name().to_string() } else { name.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(kind: Kind, index: usize, name: &str, installed: bool) -> FoundDevice {
        FoundDevice { kind, index, name: name.into(), installed }
    }

    #[test]
    fn fresh_pc_should_offer_all_eight_devices() {
        let form = Form::from_pc(&Found::default());

        assert_eq!((form.count(Kind::Mic), form.count(Kind::Output)), (4, 4));
    }

    #[test]
    fn existing_devices_should_be_read_with_their_names() {
        let found = Found { devices: vec![device(Kind::Mic, 0, "Discord", true), device(Kind::Mic, 1, "", false)], ..Found::default() };
        let form = Form::from_pc(&found);

        assert_eq!((form.mics[0].name.as_str(), form.mics[1].on, form.outputs[0].on), ("Discord", false, false));
    }

    #[test]
    fn count_should_switch_on_the_first_devices() {
        let mut form = Form::from_pc(&Found::default());
        form.set_count(Kind::Output, 2);

        assert_eq!(form.outputs.each_ref().map(|row| row.on), [true, true, false, false]);
    }

    #[test]
    fn bad_name_should_block_only_a_device_that_is_on() {
        let mut form = Form::from_pc(&Found::default());
        form.mics[3].name = "a{b".into();
        let blocked = form.plan().is_none();
        form.mics[3].on = false;

        assert!(blocked && form.plan().is_some());
    }

    #[test]
    fn typed_tag_and_spaces_should_change_nothing() {
        let found = Found { devices: vec![device(Kind::Mic, 0, "Discord", true)], ..Found::default() };
        let before = Form::from_pc(&found);
        let mut form = before.clone();
        form.mics[0].name = " B1  Discord ".into();
        let same = !form.differs(&before);
        form.mics[0].name = "Chat".into();

        assert!(same && form.differs(&before));
    }

    #[test]
    fn plan_should_leave_the_default_name_empty() -> Result<(), serde_json::Error> {
        let plan = serde_json::to_value(Form::from_pc(&Found::default()).plan())?;

        assert_eq!(plan["mic_names"][0], "");
        Ok(())
    }

    #[test]
    fn output_of_the_add_on_should_be_understood() -> Result<(), serde_json::Error> {
        let text = r#"{"steam_microphone":true,"steam_speakers":false,"devices":[{"kind":"output","index":2,"name":"Game","installed":true}]}"#;
        let found: Found = serde_json::from_str(text)?;

        assert_eq!((found.steam_speakers, Form::from_pc(&found).outputs[2].name.as_str()), (false, "Game"));
        Ok(())
    }
}
