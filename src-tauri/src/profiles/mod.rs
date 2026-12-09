//! Profiles map a PC capability (volume, brightness, ...) onto the knob.
//!
//! A profile owns its state, decides where the motor's lock points are, turns a knob
//! angle into a new state and describes what the round display should show.
//! New integrations implement [`Profile`] and get a [`ProfileKind`] variant.

mod discrete;
mod range;

pub use discrete::DiscreteProfile;
pub use range::RangeProfile;

use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

/// Everything the UI (or, later, the knob's own screen) needs to render a profile.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DisplayModel {
    /// Icon identifier, resolved by the frontend.
    pub icon: &'static str,
    /// Accent colour as CSS hex.
    pub accent: &'static str,
    /// Large primary text, e.g. "42" or "On".
    pub value_text: String,
    /// Small unit next to the value, e.g. "%".
    pub unit: &'static str,
    /// Secondary line under the value, e.g. "Volume" or "Muted".
    pub caption: String,
    /// Fill level 0..=1 for gauges.
    pub fraction: f32,
    pub style: DisplayStyle,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum DisplayStyle {
    /// Continuous arc gauge.
    Arc,
    /// A ring of `count` segments with `index` selected.
    Segments { count: usize, index: usize },
    /// Two-state switch.
    Toggle { on: bool },
}

pub trait Profile: Send {
    fn kind(&self) -> ProfileKind;
    /// Lock point angles in radians, sorted ascending. Outermost points are end stops.
    fn lock_points(&self) -> Vec<f32>;
    /// The knob angle that represents the current state.
    fn angle(&self) -> f32;
    /// Updates the state from a knob angle. Returns whether the state changed.
    fn apply_angle(&mut self, angle: f32) -> bool;
    /// Moves the state by whole steps, as the PC would when changed from elsewhere
    /// (keyboard volume keys, OS settings ...). Returns whether the state changed.
    fn step(&mut self, steps: i32) -> bool;
    /// Persistable scalar state.
    fn value(&self) -> f64;
    fn display(&self) -> DisplayModel;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProfileKind {
    Volume,
    Brightness,
    LightSwitch,
    FanMode,
}

/// Lock points spread evenly over `sweep` radians, centred on 12 o'clock.
pub(crate) fn spread(count: usize, sweep: f32) -> Vec<f32> {
    if count <= 1 {
        return vec![0.0];
    }
    (0..count)
        .map(|i| -sweep / 2.0 + sweep * i as f32 / (count - 1) as f32)
        .collect()
}

/// Index of the lock point closest to `angle`.
pub(crate) fn nearest_index(points: &[f32], angle: f32) -> usize {
    points
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| (*a - angle).abs().total_cmp(&(*b - angle).abs()))
        .map(|(i, _)| i)
        .unwrap_or(0)
}

const FULL_SWEEP: f32 = 1.5 * PI; // 270°, like a classic volume pot

impl ProfileKind {
    pub const ALL: [ProfileKind; 4] = [
        ProfileKind::Volume,
        ProfileKind::Brightness,
        ProfileKind::LightSwitch,
        ProfileKind::FanMode,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            ProfileKind::Volume => "volume",
            ProfileKind::Brightness => "brightness",
            ProfileKind::LightSwitch => "lightSwitch",
            ProfileKind::FanMode => "fanMode",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == s)
    }

    pub fn default_name(self) -> &'static str {
        match self {
            ProfileKind::Volume => "System Volume",
            ProfileKind::Brightness => "Display Brightness",
            ProfileKind::LightSwitch => "Desk Lamp",
            ProfileKind::FanMode => "Fan Speed",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            ProfileKind::Volume => "Master output volume, 2% detents",
            ProfileKind::Brightness => "Monitor backlight, 10% steps",
            ProfileKind::LightSwitch => "On / off switch with two hard detents",
            ProfileKind::FanMode => "Pick one of several discrete modes",
        }
    }

    /// Builds a profile, restoring `value` if one was persisted.
    pub fn build(self, value: Option<f64>) -> Box<dyn Profile> {
        match self {
            ProfileKind::Volume => Box::new(RangeProfile {
                kind: self,
                min: 0.0,
                max: 100.0,
                step: 2.0,
                value: value.unwrap_or(40.0),
                sweep: FULL_SWEEP,
                unit: "%",
                label: "Volume",
                zero_label: Some("Muted"),
                icon: "volume",
                accent: "#5eead4",
            }),
            ProfileKind::Brightness => Box::new(RangeProfile {
                kind: self,
                min: 0.0,
                max: 100.0,
                step: 10.0,
                value: value.unwrap_or(70.0),
                sweep: FULL_SWEEP,
                unit: "%",
                label: "Brightness",
                zero_label: None,
                icon: "sun",
                accent: "#fbbf24",
            }),
            ProfileKind::LightSwitch => Box::new(DiscreteProfile {
                kind: self,
                options: &["Off", "On"],
                index: value.map_or(0, |v| v as usize),
                sweep: PI / 2.0,
                toggle: true,
                label: "Lamp",
                icon: "bulb",
                accent: "#f472b6",
            }),
            ProfileKind::FanMode => Box::new(DiscreteProfile {
                kind: self,
                options: &["Off", "Silent", "Low", "Medium", "High", "Turbo"],
                index: value.map_or(2, |v| v as usize),
                sweep: PI,
                toggle: false,
                label: "Fan",
                icon: "fan",
                accent: "#818cf8",
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_round_trips_its_angle() {
        for kind in ProfileKind::ALL {
            let mut p = kind.build(None);
            let before = p.value();
            assert!(
                !p.apply_angle(p.angle()),
                "{kind:?} changed on its own angle"
            );
            assert_eq!(p.value(), before);
            assert!(p.lock_points().windows(2).all(|w| w[0] < w[1]));
            assert_eq!(ProfileKind::parse(kind.as_str()), Some(kind));
        }
    }

    #[test]
    fn spread_is_symmetric() {
        let pts = spread(3, PI);
        assert_eq!(pts, vec![-PI / 2.0, 0.0, PI / 2.0]);
    }
}
