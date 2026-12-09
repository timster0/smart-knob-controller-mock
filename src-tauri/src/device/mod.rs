//! Abstraction over the physical connection to the knob.

pub mod mock;

use crate::protocol::HostMessage;

/// Outgoing half of a device connection. Incoming [`crate::protocol::DeviceMessage`]s
/// are delivered through an `mpsc::Sender` handed to the transport on creation.
pub trait DeviceLink: Send + Sync {
    fn send(&self, msg: HostMessage);
}
