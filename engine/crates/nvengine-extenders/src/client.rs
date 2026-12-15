// SPDX-License-Identifier: GPL-3.0-only

//! The host that client-side bodies run against.

use std::any::{Any, TypeId};

use nvsim_script::Host;

/// SYNTHETIC. A stand-in for a part of the client, such as its sound or its UI. It exists so
/// that the example body has something on the client to change. A real part of the client
/// replaces it when the first documented client-side function is added.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExampleClient {
    /// How many beeps were asked for so far.
    pub beeps: u32,
}

/// The engine's host: the log, and the parts of the client that bodies may ask for by type.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientHost {
    /// The lines logged so far.
    pub lines: Vec<String>,
    /// The synthetic client part.
    pub example: ExampleClient,
}

impl Host for ClientHost {
    fn log(&mut self, line: &str) {
        self.lines.push(line.to_owned());
    }

    fn extension(&mut self, type_id: TypeId) -> Option<&mut dyn Any> {
        (type_id == TypeId::of::<ExampleClient>()).then_some(&mut self.example as &mut dyn Any)
    }
}

#[cfg(test)]
mod tests {
    use nvsim_script::extension;

    use super::*;

    #[test]
    fn the_client_host_gives_its_parts_by_type() {
        let mut host = ClientHost::default();
        extension::<ExampleClient>(&mut host)
            .expect("the part")
            .beeps = 4;
        assert_eq!(host.example.beeps, 4);
        assert!(extension::<u8>(&mut host).is_none());
    }
}
