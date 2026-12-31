use std::fs;
use std::io;
use std::io::BufRead;
use std::io::Write;
use std::sync::atomic;
use std::sync::mpsc;
use std::thread;
use std::time;

use crate::chess::*;
use crate::engine::*;
use crate::fen::*;
use crate::moves::*;
use crate::moves_impl::*;
use crate::perft::*;
use crate::search::*;
use crate::types::*;
use crate::*;

// https://official-stockfish.github.io/docs/stockfish-wiki/UCI-Protocol-and-Stockfish-Commands.html
pub fn uci(args: Args) -> anyhow::Result<()>
{
        log::warn!("+ ================ +");
        log::warn!("      UCI LOOP      ");
        log::warn!("+ ================ +");

        let mut writer = io::BufWriter::new(io::stdout());
        let mut chess = Engine::start_pos();
        chess.open_channel();
        chess.options = args;

        spawn_stdin(chess.get_sender());

        loop
        {
                if handle_response(&mut writer, &mut chess)?
                {
                        break;
                }
        }

        Ok(())
}

fn handle_response(writer: &mut io::BufWriter<io::Stdout>, chess: &mut Engine)
-> Result<bool, anyhow::Error>
{
        match chess.get_recver().recv()?
        {
                | EngineArg::External(line) =>
                {
                        let toks = line.split_whitespace().collect::<Vec<&str>>();
                        if toks.is_empty()
                        {
                                return Ok(false);
                        }

                        log::info!(
                                "UCI RECV: {} - {:?}",
                                toks[0],
                                &toks[1 .. (chess.options.log_len as usize).min(toks.len())]
                        );
                        if handle_uci_cmd(toks, chess, writer)?
                        {
                                return Ok(true);
                        }
                }
                | EngineArg::Internal(response) =>
                {
                        if let Some(mv) = response.bestmove
                        {
                                #[cfg(debug_assertions)]
                                if !chess.pos.mvs().contains(&mv)
                                {
                                        log::error!("Search sent an illegal move: {}", mv);
                                        log::error!("FEN: {}", chess.pos.to_fen()?);
                                        log::error!("Board: {}", chess.pos);
                                        panic!("Aborting on illegal move - forfeiting game");
                                }

                                write(writer, &format!("bestmove {}", mv))?;
                        }
                        else
                        {
                                write(writer, "bestmove 0000")?;
                        }

                        log::debug!(
                                "Searched {} nodes in {} ms",
                                response.telem.nodes,
                                if let (Some(start), Some(end)) = (response.telem.start, response.telem.stop)
                                {
                                        (end - start).as_millis().to_string()
                                }
                                else
                                {
                                        "UNDEF".to_string()
                                }
                        );
                }
        }

        writer.flush()?;

        Ok(false)
}

fn handle_uci_cmd<W>(toks: Vec<&str>, chess: &mut Engine, w: &mut W) -> anyhow::Result<bool>
where
        W: Write,
{
        let len = toks.len();
        for _ in 0 .. 1
        {
                match toks[0]
                {
                        | "quit" | "exit" | "q" =>
                        {
                                write(w, "Quit")?;
                                return Ok(true);
                        }
                        | "uci" =>
                        {
                                write(w, "id name Adelie 2.0")?;
                                write(w, "id author Adam Biggs")?;
                                write(w, "uciok")?;
                        }
                        | "position" =>
                        {
                                if len < 2
                                {
                                        break;
                                }
                                let t = toks[1];
                                match t
                                {
                                        | "fen" =>
                                        {
                                                let fen = toks[2 ..].join(" ");
                                                chess.pos = Position::from_fen(&fen)?;
                                        }
                                        | "startpos" =>
                                        {
                                                chess.pos = Position::start_pos();
                                                if len < 3
                                                {
                                                        break;
                                                }
                                                _ = toks[2];
                                                for mv in &toks[3 ..]
                                                {
                                                        let mv = Mv::infer_kind(&chess.pos, mv)?;
                                                        chess.pos.make_mv(mv);
                                                }
                                        }
                                        | _ =>
                                        {}
                                }
                        }
                        | "setoption" =>
                        {
                                if len < 4
                                {
                                        println!("Options: {:?}", chess.options);
                                        break;
                                }
                                if toks[1] != "name"
                                {
                                        break;
                                }
                                let val = toks[3];
                                match toks[2]
                                {
                                        | "min_depth" =>
                                        {
                                                chess.options.min_depth = val.parse()?;
                                        }
                                        | "max_depth" =>
                                        {
                                                chess.options.max_depth = val.parse()?;
                                        }
                                        | "min_time" =>
                                        {
                                                chess.options.min_time = val.parse()?;
                                        }
                                        | "max_time" =>
                                        {
                                                chess.options.max_time = val.parse()?;
                                        }
                                        | "uci_delay" =>
                                        {
                                                chess.options.uci_delay = val.parse()?;
                                        }
                                        | "tt" =>
                                        {
                                                chess.options.tt = val.parse()?;
                                        }
                                        | _ =>
                                        {
                                                write(w, &format!("Optoin '{}' not recognized", toks[2]))?;
                                        }
                                }
                                println!("Options: {:?}", chess.options);
                        }
                        | "ucinewgame" =>
                        {
                                chess.reset();
                        }
                        | "isready" =>
                        {
                                write(w, "readyok")?;
                        }
                        | "go" =>
                        {
                                if len < 2
                                {
                                        handle_uci_cmd("go default".split_whitespace().collect(), chess, w)?;
                                        continue;
                                }
                                match toks[1]
                                {
                                        | "perft" =>
                                        {
                                                let depth = if len < 3 { 1 } else { toks[2].parse()? };
                                                perft_divide(chess, depth, Some(w))?;
                                        }
                                        | "bench" =>
                                        {
                                                if len < 3
                                                {
                                                        continue;
                                                }
                                                match toks[2]
                                                {
                                                        | "perft" =>
                                                        {
                                                                let start = time::Instant::now();
                                                                let depth = if len < 4
                                                                {
                                                                        1
                                                                }
                                                                else
                                                                {
                                                                        toks[3].parse()?
                                                                };
                                                                let res =
                                                                        perft_divide(chess, depth, Some(w))?;
                                                                let nps = PrettyFloat {
                                                                        inner: res.nodes as f64
                                                                                / start.elapsed()
                                                                                        .as_secs_f64(),
                                                                };
                                                                println!("NPS: {}", nps);
                                                        }
                                                        | "depth" =>
                                                        {
                                                                let start = time::Instant::now();
                                                                let depth = if len < 4
                                                                {
                                                                        1
                                                                }
                                                                else
                                                                {
                                                                        toks[3].parse()?
                                                                };
                                                                let res = Search {
                                                                        pos: chess.pos,
                                                                        params: Params {
                                                                                max_depth: depth,
                                                                                max_time: u64::MAX,
                                                                                tt: chess.options.tt,
                                                                                ..Default::default()
                                                                        },
                                                                        shared: chess.shared.clone(),
                                                                        ..Default::default()
                                                                }
                                                                .go();
                                                                println!("Bench stats: {}", res.telem);
                                                                println!(
                                                                        "Dive to depth {} in {:.3} seconds",
                                                                        depth,
                                                                        start.elapsed().as_secs_f64()
                                                                );
                                                        }
                                                        | _ =>
                                                        {}
                                                }
                                        }
                                        | "movetime" =>
                                        {
                                                if len < 3
                                                {
                                                        log::error!("Requested 'movetime' without time spec");
                                                        continue;
                                                }
                                                let time = (toks[2].parse::<u64>()? - MOVETIME_BUFFER)
                                                        * (MICROPSEC / MILLIPSEC);
                                                chess.shared.stop.store(false, atomic::Ordering::Relaxed);
                                                spawn_search(
                                                        chess.get_sender(),
                                                        Search {
                                                                pos: chess.pos,
                                                                params: Params {
                                                                        max_depth: chess.options.max_depth,
                                                                        min_depth: chess.options.min_depth,
                                                                        max_time: time,
                                                                        min_time: chess.options.min_time,
                                                                        tt: chess.options.tt,
                                                                        ..Default::default()
                                                                },
                                                                shared: chess.shared.clone(),
                                                                ..Default::default()
                                                        },
                                                );
                                        }
                                        | "depth" =>
                                        {
                                                let depth = if len < 3 { 1 } else { toks[2].parse()? };
                                                chess.shared.stop.store(false, atomic::Ordering::Relaxed);
                                                spawn_search(
                                                        chess.get_sender(),
                                                        Search {
                                                                pos: chess.pos,
                                                                params: Params {
                                                                        max_depth: depth,
                                                                        min_depth: chess.options.min_depth,
                                                                        max_time: u64::MAX,
                                                                        min_time: chess.options.min_time,
                                                                        tt: chess.options.tt,
                                                                        ..Default::default()
                                                                },
                                                                shared: chess.shared.clone(),
                                                                ..Default::default()
                                                        },
                                                );
                                        }
                                        | "infinite" | "inf" =>
                                        {
                                                chess.shared.stop.store(false, atomic::Ordering::Relaxed);
                                                spawn_search(
                                                        chess.get_sender(),
                                                        Search {
                                                                pos: chess.pos,
                                                                params: Params {
                                                                        max_depth: u32::MAX,
                                                                        min_depth: chess.options.min_depth,
                                                                        max_time: u64::MAX,
                                                                        min_time: chess.options.min_time,
                                                                        tt: chess.options.tt,
                                                                        ..Default::default()
                                                                },
                                                                shared: chess.shared.clone(),
                                                                ..Default::default()
                                                        },
                                                );
                                        }
                                        | _ =>
                                        {
                                                let col = chess.pos.side;
                                                let (n1, n2) = match col
                                                {
                                                        | Black => ("btime", "binc"),
                                                        | White => ("wtime", "winc"),
                                                };
                                                let tc = toks.iter().skip_while(|&tok| tok != &n1).nth(1);
                                                let ti = toks.iter().skip_while(|&tok| tok != &n2).nth(1);
                                                if let Some(time_ms) = tc
                                                {
                                                        chess.time_control(
                                                                time_ms.parse()?,
                                                                if let Some(inc_ms) = ti
                                                                {
                                                                        Some(inc_ms.parse()?)
                                                                }
                                                                else
                                                                {
                                                                        None
                                                                },
                                                        );
                                                        log::debug!(
                                                                "Max search time: {} us",
                                                                chess.options.max_time
                                                        );
                                                }
                                                chess.shared.stop.store(false, atomic::Ordering::Relaxed);
                                                spawn_search(
                                                        chess.get_sender(),
                                                        Search {
                                                                pos: chess.pos,
                                                                params: Params {
                                                                        max_depth: chess.options.max_depth,
                                                                        min_depth: chess.options.min_depth,
                                                                        max_time: chess.options.max_time,
                                                                        min_time: chess.options.min_time,
                                                                        tt: chess.options.tt,
                                                                        ..Default::default()
                                                                },
                                                                shared: chess.shared.clone(),
                                                                ..Default::default()
                                                        },
                                                );
                                        }
                                }
                        }
                        | "stop" =>
                        {
                                chess.shared.stop.store(true, atomic::Ordering::Relaxed);
                        }
                        | "display" | "d" | "ls" =>
                        {
                                println!("{}", chess.pos);
                        }
                        | "save" | "s" | "w" =>
                        {
                                let path = "./saves/game.fen";
                                fs::write(path, chess.pos.to_fen()?)?;
                                write(w, &format!("Game saved to {}\nFEN: {}", path, chess.pos.to_fen()?))?;
                        }
                        | "move" | "mv" =>
                        {
                                if len < 2
                                {
                                        break;
                                }
                                for mv in &toks[1 ..]
                                {
                                        let mv = Mv::infer_kind(&chess.pos, mv)?;
                                        chess.pos.make_mv(mv);
                                }
                        }
                        | "movecount" | "mvcount" | "mc" =>
                        {
                                for i in 0 .. 8
                                {
                                        for j in 0 .. 8
                                        {
                                                let mc = chess.pos.mvs_at(rc(i, j)).len();
                                                print!("{} ", mc);
                                        }
                                        println!();
                                }
                        }
                        | "tt_clear" =>
                        {
                                chess.__ttable = Default::default();
                        }
                        | "compiler" =>
                        {
                                write(w, env!("CARGO_PKG_RUST_VERSION"))?;
                                write(w, env::consts::ARCH)?;
                                write(w, env::consts::FAMILY)?;
                        }
                        | "dev_debug" =>
                        {
                                let path = "./saves/game.fen";
                                chess.pos = Position::from_fen(&fs::read_to_string(path)?)?;
                                println!("{}", chess.pos);
                        }
                        | _ =>
                        {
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

fn spawn_stdin(tx: mpsc::Sender<EngineArg>) -> thread::JoinHandle<Result<(), anyhow::Error>>
{
        thread::spawn(move || -> anyhow::Result<()> {
                let mut reader = io::BufReader::new(io::stdin());
                let mut buf = String::new();
                loop
                {
                        buf.clear();
                        let len = reader.read_line(&mut buf)?;
                        if len == 0
                        {
                                break;
                        }
                        tx.send(EngineArg::External(buf.to_owned()))?;
                }
                Ok(())
        })
}

fn spawn_search(
        tx: mpsc::Sender<EngineArg>,
        mut search: Search,
) -> thread::JoinHandle<Result<(), anyhow::Error>>
{
        thread::spawn(move || -> anyhow::Result<()> {
                tx.send(EngineArg::Internal(search.go()))?;
                Ok(())
        })
}

#[cfg(test)]
mod tests
{
        use super::*;
        use crate::consts::*;

        fn cmd_output(cmd: &str) -> anyhow::Result<Vec<u8>>
        {
                let toks = cmd.split_whitespace().collect::<Vec<&str>>();
                let mut writer = Vec::new();
                let mut chess = Engine::start_pos();
                handle_uci_cmd(toks, &mut chess, &mut writer)?;
                Ok(writer)
        }

        #[test]
        fn uci_quit() -> anyhow::Result<()>
        {
                let resp = cmd_output("quit")?;
                assert2::assert!(resp.starts_with("Quit".as_bytes()));
                Ok(())
        }

        #[test]
        fn uci_isready() -> anyhow::Result<()>
        {
                let resp = cmd_output("isready")?;
                assert2::assert!(resp.starts_with("readyok".as_bytes()));
                Ok(())
        }

        #[test]
        fn uci_pos_moves() -> anyhow::Result<()>
        {
                let toks = "position startpos moves a2a3";
                let mut writer = Vec::new();
                let mut chess = Engine::start_pos();
                handle_uci_cmd(toks.split_whitespace().collect(), &mut chess, &mut writer)?;
                assert2::assert!(chess.pos.board.get(Tile::A3) == Some(Piece::new(White, Pawn)));
                Ok(())
        }

        #[test]
        fn uci_pos_fen() -> anyhow::Result<()>
        {
                let toks = format!("position fen {}", DEFAULT_FEN);
                let mut writer = Vec::new();
                let mut chess = Engine::start_pos();
                handle_uci_cmd(toks.split_whitespace().collect(), &mut chess, &mut writer)?;
                assert2::assert!(chess.pos == Position::start_pos());
                Ok(())
        }
}
