//! Host-side brain: tracks the connection, owns the profiles, reacts to knob
//! movement and tells the knob where its lock points are.

use std::sync::Arc;
use std::time::{Duration, Instant};

use log::{info, warn};
use serde::Serialize;

use crate::db::{Db, DbResult, ProfileRow, SETTING_ACTIVE_PROFILE};
use crate::device::DeviceLink;
use crate::profiles::{DisplayModel, Profile, ProfileKind};
use crate::protocol::{DeviceMessage, HostMessage};

/// No heartbeat for this long means the knob is gone.
pub const HEARTBEAT_TIMEOUT: Duration = Duration::from_millis(1500);

struct Entry {
    id: i32,
    name: String,
    profile: Box<dyn Profile>,
}

impl Entry {
    fn from_row(row: ProfileRow) -> Option<Self> {
        let Some(kind) = ProfileKind::parse(&row.kind) else {
            warn!(
                "skipping profile {} with unknown kind {:?}",
                row.id, row.kind
            );
            return None;
        };
        Some(Self {
            id: row.id,
            name: row.name,
            profile: kind.build(row.value),
        })
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileView {
    pub id: i32,
    pub name: String,
    pub kind: ProfileKind,
    pub display: DisplayModel,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnobView {
    pub current: f32,
    pub target: f32,
    pub lock_points: Vec<f32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub connected: bool,
    pub active_profile_id: Option<i32>,
    pub profiles: Vec<ProfileView>,
    pub knob: KnobView,
    /// Simulation-only info, filled in by the mock layer.
    pub mock: MockView,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MockView {
    pub plugged_in: bool,
    pub profile_updates: u64,
}

pub struct Controller {
    link: Arc<dyn DeviceLink>,
    db: Db,
    entries: Vec<Entry>,
    active: Option<i32>,
    /// The profile the user last picked; restored when the knob reconnects.
    preferred: Option<i32>,
    last_heartbeat: Option<Instant>,
    connected: bool,
    knob: (f32, f32),
    dirty: bool,
}

impl Controller {
    pub fn new(link: Arc<dyn DeviceLink>, mut db: Db) -> DbResult<Self> {
        db.seed_defaults()?;
        let entries = db
            .load_profiles()?
            .into_iter()
            .filter_map(Entry::from_row)
            .collect();
        let preferred = db
            .get_setting(SETTING_ACTIVE_PROFILE)?
            .and_then(|s| s.parse().ok());
        Ok(Self {
            link,
            db,
            entries,
            active: None,
            preferred,
            last_heartbeat: None,
            connected: false,
            knob: (0.0, 0.0),
            dirty: true,
        })
    }

    pub fn connected(&self) -> bool {
        self.connected
    }

    pub fn active(&self) -> Option<i32> {
        self.active
    }

    /// Returns and clears the "something changed" flag.
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    fn entry_mut(&mut self, id: i32) -> Option<&mut Entry> {
        self.entries.iter_mut().find(|e| e.id == id)
    }

    pub fn handle(&mut self, msg: DeviceMessage, now: Instant) {
        match msg {
            DeviceMessage::Heartbeat => {
                self.last_heartbeat = Some(now);
                if !self.connected {
                    info!("knob connected");
                    self.connected = true;
                    self.dirty = true;
                    self.on_connected();
                }
            }
            DeviceMessage::Position { current, target } => {
                if !self.connected {
                    return;
                }
                self.knob = (current, target);
                self.dirty = true;
                let Some(id) = self.active else { return };
                let Some(entry) = self.entry_mut(id) else {
                    return;
                };
                if entry.profile.apply_angle(target) {
                    let value = entry.profile.value();
                    // In the real app this is where the OS volume etc. would be set.
                    self.persist_value(id, value);
                    self.link.send(HostMessage::ProfileUpdated);
                }
            }
        }
    }

    /// Checks the heartbeat watchdog.
    pub fn tick(&mut self, now: Instant) {
        if self.connected
            && self
                .last_heartbeat
                .is_none_or(|t| now.duration_since(t) > HEARTBEAT_TIMEOUT)
        {
            warn!("knob heartbeat lost");
            self.connected = false;
            self.active = None;
            self.dirty = true;
        }
    }

    fn on_connected(&mut self) {
        // The knob may have rebooted, so always resend its configuration.
        let restore = self
            .preferred
            .filter(|id| self.entries.iter().any(|e| e.id == *id));
        match restore {
            Some(id) => {
                let _ = self.activate(id);
            }
            None => self.push_idle(),
        }
    }

    fn push_idle(&mut self) {
        self.link.send(HostMessage::LockPoints(Vec::new()));
        self.link.send(HostMessage::ProfileUpdated);
    }

    pub fn activate(&mut self, id: i32) -> Result<(), String> {
        if !self.connected {
            return Err("The knob is not connected".into());
        }
        let entry = self
            .entries
            .iter()
            .find(|e| e.id == id)
            .ok_or("Unknown profile")?;
        self.link
            .send(HostMessage::LockPoints(entry.profile.lock_points()));
        self.link
            .send(HostMessage::ExpectedPosition(entry.profile.angle()));
        self.link.send(HostMessage::ProfileUpdated);
        self.active = Some(id);
        self.preferred = Some(id);
        self.dirty = true;
        if let Err(e) = self
            .db
            .set_setting(SETTING_ACTIVE_PROFILE, Some(&id.to_string()))
        {
            warn!("could not persist active profile: {e}");
        }
        Ok(())
    }

    pub fn deactivate(&mut self) {
        if self.active.take().is_some() {
            self.preferred = None;
            self.dirty = true;
            if let Err(e) = self.db.set_setting(SETTING_ACTIVE_PROFILE, None) {
                warn!("could not persist active profile: {e}");
            }
            if self.connected {
                self.push_idle();
            }
        }
    }

    /// Simulates the PC changing the active profile's state from elsewhere
    /// (e.g. keyboard volume keys); the motor follows.
    pub fn external_change(&mut self, steps: i32) -> Result<(), String> {
        let id = self.active.ok_or("No active profile")?;
        let entry = self.entry_mut(id).ok_or("Unknown profile")?;
        if entry.profile.step(steps) {
            let (value, angle) = (entry.profile.value(), entry.profile.angle());
            self.persist_value(id, value);
            self.link.send(HostMessage::ExpectedPosition(angle));
            self.link.send(HostMessage::ProfileUpdated);
            self.dirty = true;
        }
        Ok(())
    }

    pub fn create_profile(
        &mut self,
        kind: ProfileKind,
        name: Option<String>,
    ) -> Result<i32, String> {
        let name = name.map(|n| n.trim().to_string()).filter(|n| !n.is_empty());
        let row = self
            .db
            .insert_profile(kind, name.as_deref().unwrap_or(kind.default_name()))
            .map_err(|e| e.to_string())?;
        let id = row.id;
        self.entries.extend(Entry::from_row(row));
        self.dirty = true;
        Ok(id)
    }

    pub fn rename_profile(&mut self, id: i32, name: String) -> Result<(), String> {
        let name = name.trim().to_string();
        if name.is_empty() {
            return Err("Name must not be empty".into());
        }
        self.db
            .rename_profile(id, &name)
            .map_err(|e| e.to_string())?;
        self.entry_mut(id).ok_or("Unknown profile")?.name = name;
        self.dirty = true;
        Ok(())
    }

    pub fn delete_profile(&mut self, id: i32) -> Result<(), String> {
        if self.active == Some(id) {
            self.deactivate();
        }
        if self.preferred == Some(id) {
            self.preferred = None;
        }
        self.db.delete_profile(id).map_err(|e| e.to_string())?;
        self.entries.retain(|e| e.id != id);
        self.dirty = true;
        Ok(())
    }

    fn persist_value(&mut self, id: i32, value: f64) {
        if let Err(e) = self.db.update_value(id, value) {
            warn!("could not persist value of profile {id}: {e}");
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        let lock_points = self
            .active
            .and_then(|id| self.entries.iter().find(|e| e.id == id))
            .map(|e| e.profile.lock_points())
            .unwrap_or_default();
        Snapshot {
            connected: self.connected,
            active_profile_id: self.active,
            profiles: self
                .entries
                .iter()
                .map(|e| ProfileView {
                    id: e.id,
                    name: e.name.clone(),
                    kind: e.profile.kind(),
                    display: e.profile.display(),
                })
                .collect(),
            knob: KnobView {
                current: self.knob.0,
                target: self.knob.1,
                lock_points,
            },
            mock: MockView::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Recorder(Mutex<Vec<HostMessage>>);

    impl DeviceLink for Recorder {
        fn send(&self, msg: HostMessage) {
            self.0.lock().unwrap().push(msg);
        }
    }

    impl Recorder {
        fn take(&self) -> Vec<HostMessage> {
            std::mem::take(&mut self.0.lock().unwrap())
        }
    }

    fn setup() -> (Arc<Recorder>, Controller) {
        let rec = Arc::new(Recorder::default());
        let ctl = Controller::new(rec.clone(), Db::open(":memory:").unwrap()).unwrap();
        (rec, ctl)
    }

    fn connect(ctl: &mut Controller, now: Instant) {
        ctl.handle(DeviceMessage::Heartbeat, now);
    }

    fn id_of(ctl: &Controller, kind: ProfileKind) -> i32 {
        ctl.snapshot()
            .profiles
            .iter()
            .find(|p| p.kind == kind)
            .unwrap()
            .id
    }

    #[test]
    fn cannot_activate_while_disconnected() {
        let (_, mut ctl) = setup();
        let id = id_of(&ctl, ProfileKind::Volume);
        assert!(ctl.activate(id).is_err());
    }

    #[test]
    fn activation_sends_lock_points_and_position() {
        let (rec, mut ctl) = setup();
        let now = Instant::now();
        connect(&mut ctl, now);
        rec.take();
        let id = id_of(&ctl, ProfileKind::LightSwitch);
        ctl.activate(id).unwrap();
        let sent = rec.take();
        assert!(matches!(&sent[0], HostMessage::LockPoints(p) if p.len() == 2));
        assert!(matches!(sent[1], HostMessage::ExpectedPosition(_)));
        assert_eq!(sent[2], HostMessage::ProfileUpdated);
    }

    #[test]
    fn knob_movement_updates_active_profile() {
        let (rec, mut ctl) = setup();
        let now = Instant::now();
        connect(&mut ctl, now);
        let id = id_of(&ctl, ProfileKind::LightSwitch);
        ctl.activate(id).unwrap();
        rec.take();
        let on = std::f32::consts::FRAC_PI_4;
        ctl.handle(
            DeviceMessage::Position {
                current: on,
                target: on,
            },
            now,
        );
        let view = ctl
            .snapshot()
            .profiles
            .into_iter()
            .find(|p| p.id == id)
            .unwrap();
        assert_eq!(view.display.value_text, "On");
        assert_eq!(rec.take(), vec![HostMessage::ProfileUpdated]);
    }

    #[test]
    fn heartbeat_loss_deactivates_and_reconnect_restores() {
        let (_, mut ctl) = setup();
        let t0 = Instant::now();
        connect(&mut ctl, t0);
        let id = id_of(&ctl, ProfileKind::Volume);
        ctl.activate(id).unwrap();
        ctl.tick(t0 + Duration::from_millis(500));
        assert!(ctl.connected());
        ctl.tick(t0 + HEARTBEAT_TIMEOUT + Duration::from_millis(1));
        assert!(!ctl.connected());
        assert_eq!(ctl.active(), None);
        connect(&mut ctl, t0 + Duration::from_secs(5));
        assert_eq!(ctl.active(), Some(id));
    }

    #[test]
    fn external_change_moves_the_motor() {
        let (rec, mut ctl) = setup();
        connect(&mut ctl, Instant::now());
        let id = id_of(&ctl, ProfileKind::Brightness);
        ctl.activate(id).unwrap();
        rec.take();
        ctl.external_change(1).unwrap();
        let sent = rec.take();
        assert!(matches!(sent[0], HostMessage::ExpectedPosition(_)));
    }

    #[test]
    fn deleting_active_profile_releases_the_knob() {
        let (rec, mut ctl) = setup();
        connect(&mut ctl, Instant::now());
        let id = ctl
            .create_profile(ProfileKind::FanMode, Some("  Case fans ".into()))
            .unwrap();
        ctl.activate(id).unwrap();
        rec.take();
        ctl.delete_profile(id).unwrap();
        assert_eq!(ctl.active(), None);
        assert_eq!(rec.take()[0], HostMessage::LockPoints(vec![]));
        assert!(ctl.snapshot().profiles.iter().all(|p| p.id != id));
    }
}
