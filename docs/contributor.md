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
