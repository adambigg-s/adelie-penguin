use std::fs;
use std::io;
use std::io::Write;
use std::str::FromStr;

use crate::chess::*;
use crate::fen::*;
use crate::moves::*;
use crate::perft::perft_divide;
use crate::types::*;

/// https://official-stockfish.github.io/docs/stockfish-wiki/UCI-Protocol-and-Stockfish-Commands.html
pub fn uci() -> anyhow::Result<()> {
        log::warn!("+================+");
        log::warn!("     UCI LOOP    ");
        log::warn!("+=================");
        let mut chess = Chess::start_pos();
        loop {
                let Some(line) = io::stdin().lines().next() else {
                        break;
                };
                let line = line?;
                let toks = line.split_whitespace().collect::<Vec<&str>>();
                let len = toks.len();

                if len == 0 {
                        continue;
                }

                log::info!("UCI RECV: {} - {:?}", toks[0], &toks[1..]);

                match toks[0] {
                        "quit" | "exit" | "q" => {
                                log::warn!("Quitting");
                                break;
                        }
                        "uci" => {
                                write("uciok")?;
                        }
                        "position" => {
                                if toks.len() < 2 {
                                        continue;
                                }
                                let ty = toks[1];
                                match ty {
                                        "fen" => {
                                                if toks.len() < 3 {
                                                        continue;
                                                }
                                                let fen = toks[2..].join(" ");
                                                chess = Chess::from_fen(&fen)?;
                                        }
                                        "startpos" => {
                                                if toks.len() < 3 || toks[2] != "moves" {
                                                        continue;
                                                }
                                                chess = Chess::start_pos();
                                                for mv in &toks[3..] {
                                                        let mv = Mv::infer_kind(&chess.board, mv)?;
                                                        chess.make_mv(mv);
                                                }
                                        }
                                        _ => {
                                                eprintln!("Unknown position command: {:?}", toks);
                                        }
                                }
                        }
                        "ucinewgame" | "n" => {
                                chess = Chess::start_pos();
                                log::info!("New game created");
                        }
                        "isready" => {
                                write("readyok")?;
                        }
                        "go" => {
                                let moves = chess.mvs();
                                let idx = rand::random::<u64>() as usize % moves.len();
                                write(&format!("bestmove {}", moves[idx]))?;
                        }
                        "stop" => {
                                write("go")?;
                        }
                        "d" | "ls" | "display" => {
                                chess.print();
                        }
                        "mc" => {
                                for i in 0..8 {
                                        for j in 0..8 {
                                                eprint!("{} ", chess.mvs_at(rc(i, j)).len());
                                        }
                                        eprintln!();
                                }
                        }
                        "mv" | "moves" => {
                                if let Some(mv) = toks.get(1) {
                                        let (from, to) = mv.split_at(2);
                                        let to = Tile::from_str(to)?;
                                        let from = Tile::from_str(from)?;
                                        let mv = Mv { to, from, kind: Quiet };
                                        eprintln!("mv request: {}", mv);
                                        chess.make_mv(mv);
                                } else {
                                        eprintln!("mv failed");
                                }
                        }
                        "save" | "s" => {
                                fs::write("./saves/game.fen", chess.to_fen()?)?;
                        }
                        "mvlist" => {
                                let mvs = chess.mvs();
                                for mv in &*mvs {
                                        log::info!("{}", mv);
                                }
                        }
                        "perft" => {
                                if toks.len() < 2 {
                                        continue;
                                }
                                let depth = toks[1].parse()?;
                                perft_divide(
                                        &mut chess,
                                        depth,
                                        Some(&mut fs::File::create("./log/perft.log")?),
                                )?;
                        }
                        "echo" => {
                                eprintln!("{:?}", &toks[0..len])
                        }
                        "license" => {
                                eprintln!("{}", fs::read_to_string("./LICENSE")?)
                        }
                        "debug" => {
                                eprintln!("{:?}", chess.board);
                        }
                        _ => {
                                eprintln!("Command not recognzied");
                        }
                }
        }

        Ok(())
}

fn write(message: &str) -> anyhow::Result<()> {
        log::info!("UCI SEND: {}", message);
        writeln!(io::stdout().lock(), "{}", message)?;
        io::stdout().flush()?;
        Ok(())
}
