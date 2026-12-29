Play, experiment, and try your own ideas. You do not need to edit Domins.

# Command line

New here? Read [`crate::guide::start`] first.

```bash
cargo install domins

domins play --tui                 # full-screen assistant
domins play -r spilang -l id      # local rule, Indonesian
domins versus -a lock-aware -b greedy -g 10000 --seed 1 --csv result.csv
domins sim -g 1000 --seed 1       # measure the engine
```

Use `domins <command> --help` for every option.

# Run an experiment

Question: is `lock-aware` really better than `greedy`?

```text
domins versus -a lock-aware -b greedy -g 2000 --seed 1 --csv result.csv
```

```text
lock-aware (A) vs greedy (B), duo mode, 2000 deals x 2 seatings
Seed: 1
A lock-aware: 59.1% (+-0.7)
B greedy: 40.9% (+-0.7)
```

The gap from 50% is far more than twice the error, so it is not luck under
these settings. Another mode or opening rule may give another answer.

The CSV file has one row per round:

```text
seed,policy_a,policy_b,mode,deal,a_seats,first_player,blocked,a_score
1,lock-aware,greedy,duo,1,1+3,4,true,1
1,lock-aware,greedy,duo,1,2+4,4,false,0
```

Here the first deal was won by `lock-aware` from seats 1 and 3, and lost from
seats 2 and 4. Keep both rows of a deal together when computing errors.

# Recommend a move from code

This is a complete program. Add the library with `cargo add domins`.

```
use domins::board::Side;
use domins::engine::{Advice, Budget, Engine};
use domins::mode::Mode;
use domins::moves::Action;
use domins::player::Player;
use domins::policy::LockAware;
use domins::state::GameState;
use domins::tile::Tile;
use std::time::Duration;

fn main() -> Result<(), String> {
    // Your seven tiles.
    let hand: Vec<Tile> = ["00", "12", "34", "56", "11", "22", "33"]
        .iter()
        .map(|text| text.parse())
        .collect::<Result<_, _>>()?;

    // P4 opens with 0-1, so it is then your turn.
    let p4 = Player::new(4).unwrap();
    let mut state = GameState::new(&hand, p4)?;
    state.apply(Action::Play("01".parse()?, Side::Left))?;

    let budget = Budget { time: Duration::from_millis(100), max_worlds: 200 };
    let mut engine = Engine::new(Mode::Duo, budget, 1).with_policy(&LockAware);

    match engine.advise(&state)? {
        Advice::MustPass => println!("pass"),
        Advice::OnlyMove(tile, side) => println!("only move: {tile} {side:?}"),
        Advice::Ranked { options, worlds } => {
            for o in options {
                println!("{} {:?}: {:.0}%", o.tile, o.side, o.score * 100.0);
            }
            println!("{worlds} worlds");
        }
    }
    Ok(())
}
```

# Write your own policy

Implement [`Policy`](crate::policy::Policy) in your own project
(`cargo add domins`), then let it play against a built-in one.

```rust
use domins::board::Side;
use domins::bot::View;
use domins::mode::Mode;
use domins::policy::{Greedy, Policy};
use domins::rng::Rng;
use domins::rules::OpeningRule;
use domins::tile::Tile;
use domins::versus::{self, VersusConfig};

/// Gets rid of doubles first, otherwise takes the first legal move.
#[derive(Debug)]
struct DoublesFirst;

impl Policy for DoublesFirst {
    // Name used in reports.
    fn name(&self) -> &'static str {
        "doubles-first"
    }

    // `moves` holds every legal (tile, side) pair.
    fn choose(&self, _view: &View, moves: &[(Tile, Side)], _rng: &mut Rng) -> Option<(Tile, Side)> {
        moves
            .iter()
            .find(|(tile, _)| tile.is_double())
            .or_else(|| moves.first())
            .copied()
    }
}

// Each deal is played twice with seats swapped, so card luck cancels out.
let result = versus::run(&VersusConfig {
    a: &DoublesFirst,
    b: &Greedy,
    mode: Mode::Duo,
    rule: OpeningRule::Free,
    deals: 200,
    seed: 1,
});
println!("{:.1}% +- {:.1}", result.a_score * 100.0, result.std_error * 100.0);
```

Treat a gap from 50% smaller than about twice the standard error as noise.

# Try your own opening rule

From your own project you can choose any of the
[`OpeningRule`](crate::rules::OpeningRule) kinds, including a different
required tile. A completely new kind of rule has to be added to Domins itself,
see the [contributor guide](crate::guide::contributor).

```rust
use domins::mode::Mode;
use domins::policy::{Greedy, LockAware};
use domins::rules::OpeningRule;
use domins::tile::Tile;
use domins::versus::{self, VersusConfig};

let six_six = Tile::new(6, 6).unwrap();
let result = versus::run(&VersusConfig {
    a: &LockAware,
    b: &Greedy,
    mode: Mode::Solo,
    rule: OpeningRule::MustPlay(six_six), // The holder of 6-6 opens.
    deals: 100,
    seed: 1,
});
assert!(result.a_score > 0.0);
```

# Glossary

| Term | Meaning |
|---|---|
| Deal | One random distribution of the 28 tiles. |
| Pips | The dots on a tile. `3-5` has 8. |
| Blocked | Four passes in a row. The lowest pip total wins. |
| Solo, duo | Every player alone, or P1 and P3 against P2 and P4. |
| Policy | A strategy that picks one legal move. |
| Engine | The recommender. It tries each move in many possible worlds. |
| World | One guess of the hidden hands that agrees with every recorded pass. |
| Seed | A number that makes a random run repeatable. |
| Win share | Fraction of wins. A tie splits one win between the winners. |
| Standard error | How far a measured share may be off by chance. |
| Noise | A difference too small to tell apart from luck, here under about two standard errors. |
