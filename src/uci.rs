use std::fs;
use std::io;
use std::io::BufRead;
use std::io::Write;
use std::thread;
use std::time;

use crate::chess::*;
use crate::engine::*;
use crate::fen::*;
use crate::moves::*;
use crate::perft::*;
use crate::search_sync::Search;
use crate::*;

/// https://official-stockfish.github.io/docs/stockfish-wiki/UCI-Protocol-and-Stockfish-Commands.html
pub fn uci(args: Args) -> anyhow::Result<()> {
        log::warn!("+================+");
        log::warn!("     UCI LOOP     ");
        log::warn!("+================+");

        let mut reader = io::BufReader::new(io::stdin().lock());
        let mut writer = io::BufWriter::new(io::stdout().lock());
        let mut buf = String::new();
        let mut chess = Engine::start_pos();
        // chess.attach_transponder(SearchTransponder::startup());

        loop {
                buf.clear();
                writer.flush()?;
                reader.read_line(&mut buf)?;
                thread::sleep(time::Duration::from_millis(args.uci_delay));

                let toks = buf.split_whitespace().collect::<Vec<&str>>();
                if toks.is_empty() {
                        continue;
                }

                log::info!("UCI RECV: {} - {:?}", toks[0], &toks[1..(args.log_len as usize).min(toks.len())]);
                if handle_uci_cmd(toks, &mut chess, &mut writer)? {
                        break;
                }
        }

        // chess.clear_transponder()?;

        Ok(())
}

fn handle_uci_cmd<W>(toks: Vec<&str>, chess: &mut Engine, w: &mut W) -> anyhow::Result<bool>
where
        W: Write,
{
        let len = toks.len();
        for _ in 0..1 {
                match toks[0] {
                        "quit" | "exit" | "q" => {
                                write(w, "Quit")?;
                                return Ok(true);
                        }
                        "uci" => {
                                write(w, "id name Adelie 2.0")?;
                                write(w, "id author Adam Biggs")?;
                                write(w, "uciok")?;
                        }
                        "position" => {
                                if len < 2 {
                                        break;
                                }
                                let t = toks[1];
                                match t {
                                        "fen" => {
                                                let fen = toks[2..].join(" ");
                                                chess.pos = Position::from_fen(&fen)?;
                                        }
                                        "startpos" => {
                                                chess.pos = Position::start_pos();
                                                if len < 3 {
                                                        break;
                                                }
                                                _ = toks[2];
                                                for mv in &toks[3..] {
                                                        let mv = Mv::infer_kind(&chess.pos, mv)?;
                                                        chess.pos.make_mv(mv);
                                                }
                                        }
                                        _ => {}
                                }
                        }
                        "ucinewgame" => {
                                chess.pos = Position::start_pos();
                        }
                        "isready" => {
                                write(w, "readyok")?;
                        }
                        "go" => {
                                if len < 2 {
                                        break;
                                }
                                match toks[1] {
                                        "perft" => {
                                                let depth = if len < 3 { 1 } else { toks[2].parse()? };
                                                perft_divide(chess, depth, Some(w))?;
                                        }
                                        _ => {
                                                if let Some(bestmove) =
                                                        (Search { pos: chess.pos, depth: 5 }.go())
                                                {
                                                        write(w, &format!("bestmove {}", bestmove))?;
                                                } else {
                                                        write(w, "No moves found - checkmate")?;
                                                }
                                        }
                                }
                        }
                        "stop" => {
                                return Ok(true);
                        }
                        "display" | "d" | "ls" => {
                                println!("{}", chess.pos);
                        }
                        "save" | "s" | "w" => {
                                let path = "./saves/game.fen";
                                fs::write(path, chess.pos.to_fen()?)?;
                                write(w, &format!("Game saved to {}", path))?;
                        }
                        "move" | "mv" => {
                                if len < 2 {
                                        break;
                                }
                                for mv in &toks[1..] {
                                        let mv = Mv::infer_kind(&chess.pos, mv)?;
                                        chess.pos.make_mv(mv);
                                }
                        }
                        _ => {
                                write(w, &format!("Unrecognized command: {:?}", toks))?;
                        }
                }
        }
        Ok(false)
}

fn write<W>(w: &mut W, message: &str) -> anyhow::Result<()>
where
        W: Write,
{
        log::info!("UCI SEND: {}", message);
        writeln!(w, "{}", message)?;
        Ok(())
}

#[cfg(test)]
mod tests {
        use super::*;
        use crate::consts::*;
        use crate::types::*;

        fn get_output(cmd: &str) -> anyhow::Result<Vec<u8>> {
                let toks = cmd.split_whitespace().collect::<Vec<&str>>();
                let mut writer = Vec::new();
                let mut chess = Engine::start_pos();
                handle_uci_cmd(toks, &mut chess, &mut writer)?;
                Ok(writer)
        }

        #[test]
        fn uci_quit() -> anyhow::Result<()> {
                let resp = get_output("quit")?;
                assert2::assert!(resp.starts_with("Quit".as_bytes()));
                Ok(())
        }

        #[test]
        fn uci_isready() -> anyhow::Result<()> {
                let resp = get_output("isready")?;
                assert2::assert!(resp.starts_with("readyok".as_bytes()));
                Ok(())
        }

        #[test]
        fn uci_go() -> anyhow::Result<()> {
                let resp = get_output("go 100")?;
                assert2::assert!(resp.starts_with("bestmove".as_bytes()));
                Ok(())
        }

        #[test]
        fn uci_pos_moves() -> anyhow::Result<()> {
                let toks = "position startpos moves a2a3";
                let mut writer = Vec::new();
                let mut chess = Engine::start_pos();
                handle_uci_cmd(toks.split_whitespace().collect(), &mut chess, &mut writer)?;
                assert2::assert!(chess.pos.board.get(Tile::A3) == Some(Piece::new(White, Pawn)));
                Ok(())
        }

        #[test]
        fn uci_pos_fen() -> anyhow::Result<()> {
                let toks = format!("position fen {}", DEFAULT_FEN);
                let mut writer = Vec::new();
                let mut chess = Engine::start_pos();
                handle_uci_cmd(toks.split_whitespace().collect(), &mut chess, &mut writer)?;
                assert2::assert!(chess.pos == Position::start_pos());
                Ok(())
        }
}
