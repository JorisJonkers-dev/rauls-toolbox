// SPDX-License-Identifier: GPL-3.0-only

//! SYNTHETIC bodies for the rows of `catalogue/example.toml` that need the client. They
//! describe no function of the game or of any script extender. They show the shape of a
//! client-side body file.

use nvdata_resolve::{FormId, LocalId};
use nvsim_script::{BodyCtx, CallError, FunctionTable, Value};

/// SYNTHETIC. The form of the beep. It is no form of a plugin, so nobody hears anything.
const BEEP: FormId = FormId::run_time(LocalId::MAX);

/// The most beeps of one call. Every beep is an event, and a script gives the number.
const MOST: i64 = 100;

/// Binds the bodies of this file. The build calls it; nobody lists this file.
pub fn register(table: &mut FunctionTable) {
    table.register("ExampleClientBeep", example_client_beep);
}

fn example_client_beep(ctx: &mut BodyCtx<'_>, args: &[Value]) -> Result<Value, CallError> {
    let times = args.first().and_then(Value::as_int).unwrap_or(1);
    if !(0..=MOST).contains(&times) {
        let reason = format!("ExampleClientBeep needs a count from 0 to {MOST}");
        return Err(CallError::Failed(reason));
    }
    let sound = ctx.sound()?;
    for _ in 0..times {
        sound.play(BEEP, None);
    }
    Ok(Value::Int(times))
}

#[cfg(test)]
mod tests {
    use nvdata_script::Capability;
    use nvsim_core::{Origin, SystemId};
    use nvsim_script::Recording;
    use nvsim_script::capabilities::{RecordingLog, SoundPlayed};

    use super::*;

    fn asked() -> Recording {
        Recording::new(Origin::System(SystemId("a test")))
    }

    #[test]
    fn the_body_plays_as_many_sounds_as_it_says_and_one_without_a_number() {
        for (args, times) in [
            (vec![], 1),
            (vec![Value::Int(0)], 0),
            (vec![Value::Int(MOST)], MOST),
        ] {
            let mut asked = asked();
            let count = example_client_beep(&mut asked.ctx(), &args);
            assert_eq!(count, Ok(Value::Int(times)));
            let (sound, at) = (BEEP, None);
            let beeps = vec![SoundPlayed { sound, at }; usize::try_from(times).unwrap()];
            assert_eq!(asked.sound.sounds, beeps);
        }
    }

    #[test]
    fn a_count_below_zero_or_beyond_the_most_plays_nothing() {
        let mut asked = asked();
        for times in [-1, MOST + 1, i64::MAX] {
            let refused = example_client_beep(&mut asked.ctx(), &[Value::Int(times)]);
            assert!(matches!(refused, Err(CallError::Failed(_))), "{times}");
        }
        assert_eq!(asked, self::asked());
    }

    #[test]
    fn without_sounds_the_body_says_which_word_its_row_lacks() {
        let (mut log, origin) = (RecordingLog::default(), asked().origin);
        let mut ctx = BodyCtx::new(&mut log, &origin);
        let refused = example_client_beep(&mut ctx, &[]);
        assert_eq!(refused, Err(CallError::NotNamed(Capability::Sound)));
    }
}
