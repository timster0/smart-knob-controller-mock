//! A simulated Smart Knob: a shaft with a motor that snaps to lock points,
//! a heartbeat, and controls so the UI can "turn" it or pull the USB cable.

use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::DeviceLink;
use crate::protocol::{DeviceMessage, HostMessage};

const TICK: Duration = Duration::from_millis(10);
const HEARTBEAT_EVERY: Duration = Duration::from_millis(400);
/// Simulated time between plugging in and the firmware being ready.
const BOOT_TIME: Duration = Duration::from_millis(900);
/// How long after the last user input the hand is considered to still hold the knob.
const HOLD_TIME: Duration = Duration::from_millis(120);
/// How far the user can push past an end stop before the motor fights back.
const END_STOP_OVERSHOOT: f32 = 0.12;
/// Fraction of the remaining distance the motor covers per tick.
const MOTOR_GAIN: f32 = 0.2;

#[derive(Debug)]
pub struct MockKnob {
    pub position: f32,
    pub target: f32,
    pub lock_points: Vec<f32>,
    last_input: Option<Instant>,
}

impl Default for MockKnob {
    fn default() -> Self {
        Self {
            position: 0.0,
            target: 0.0,
            lock_points: Vec::new(),
            last_input: None,
        }
    }
}

impl MockKnob {
    pub fn nearest_lock(&self, angle: f32) -> f32 {
        self.lock_points
            .iter()
            .copied()
            .min_by(|a, b| (a - angle).abs().total_cmp(&(b - angle).abs()))
            .unwrap_or(angle)
    }

    fn holding(&self, now: Instant) -> bool {
        self.last_input
            .is_some_and(|t| now.duration_since(t) < HOLD_TIME)
    }

    /// The user rotates the shaft by `delta` radians.
    pub fn turn(&mut self, delta: f32, now: Instant) {
        let mut p = self.position + delta;
        if let (Some(lo), Some(hi)) = (self.lock_points.first(), self.lock_points.last()) {
            p = p.clamp(lo - END_STOP_OVERSHOOT, hi + END_STOP_OVERSHOOT);
        }
        self.position = p;
        self.target = self.nearest_lock(p);
        self.last_input = Some(now);
    }

    pub fn apply(&mut self, msg: &HostMessage, now: Instant) {
        match msg {
            HostMessage::LockPoints(points) => {
                let mut points = points.clone();
                points.sort_by(f32::total_cmp);
                self.lock_points = points;
                self.target = self.nearest_lock(self.position);
            }
            HostMessage::ExpectedPosition(angle) => {
                // The hand on the knob wins over the motor.
                if !self.holding(now) {
                    self.target = self.nearest_lock(*angle);
                }
            }
            HostMessage::ProfileUpdated => {}
        }
    }

    /// Advances the motor simulation by one tick.
    pub fn step(&mut self, now: Instant) {
        if self.holding(now) || self.lock_points.is_empty() {
            return;
        }
        let diff = self.target - self.position;
        self.position = if diff.abs() < 0.0005 {
            self.target
        } else {
            self.position + diff * MOTOR_GAIN
        };
    }
}

struct Inner {
    knob: MockKnob,
    plugged_in: bool,
    plugged_since: Instant,
    profile_updates: u64,
}

impl Inner {
    fn online(&self, now: Instant) -> bool {
        self.plugged_in && now.duration_since(self.plugged_since) >= BOOT_TIME
    }
}

/// Handle to the simulated device. Cloning shares the same device.
#[derive(Clone)]
pub struct MockDevice {
    inner: Arc<Mutex<Inner>>,
}

impl MockDevice {
    /// Starts the device simulation thread; messages from the "knob" go to `tx`.
    pub fn spawn(tx: Sender<DeviceMessage>) -> Self {
        let inner = Arc::new(Mutex::new(Inner {
            knob: MockKnob::default(),
            plugged_in: true,
            plugged_since: Instant::now(),
            profile_updates: 0,
        }));
        let device = Self {
            inner: inner.clone(),
        };
        thread::Builder::new()
            .name("mock-knob".into())
            .spawn(move || run(inner, tx))
            .expect("failed to spawn mock device thread");
        device
    }

    pub fn turn(&self, delta: f32) {
        let mut s = self.inner.lock().unwrap();
        let now = Instant::now();
        if s.online(now) {
            s.knob.turn(delta, now);
        }
    }

    pub fn set_plugged_in(&self, plugged_in: bool) {
        let mut s = self.inner.lock().unwrap();
        if plugged_in && !s.plugged_in {
            s.plugged_since = Instant::now();
            // A fresh boot forgets everything the host told it.
            s.knob.lock_points.clear();
        }
        s.plugged_in = plugged_in;
    }

    pub fn plugged_in(&self) -> bool {
        self.inner.lock().unwrap().plugged_in
    }

    pub fn profile_updates(&self) -> u64 {
        self.inner.lock().unwrap().profile_updates
    }
}

impl DeviceLink for MockDevice {
    fn send(&self, msg: HostMessage) {
        let mut s = self.inner.lock().unwrap();
        let now = Instant::now();
        if !s.online(now) {
            return; // nobody listening on the other end of the cable
        }
        if msg == HostMessage::ProfileUpdated {
            s.profile_updates += 1;
        }
        s.knob.apply(&msg, now);
    }
}

fn run(inner: Arc<Mutex<Inner>>, tx: Sender<DeviceMessage>) {
    let mut last_heartbeat: Option<Instant> = None;
    let mut last_sent: Option<(f32, f32)> = None;
    loop {
        thread::sleep(TICK);
        let now = Instant::now();
        let mut out = Vec::new();
        {
            let mut s = inner.lock().unwrap();
            if !s.online(now) {
                last_heartbeat = None;
                last_sent = None;
                continue;
            }
            s.knob.step(now);
            if last_heartbeat.is_none_or(|t| now.duration_since(t) >= HEARTBEAT_EVERY) {
                last_heartbeat = Some(now);
                out.push(DeviceMessage::Heartbeat);
            }
            let pos = (s.knob.position, s.knob.target);
            let changed =
                last_sent.is_none_or(|(c, t)| (c - pos.0).abs() > 1e-4 || (t - pos.1).abs() > 1e-4);
            if changed {
                last_sent = Some(pos);
                out.push(DeviceMessage::Position {
                    current: pos.0,
                    target: pos.1,
                });
            }
        }
        for msg in out {
            if tx.send(msg).is_err() {
                return; // host side shut down
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn knob_with_points(points: &[f32]) -> MockKnob {
        let mut k = MockKnob::default();
        k.apply(&HostMessage::LockPoints(points.to_vec()), Instant::now());
        k
    }

    #[test]
    fn turning_targets_nearest_lock_point() {
        let mut k = knob_with_points(&[-1.0, 0.0, 1.0]);
        k.turn(0.7, Instant::now());
        assert_eq!(k.target, 1.0);
        k.turn(-0.4, Instant::now());
        assert_eq!(k.target, 0.0);
    }

    #[test]
    fn end_stops_limit_rotation() {
        let mut k = knob_with_points(&[-1.0, 1.0]);
        k.turn(10.0, Instant::now());
        assert!(k.position <= 1.0 + END_STOP_OVERSHOOT + f32::EPSILON);
        assert_eq!(k.target, 1.0);
    }

    #[test]
    fn motor_settles_on_target_after_release() {
        let mut k = knob_with_points(&[0.0, 0.5]);
        let t0 = Instant::now();
        k.turn(0.3, t0);
        let later = t0 + Duration::from_secs(1);
        for _ in 0..200 {
            k.step(later);
        }
        assert_eq!(k.position, 0.5);
    }

    #[test]
    fn expected_position_ignored_while_held() {
        let mut k = knob_with_points(&[0.0, 0.5, 1.0]);
        let t0 = Instant::now();
        k.turn(0.5, t0);
        k.apply(&HostMessage::ExpectedPosition(1.0), t0);
        assert_eq!(k.target, 0.5);
        k.apply(
            &HostMessage::ExpectedPosition(1.0),
            t0 + Duration::from_secs(1),
        );
        assert_eq!(k.target, 1.0);
    }
}
