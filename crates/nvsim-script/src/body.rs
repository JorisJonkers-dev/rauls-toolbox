// SPDX-License-Identifier: GPL-3.0-only

//! What a body is given.

use std::fmt;

use nvdata_resolve::FormId;
use nvdata_script::Capability;
use nvsim_core::Origin;

use crate::capabilities::{
    Log, RecordingLog, RecordingSound, RecordingUi, RecordingWorld, Sound, Ui, World,
};
use crate::{CallError, Value};

/// The Rust function behind a row.
///
/// The table has already checked the number and the types of the arguments against the row, and the context holds every
/// capability that the row names in `needs`.
pub type Body = fn(ctx: &mut BodyCtx<'_>, args: &[Value]) -> Result<Value, CallError>;

/// The outside, as a body sees it: the log, who is calling, and the capabilities that its row names.
///
/// It exists so that a body reaches nothing else. It has no global, no window and no engine.
pub struct BodyCtx<'a> {
    log: &'a mut dyn Log,
    origin: &'a Origin,
    reference: Option<FormId>,
    ui: Option<&'a mut dyn Ui>,
    sound: Option<&'a mut dyn Sound>,
    world: Option<&'a mut dyn World>,
}

impl fmt::Debug for BodyCtx<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let has = Capability::ALL.iter().filter(|part| self.has(**part));
        f.debug_struct("BodyCtx")
            .field("origin", self.origin)
            .field("has", &has.collect::<Vec<_>>())
            .finish_non_exhaustive()
    }
}

impl<'a> BodyCtx<'a> {
    /// A context with the log, for the calls of `origin`. A script is [`Origin::Script`]. With the bridges it is the
    /// origin of the [`Change`](nvsim_core::Change) that they write to, so that a body and its events name one caller.
    #[must_use]
    pub const fn new(log: &'a mut dyn Log, origin: &'a Origin) -> Self {
        Self {
            log,
            origin,
            reference: None,
            ui: None,
            sound: None,
            world: None,
        }
    }

    /// The same for a call on this reference.
    #[must_use]
    pub const fn on(mut self, reference: FormId) -> Self {
        self.reference = Some(reference);
        self
    }

    /// The same with messages for the player.
    #[must_use]
    pub fn with_ui(mut self, ui: &'a mut dyn Ui) -> Self {
        self.ui = Some(ui);
        self
    }

    /// The same with sounds for the player.
    #[must_use]
    pub fn with_sound(mut self, sound: &'a mut dyn Sound) -> Self {
        self.sound = Some(sound);
        self
    }

    /// The same with changes of the world.
    #[must_use]
    pub fn with_world(mut self, world: &'a mut dyn World) -> Self {
        self.world = Some(world);
        self
    }

    /// Whether the context holds this capability.
    #[must_use]
    pub const fn has(&self, capability: Capability) -> bool {
        match capability {
            Capability::Log => true,
            Capability::Ui => self.ui.is_some(),
            Capability::Sound => self.sound.is_some(),
            Capability::World => self.world.is_some(),
            // These have no trait yet.
            Capability::Actors
            | Capability::Forms
            | Capability::Inventory
            | Capability::Quests
            | Capability::Input
            | Capability::Settings
            | Capability::Files
            | Capability::ModData
            | Capability::Time
            | Capability::Script => false,
        }
    }

    /// The same context with only the capabilities that a row names, for the call of its body.
    pub(crate) fn only(&mut self, needs: &[Capability]) -> BodyCtx<'_> {
        let mut ctx = BodyCtx::new(&mut *self.log, self.origin);
        ctx.reference = self.reference;
        if let Some(ui) = &mut self.ui
            && needs.contains(&Capability::Ui)
        {
            ctx = ctx.with_ui(&mut **ui);
        }
        if let Some(sound) = &mut self.sound
            && needs.contains(&Capability::Sound)
        {
            ctx = ctx.with_sound(&mut **sound);
        }
        if let Some(world) = &mut self.world
            && needs.contains(&Capability::World)
        {
            ctx = ctx.with_world(&mut **world);
        }
        ctx
    }

    /// Writes a line for the developer.
    pub fn log(&mut self, line: &str) {
        self.log.log(line);
    }

    /// Who is calling. What the body changes carries this origin.
    #[must_use]
    pub const fn origin(&self) -> &Origin {
        self.origin
    }

    /// The reference that the function acts on: the one that the call names, or else the one that the script runs on.
    /// `[documented]`: claims C14 and C15 of `specs/script/language-expressions-and-calls.md`.
    ///
    /// # Errors
    ///
    /// Returns [`CallError::Failed`] when there is neither, as in a script that runs on no reference.
    pub fn reference(&self) -> Result<FormId, CallError> {
        let reference = self.reference;
        reference.ok_or_else(|| CallError::Failed("it is called on no reference".to_owned()))
    }

    /// Messages for the player.
    ///
    /// # Errors
    ///
    /// Returns [`CallError::NotNamed`] when the row of the function does not name `ui` in its `needs`.
    pub fn ui(&mut self) -> Result<&mut dyn Ui, CallError> {
        match &mut self.ui {
            Some(ui) => Ok(&mut **ui),
            None => Err(CallError::NotNamed(Capability::Ui)),
        }
    }

    /// Sounds for the player.
    ///
    /// # Errors
    ///
    /// Returns [`CallError::NotNamed`] when the row of the function does not name `sound` in its `needs`.
    pub fn sound(&mut self) -> Result<&mut dyn Sound, CallError> {
        match &mut self.sound {
            Some(sound) => Ok(&mut **sound),
            None => Err(CallError::NotNamed(Capability::Sound)),
        }
    }

    /// Changes of the world.
    ///
    /// # Errors
    ///
    /// Returns [`CallError::NotNamed`] when the row of the function does not name `world` in its `needs`.
    pub fn world(&mut self) -> Result<&mut dyn World, CallError> {
        match &mut self.world {
            Some(world) => Ok(&mut **world),
            None => Err(CallError::NotNamed(Capability::World)),
        }
    }
}

/// The recording fakes of all capabilities, for the test of a body.
#[derive(Debug, Clone, PartialEq)]
pub struct Recording {
    /// Who calls the bodies.
    pub origin: Origin,
    /// What was logged.
    pub log: RecordingLog,
    /// What was shown.
    pub ui: RecordingUi,
    /// What was played.
    pub sound: RecordingSound,
    /// What was moved.
    pub world: RecordingWorld,
}

impl Recording {
    /// Nothing yet, for the calls of `origin`.
    #[must_use]
    pub fn new(origin: Origin) -> Self {
        Self {
            origin,
            log: RecordingLog::default(),
            ui: RecordingUi::default(),
            sound: RecordingSound::default(),
            world: RecordingWorld::default(),
        }
    }

    /// A context with every capability. What a body asks of it is kept here.
    pub fn ctx(&mut self) -> BodyCtx<'_> {
        BodyCtx::new(&mut self.log, &self.origin)
            .with_ui(&mut self.ui)
            .with_sound(&mut self.sound)
            .with_world(&mut self.world)
    }
}
