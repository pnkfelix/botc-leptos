//! Thin UI shell over `crate::game::Game`.
//!
//! Each phase is one small `#[component]`. None of them contain game logic —
//! they read `game` to render and call a `Game` method inside
//! `game.update(..)` to change anything. To follow the app, read
//! `crate::game` first, then this file top to bottom.

use leptos::prelude::*;

use crate::components::bag_builder::BagBuilder;
use crate::constraints::Constraints;
use crate::game::{Game, Phase, ROSTER};
use crate::roles::Role;

/// Ask the browser for a line of text (used for reminder tokens). Returns
/// `None` if the user cancels. Kept trivial on purpose — no extra signals.
fn prompt(message: &str) -> Option<String> {
    web_sys::window()?
        .prompt_with_message(message)
        .ok()
        .flatten()
        .filter(|s| !s.trim().is_empty())
}

/// Top-level: owns the two pieces of state and shows one phase at a time.
#[component]
pub fn GameApp() -> impl IntoView {
    // The bag (shared with the existing BagBuilder) and everything else.
    let constraints = RwSignal::new(Constraints::initial());
    let game = RwSignal::new(Game::new());

    view! {
        <div class="game">
            <header class="game-bar">
                <b>"BOTC scaffold — "</b>
                <span>{move || game.with(|g| g.phase.label())}</span>
                <button on:click=move |_| {
                    constraints.set(Constraints::initial());
                    game.set(Game::new());
                }>"Restart"</button>
            </header>

            {move || match game.with(|g| g.phase) {
                Phase::Bag => view! {
                    <BagBuilder constraints=constraints />
                    <div class="step-nav">
                        <button on:click=move |_| game.update(|g| g.goto(Phase::Players))>
                            "Choose players →"
                        </button>
                    </div>
                }.into_any(),
                Phase::Players => view! {
                    <PlayersPanel game=game />
                }.into_any(),
                Phase::Circle => view! {
                    <CirclePanel game=game />
                }.into_any(),
                Phase::Distribute => view! {
                    <DistributePanel game=game constraints=constraints />
                }.into_any(),
                Phase::Night(_) => view! {
                    <NightPanel game=game />
                }.into_any(),
                Phase::Day(_) => view! {
                    <DayPanel game=game />
                }.into_any(),
            }}

            <Log game=game />
        </div>
    }
}

/// Step 1 — pick which roster names are playing.
#[component]
fn PlayersPanel(game: RwSignal<Game>) -> impl IntoView {
    // Local selection; committed to `game` only when we leave this step.
    let chosen = RwSignal::new(Vec::<String>::new());

    let toggle = move |name: String| {
        chosen.update(|v| {
            if let Some(i) = v.iter().position(|n| n == &name) {
                v.remove(i);
            } else {
                v.push(name);
            }
        });
    };

    view! {
        <section class="panel">
            <h3>"Select players"</h3>
            <p class="hint">"Click names to seat them. Need at least 5."</p>
            <div class="chips">
                {ROSTER.iter().map(|&name| {
                    let n1 = name.to_string();
                    let n2 = name.to_string();
                    let toggle = toggle.clone();
                    view! {
                        <button
                            class=move || if chosen.with(|v| v.iter().any(|x| x == &n1)) {
                                "chip on"
                            } else {
                                "chip"
                            }
                            on:click=move |_| toggle(n2.clone())
                        >{name}</button>
                    }
                }).collect_view()}
            </div>
            <p>{move || format!("{} selected", chosen.with(|v| v.len()))}</p>
            <button
                disabled=move || chosen.with(|v| v.len()) < 5
                on:click=move |_| {
                    let names = chosen.get();
                    game.update(|g| {
                        g.set_players(names);
                        g.goto(Phase::Circle);
                    });
                }
            >"Make circle →"</button>
        </section>
    }
}

/// Step 2 — reorder seats into the desired circle.
#[component]
fn CirclePanel(game: RwSignal<Game>) -> impl IntoView {
    view! {
        <section class="panel">
            <h3>"Arrange the circle"</h3>
            <p class="hint">
                "Seat order is the circle; the last seat sits next to the first."
            </p>
            <ol class="seats">
                {move || game.with(|g| g.seats.iter().enumerate().map(|(i, s)| {
                    let name = s.name.clone();
                    view! {
                        <li>
                            <span class="seat-name">{name}</span>
                            <button on:click=move |_| game.update(|g| g.move_seat(i, -1))>"↑"</button>
                            <button on:click=move |_| game.update(|g| g.move_seat(i, 1))>"↓"</button>
                        </li>
                    }
                }).collect_view())}
            </ol>
            <button on:click=move |_| game.update(|g| g.goto(Phase::Distribute))>
                "Distribute roles →"
            </button>
        </section>
    }
}

/// Step 3 — hand each seat a role drawn from the bag.
#[component]
fn DistributePanel(game: RwSignal<Game>, constraints: RwSignal<Constraints>) -> impl IntoView {
    view! {
        <section class="panel">
            <h3>"Distribute roles from the bag"</h3>
            <p class="hint">
                "Each dropdown lists the roles whose token is in the bag "
                "(built on the Bag screen). Assign one per seat."
            </p>
            <table class="grid">
                {move || {
                    let bag = constraints.with(|c| c.in_bag_roles());
                    game.with(|g| g.seats.iter().enumerate().map(|(i, s)| {
                        let current = s.role.map(|r| r.name());
                        let bag = bag.clone();
                        view! {
                            <tr>
                                <td>{s.name.clone()}</td>
                                <td>
                                    <select on:change=move |ev| {
                                        let v = event_target_value(&ev);
                                        let role: Option<&'static dyn Role> =
                                            v.parse::<usize>().ok()
                                                .and_then(|idx| constraints.with(|c| {
                                                    c.in_bag_roles().get(idx).copied()
                                                }));
                                        game.update(|g| g.assign_role(i, role));
                                    }>
                                        <option value="">"— none —"</option>
                                        {bag.iter().enumerate().map(|(idx, r)| {
                                            let selected = current == Some(r.name());
                                            view! {
                                                <option value=idx.to_string() selected=selected>
                                                    {r.name()}
                                                </option>
                                            }
                                        }).collect_view()}
                                    </select>
                                </td>
                            </tr>
                        }
                    }).collect_view())
                }}
            </table>
            <button on:click=move |_| game.update(|g| g.advance_phase())>
                "Start Night 1 →"
            </button>
        </section>
    }
}

/// Shared seat view used by Night and Day. Shows role, life, neighbours and
/// reminder tokens, with the storyteller controls passed in as `children`-like
/// per-seat buttons via `controls`.
#[component]
fn Grimoire(game: RwSignal<Game>) -> impl IntoView {
    view! {
        <table class="grid grimoire">
            <tr>
                <th>"#"</th><th>"Player"</th><th>"Role"</th>
                <th>"State"</th><th>"Reminders"</th><th>"Actions"</th>
            </tr>
            {move || game.with(|g| {
                let len = g.seats.len();
                g.seats.iter().enumerate().map(|(i, s)| {
                    let (l, r) = g.neighbors(i);
                    let neighbours = if len > 0 {
                        format!("between {} & {}", g.seats[l].name, g.seats[r].name)
                    } else {
                        String::new()
                    };
                    let role = s.role.map(|r| r.name()).unwrap_or("—");
                    let alive = s.alive;
                    let on_block = g.on_block == Some(i);
                    let state = if !alive {
                        if s.executed { "executed" } else { "dead" }
                    } else if on_block {
                        "alive · ON BLOCK"
                    } else {
                        "alive"
                    };
                    let reminders = s.reminders.clone();
                    view! {
                        <tr class=if alive { "" } else { "dead" }>
                            <td>{i}</td>
                            <td title=neighbours>{s.name.clone()}</td>
                            <td>{role}</td>
                            <td>{state}</td>
                            <td>
                                {reminders.into_iter().enumerate().map(|(ri, txt)| {
                                    view! {
                                        <span class="rem">
                                            {txt}
                                            <button on:click=move |_| {
                                                game.update(|g| g.remove_reminder(i, ri))
                                            }>"×"</button>
                                        </span>
                                    }
                                }).collect_view()}
                            </td>
                            <td>
                                <button on:click=move |_| {
                                    game.update(|g| g.set_alive(i, !alive))
                                }>{if alive { "kill" } else { "revive" }}</button>
                                <button
                                    title="Execute (vote, Virgin, …) — distinct from a plain kill"
                                    on:click=move |_| game.update(|g| g.execute(i))
                                >"execute"</button>
                                <button on:click=move |_| {
                                    if let Some(t) = prompt("Reminder token text:") {
                                        game.update(|g| g.add_reminder(i, t));
                                    }
                                }>"+ reminder"</button>
                            </td>
                        </tr>
                    }
                }).collect_view()
            })}
        </table>
    }
}

/// Night phase — storyteller wakes players, applies effects via the grimoire
/// controls, then advances to Day.
#[component]
fn NightPanel(game: RwSignal<Game>) -> impl IntoView {
    view! {
        <section class="panel">
            <h3>{move || game.with(|g| g.phase.label())}</h3>
            <p class="hint">
                "Storyteller → player actions: kill/revive and drop reminder "
                "tokens. (Player → player interactions are out of scope.)"
            </p>
            <Grimoire game=game />
            <button on:click=move |_| game.update(|g| g.advance_phase())>
                "Open eyes — go to Day →"
            </button>
        </section>
    }
}

/// Day phase — public grimoire, plus one nomination → vote → execution at a
/// time, then advance to the next Night.
#[component]
fn DayPanel(game: RwSignal<Game>) -> impl IntoView {
    // Form state for opening a nomination.
    let nominator = RwSignal::new(0usize);
    let nominee = RwSignal::new(0usize);

    view! {
        <section class="panel">
            <h3>{move || game.with(|g| g.phase.label())}</h3>
            <p class="hint">
                {move || game.with(|g| match g.on_block {
                    Some(i) => format!(
                        "On the block: {} — use that seat's “execute” to carry it out.",
                        g.seats[i].name,
                    ),
                    None => "Nobody is on the block.".to_string(),
                })}
            </p>
            <Grimoire game=game />

            <div class="vote-box">
                {move || {
                    if game.with(|g| g.nomination.is_some()) {
                        view! { <VoteTally game=game /> }.into_any()
                    } else {
                        // Nomination form: pick nominator + nominee by seat #.
                        let opts = move || game.with(|g| {
                            g.seats.iter().enumerate()
                                .map(|(i, s)| view! {
                                    <option value=i.to_string()>
                                        {format!("{}: {}", i, s.name)}
                                    </option>
                                }).collect_view()
                        });
                        view! {
                            <div class="nominate">
                                "Nominator "
                                <select on:change=move |ev| {
                                    if let Ok(v) = event_target_value(&ev).parse() {
                                        nominator.set(v);
                                    }
                                }>{opts()}</select>
                                " nominates "
                                <select on:change=move |ev| {
                                    if let Ok(v) = event_target_value(&ev).parse() {
                                        nominee.set(v);
                                    }
                                }>{opts()}</select>
                                <button on:click=move |_| {
                                    let (a, b) = (nominator.get(), nominee.get());
                                    game.update(|g| g.open_nomination(a, b));
                                }>"Nominate"</button>
                            </div>
                        }.into_any()
                    }
                }}
            </div>

            <button on:click=move |_| game.update(|g| g.advance_phase())>
                "End day — go to Night →"
            </button>
        </section>
    }
}

/// The live vote tally for the open nomination.
#[component]
fn VoteTally(game: RwSignal<Game>) -> impl IntoView {
    view! {
        <div class="tally">
            <p>{move || game.with(|g| {
                let n = g.nomination.as_ref().unwrap();
                format!(
                    "{} on the block (nominated by {}). {} / {} votes (need {}).",
                    g.seats[n.nominee].name,
                    g.seats[n.nominator].name,
                    n.votes.len(),
                    g.alive_count(),
                    g.votes_needed(),
                )
            })}</p>
            <div class="chips">
                {move || game.with(|g| {
                    let yes: Vec<usize> = g.nomination
                        .as_ref().map(|n| n.votes.clone()).unwrap_or_default();
                    g.seats.iter().enumerate()
                        .filter(|(_, s)| s.alive)
                        .map(|(i, s)| {
                            let on = yes.contains(&i);
                            let name = s.name.clone();
                            view! {
                                <button
                                    class=if on { "chip on" } else { "chip" }
                                    on:click=move |_| game.update(|g| g.toggle_vote(i))
                                >{name}</button>
                            }
                        }).collect_view()
                })}
            </div>
            <button
                title="A successful vote only puts them up for execution"
                on:click=move |_| game.update(|g| g.resolve_nomination(true))
            >"Put on the block"</button>
            <button on:click=move |_| game.update(|g| g.resolve_nomination(false))>
                "Close (block unchanged)"
            </button>
        </div>
    }
}

/// The running log — the simplest possible record of what happened.
#[component]
fn Log(game: RwSignal<Game>) -> impl IntoView {
    view! {
        <details class="log">
            <summary>"Game log"</summary>
            <ol>
                {move || game.with(|g| {
                    g.log.iter().map(|l| view! { <li>{l.clone()}</li> }).collect_view()
                })}
            </ol>
        </details>
    }
}
