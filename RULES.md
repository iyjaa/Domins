# Game Rules

The rule sets Domins currently supports.

## Basics (all variants)

- Double-six set: 28 tiles, 4 players, 7 tiles each.
- Turns rotate P1 → P2 → P3 → P4. P1 is you.
- A tile must match one of the two open ends of the board.
- If you can't play, you pass. You can't pass while holding a legal tile.
- **Solo:** every player for themselves. **Duo:** P1 and P3 against P2 and P4.

## End of a round

- A player who empties their hand wins (in duo, their team).
- After 4 passes in a row the board is blocked. The lowest remaining pip total wins (in duo, that player's team). Equal lowest totals mean shared winners.

## Standard

No opening rule: the first player may open with any tile.

```bash
domins play -m standard
```

## Spilang

A local variant.

- Round 1 must open with **0-0**.
- From round 2, a winner of the previous round opens with a **double**. Without a double, they pass.

```bash
domins play -m spilang
```

## Adding your own rules

Open an issue with the **New rule** template, or send a pull request:

1. Describe the rule in this file.
2. Add it in `src/plays/rules.rs` (`Variant`, and `OpeningRule` if needed).
3. Register it in `src/cli.rs` (`VariantArg`).
4. Add its messages in `src/i18n.rs` and write tests.
