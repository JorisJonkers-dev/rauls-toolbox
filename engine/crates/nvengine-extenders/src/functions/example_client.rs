// SPDX-License-Identifier: GPL-3.0-only

//! SYNTHETIC bodies for the rows of `catalogue/example.toml` that need the client. They
//! describe no function of the game or of any script extender. They show the shape of a
//! client-side body file.

use nvsim_script::{CallError, FunctionTable, Host, Value, extension};

use crate::ExampleClient;

/// Binds the bodies of this file. The build calls it; nobody lists this file.
pub fn register(table: &mut FunctionTable) {
    table.register("ExampleClientBeep", example_client_beep);
}

fn example_client_beep(host: &mut dyn Host, args: &[Value]) -> Result<Value, CallError> {
    let times = args.first().and_then(Value::as_int).unwrap_or(1);
    let times = u32::try_from(times)
        .map_err(|_| CallError::Failed("ExampleClientBeep needs a count from 0".to_owned()))?;
    let client = extension::<ExampleClient>(host).ok_or(CallError::HostLacks("client"))?;
    client.beeps = client.beeps.saturating_add(times);
    Ok(Value::Int(i64::from(client.beeps)))
}

#[cfg(test)]
mod tests {
    use nvsim_script::RecordingHost;

    use super::*;
    use crate::ClientHost;

    #[test]
    fn the_body_counts_on_the_client_and_defaults_to_one() {
        let mut host = ClientHost::default();
        assert_eq!(example_client_beep(&mut host, &[]), Ok(Value::Int(1)));
        assert_eq!(
            example_client_beep(&mut host, &[Value::Int(3)]),
            Ok(Value::Int(4))
        );
        assert_eq!(host.example.beeps, 4);
    }

    #[test]
    fn a_negative_count_and_a_headless_host_are_refused() {
        let mut host = ClientHost::default();
        assert!(matches!(
            example_client_beep(&mut host, &[Value::Int(-1)]),
            Err(CallError::Failed(_))
        ));
        let mut headless = RecordingHost::default();
        assert_eq!(
            example_client_beep(&mut headless, &[]),
            Err(CallError::HostLacks("client"))
        );
    }
}
