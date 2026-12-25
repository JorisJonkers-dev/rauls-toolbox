// SPDX-License-Identifier: GPL-3.0-only

//! SYNTHETIC bodies for the rows of `catalogue/example.toml` whose domain is scripting itself.
//! They describe no function of the game. They show the shape of a body file.

use crate::{BodyCtx, CallError, FunctionTable, Value};

/// Binds the bodies of this file. The build calls it; nobody lists this file.
pub fn register(table: &mut FunctionTable) {
    table.register("ExampleAdd", example_add);
}

fn example_add(_: &mut BodyCtx<'_>, args: &[Value]) -> Result<Value, CallError> {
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
    use nvsim_core::{Origin, SystemId};

    use super::*;
    use crate::capabilities::NullLog;

    #[test]
    fn example_add_adds_and_refuses_a_sum_that_does_not_fit() {
        let origin = Origin::System(SystemId("a test"));
        let mut log = NullLog;
        let ctx = &mut BodyCtx::new(&mut log, &origin);
        assert_eq!(
            example_add(ctx, &[Value::Int(2), Value::Int(3)]),
            Ok(Value::Int(5))
        );
        assert!(example_add(ctx, &[Value::Int(i64::MAX), Value::Int(1)]).is_err());
        assert!(example_add(ctx, &[Value::Int(1)]).is_err());
    }
}
