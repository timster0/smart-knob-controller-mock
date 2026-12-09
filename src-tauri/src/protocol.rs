//! Wire-level messages exchanged between the Smart Knob (ESP32) and the host PC.
//!
//! The real transport (UART / USB CDC / HID ...) and encoding are still undecided,
//! so these are plain Rust enums. A future transport only has to (de)serialize them.
//! All angles are in radians; positive values are clockwise from the 12 o'clock rest.

/// Messages sent by the knob to the host.
#[derive(Debug, Clone, PartialEq)]
pub enum DeviceMessage {
    /// Current shaft position and the lock point the motor is currently pulling towards.
    Position { current: f32, target: f32 },
    /// Periodic liveness ping.
    Heartbeat,
}

/// Messages sent by the host to the knob.
#[derive(Debug, Clone, PartialEq)]
pub enum HostMessage {
    /// Position the motor should move the shaft to (e.g. after the PC state changed).
    ExpectedPosition(f32),
    /// Detent / lock points the motor should snap to. Empty = free spinning.
    /// The outermost points act as end stops.
    LockPoints(Vec<f32>),
    /// The selected profile (or its state) changed; the knob should refresh its display.
    ProfileUpdated,
}
