// SPDX-License-Identifier: GPL-3.0-only

//! What a function body may ask of the outside.

use std::any::{Any, TypeId};

/// The outside, as a function body sees it.
///
/// This is the host-trait pattern every `nvsim` crate uses: the crate owns a small trait for
/// what it needs, and whoever runs it implements the trait. The simulation never reaches for
/// a global, a window or the engine.
///
/// The trait starts small on purpose. A method is added together with the first body that
/// needs it and the spec that describes it.
pub trait Host {
    /// Records a line for the developer. Never shown to the player.
    fn log(&mut self, line: &str);

    /// A part of the host that only some bodies know, by its type.
    ///
    /// A body that needs the client (sound, UI, input) asks for the client's own type with
    /// [`extension`]. A headless host returns `None`, and the body reports
    /// [`CallError::HostLacks`](crate::CallError::HostLacks).
    fn extension(&mut self, type_id: TypeId) -> Option<&mut dyn Any> {
        let _ = type_id;
        None
    }
}

/// The host's part of type `T`, if it has one.
pub fn extension<T: Any>(host: &mut dyn Host) -> Option<&mut T> {
    host.extension(TypeId::of::<T>())?.downcast_mut()
}

/// A host for headless runs and tests: it keeps the log lines and has no extension.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RecordingHost {
    /// The lines logged so far.
    pub lines: Vec<String>,
}

impl Host for RecordingHost {
    fn log(&mut self, line: &str) {
        self.lines.push(line.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Client {
        beeps: u32,
    }

    struct ClientHost {
        client: Client,
    }

    impl Host for ClientHost {
        fn log(&mut self, _line: &str) {}

        fn extension(&mut self, type_id: TypeId) -> Option<&mut dyn Any> {
            (type_id == TypeId::of::<Client>()).then_some(&mut self.client as &mut dyn Any)
        }
    }

    #[test]
    fn a_headless_host_has_no_extension() {
        let mut host = RecordingHost::default();
        assert!(extension::<Client>(&mut host).is_none());
        host.log("a line");
        assert_eq!(host.lines, ["a line"]);
    }

    #[test]
    fn a_host_gives_its_part_by_type_and_nothing_for_another_type() {
        let mut host = ClientHost {
            client: Client { beeps: 2 },
        };
        extension::<Client>(&mut host).expect("the client").beeps += 1;
        assert_eq!(host.client.beeps, 3);
        assert!(extension::<String>(&mut host).is_none());
    }
}
