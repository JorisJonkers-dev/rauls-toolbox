// SPDX-License-Identifier: GPL-3.0-only

//! SYNTHETIC bodies for the rows of `catalogue/example.toml` whose domain is scripting itself.
//! They describe no function of the game. They show the shape of a body file.

use crate::{CallError, FunctionTable, Host, Value};

/// Binds the bodies of this file. The build calls it; nobody lists this file.
pub fn register(table: &mut FunctionTable) {
    table.register("ExampleAdd", example_add);
}

fn example_add(_host: &mut dyn Host, args: &[Value]) -> Result<Value, CallError> {
    let (Some(left), Some(right)) = (
        args.first().and_then(Value::as_int),
        args.get(1).and_then(Value::as_int),
    ) else {
        return Err(CallError::Failed(
            "ExampleAdd needs two whole numbers".to_owned(),
        ));
    };
    left.checked_add(right)
        .map(Value::Int)
        .ok_or_else(|| CallError::Failed("the sum is too large".to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RecordingHost;

    #[test]
    fn example_add_adds_and_refuses_a_sum_that_does_not_fit() {
        let mut host = RecordingHost::default();
        assert_eq!(
            example_add(&mut host, &[Value::Int(2), Value::Int(3)]),
            Ok(Value::Int(5))
        );
        assert!(example_add(&mut host, &[Value::Int(i64::MAX), Value::Int(1)]).is_err());
        assert!(example_add(&mut host, &[Value::Int(1)]).is_err());
    }
}
