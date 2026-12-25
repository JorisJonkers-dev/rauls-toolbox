// SPDX-License-Identifier: GPL-3.0-only

//! The bodies of the rows in `catalogue/vanilla_ui.toml`.

use crate::{BodyCtx, CallError, FunctionTable, Value, form_at};

/// Binds the bodies of this file. The build calls it; nobody lists this file.
pub fn register(table: &mut FunctionTable) {
    table.register("ShowMessage", show_message);
}

/// Those who get what the script gives see it. The script goes on at once: the page of the row has scripts that show a
/// message and ask in a later run which button was pressed.
fn show_message(ctx: &mut BodyCtx<'_>, args: &[Value]) -> Result<Value, CallError> {
    let message = form_at(args, 0, "message")?;
    let values = args.get(1..).unwrap_or_default();
    let players = ctx.players();
    ctx.ui()?.show_message(players.get(), message, values);
    Ok(Value::Nothing)
}

#[cfg(test)]
mod tests {
    use nvdata_resolve::FormId;
    use nvsim_core::Origin;

    use super::*;
    use crate::capabilities::MessageShown;
    use crate::{Players, Recording, built_in};

    fn id(local: u32) -> FormId {
        FormId::from_parts(0, local).unwrap()
    }

    #[test]
    fn those_who_get_what_the_script_gives_see_its_message_with_the_value() {
        let (ann, bob, message) = (id(0x30), id(0x31), id(0x40));
        let here = vec![ann, bob];
        for (players, to) in [
            (Players::of_a_quest(Some(bob), here.clone()), here.clone()),
            (Players::new(Some(bob), here.clone()), vec![bob]),
            (Players::new(None, here.clone()), here.clone()),
        ] {
            let mut asked = Recording::new(Origin::Script(id(0x10)));
            asked.players = players;
            let args = [Value::Form(Some(message)), Value::Float(2.5)];
            for args in [&args[..1], &args] {
                let gave = built_in().call(&mut asked.ctx(), "ShowMessage", args);
                assert_eq!(gave, Ok(Value::Nothing));
            }
            let shown = |args: &[Value]| {
                let (to, args) = (to.clone(), args.to_vec());
                MessageShown { to, message, args }
            };
            assert_eq!(asked.ui.messages, [shown(&[]), shown(&args[1..])]);
        }
    }

    #[test]
    fn a_variable_that_holds_no_message_stops_the_script() {
        let mut asked = Recording::new(Origin::Script(id(0x10)));
        let refused = built_in().call(&mut asked.ctx(), "ShowMessage", &[Value::Form(None)]);
        assert_eq!(
            refused.unwrap_err().to_string(),
            "the script names no message"
        );
        assert_eq!(asked.ui.messages, []);
    }
}
