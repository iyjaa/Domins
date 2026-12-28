# How to Play with Domins

## Start a game

```bash
domins play [options]
```

| Option | Description | Default |
|---|---|---|
| `-d`, `--duo` | Duo mode | yes |
| `-s`, `--solo` | Solo mode | |
| `-r`, `--rules <rules>` | `standard` or `spilang` (`-m`, `--mode` still work) | `standard` |
| `-f`, `--first <1-4>` | First player (first round only) | asked |
| `-l`, `--lang <en\|id>` | Language | `en` |
| `--tui` | Full-screen interface | off |
| `--explain` | Show statistics behind each recommendation | off |

Example: `domins play --solo -r spilang -l id`

Players are numbered in seating order. P1 is you; in duo mode P3 is your partner.

## Full-screen mode

`domins play --tui` shows the table, win chance, unplayed tile counts, and a message log.

- When a tile fits both ends, you are asked which number to attach it to. Enter cancels.
- When the board is blocked, typing the opponents' tiles is optional. Enter skips.
- Press Esc or type `q` to quit.
- Type `x` to show or hide the statistics.

## Reading the statistics

For the two best moves: estimated win chance with its standard error, how often the next player passes right after that move, and how often that move leads to a blocked board. The last line shows the gap between them and the number of sampled worlds. All numbers come from simulations against bot players, not real people.

## Entering tiles

First type your hand, for example `0-0 12 3.4 5 6 ...`. Each tile can be written as `3-4`, `34`, `3.4`, or `3 4`.

On each turn, type the tile the current player played. Add a side if needed: `34 left` or `34 right` (also `l`/`r`, `ki`/`ka`).

## In-game commands

| Command | Short | Action |
|---|---|---|
| `pass` | `p` | Current player passes |
| `recommend` | `r`, `rec` | Play the recommended tile (your turn only) |
| `unseen` | `b` | Show unplayed tiles |
| `0b` to `6b` | | Unplayed tiles with that number |
| `status` | `s`, `st` | Show game status |
| `undo` | `u` | Undo the last move |
| `help` | `?` | Show help |
| `quit` | `q`, `exit` | Quit |

## Simulation

```bash
domins sim [options]
```

| Option | Description | Default |
|---|---|---|
| `-m`, `--mode <solo\|duo>` | Game mode | `duo` |
| `-g`, `--games <n>` | Rounds | `200` |
| `-w`, `--worlds <n>` | Worlds per decision | `100` |
| `--engine-policy <p>` | `greedy`, `lock-aware`, or `random` | `lock-aware` |
| `--opponent-policy <p>` | `greedy`, `lock-aware`, or `random` | `greedy` |
| `-r`, `--rule <rule>` | `free`, `0-0`, or `double` | `free` |
| `--seed <n>` | Reproduce a run | time-based |
| `-l`, `--lang <en\|id>` | Language | `en` |

Example: `domins sim -m duo -g 1000 -w 100`

## Head-to-head

```bash
domins versus -a <policy> -b <policy> [options]
```

| Option | Description | Default |
|---|---|---|
| `-m`, `--mode <solo\|duo>` | Game mode | `duo` |
| `-g`, `--games <n>` | Deals, each played twice | `1000` |
| `-r`, `--rule <rule>` | `free`, `0-0`, or `double` | `free` |
| `--seed <n>` | Reproduce a run | time-based |
| `--csv <file>` | Write one row per round | off |
| `-l`, `--lang <en\|id>` | Language | `en` |

CSV columns: `seed`, `policy_a`, `policy_b`, `mode`, `deal`, `a_seats`, `first_player`, `blocked`, `a_score` (share of winners in A's seats). The two rows of a deal are paired, so compute errors per deal, not per row.

In solo mode each policy controls two opposite seats.

## Other

```bash
domins --help
domins --version
```
