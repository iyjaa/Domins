//! Full-screen interface: table, info, message log, and input line.
use crate::board::Side;
use crate::endgame::{self, Verdict};
use crate::engine::{Advice, Budget, Engine, Scored};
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
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::layout::{Alignment, Constraint, Layout};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::{DefaultTerminal, Frame};
use std::collections::VecDeque;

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
            match rule {
                OpeningRule::MustPlay(t) if self.hand.contains(&t) => Some(Player::ME),
                _ => self.first_arg,
            }
        } else {
            match line.parse::<Player>() {
                Ok(p) => Some(p),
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
            Ok(Command::Play(tile, side)) => {
                let sides = state.board().legal_sides(tile);
                match side {
                    Some(s) => Action::Play(tile, s),
                    // Equal ends give the same result on either side.
                    None if sides.len() == 2
                        && state.board().ends().is_some_and(|(l, r)| l != r) =>
                    {
                        self.pending = Some(tile);
                        return;
                    }
                    None => Action::Play(tile, sides.first().copied().unwrap_or(Side::Left)),
                }
            }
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
            self.pips[0] = state.my_hand().iter().map(|t| t.pips() as u32).sum();
            // Estimate the result, so the opponents' tiles can be skipped.
            let m = i18n::msg();
            self.chance.clear();
            let verdict = match endgame::analyze(state, self.mode, 3000, time_seed()).verdict {
                Verdict::SureWin => (Color::Green, m.result_sure_win.to_string()),
                Verdict::SureLoss => (Color::Red, m.result_sure_loss.to_string()),
                Verdict::Chance(c) => (
                    Color::Yellow,
                    fill(m.result_chance, &[&format!("{:.0}", c * 100.0)]),
                ),
                Verdict::Unknown => (Color::Red, m.result_unknown.to_string()),
            };
            self.log.push(verdict);
            return self.ask_after(Player::ME);
        }
        let m = i18n::msg();
        self.chance = match current_chance(state, self.mode, POLICY, 1000, time_seed()) {
            Some(c) => {
                // Same thresholds as the classic interface: compare with an even chance.
                let even = if self.mode == Mode::Duo { 0.5 } else { 0.25 };
                self.chance_color = if c.value > even + c.error {
                    Color::Green
                } else if c.value < even - c.error {
                    Color::Red
                } else {
                    Color::Yellow
                };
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
        self.asking = Player::all()
            .into_iter()
            .find(|&p| p.index() > from.index() && k.remaining(p) > 0);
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

    fn draw(&self, f: &mut Frame) {
        let [table, info, log, input] = Layout::vertical([
            Constraint::Min(4),
            Constraint::Length(if self.shows_details() { 5 } else { 4 }),
            Constraint::Length(3),
            Constraint::Length(3),
        ])
        .areas(f.area());

        let (row, unseen, mine) = match self.state.as_ref() {
            Some(s) => {
                let k = Knowledge::from_state(s);
                let counts: Vec<String> = (0..=6u8)
                    .map(|n| format!("{n}:{}", k.unseen_with(n).len()))
                    .collect();
                (chain(s), counts.join(" "), s.my_hand())
            }
            None => (Vec::new(), String::new(), self.hand.clone()),
        };
        let title = format!(" Domins · {} {} ", i18n::msg().round_title, self.round);
        let ends = self
            .state
            .as_ref()
            .and_then(|s| s.board().ends())
            .map_or(String::new(), |(l, r)| {
                format!(" {}: {l} · {r} ", tr("Ujung", "Ends"))
            });
        let block = Block::bordered()
            .title(title.bold())
            .title_bottom(Line::from(ends).bold().centered())
            .border_style(Style::new().fg(Color::Cyan));
        let inner = block.inner(table);
        let mut lines = snake(&row, inner.width.saturating_sub(2));
        // Center vertically; on a very short screen keep the newest rows.
        let spare = inner.height.saturating_sub(lines.len() as u16) / 2;
        let skip = lines.len().saturating_sub(inner.height as usize);
        lines.drain(..skip);
        for _ in 0..spare {
            lines.insert(0, Line::default());
        }
        f.render_widget(
            Paragraph::new(lines)
                .alignment(Alignment::Center)
                .block(block),
            table,
        );
        let mut text = vec![
            Line::from(self.chance.as_str())
                .fg(self.chance_color)
                .bold(),
            Line::from(unseen).fg(Color::Cyan),
            hand_line(&mine),
        ];
        if self.shows_details() {
            text.extend(self.details.iter().map(|d| Line::from(d.as_str())));
        } else {
            text.push(Line::from(self.hint.as_str()).fg(Color::Yellow));
        }
        f.render_widget(Paragraph::new(text), info);
        // Newest messages stay visible.
        let start = self.log.len().saturating_sub(2);
        f.render_widget(
            Paragraph::new(
                self.log[start..]
                    .iter()
                    .map(|(color, text)| Line::from(text.as_str()).fg(*color))
                    .collect::<Vec<_>>(),
            )
            .wrap(Wrap { trim: true })
            .block(Block::new().borders(Borders::TOP).title(" Log ")),
            log,
        );
        f.render_widget(
            Paragraph::new(format!("> {}_", self.input)).block(
                Block::bordered()
                    .title(self.prompt().bold())
                    .border_style(Style::new().fg(Color::Green)),
            ),
            input,
        );
    }
}

/// One short line per move, so the table keeps its space.
fn compact_stats(
    options: &[Scored],
    worlds: usize,
    target: impl Fn(Side) -> String,
) -> Vec<String> {
    let lines = options.iter().take(2).enumerate().map(|(i, o)| {
        let last = if i == 0 {
            format!("N={worlds}")
        } else {
            let gap = options[0].score - o.score;
            if gap <= options[0].std_error.hypot(o.std_error) {
                tr("setara", "equal").to_string()
            } else {
                format!("-{:.1}", gap * 100.0)
            }
        };
        format!(
            "{}{} {:.0}% · pass {:.0} · {} {:.0} · {last}",
            o.tile,
            target(o.side).replace(tr(" → panjat ", " → attach to "), "→"),
            o.score * 100.0,
            o.next_pass_rate * 100.0,
            tr("kunci", "lock"),
            o.locked_rate * 100.0,
        )
    });
    lines.collect()
}

fn join<T: ToString>(items: &[T]) -> String {
    crate::display::join(items, " ")
}

/// Tiles on the table from left to right, turned so touching numbers match.
fn chain(state: &GameState) -> Vec<(u8, u8)> {
    let mut row: VecDeque<(u8, u8)> = VecDeque::new();
    for m in state.history() {
        let Action::Play(tile, side) = m.action else {
            continue;
        };
        let text = tile.to_string();
        let mut digits = text.bytes().filter(u8::is_ascii_digit).map(|b| b - b'0');
        let (Some(a), Some(b)) = (digits.next(), digits.next()) else {
            continue;
        };
        match side {
            _ if row.is_empty() => row.push_back((a, b)),
            Side::Left => {
                let end = row[0].0;
                row.push_front(if b == end { (a, b) } else { (b, a) });
            }
            Side::Right => {
                let end = row[row.len() - 1].1;
                row.push_back(if a == end { (a, b) } else { (b, a) });
            }
        }
    }
    row.into_iter().collect()
}

/// Like real gaple tiles, 1 and 4 are red.
fn number(n: u8) -> Span<'static> {
    let color = if n == 1 || n == 4 {
        Color::Red
    } else {
        Color::White
    };
    Span::from(n.to_string()).fg(color).bold()
}

fn frame(text: &'static str) -> Span<'static> {
    Span::from(text).fg(Color::Green)
}

/// One tile as three lines. A double stands upright, other tiles lie flat.
fn tile_art(a: u8, b: u8) -> [Vec<Span<'static>>; 3] {
    if a == b {
        [
            vec![frame("┌"), number(a), frame("┐")],
            vec![frame("├─┤")],
            vec![frame("└"), number(b), frame("┘")],
        ]
    } else {
        [
            vec![Span::from("     ")],
            vec![frame("["), number(a), frame("|"), number(b), frame("]")],
            vec![Span::from("     ")],
        ]
    }
}

fn tile_width(a: u8, b: u8) -> usize {
    if a == b { 3 } else { 5 }
}

/// Lays the chain out as one connected path: right, down, left, down, and so on.
fn snake(row: &[(u8, u8)], width: u16) -> Vec<Line<'static>> {
    // Two columns on each side are kept for the turns.
    let width = usize::from(width).saturating_sub(4).max(5);
    let mut rows: Vec<Vec<(u8, u8)>> = Vec::new();
    let mut used = width;
    for &(a, b) in row {
        if used + tile_width(a, b) > width {
            rows.push(Vec::new());
            used = 0;
        }
        used += tile_width(a, b);
        if let Some(last) = rows.last_mut() {
            last.push((a, b));
        }
    }
    let mut lines = Vec::new();
    for (n, part) in rows.iter().enumerate() {
        let leftward = n % 2 == 1;
        let turns = n + 1 < rows.len();
        let mut tiles = part.clone();
        if leftward {
            // A leftward row is mirrored so touching numbers stay together.
            tiles = tiles.iter().rev().map(|&(a, b)| (b, a)).collect();
        }
        let gap = width - tiles.iter().map(|&(a, b)| tile_width(a, b)).sum::<usize>();
        let mut art: [Vec<Span>; 3] = Default::default();
        for (a, b) in tiles {
            for (line, piece) in art.iter_mut().zip(tile_art(a, b)) {
                line.extend(piece);
            }
        }
        // Top, middle, and bottom pieces of the left and right turn columns.
        let left = match (leftward, n > 0, turns) {
            (false, true, _) => ["│ ", "└─", "  "],
            (true, _, true) => ["  ", "┌─", "│ "],
            _ => ["  "; 3],
        };
        let right = match (leftward, turns) {
            (true, _) => [" │", "─┘", "  "],
            (false, true) => ["  ", "─┐", " │"],
            _ => ["  "; 3],
        };
        for (i, mut spans) in art.into_iter().enumerate() {
            let fill = if i == 1 && turns { "─" } else { " " };
            let pad = Span::from(fill.repeat(gap)).fg(Color::Cyan);
            if leftward {
                spans.insert(0, pad);
            } else {
                spans.push(pad);
            }
            spans.insert(0, Span::from(left[i]).fg(Color::Cyan));
            spans.push(Span::from(right[i]).fg(Color::Cyan));
            lines.push(Line::from(spans));
        }
    }
    lines
}

/// My hand on one line, with the same number colors as the table.
fn hand_line(tiles: &[crate::tile::Tile]) -> Line<'static> {
    let mut spans = vec![Span::from(tr("Batu: ", "Hand: "))];
    for tile in tiles {
        let text = tile.to_string();
        let mut digits = text.bytes().filter(u8::is_ascii_digit).map(|b| b - b'0');
        if let (Some(a), Some(b)) = (digits.next(), digits.next()) {
            spans.extend([number(a), frame("-"), number(b), Span::from("  ")]);
        }
    }
    Line::from(spans)
}

/// Short texts that only this screen needs, in the two supported languages.
fn tr(id: &'static str, en: &'static str) -> &'static str {
    if i18n::msg().side_left == "kiri" {
        id
    } else {
        en
    }
}
