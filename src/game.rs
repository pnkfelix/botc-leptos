//! The entire game model lives here.
//!
//! Design goal: be readable in one sitting with no internet. There is exactly
//! one state struct, `Game`, and every change to a game goes through a short
//! method on it. The UI (`components/game.rs`) is a thin shell that calls
//! these methods — no game logic lives in the UI.
//!
//! Phases mirror botc-asp's timeline: bag → players → circle → distribute,
//! then a loop of night(N) → day(N) → night(N+1) → …

use crate::roles::Role;

/// Predefined roster, taken from `botc-asp/players.lp`. The storyteller picks
/// a subset of these to actually seat.
pub const ROSTER: &[&str] = &[
    "Amanda", "Rob", "Taylor", "Courtney", "Neha", "Pratik", "Steph", "Felix",
    "Kunjal", "Cyrielle", "Logan", "Lou", "Kate", "Ivan", "Ricky", "Kyla",
];

/// One seat in the circle.
///
/// Seat order *is* the circle: `seats[i]`'s neighbours are `seats[i-1]` and
/// `seats[i+1]`, wrapping around the ends (see `Game::neighbors`).
#[derive(Debug, Clone)]
pub struct Seat {
    pub name: String,
    /// The role this seat drew from the bag. `None` until distribution.
    pub role: Option<&'static dyn Role>,
    pub alive: bool,
    /// True once this seat has been *executed* (by a vote or any other
    /// effect). Tracked separately from `alive` because being executed is
    /// its own event — roles like the Undertaker and Saint care about who
    /// was executed, not merely who died.
    pub executed: bool,
    /// A dead player keeps one "ghost vote" they may spend once.
    pub ghost_vote_used: bool,
    /// Reminder tokens parked on this seat — just free text for scaffolding,
    /// e.g. "Poisoned", "Red herring", "Drunk".
    pub reminders: Vec<String>,
}

/// Which screen / step of the game we are on. The number on `Night`/`Day` is
/// the 1-based night/day count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Building the bag (the existing `BagBuilder` UI).
    Bag,
    /// Choosing which roster names are playing.
    Players,
    /// Re-ordering seats into the desired circle.
    Circle,
    /// Handing each seat a role from the bag.
    Distribute,
    Night(u32),
    Day(u32),
}

impl Phase {
    pub fn label(self) -> String {
        match self {
            Phase::Bag => "Bag".into(),
            Phase::Players => "Players".into(),
            Phase::Circle => "Circle".into(),
            Phase::Distribute => "Distribute".into(),
            Phase::Night(n) => format!("Night {n}"),
            Phase::Day(n) => format!("Day {n}"),
        }
    }
}

/// A nomination in progress during a Day. Only one is tracked at a time —
/// resolve or cancel it before starting another.
#[derive(Debug, Clone)]
pub struct Nomination {
    /// Seat index of the player who nominated.
    pub nominator: usize,
    /// Seat index of the player on the block.
    pub nominee: usize,
    /// Seat indices voting "yes".
    pub votes: Vec<usize>,
}

/// All mutable game state. Held in a single `RwSignal<Game>` in the UI.
#[derive(Debug)]
pub struct Game {
    pub phase: Phase,
    pub seats: Vec<Seat>,
    pub nomination: Option<Nomination>,
    /// Seat index currently "on the block" this Day — the candidate a
    /// successful vote put up for execution. Being on the block does NOT
    /// kill: the storyteller still has to actually execute (see `execute`).
    /// Cleared when the Day ends.
    pub on_block: Option<usize>,
    /// Human-readable history, newest last. Pure scaffolding aid.
    pub log: Vec<String>,
}

impl Game {
    pub fn new() -> Self {
        Self {
            phase: Phase::Bag,
            seats: Vec::new(),
            nomination: None,
            on_block: None,
            log: vec!["Game created — build the bag.".into()],
        }
    }

    fn log(&mut self, msg: impl Into<String>) {
        self.log.push(msg.into());
    }

    fn seat_name(&self, i: usize) -> String {
        self.seats.get(i).map(|s| s.name.clone()).unwrap_or_default()
    }

    // --- Setup steps --------------------------------------------------------

    /// Replace the seating with the chosen names (called when leaving the
    /// Players step). Everyone starts alive with no role.
    pub fn set_players(&mut self, names: Vec<String>) {
        self.seats = names
            .into_iter()
            .map(|name| Seat {
                name,
                role: None,
                alive: true,
                executed: false,
                ghost_vote_used: false,
                reminders: Vec::new(),
            })
            .collect();
        self.log(format!("Seated {} players.", self.seats.len()));
    }

    /// Swap seat `i` with the seat `delta` steps away (wrapping). Used by the
    /// Circle screen's up/down buttons to arrange the ring.
    pub fn move_seat(&mut self, i: usize, delta: isize) {
        let n = self.seats.len();
        if n < 2 || i >= n {
            return;
        }
        let j = (i as isize + delta).rem_euclid(n as isize) as usize;
        self.seats.swap(i, j);
    }

    /// Give (or clear, with `None`) the role a seat drew from the bag.
    pub fn assign_role(&mut self, seat: usize, role: Option<&'static dyn Role>) {
        if let Some(s) = self.seats.get_mut(seat) {
            s.role = role;
        }
    }

    // --- Circle helpers -----------------------------------------------------

    pub fn alive_count(&self) -> usize {
        self.seats.iter().filter(|s| s.alive).count()
    }

    /// `(left, right)` seat indices around the circle. Panics-safe: returns
    /// `(i, i)` if there are no seats.
    pub fn neighbors(&self, i: usize) -> (usize, usize) {
        let n = self.seats.len();
        if n == 0 {
            return (i, i);
        }
        ((i + n - 1) % n, (i + 1) % n)
    }

    // --- Night/Day actions (storyteller → player) --------------------------

    pub fn set_alive(&mut self, seat: usize, alive: bool) {
        let name = self.seat_name(seat);
        if let Some(s) = self.seats.get_mut(seat) {
            if s.alive != alive {
                s.alive = alive;
                self.log(if alive {
                    format!("{name} revived.")
                } else {
                    format!("{name} died.")
                });
            }
        }
    }

    pub fn add_reminder(&mut self, seat: usize, text: String) {
        let text = text.trim().to_string();
        if text.is_empty() {
            return;
        }
        let name = self.seat_name(seat);
        if let Some(s) = self.seats.get_mut(seat) {
            s.reminders.push(text.clone());
            self.log(format!("Reminder '{text}' on {name}."));
        }
    }

    pub fn remove_reminder(&mut self, seat: usize, idx: usize) {
        if let Some(s) = self.seats.get_mut(seat) {
            if idx < s.reminders.len() {
                let r = s.reminders.remove(idx);
                let name = s.name.clone();
                self.log(format!("Removed reminder '{r}' from {name}."));
            }
        }
    }

    // --- Phase transitions --------------------------------------------------

    /// Jump straight to a phase (used by the setup-step buttons).
    pub fn goto(&mut self, phase: Phase) {
        self.phase = phase;
        self.log(format!("→ {}", phase.label()));
    }

    /// Night → Day(same N) → Night(N+1) → … Anything earlier than Night just
    /// advances into Night 1. Clears any open nomination on the way out of a
    /// Day.
    pub fn advance_phase(&mut self) {
        self.phase = match self.phase {
            Phase::Night(n) => Phase::Day(n),
            Phase::Day(n) => {
                self.nomination = None;
                self.on_block = None;
                Phase::Night(n + 1)
            }
            _ => Phase::Night(1),
        };
        self.log(format!("→ {}", self.phase.label()));
    }

    // --- Nominations / voting / execution ----------------------------------

    /// Living players needed to vote "yes" for an execution to be possible:
    /// at least half the living players, rounded up. (A real game also
    /// requires beating the day's previous highest vote — left as a TODO.)
    pub fn votes_needed(&self) -> usize {
        (self.alive_count() + 1) / 2
    }

    pub fn open_nomination(&mut self, nominator: usize, nominee: usize) {
        self.nomination = Some(Nomination {
            nominator,
            nominee,
            votes: Vec::new(),
        });
        self.log(format!(
            "{} nominated {}.",
            self.seat_name(nominator),
            self.seat_name(nominee),
        ));
    }

    pub fn toggle_vote(&mut self, voter: usize) {
        if let Some(nom) = &mut self.nomination {
            if let Some(p) = nom.votes.iter().position(|&v| v == voter) {
                nom.votes.remove(p);
            } else {
                nom.votes.push(voter);
            }
        }
    }

    /// Close the current nomination. If `to_block`, the nominee goes on the
    /// block (replacing whoever was there). This does NOT kill anyone — see
    /// `execute`.
    ///
    /// Real rule: a nominee only takes the block with *strictly more* votes
    /// than the current block-holder, and a tie clears the block. That
    /// comparison is left to storyteller judgement here (the tally is shown).
    pub fn resolve_nomination(&mut self, to_block: bool) {
        let Some(nom) = self.nomination.take() else {
            return;
        };
        if to_block {
            self.on_block = Some(nom.nominee);
            self.log(format!("{} is on the block.", self.seat_name(nom.nominee)));
        } else {
            self.log("Nomination closed — block unchanged.".to_string());
        }
    }

    /// Execute a seat. Deliberately distinct from a plain death/kill:
    ///
    /// - Many things besides a vote cause executions (the Virgin, etc.), so
    ///   this isn't tied to nominations.
    /// - Other roles care specifically about being *executed* (Undertaker
    ///   learns the executed player's role; the Saint loses the game), so
    ///   `executed` is recorded separately from `alive`.
    ///
    /// An execution normally kills, so this also clears `alive` — the
    /// storyteller can revive afterwards to model a prevented execution.
    /// Only one execution should happen per Day; that limit is left to
    /// storyteller judgement.
    pub fn execute(&mut self, seat: usize) {
        let name = self.seat_name(seat);
        if let Some(s) = self.seats.get_mut(seat) {
            s.executed = true;
            s.alive = false;
        }
        if self.on_block == Some(seat) {
            self.on_block = None;
        }
        self.log(format!("{name} was executed."));
    }
}
