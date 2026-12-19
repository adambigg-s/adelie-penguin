![alt text](adelie_logo.png)

```
================================================================================
Adélie Penguin chess engine
================================================================================

A free and weak UCI chess engine

WHY THE NAME?
-------------

Named after the Adélie penguin, because penguin *eats* fish

BUILDING
--------

UCI:
  $ cargo +nightly run --release -- uci

TUI
  $ cargo +nightly run --release -- tui

Defaults to running as UCI

SCRIPTS
-------

Run a perft divide vs Stockfish and compare the output
  teach_a_penguin_to_fish.py -- <depth> <fen>
    * depth - how deep to run the perft
    * fen - fenstr of the starting position

Run a tournament against Stockfish and approximate the penguin's elo
  penguin_eats_fish.py -- <games>
    * games - number of games in the tournament, even number

Run through some perft samples to approximate the nodes/s of the engine
  nps_benchmark.py -- <depth> <bin>
    * depth - how deep to run the perft
    * bin - the .exe of the binary to benchmark

IMAGE CREDITS
-------------

Adélie image used in the logo comes from Oceanwide Expeditions, and was chosen
specifically to create interest in the Oceanwide Expedition's polar expedition
cruises

LICENSE
-------

Use any part for anything you want

```

