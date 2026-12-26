// SPDX-License-Identifier: GPL-3.0-only

//! What a body is given.

use std::fmt;

use nvdata_resolve::FormId;
use nvdata_script::Capability;
use nvsim_core::Origin;

use crate::capabilities::{
    Inventory, Light, Log, Quests, RecordingInventory, RecordingLight, RecordingLog,
    RecordingQuests, RecordingSound, RecordingUi, RecordingWeather, RecordingWorld, Sound, Ui,
    Weather, World,
};
use crate::{CallError, Players, Value, is_the_player};

/// The Rust function behind a row.
///
/// The table has already checked the number and the types of the arguments against the row, and the context holds every
/// capability that the row names in `needs`.
pub type Body = fn(ctx: &mut BodyCtx<'_>, args: &[Value]) -> Result<Value, CallError>;

/// Nobody plays.
static NOBODY: Players = Players::new(None, Vec::new());

/// The outside, as a body sees it: the log, who is calling, who plays, and the capabilities that its row names.
///
/// It exists so that a body reaches nothing else. It has no global, no window and no engine.
pub struct BodyCtx<'a> {
    log: &'a mut dyn Log,
    origin: &'a Origin,
    reference: Option<FormId>,
    players: &'a Players,
    ui: Option<&'a mut dyn Ui>,
    sound: Option<&'a mut dyn Sound>,
    world: Option<&'a mut dyn World>,
    inventory: Option<&'a mut dyn Inventory>,
    quests: Option<&'a mut dyn Quests>,
    light: Option<&'a mut dyn Light>,
    weather: Option<&'a mut dyn Weather>,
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
            players: &NOBODY,
            ui: None,
            sound: None,
            world: None,
            inventory: None,
            quests: None,
            light: None,
            weather: None,
        }
    }

    /// The same for a call on this reference.
    #[must_use]
    pub const fn on(mut self, reference: FormId) -> Self {
        self.reference = Some(reference);
        self
    }

    /// The same for a script with these players. Without them nobody plays.
    #[must_use]
    pub const fn with_players(mut self, players: &'a Players) -> Self {
        self.players = players;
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

    /// The same with what people and containers hold.
    #[must_use]
    pub fn with_inventory(mut self, inventory: &'a mut dyn Inventory) -> Self {
        self.inventory = Some(inventory);
        self
    }

    /// The same with the quests.
    #[must_use]
    pub fn with_quests(mut self, quests: &'a mut dyn Quests) -> Self {
        self.quests = Some(quests);
        self
    }

    /// The same with the light.
    #[must_use]
    pub fn with_light(mut self, light: &'a mut dyn Light) -> Self {
        self.light = Some(light);
        self
    }

    /// The same with the weather.
    #[must_use]
    pub fn with_weather(mut self, weather: &'a mut dyn Weather) -> Self {
        self.weather = Some(weather);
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
            Capability::Inventory => self.inventory.is_some(),
            Capability::Quests => self.quests.is_some(),
            Capability::Light => self.light.is_some(),
            Capability::Weather => self.weather.is_some(),
            // These have no trait yet.
            Capability::Actors
            | Capability::Forms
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
        ctx.players = self.players;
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
        if let Some(inventory) = &mut self.inventory
            && needs.contains(&Capability::Inventory)
        {
            ctx = ctx.with_inventory(&mut **inventory);
        }
        if let Some(quests) = &mut self.quests
            && needs.contains(&Capability::Quests)
        {
            ctx = ctx.with_quests(&mut **quests);
        }
        if let Some(light) = &mut self.light
            && needs.contains(&Capability::Light)
        {
            ctx = ctx.with_light(&mut **light);
        }
        if let Some(weather) = &mut self.weather
            && needs.contains(&Capability::Weather)
        {
            ctx = ctx.with_weather(&mut **weather);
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

    /// Who plays. What a body starts for later is told who acted.
    #[must_use]
    pub const fn players(&self) -> &'a Players {
        self.players
    }

    /// To whom a gift for this form goes. That is the form itself, and for the player one of those who play, all
    /// of them or nobody: see [`Players::get`].
    #[must_use]
    pub fn who_gets(&self, form: FormId) -> Vec<FormId> {
        if is_the_player(form) {
            return self.players.get().to_vec();
        }
        vec![form]
    }

    /// From whom something is taken that this form has to give, and who is asked for something that it has: see
    /// [`Players::pay`].
    #[must_use]
    pub fn who_pays(&self, form: FormId) -> Vec<FormId> {
        if is_the_player(form) {
            return self.players.pay().to_vec();
        }
        vec![form]
    }

    /// The reference that the function acts on: the one that the call names, or else the one that the script runs on.
    /// `[documented]`: claims C14 and C15 of `specs/script/language-expressions-and-calls.md`. It can be
    /// [the player](is_the_player), who is nobody in the world: [`BodyCtx::who_gets`] and [`BodyCtx::who_pays`] say who
    /// that is.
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

    /// What people and containers hold.
    ///
    /// # Errors
    ///
    /// Returns [`CallError::NotNamed`] when the row of the function does not name `inventory` in its `needs`.
    pub fn inventory(&mut self) -> Result<&mut dyn Inventory, CallError> {
        match &mut self.inventory {
            Some(inventory) => Ok(&mut **inventory),
            None => Err(CallError::NotNamed(Capability::Inventory)),
        }
    }

    /// The quests.
    ///
    /// # Errors
    ///
    /// Returns [`CallError::NotNamed`] when the row of the function does not name `quests` in its `needs`.
    pub fn quests(&mut self) -> Result<&mut dyn Quests, CallError> {
        match &mut self.quests {
            Some(quests) => Ok(&mut **quests),
            None => Err(CallError::NotNamed(Capability::Quests)),
        }
    }

    /// The light of rooms, and the lamps.
    ///
    /// # Errors
    ///
    /// Returns [`CallError::NotNamed`] when the row of the function does not name `light` in its `needs`.
    pub fn light(&mut self) -> Result<&mut dyn Light, CallError> {
        match &mut self.light {
            Some(light) => Ok(&mut **light),
            None => Err(CallError::NotNamed(Capability::Light)),
        }
    }

    /// The weather.
    ///
    /// # Errors
    ///
    /// Returns [`CallError::NotNamed`] when the row of the function does not name `weather` in its `needs`.
    pub fn weather(&mut self) -> Result<&mut dyn Weather, CallError> {
        match &mut self.weather {
            Some(weather) => Ok(&mut **weather),
            None => Err(CallError::NotNamed(Capability::Weather)),
        }
    }
}

/// The recording fakes of all capabilities, for the test of a body.
#[derive(Debug, Clone, PartialEq)]
pub struct Recording {
    /// Who calls the bodies.
    pub origin: Origin,
    /// Who plays. Nobody, unless the test says so.
    pub players: Players,
    /// What was logged.
    pub log: RecordingLog,
    /// What was shown.
    pub ui: RecordingUi,
    /// What was played.
    pub sound: RecordingSound,
    /// What was moved.
    pub world: RecordingWorld,
    /// What everybody holds.
    pub inventory: RecordingInventory,
    /// What was asked of the quests.
    pub quests: RecordingQuests,
    /// What was asked of the light.
    pub light: RecordingLight,
    /// What was asked of the weather.
    pub weather: RecordingWeather,
}

impl Recording {
    /// Nothing yet, for the calls of `origin`.
    #[must_use]
    pub fn new(origin: Origin) -> Self {
        Self {
            origin,
            players: Players::default(),
            log: RecordingLog::default(),
            ui: RecordingUi::default(),
            sound: RecordingSound::default(),
            world: RecordingWorld::default(),
            inventory: RecordingInventory::default(),
            quests: RecordingQuests::default(),
            light: RecordingLight::default(),
            weather: RecordingWeather::default(),
        }
    }

    /// A context with every capability. What a body asks of it is kept here.
    pub fn ctx(&mut self) -> BodyCtx<'_> {
        BodyCtx::new(&mut self.log, &self.origin)
            .with_players(&self.players)
            .with_ui(&mut self.ui)
            .with_sound(&mut self.sound)
            .with_world(&mut self.world)
            .with_inventory(&mut self.inventory)
            .with_quests(&mut self.quests)
            .with_light(&mut self.light)
            .with_weather(&mut self.weather)
    }
}
