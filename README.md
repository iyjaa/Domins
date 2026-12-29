# Domins

![Rust](https://img.shields.io/badge/built_with-Rust-orange)
![Status](https://img.shields.io/badge/status-experimental-yellow)
![License](https://img.shields.io/badge/license-Apache--2.0-blue)
[![crates.io](https://img.shields.io/crates/v/domins.svg)](https://crates.io/crates/domins)
[![docs.rs](https://docs.rs/domins/badge.svg)](https://docs.rs/domins)

Domins is a terminal sandbox written in Rust for researching gaple and experimenting with move policies. It uses pure computation, no LLM.

With it you can compare policies head-to-head, simulate rounds, and inspect the estimated win chance behind each possible move. It assumes you already know basic gaple rules and strategy.

<p align="center">
  <img src="docs/tui.png" alt="Domins full-screen interface showing the board, win chance, unplayed tile counts, and move log" width="360">
</p>

*The full-screen interface (`domins play --tui`) running on Android.*

## Purpose

This project is **for experimentation and entertainment only**. It is not meant to be used as a cheat. Don't use it in a game without the other players knowing, and never for gambling.

## Features

- Solo and duo modes
- Standard rules and **spilang** (the first round opens with 0-0, later rounds with a double)
- Tile recommendations and live win chance
- Tracking of unplayed tiles, plus undo
- Head-to-head policy comparison (`domins versus`), with CSV export
- Bot-vs-bot simulator with reproducible seeds
- English and Indonesian
- Full-screen terminal interface (`domins play --tui`)
- Statistics behind each recommendation (`--explain`)

## Installation

```bash
curl -fsSL https://raw.githubusercontent.com/iyjaa/Domins/master/install.sh | sh
```
or via cargo
```bash
cargo install domins
```

Supported: Linux and Alpine (x86_64, aarch64), macOS (Intel, or Apple Silicon through Rosetta), and Termux (aarch64). Windows is not supported yet.

The binary is installed to `~/.local/bin`. To choose another folder, for example on Termux:

```bash
curl -fsSL https://raw.githubusercontent.com/iyjaa/Domins/master/install.sh | DOMINS_INSTALL_DIR="$PREFIX/bin" sh
```

Then start a game:

```bash
domins play
```

See [PLAY.md](PLAY.md) for all commands. In both interfaces you type tiles and commands; there is no arrow-key navigation.

## Building from Source

Requires Rust 1.85 or newer.

```bash
cargo build --release
./target/release/domins play
```

## Sample Output

Shortened; the numbers vary between runs.

```text
Recommended: 3-3 (left), win chance 51%
  3-3 left   51%
  2-2 left   51%
  1-1 left   49%
(2267 simulations) Type 'r' to play the recommendation.
```

## How the Engine Works

1. It tracks your hand, the tiles played, and who passed.
2. Passes reveal which numbers a player doesn't have.
3. With no legal tile you pass; with only one, it is chosen right away.
4. Otherwise it samples many possible "worlds" (ways the unseen tiles could be split among the other players).
5. It plays each of your options to the end of the round in those worlds, then ranks them by estimated win chance. By default it stops after about 1 second or 20,000 worlds.

Inside those simulated rounds, moves are chosen by a **policy**:

- **Greedy**: always plays the highest-pip tile.
- **Random**: any legal move, used as a baseline.
- **LockAware**: starts from Greedy, but also keeps its own tiles playable, keeps the partner's numbers open, presses numbers opponents passed on, and weighs whether blocking the board helps or hurts.

### Why the engine is not complete yet

There are **only two real strategies, Greedy and LockAware** (`random` is a baseline). LockAware has basic teamwork, but it follows fixed rules: it does not plan ahead with a partner or learn how real players behave.

## Reproducing the Benchmark

```bash
domins sim -m duo -g 10000 -w 100 --rule double --seed 1
```

## Comparing Policies

```bash
domins versus -a lock-aware -b greedy -g 10000 --seed 1
```

Both policies play directly, without the engine. Every deal is played twice with seats swapped, so neither side gets better cards. The result applies only to the rules, mode, and opponents tested.

### Results

10,000 deals, each played twice with seats swapped, `free` rule, seed 1. The number is the win share of the first policy; standard error is about 0.3 points.

| Matchup | Duo | Solo |
|---|---|---|
| LockAware vs Greedy | 57.6% | 55.7% |
| LockAware vs Random | 60.6% | 59.9% |
| Greedy vs Random | 52.6% | 52.6% |

```bash
domins versus -a lock-aware -b greedy -g 10000 -m duo --seed 1
```

## Adding a Policy

1. Create a file in `src/engines/policy/` with a type that implements the `Policy` trait (`name` and `choose`).
2. Declare the module in `policy/mod.rs` and add the type to `POLICIES`.
3. Run `cargo test`, then compare it:

```bash
domins versus -a your-policy -b lock-aware --seed 1
```

In `sim`, `--engine-policy` is only how the engine models players. A policy only sees its own hand and public information.

## Strengths

- No LLM; the logic can be read in the source
- Uses pass information, with basic teamwork in duo mode
- In a duo simulation against Greedy bots (10,000 rounds, 100 worlds), Domins won 63.5% vs 50.0% for a regular bot (seed 1)
- Runs on a phone

## Weaknesses

- Only two simple rule-based strategies
- The edge is much smaller against stronger bots: about 5 points against LockAware (15,000 rounds, 50 worlds)
- Opponent hands are estimates, not knowledge
- Simulation results may not hold against humans; real-game testing is very limited
- Every move and pass must be typed manually
- Runs in a terminal only

## Contributing

Contributions are welcome, especially for:

- **Engine**: new policies or better evaluation
- **UI**: display and input
- **Language**: translations and new languages
- **Rules**: new variants, see [RULES.md](RULES.md)

Open an issue using the Rule, Language, or Engine template.

Fork the repo, create a branch, run `cargo test`, and open a pull request.

## License

Licensed under either of:
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))