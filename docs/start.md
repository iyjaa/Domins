New to Domins or to gaple? Read this page from top to bottom.

# What Domins does

Domins helps you study gaple. You type your seven tiles and then every move
made at the table. On your turn it estimates how often each of your legal
moves ends in a win. It can also pit two strategies against each other.

It does not see anyone's tiles, and it does not use an AI model. The numbers
come from dealing the unknown tiles at random many times and playing each deal
to the end.

# Gaple in one minute

- The set has 28 tiles, from 0-0 to 6-6.
- Four players take 7 tiles each and move in turn: P1, P2, P3, P4.
- A tile must match one of the two open ends of the chain.
- A player who cannot play passes. Passing with a playable tile is not allowed.
- Playing your last tile wins the round.
- Four passes in a row block the board. The fewest remaining pips (dots) wins.
- In **duo** mode P1 and P3 are a team, against P2 and P4. In **solo** mode
  everyone plays alone.

The local variant **spilang** also fixes which tile may open a round: 0-0 in
round 1, then any double by a winner of the previous round.

# Install

```text
cargo install domins
```

This needs Rust 1.85 or newer.

# Your first round

Start the line interface and say that P4 opens:

```text
domins play -f 4
```

Type your hand as seven pairs, then one line per move.

| You type | Meaning |
|---|---|
| `00 12 34 56 11 22 33` | Your tiles (only at the start). |
| `01` | The player whose turn it is played 0-1. |
| `05 l` | They played 0-5 on the left end. |
| `p` | They passed. |
| `r` | Play the recommendation (your turn). |
| `u` | Undo the last move. |
| `status` | Tiles left and numbers each player lacks. |
| `help` | All commands. |
| `q` | Quit. |

The prompt, such as `Turn P2>`, tells you whose move to type. Your own seat is
`P1 (you)`. For a full-screen table add `--tui`.

# Reading the answer

After P4 opens with 0-1, the program prints something like this:

```text
Board: [0 | 1]  (tiles in your hand: 7)
Unseen per number: 0:5 1:4 2:5 3:5 4:6 5:6 6:6
 WIN CHANCE 37%  (+-2)
Recommended: 1-1 (right), win chance 37%
  1-1 right  37%
  1-2 right  37% ~ equal
  0-0 left   35%
(15159 simulations) Type 'r' to play the recommendation.
```

| Line | How to read it |
|---|---|
| `[0 \| 1]` | The open ends: 0 on the left, 1 on the right. |
| `Unseen per number: 0:5` | Five tiles with a 0 are neither played nor yours. |
| `WIN CHANCE 37% (+-2)` | Your side wins about 37% of the guessed deals. An even share is 50% in duo and 25% in solo. |
| `1-2 right 37% ~ equal` | Too close to the best move to tell apart. Either is fine. |
| `0-0 left 35%` | Measured a little worse. |

Your numbers will differ slightly, because the deals are random. Treat them as
a guide for comparing moves, not as exact odds.

# When input is refused

| Message | Usual cause |
|---|---|
| `0-0 is in your hand` | You typed one of your tiles for another player. |
| `tile does not fit either end of the board` | Typo in the tile. |
| `you still have a tile you can play` | You typed `p` on your turn. |
| `contradicts an earlier pass` | This move or an earlier `p` was typed wrong. |
| `Impossible move` | No deal can explain the passes. Check the last ones. |

Type `u` to undo back to the mistake.

# Where to go next

- [`user`](crate::guide::user): experiments and your own strategy.
- [`contributor`](crate::guide::contributor): change Domins itself.
