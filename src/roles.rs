use std::fmt::Debug;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Team {
    Townsfolk,
    Outsider,
    Minion,
    Demon,
}

impl Team {
    pub fn label(self) -> &'static str {
        match self {
            Team::Townsfolk => "Townsfolk",
            Team::Outsider => "Outsiders",
            Team::Minion => "Minions",
            Team::Demon => "Demon",
        }
    }

    pub fn css_class(self) -> &'static str {
        match self {
            Team::Townsfolk => "townsfolk",
            Team::Outsider => "outsider",
            Team::Minion => "minion",
            Team::Demon => "demon",
        }
    }
}

/// What "in play" implies about "in bag" for a given role at setup.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InPlayRouting {
    /// Role in play ⇒ role-token is in the bag (the common case).
    ImpliesInBag,
    /// Role in play ⇒ role-token is NOT in the bag (a different token sits in
    /// the bag instead). Trouble Brewing's Drunk is the canonical example.
    ImpliesNotInBag,
    /// Role in play is ambiguous about bag membership; the user must pick.
    /// Bad Moon Rising's Lunatic is the canonical example.
    CanBeInOrOutOfBag,
}

/// Behavior shared by every role. Each role is its own zero-sized struct
/// implementing this trait; the rest of the app handles roles as
/// `&'static dyn Role` trait objects (see `roles::ALL`), so this trait must
/// stay object-safe — `&self` methods only, no generics, no `Self` returns.
///
/// `Send + Sync` is required because role tokens live inside a `RwSignal`,
/// whose default storage is `Send + Sync`; it costs nothing here, as roles
/// are stateless zero-sized types.
pub trait Role: Debug + Send + Sync {
    /// Display name, e.g. "Fortune Teller".
    fn name(&self) -> &'static str;

    /// Which team the role belongs to.
    fn team(&self) -> Team;

    /// What having this role in play implies about its token being in the bag.
    /// Defaults to the common case — in play means in bag — so only the
    /// handful of roles that break that rule override this.
    fn in_play_routing(&self) -> InPlayRouting {
        InPlayRouting::ImpliesInBag
    }
}

// ===== Townsfolk =============================================================

#[derive(Debug, Clone, Copy)]
pub struct Washerwoman;
impl Role for Washerwoman {
    fn name(&self) -> &'static str { "Washerwoman" }
    fn team(&self) -> Team { Team::Townsfolk }
}

#[derive(Debug, Clone, Copy)]
pub struct Librarian;
impl Role for Librarian {
    fn name(&self) -> &'static str { "Librarian" }
    fn team(&self) -> Team { Team::Townsfolk }
}

#[derive(Debug, Clone, Copy)]
pub struct Investigator;
impl Role for Investigator {
    fn name(&self) -> &'static str { "Investigator" }
    fn team(&self) -> Team { Team::Townsfolk }
}

#[derive(Debug, Clone, Copy)]
pub struct Chef;
impl Role for Chef {
    fn name(&self) -> &'static str { "Chef" }
    fn team(&self) -> Team { Team::Townsfolk }
}

#[derive(Debug, Clone, Copy)]
pub struct Empath;
impl Role for Empath {
    fn name(&self) -> &'static str { "Empath" }
    fn team(&self) -> Team { Team::Townsfolk }
}

#[derive(Debug, Clone, Copy)]
pub struct FortuneTeller;
impl Role for FortuneTeller {
    fn name(&self) -> &'static str { "Fortune Teller" }
    fn team(&self) -> Team { Team::Townsfolk }
}

#[derive(Debug, Clone, Copy)]
pub struct Undertaker;
impl Role for Undertaker {
    fn name(&self) -> &'static str { "Undertaker" }
    fn team(&self) -> Team { Team::Townsfolk }
}

#[derive(Debug, Clone, Copy)]
pub struct Monk;
impl Role for Monk {
    fn name(&self) -> &'static str { "Monk" }
    fn team(&self) -> Team { Team::Townsfolk }
}

#[derive(Debug, Clone, Copy)]
pub struct Ravenkeeper;
impl Role for Ravenkeeper {
    fn name(&self) -> &'static str { "Ravenkeeper" }
    fn team(&self) -> Team { Team::Townsfolk }
}

#[derive(Debug, Clone, Copy)]
pub struct Virgin;
impl Role for Virgin {
    fn name(&self) -> &'static str { "Virgin" }
    fn team(&self) -> Team { Team::Townsfolk }
}

#[derive(Debug, Clone, Copy)]
pub struct Slayer;
impl Role for Slayer {
    fn name(&self) -> &'static str { "Slayer" }
    fn team(&self) -> Team { Team::Townsfolk }
}

#[derive(Debug, Clone, Copy)]
pub struct Soldier;
impl Role for Soldier {
    fn name(&self) -> &'static str { "Soldier" }
    fn team(&self) -> Team { Team::Townsfolk }
}

#[derive(Debug, Clone, Copy)]
pub struct Mayor;
impl Role for Mayor {
    fn name(&self) -> &'static str { "Mayor" }
    fn team(&self) -> Team { Team::Townsfolk }
}

// ===== Outsiders =============================================================

#[derive(Debug, Clone, Copy)]
pub struct Butler;
impl Role for Butler {
    fn name(&self) -> &'static str { "Butler" }
    fn team(&self) -> Team { Team::Outsider }
}

#[derive(Debug, Clone, Copy)]
pub struct Drunk;
impl Role for Drunk {
    fn name(&self) -> &'static str { "Drunk" }
    fn team(&self) -> Team { Team::Outsider }
    // In play, but a different token sits in the bag instead.
    fn in_play_routing(&self) -> InPlayRouting { InPlayRouting::ImpliesNotInBag }
}

#[derive(Debug, Clone, Copy)]
pub struct Recluse;
impl Role for Recluse {
    fn name(&self) -> &'static str { "Recluse" }
    fn team(&self) -> Team { Team::Outsider }
}

#[derive(Debug, Clone, Copy)]
pub struct Saint;
impl Role for Saint {
    fn name(&self) -> &'static str { "Saint" }
    fn team(&self) -> Team { Team::Outsider }
}

#[derive(Debug, Clone, Copy)]
pub struct Lunatic;
impl Role for Lunatic {
    fn name(&self) -> &'static str { "Lunatic" }
    fn team(&self) -> Team { Team::Outsider }
    // Bag membership is ambiguous when this role is in play.
    fn in_play_routing(&self) -> InPlayRouting { InPlayRouting::CanBeInOrOutOfBag }
}

// ===== Minions ===============================================================

#[derive(Debug, Clone, Copy)]
pub struct Poisoner;
impl Role for Poisoner {
    fn name(&self) -> &'static str { "Poisoner" }
    fn team(&self) -> Team { Team::Minion }
}

#[derive(Debug, Clone, Copy)]
pub struct Spy;
impl Role for Spy {
    fn name(&self) -> &'static str { "Spy" }
    fn team(&self) -> Team { Team::Minion }
}

#[derive(Debug, Clone, Copy)]
pub struct Baron;
impl Role for Baron {
    fn name(&self) -> &'static str { "Baron" }
    fn team(&self) -> Team { Team::Minion }
}

#[derive(Debug, Clone, Copy)]
pub struct ScarletWoman;
impl Role for ScarletWoman {
    fn name(&self) -> &'static str { "Scarlet Woman" }
    fn team(&self) -> Team { Team::Minion }
}

#[derive(Debug, Clone, Copy)]
pub struct Marionette;
impl Role for Marionette {
    fn name(&self) -> &'static str { "Marionette" }
    fn team(&self) -> Team { Team::Minion }
    // In play, but a different token sits in the bag instead.
    fn in_play_routing(&self) -> InPlayRouting { InPlayRouting::ImpliesNotInBag }
}

// ===== Demon =================================================================

#[derive(Debug, Clone, Copy)]
pub struct Imp;
impl Role for Imp {
    fn name(&self) -> &'static str { "Imp" }
    fn team(&self) -> Team { Team::Demon }
}

// =============================================================================

/// One `'static` instance of every role, in canonical display order. The app
/// treats roles as `&'static dyn Role` trait objects throughout; this is the
/// single source of truth for "every role that exists".
pub const ALL: &[&dyn Role] = &[
    &Washerwoman,
    &Librarian,
    &Investigator,
    &Chef,
    &Empath,
    &FortuneTeller,
    &Undertaker,
    &Monk,
    &Ravenkeeper,
    &Virgin,
    &Slayer,
    &Soldier,
    &Mayor,
    &Butler,
    &Drunk,
    &Recluse,
    &Saint,
    &Lunatic,
    &Poisoner,
    &Spy,
    &Baron,
    &ScarletWoman,
    &Marionette,
    &Imp,
];
