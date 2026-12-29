How Domins is organised, and how to get a change merged.

# Layout

| Folder | Contents |
|---|---|
| `src/plays` | Rules of the game: tiles, board, turns, validation |
| `src/engines` | Policies, recommendations, simulation, head-to-head |
| `src/analyzing` | What can be inferred about hidden tiles |
| `src/front` | Line and full-screen interfaces |
| `src/cli.rs`, `src/i18n.rs` | Command-line options and translated text |

A move typed by a user goes through `front::input` (parse), `front::flow`
(decide what it means), and [`GameState::apply`](crate::state::GameState::apply)
(validate and record).

# Follow one move through the code

Take the line `05 l`, typed during P2's turn.

1. `front::input::parse_command` turns the text into a command: play 0-5, left.
2. `front::flow::interpret` decides what to do with it. If a tile fits both
   ends and no side was given, the interface asks.
3. [`GameState::apply`](crate::state::GameState::apply) checks the move. A
   refused move leaves the state unchanged.
4. The interface shows the board and asks
   [`live_chance`](crate::live_chance) for a new estimate.
5. On your turn, [`Engine::advise`](crate::engine::Engine::advise) ranks your
   moves.

Only step 3 changes the state. Undo removes the last entry from the history,
and everything else is derived from that history again.

# Ideas that are kept on purpose

- **No hidden information.** A policy gets a [`View`](crate::bot::View), which
  cannot reach other hands. Keep new accessors public information only.
- **Repeatable runs.** Random choices come from [`Rng`](crate::rng::Rng) with
  a seed. Do not add another source of randomness to simulations.
- **Refuse impossible input.** New rules must work with the checks in
  `GameState::apply`.
- **Two languages.** Text shown to players belongs in `i18n.rs`.

# Where tests live

Unit tests sit at the bottom of each file. Command-line tests are in
`tests/cli.rs`. The examples in these docs are tests too.

```text
cargo test                       # everything
cargo test policy                # tests with "policy" in their name
cargo doc --no-deps              # build these pages
```

# Add a built-in policy

1. Create a file in `src/engines/policy/` with a type implementing
   [`Policy`](crate::policy::Policy).
2. Declare the module in `policy/mod.rs` and add the type to
   [`POLICIES`](crate::policy::POLICIES). The command line picks it up.
3. Run `cargo test`. Registered policies are checked for unique names and
   legal moves.
4. Compare it: `domins versus -a your-policy -b lock-aware --seed 1`.

# Add a rule

1. Describe it in `RULES.md`.
2. Add it to `src/plays/rules.rs` ([`Variant`](crate::rules::Variant), and
   [`OpeningRule`](crate::rules::OpeningRule) if needed).
3. Register it in `src/cli.rs` (`VariantArg`).
4. Add messages in **both** languages in `src/i18n.rs`.
5. Write tests. Use positions that can happen in a real game, because
   impossible ones are rejected.

# Before opening a pull request

```text
cargo fmt
cargo clippy --all-targets
cargo test --locked
```

In the pull request, say what changed and why. For a policy, include the
`versus` command, seed, and result.

# Releasing (maintainers)

1. Raise the version in `Cargo.toml`, run `cargo build`, commit it together
   with `Cargo.lock`.
2. Wait for CI to pass, then push the tag `vX.Y.Z`.

A version on crates.io cannot be replaced, so never move a published tag.
