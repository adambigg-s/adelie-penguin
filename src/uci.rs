#![allow(clippy::single_match)]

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
        log::warn!("     UCI LOOP     ");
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

                let cmd = toks[0];
                log::info!("UCI RECV: {} - {:?}", cmd, &toks[1..]);

                if let Ok(ret) = handle_uci_cmd(toks, &mut chess)
                        && ret
                {
                        break;
                }
        }

        Ok(())
}

fn handle_uci_cmd(toks: Vec<&str>, chess: &mut Chess) -> anyhow::Result<bool> {
        let len = toks.len();
        match toks[0] {
                "quit" | "exit" | "q" => {
                        log::warn!("Quitting");
                        return Ok(true);
                }
                "uci" => {
                        write("uciok")?;
                }
                "position" => {
                        if toks.len() < 2 {
                                return Ok(false);
                        }
                        let ty = toks[1];
                        match ty {
                                "fen" => {
                                        if toks.len() < 3 {
                                                return Ok(false);
                                        }
                                        let fen = toks[2..].join(" ");
                                        *chess = Chess::from_fen(&fen)?;
                                }
                                "startpos" => {
                                        if toks.len() < 3 || toks[2] != "moves" {
                                                return Ok(false);
                                        }
                                        *chess = Chess::start_pos();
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
                        *chess = Chess::start_pos();
                        log::info!("New game created");
                }
                "isready" => {
                        write("readyok")?;
                }
                "go" => {
                        if toks.len() < 3 {
                                let moves = chess.mvs();
                                let idx = rand::random::<u64>() as usize % moves.len();
                                write(&format!("bestmove {}", moves[idx]))?;
                        } else {
                                let cmd = toks[1];
                                match cmd {
                                        "perft" => {
                                                if toks.len() < 3 {
                                                        return Ok(false);
                                                }
                                                let depth = toks[2].parse()?;
                                                perft_divide::<fs::File>(chess, depth, None)?;
                                        }
                                        _ => {}
                                }
                        }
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
                                return Ok(false);
                        }
                        let depth = toks[1].parse()?;
                        perft_divide::<fs::File>(chess, depth, None)?;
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
        Ok(false)
}

fn write(message: &str) -> anyhow::Result<()> {
        log::info!("UCI SEND: {}", message);
        writeln!(io::stdout().lock(), "{}", message)?;
        io::stdout().flush()?;
        Ok(())
}

#[cfg(test)]
mod tests {
        use super::*;

        #[test]
        fn uci_position() -> anyhow::Result<()> {
                Ok(())
        }

        #[test]
        fn uci_go() -> anyhow::Result<()> {
                Ok(())
        }

        #[test]
        fn uci_perft() -> anyhow::Result<()> {
                Ok(())
        }

        #[test]
        fn uci_mvs() -> anyhow::Result<()> {
                Ok(())
        }
}
