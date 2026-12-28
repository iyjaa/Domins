//! Drawing: the table, statistics, log, and input line.
use super::*;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout};
use ratatui::style::{Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use std::collections::VecDeque;

impl App {
    pub(super) fn draw(&self, f: &mut Frame) {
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
pub(super) fn compact_stats(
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
pub(super) fn tr(id: &'static str, en: &'static str) -> &'static str {
    if i18n::msg().side_left == "kiri" {
        id
    } else {
        en
    }
}
