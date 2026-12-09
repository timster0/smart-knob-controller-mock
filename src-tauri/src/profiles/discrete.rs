use super::{DisplayModel, DisplayStyle, Profile, ProfileKind, nearest_index, spread};

/// One of a fixed list of named options, one detent per option.
pub struct DiscreteProfile {
    pub kind: ProfileKind,
    pub options: &'static [&'static str],
    pub index: usize,
    pub sweep: f32,
    /// Render as an on/off switch instead of a segment ring (2 options only).
    pub toggle: bool,
    pub label: &'static str,
    pub icon: &'static str,
    pub accent: &'static str,
}

impl DiscreteProfile {
    fn set_index(&mut self, index: usize) -> bool {
        let index = index.min(self.options.len() - 1);
        let changed = index != self.index;
        self.index = index;
        changed
    }
}

impl Profile for DiscreteProfile {
    fn kind(&self) -> ProfileKind {
        self.kind
    }

    fn lock_points(&self) -> Vec<f32> {
        spread(self.options.len(), self.sweep)
    }

    fn angle(&self) -> f32 {
        self.lock_points()[self.index.min(self.options.len() - 1)]
    }

    fn apply_angle(&mut self, angle: f32) -> bool {
        let i = nearest_index(&self.lock_points(), angle);
        self.set_index(i)
    }

    fn step(&mut self, steps: i32) -> bool {
        let i = (self.index as i64 + steps as i64).clamp(0, self.options.len() as i64 - 1);
        self.set_index(i as usize)
    }

    fn value(&self) -> f64 {
        self.index as f64
    }

    fn display(&self) -> DisplayModel {
        let count = self.options.len();
        let index = self.index.min(count - 1);
        DisplayModel {
            icon: self.icon,
            accent: self.accent,
            value_text: self.options[index].to_string(),
            unit: "",
            caption: self.label.to_string(),
            fraction: index as f32 / (count - 1).max(1) as f32,
            style: if self.toggle {
                DisplayStyle::Toggle { on: index > 0 }
            } else {
                DisplayStyle::Segments { count, index }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::profiles::{DisplayStyle, ProfileKind};

    #[test]
    fn switch_flips_with_two_detents() {
        let mut p = ProfileKind::LightSwitch.build(Some(0.0));
        let pts = p.lock_points();
        assert_eq!(pts.len(), 2);
        assert!(p.apply_angle(pts[1]));
        assert_eq!(p.display().style, DisplayStyle::Toggle { on: true });
        assert_eq!(p.display().value_text, "On");
    }

    #[test]
    fn corrupt_persisted_index_is_clamped() {
        let p = ProfileKind::FanMode.build(Some(99.0));
        assert_eq!(p.display().value_text, "Turbo");
    }
}
