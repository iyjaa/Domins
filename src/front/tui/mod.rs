//! Full-screen interface: table, info, message log, and input line.
use crate::board::Side;
use crate::endgame;
use crate::engine::{Advice, Budget, Engine, Scored};
use crate::flow::{
    Opener, Tone, chance_tone, my_pips, next_to_ask, opener, possible_winners, resolve_play,
    verdict_message,
};
use crate::front::POLICY;
use crate::i18n::{self, fill};
use crate::input::{Command, parse_command, parse_tiles};
use crate::knowledge::Knowledge;
use crate::live_chance::current_chance;
use crate::mode::{Finish, Mode};
use crate::moves::Action;
use crate::player::Player;
use crate::result::parse_remaining;
use crate::rng::time_seed;
use crate::round::advice_to_action;
use crate::rules::{OpeningRule, Variant};
use crate::state::GameState;
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::style::Color;

mod view;
use view::{compact_stats, tr};

struct App {
    mode: Mode,
    variant: Variant,
    first_arg: Option<Player>,
    round: u32,
    winners: Vec<Player>,
    hand: Vec<crate::tile::Tile>,
    state: Option<GameState>,
    /// A tile that fits both ends, waiting for the number to attach to.
    pending: Option<crate::tile::Tile>,
    /// Remaining pips collected when the board is blocked.
    pips: [u32; 4],
    asking: Option<Player>,
    done: bool,
    engine: Engine,
    chance: String,
    chance_color: Color,
    hint: String,
    /// Statistics for the current recommendation.
    details: Vec<String>,
    log: Vec<(Color, String)>,
    input: String,
}

pub fn run(mode: Mode, variant: Variant, first: Option<Player>) -> std::io::Result<()> {
    let mut app = App {
        mode,
        variant,
        first_arg: first,
        round: 1,
        winners: Vec::new(),
        hand: Vec::new(),
        state: None,
        pending: None,
        pips: [0; 4],
        asking: None,
        done: false,
        engine: Engine::new(mode, Budget::default(), time_seed()).with_policy(POLICY),
        chance: String::new(),
        chance_color: Color::Green,
        hint: String::new(),
        details: Vec::new(),
        log: Vec::new(),
        input: String::new(),
    };
    let mut terminal = ratatui::init();
    let result = app.main_loop(&mut terminal);
    ratatui::restore();
    result
}

impl App {
    fn main_loop(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        loop {
            terminal.draw(|f| self.draw(f))?;
            let Event::Key(key) = event::read()? else {
                continue; // A resize only needs a redraw.
            };
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Esc => return Ok(()),
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    return Ok(());
                }
                KeyCode::Char(c) => self.input.push(c),
                KeyCode::Backspace => {
                    self.input.pop();
                }
                KeyCode::Enter => {
                    let line = std::mem::take(&mut self.input);
                    if !self.submit(line.trim()) {
                        return Ok(());
                    }
                }
                _ => {}
            }
        }
    }

    /// Handles one input line. Returns false to quit.
    fn submit(&mut self, line: &str) -> bool {
        if matches!(line, "q" | "quit" | "exit" | "keluar") {
            return false;
        }
        if self.done {
            // Enter starts the next round.
            self.round += 1;
            self.state = None;
            self.hand.clear();
            self.done = false;
            self.chance.clear();
            self.hint.clear();
        } else if let Some(tile) = self.pending {
            self.attach(tile, line);
        } else if line.is_empty() {
            // Entering the opponents' tiles is optional.
            if self.asking.is_some() {
                self.asking = None;
                self.done = true;
                self.log
                    .push((Color::Yellow, i18n::msg().result_not_calculated.to_string()));
            }
        } else if self.state.is_none() {
            self.setup(line);
        } else if let Some(player) = self.asking {
            self.remaining(player, line);
        } else {
            self.command(line);
        }
        true
    }

    fn setup(&mut self, line: &str) {
        let rule = self.variant.opening_rule(self.round);
        let first = if self.hand.is_empty() {
            let checked = parse_tiles(line).and_then(|t| GameState::new(&t, Player::ME).map(|_| t));
            match checked {
                Ok(tiles) => self.hand = tiles,
                Err(e) => return self.log.push((Color::Red, e)),
            }
            match opener(rule, &self.hand, self.round, self.first_arg, &self.winners) {
                Opener::Known(p) => Some(p),
                Opener::Ask(_) => None,
            }
        } else {
            match line.parse::<Player>() {
                Ok(p) if allowed_to_open(rule, self.round, &self.winners, p) => Some(p),
                Ok(_) => {
                    self.log
                        .push((Color::Red, i18n::msg().err_not_a_winner.to_string()));
                    return;
                }
                Err(e) => return self.log.push((Color::Red, e)),
            }
        };
        let Some(first) = first else { return };
        match GameState::new(&self.hand, first) {
            Ok(s) => {
                self.state = Some(s.with_rule(rule));
                self.refresh();
            }
            Err(e) => self.log.push((Color::Red, e)),
        }
    }

    fn command(&mut self, line: &str) {
        if line == "x" {
            crate::explain::set_enabled(!crate::explain::enabled());
            return;
        }
        let Some(state) = self.state.as_mut() else {
            return;
        };
        let mine = state.current_player() == Player::ME;
        let action = match parse_command(line) {
            Err(e) => return self.log.push((Color::Red, e)),
            Ok(Command::Play(tile, side)) => match resolve_play(state, tile, side) {
                Some(a) => a,
                None => {
                    self.pending = Some(tile);
                    return;
                }
            },
            Ok(Command::Pass) => Action::Pass,
            Ok(Command::Recommend) if !mine => {
                return self
                    .log
                    .push((Color::Red, i18n::msg().recommend_only_on_turn.to_string()));
            }
            Ok(Command::Recommend) => {
                let advice = self.engine.advise(state);
                match advice.map(|a| advice_to_action(&a)) {
                    Ok(Some(a)) => a,
                    Ok(None) => {
                        return self
                            .log
                            .push((Color::Red, i18n::msg().no_recommendation.to_string()));
                    }
                    Err(e) => return self.log.push((Color::Red, e)),
                }
            }
            Ok(Command::Undo) => {
                match state.undo() {
                    Some(m) => {
                        let text = fill(i18n::msg().undo_move, &[&m.describe(self.mode)]);
                        self.log.push((Color::Yellow, text));
                    }
                    None => self.log.push((Color::Red, i18n::msg().no_undo.to_string())),
                }
                return self.refresh();
            }
            Ok(Command::Unseen) => {
                let k = Knowledge::from_state(state);
                return self.log.push((Color::Cyan, join(k.unseen())));
            }
            Ok(Command::UnseenNumber(n)) => {
                let k = Knowledge::from_state(state);
                let text = format!("{n}: {}", join(&k.unseen_with(n)));
                return self.log.push((Color::Cyan, text));
            }
            Ok(Command::Status) => {
                let k = Knowledge::from_state(state);
                for p in Player::all().into_iter().filter(|&p| p != Player::ME) {
                    let text = fill(
                        i18n::msg().player_status,
                        &[
                            &self.mode.label(p),
                            &k.remaining(p).to_string(),
                            &join(&k.lacking_numbers(p)),
                        ],
                    );
                    self.log.push((Color::Cyan, text));
                }
                return;
            }
            Ok(Command::Help) => {
                return self
                    .log
                    .push((Color::Cyan, "34 [ki|ka] p r u s b 3b x q".into()));
            }
            Ok(Command::Quit) => return,
        };
        self.play(action);
    }

    fn play(&mut self, action: Action) {
        let Some(state) = self.state.as_mut() else {
            return;
        };
        match state.apply(action) {
            Ok(m) => {
                let who = self.mode.label(m.player);
                let what = match m.action {
                    Action::Play(tile, _) => tile.to_string(),
                    Action::Pass => "pass".to_string(),
                };
                let ends = state.board().ends().map_or(String::new(), |(l, r)| {
                    format!(" → {} {l} · {r}", tr("ujung", "ends"))
                });
                self.log
                    .push((Color::Green, format!("OK: {who} {what}{ends}")));
                self.refresh();
            }
            Err(e) => self.log.push((Color::Red, e)),
        }
    }

    /// Answers "which number?" for a tile that fits both ends.
    fn attach(&mut self, tile: crate::tile::Tile, line: &str) {
        let Some((l, r)) = self.state.as_ref().and_then(|s| s.board().ends()) else {
            return;
        };
        let side = match line.parse::<u8>() {
            Ok(n) if n == l => Side::Left,
            Ok(n) if n == r => Side::Right,
            _ => {
                if line.is_empty() {
                    self.pending = None;
                } else {
                    let text = format!("{} {l} / {r}", tr("Ketik", "Type"));
                    self.log.push((Color::Red, text));
                }
                return;
            }
        };
        self.pending = None;
        self.play(Action::Play(tile, side));
    }

    /// Recomputes the win chance and hint, or closes the round.
    fn refresh(&mut self) {
        let Some(state) = self.state.as_ref() else {
            return;
        };
        self.hint.clear();
        self.details.clear();
        self.asking = None;
        if state.is_over() {
            if let Some(w) = state.emptied_by() {
                return self.finish(Finish::Emptied(w));
            }
            self.log
                .push((Color::Yellow, i18n::msg().result_blocked.to_string()));
            self.pips = [0; 4];
            self.pips[0] = my_pips(state);
            // Estimate the result, so the opponents' tiles can be skipped.
            self.chance.clear();
            let analysis = endgame::analyze(state, self.mode, 3000, time_seed());
            let (tone, text) = verdict_message(analysis.verdict);
            self.log.push((color(tone), text));
            // Kept if the opponents' tiles are skipped.
            self.winners = possible_winners(analysis.verdict, self.mode);
            return self.ask_after(Player::ME);
        }
        let m = i18n::msg();
        self.chance = match current_chance(state, self.mode, POLICY, 1000, time_seed()) {
            Some(c) => {
                self.chance_color = color(chance_tone(c.value, c.error, self.mode));
                let text = fill(m.win_chance, &[&format!("{:.0}", c.value * 100.0)]);
                format!("{text} (+-{:.0})", c.error * 100.0)
            }
            None => m.chance_unavailable.to_string(),
        };
        if state.current_player() != Player::ME {
            return;
        }
        let target = |side: Side| {
            state.board().ends().map_or(String::new(), |(l, r)| {
                let n = if side == Side::Left { l } else { r };
                format!(" → {} {n}", tr("panjat", "attach to"))
            })
        };
        let advice = self.engine.advise(state);
        if let Ok(Advice::Ranked { options, worlds }) = &advice {
            self.details = compact_stats(options, *worlds, target);
        }
        self.hint = match advice {
            Ok(Advice::MustPass) => m.no_matching_tile_hint.to_string(),
            Ok(Advice::OnlyMove(t, s)) => {
                format!("{}: {t}{}", tr("Satu-satunya", "Only move"), target(s))
            }
            Ok(Advice::Ranked { options, .. }) => options.first().map_or(String::new(), |o| {
                format!(
                    "{}: {}{} ({:.0}%) · r",
                    tr("Saran", "Best"),
                    o.tile,
                    target(o.side),
                    o.score * 100.0
                )
            }),
            Err(e) => e,
        };
    }

    /// Asks the next player after `from` who still holds tiles, or finishes.
    fn ask_after(&mut self, from: Player) {
        let Some(state) = self.state.as_ref() else {
            return;
        };
        let k = Knowledge::from_state(state);
        self.asking = next_to_ask(&k, from);
        if self.asking.is_none() {
            self.finish(Finish::Blocked { pips: self.pips });
        }
    }

    fn remaining(&mut self, player: Player, line: &str) {
        let Some(state) = self.state.as_ref() else {
            return;
        };
        let k = Knowledge::from_state(state);
        match parse_remaining(line, &k, k.remaining(player)) {
            Ok(total) => {
                self.pips[player.index()] = total;
                self.ask_after(player);
            }
            Err(e) => self.log.push((Color::Red, e)),
        }
    }

    fn finish(&mut self, finish: Finish) {
        self.winners = self.mode.winners(finish);
        let names: Vec<String> = self.winners.iter().map(|&p| self.mode.label(p)).collect();
        self.log.push((
            Color::Yellow,
            fill(i18n::msg().result_winners, &[&names.join(" & ")]),
        ));
        self.asking = None;
        self.chance.clear();
        self.done = true;
    }

    fn prompt(&self) -> String {
        let m = i18n::msg();
        let Some(state) = self.state.as_ref() else {
            return match (self.hand.is_empty(), self.mode) {
                (true, _) => m.prompt_hand.to_string(),
                (false, Mode::Duo) => m.prompt_first_duo.to_string(),
                (false, Mode::Solo) => m.prompt_first_solo.to_string(),
            };
        };
        if self.done {
            return "Enter / q".to_string();
        }
        if let (Some(tile), Some((l, r))) = (self.pending, state.board().ends()) {
            let ask = tr("panjat angka mana?", "attach to which number?");
            return format!("{tile}: {ask} {l} / {r}");
        }
        match self.asking {
            Some(p) => {
                let n = Knowledge::from_state(state).remaining(p);
                let ask = fill(m.prompt_remaining, &[&self.mode.label(p), &n.to_string()]);
                format!("Enter = skip · {ask}")
            }
            None => fill(m.prompt_turn, &[&self.mode.label(state.current_player())]),
        }
    }

    fn shows_details(&self) -> bool {
        crate::explain::enabled() && !self.details.is_empty()
    }
}

/// Whether `p` may open this round (the hand itself is not at issue here).
fn allowed_to_open(rule: OpeningRule, round: u32, winners: &[Player], p: Player) -> bool {
    match opener(rule, &[], round, None, winners) {
        Opener::Known(w) => w == p,
        Opener::Ask(allowed) => allowed.contains(&p),
    }
}

fn color(tone: Tone) -> Color {
    match tone {
        Tone::Good => Color::Green,
        Tone::Even => Color::Yellow,
        Tone::Bad => Color::Red,
    }
}

fn join<T: ToString>(items: &[T]) -> String {
    crate::display::join(items, " ")
}
