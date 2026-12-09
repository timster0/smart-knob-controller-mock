use super::{DisplayModel, DisplayStyle, Profile, ProfileKind, nearest_index, spread};

/// A continuous value (0–100 %, ...) quantised into evenly spaced detents.
pub struct RangeProfile {
    pub kind: ProfileKind,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub value: f64,
    pub sweep: f32,
    pub unit: &'static str,
    pub label: &'static str,
    pub zero_label: Option<&'static str>,
    pub icon: &'static str,
    pub accent: &'static str,
}

impl RangeProfile {
    fn steps(&self) -> usize {
        ((self.max - self.min) / self.step).round() as usize
    }

    fn index(&self) -> usize {
        (((self.value - self.min) / self.step).round().max(0.0) as usize).min(self.steps())
    }

    fn set_index(&mut self, index: usize) -> bool {
        let v = self.min + index.min(self.steps()) as f64 * self.step;
        let changed = (v - self.value).abs() > f64::EPSILON;
        self.value = v;
        changed
    }
}

impl Profile for RangeProfile {
    fn kind(&self) -> ProfileKind {
        self.kind
    }

    fn lock_points(&self) -> Vec<f32> {
        spread(self.steps() + 1, self.sweep)
    }

    fn angle(&self) -> f32 {
        self.lock_points()[self.index()]
    }

    fn apply_angle(&mut self, angle: f32) -> bool {
        let i = nearest_index(&self.lock_points(), angle);
        self.set_index(i)
    }

    fn step(&mut self, steps: i32) -> bool {
        let i = (self.index() as i64 + steps as i64).clamp(0, self.steps() as i64);
        self.set_index(i as usize)
    }

    fn value(&self) -> f64 {
        self.value
    }

    fn display(&self) -> DisplayModel {
        let caption = match self.zero_label {
            Some(z) if self.value <= self.min => z,
            _ => self.label,
        };
        DisplayModel {
            icon: self.icon,
            accent: self.accent,
            value_text: format!("{:.0}", self.value),
            unit: self.unit,
            caption: caption.to_string(),
            fraction: ((self.value - self.min) / (self.max - self.min)) as f32,
            style: DisplayStyle::Arc,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::profiles::ProfileKind;

    #[test]
    fn volume_maps_angle_to_detents() {
        let mut p = ProfileKind::Volume.build(Some(0.0));
        let pts = p.lock_points();
        assert_eq!(pts.len(), 51);
        assert!(p.apply_angle(pts[10] + 0.01));
        assert_eq!(p.value(), 20.0);
        assert!(p.apply_angle(100.0), "far past the end stop clamps to max");
        assert_eq!(p.value(), 100.0);
    }

    #[test]
    fn step_clamps_to_range() {
        let mut p = ProfileKind::Brightness.build(Some(90.0));
        assert!(p.step(5));
        assert_eq!(p.value(), 100.0);
        assert!(!p.step(1));
        assert!(p.step(-20));
        assert_eq!(p.value(), 0.0);
    }

    #[test]
    fn zero_volume_shows_muted() {
        let p = ProfileKind::Volume.build(Some(0.0));
        assert_eq!(p.display().caption, "Muted");
    }
}
