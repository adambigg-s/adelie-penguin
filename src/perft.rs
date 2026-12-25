use std::io;
use std::io::Write;

use crate::chess::*;
use crate::engine::*;
use crate::fen::*;
use crate::moves::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PerftRes
{
        pub nodes: u64,
        pub checks: u64,
        pub castles: u64,
        pub captures: u64,
        pub en_passant: u64,
}

impl PerftRes
{
        #[inline]
        pub fn merge(&mut self, other: Self)
        {
                self.nodes += other.nodes;
                self.checks += other.checks;
                self.castles += other.castles;
                self.captures += other.captures;
                self.en_passant += other.en_passant;
        }
}

pub fn perft(chess: &mut Engine, depth: u32) -> PerftRes
{
        if depth == 0
        {
                return PerftRes {
                        nodes: 1,
                        ..Default::default()
                };
        }

        let mut res = PerftRes::default();
        for &mv in &*chess.pos.mvs()
        {
                chess.pos.make_mv(mv);

                if depth == 1
                {
                        let mut stats = PerftRes {
                                nodes: 1,
                                ..Default::default()
                        };
                        match mv.kind
                        {
                                | Castle => stats.castles += 1,
                                | Capture => stats.captures += 1,
                                | CapturePromotion(_) =>
                                {
                                        stats.captures += 1;
                                }
                                | EnPassant =>
                                {
                                        stats.en_passant += 1;
                                        stats.captures += 1;
                                }
                                | Quiet | QuietPromotion(_) =>
                                {}
                        }
                        res.merge(stats);
                }
                else
                {
                        res.merge(perft(chess, depth - 1));
                }

                chess.pos.un_mv(mv);
        }

        res
}

pub fn q_perft(chess: &mut Engine, depth: u32) -> PerftRes
{
        if depth == 0
        {
                return PerftRes {
                        nodes: 1,
                        ..Default::default()
                };
        }

        let mut res = PerftRes::default();
        for &mv in &*chess.pos.mvs_loud()
        {
                chess.pos.make_mv(mv);

                if depth == 1
                {
                        let mut stats = PerftRes {
                                nodes: 1,
                                ..Default::default()
                        };
                        match mv.kind
                        {
                                | Castle => stats.castles += 1,
                                | Capture => stats.captures += 1,
                                | CapturePromotion(_) =>
                                {
                                        stats.captures += 1;
                                }
                                | EnPassant =>
                                {
                                        stats.en_passant += 1;
                                        stats.captures += 1;
                                }
                                | Quiet | QuietPromotion(_) =>
                                {}
                        }
                        res.merge(stats);
                }
                else
                {
                        res.merge(q_perft(chess, depth - 1));
                }

                chess.pos.un_mv(mv);
        }

        res
}

pub fn perft_divide<W>(chess: &mut Engine, depth: u32, mut writer: Option<&mut W>) -> anyhow::Result<PerftRes>
where
        W: Write,
{
        if depth == 0
        {
                return Ok(PerftRes {
                        nodes: 1,
                        ..Default::default()
                });
        }

        let mut res = PerftRes::default();
        let mut mvs = chess.pos.mvs().into_iter().copied().collect::<Vec<Mv>>();
        mvs.sort_by_key(|mv| mv.to_string());

        for &mv in &mvs
        {
                chess.pos.make_mv(mv);
                let leaf_res = perft(chess, depth - 1);
                res.merge(leaf_res);
                chess.pos.un_mv(mv);

                if let Some(wr) = &mut writer
                {
                        writeln!(wr, "{}: {}", mv, leaf_res.nodes)?;
                }
                log::debug!("{}: {}", mv, leaf_res.nodes);
                println!("{}: {}", mv, leaf_res.nodes);
        }
        println!("Nodes searched: {}", res.nodes);
        io::stdout().flush()?;

        Ok(res)
}

pub fn q_perft_divide<W>(
        chess: &mut Engine,
        depth: u32,
        mut writer: Option<&mut W>,
) -> anyhow::Result<PerftRes>
where
        W: Write,
{
        if depth == 0
        {
                return Ok(PerftRes {
                        nodes: 1,
                        ..Default::default()
                });
        }

        let mut res = PerftRes::default();
        let mut mvs = chess.pos.mvs_loud().into_iter().copied().collect::<Vec<Mv>>();
        mvs.sort_by_key(|mv| mv.to_string());

        for &mv in &mvs
        {
                chess.pos.make_mv(mv);
                let leaf_res = perft(chess, depth - 1);
                res.merge(leaf_res);
                chess.pos.un_mv(mv);

                if let Some(wr) = &mut writer
                {
                        writeln!(wr, "{}: {}", mv, leaf_res.nodes)?;
                }
                log::debug!("{}: {}", mv, leaf_res.nodes);
                println!("{}: {}", mv, leaf_res.nodes);
        }
        println!("Nodes searched: {}", res.nodes);
        io::stdout().flush()?;

        Ok(res)
}

pub fn perft_fen(fen: &str, depth: u32) -> anyhow::Result<PerftRes>
{
        Ok(perft(&mut Engine::from_pos(Position::from_fen(fen)?), depth))
}

pub fn q_perft_fen(fen: &str, depth: u32) -> anyhow::Result<PerftRes>
{
        Ok(q_perft(&mut Engine::from_pos(Position::from_fen(fen)?), depth))
}

#[cfg(test)]
mod tests
{
        use super::*;

        const PERFT_TEST_1: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        const PERFT_TEST_2: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
        const PERFT_TEST_3: &str = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";
        const PERFT_TEST_4: &str = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
        const PERFT_TEST_5: &str = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";
        const PERFT_TEST_6: &str = "r1bqkb1r/pppppppp/2n5/3P4/P7/2N2N2/1PPKn1PP/R4B1R w kq - 0 8";
        const PERFT_TEST_7: &str = "1k1N4/8/1N4r1/3q4/4b3/q7/5Q2/2Q4K w - - 0 1";
        const PERFT_TEST_8: &str = "Qn2nBBr/QR1ppppp/4RR2/PppPPPP1/q7/1p2pKp1/1k2PbP1/8 b - - 0 1";

        #[test]
        fn perft_1() -> anyhow::Result<()>
        {
                eprintln!("{}", PERFT_TEST_1);
                assert2::assert!(perft_fen(PERFT_TEST_1, 1)?.nodes == 20);
                assert2::assert!(perft_fen(PERFT_TEST_1, 2)?.nodes == 400);
                assert2::assert!(perft_fen(PERFT_TEST_1, 3)?.nodes == 8902);
                assert2::assert!(perft_fen(PERFT_TEST_1, 4)?.nodes == 197_281);
                assert2::assert!(perft_fen(PERFT_TEST_1, 5)?.nodes == 4_865_609);
                Ok(())
        }

        #[test]
        fn perft_2() -> anyhow::Result<()>
        {
                eprintln!("{}", PERFT_TEST_2);
                assert2::assert!(perft_fen(PERFT_TEST_2, 1)?.nodes == 48);
                assert2::assert!(perft_fen(PERFT_TEST_2, 2)?.nodes == 2039);
                assert2::assert!(perft_fen(PERFT_TEST_2, 3)?.nodes == 97862);
                assert2::assert!(perft_fen(PERFT_TEST_2, 4)?.nodes == 4_085_603);
                assert2::assert!(perft_fen(PERFT_TEST_2, 5)?.nodes == 193_690_690);
                Ok(())
        }

        #[test]
        fn perft_3() -> anyhow::Result<()>
        {
                eprintln!("{}", PERFT_TEST_3);
                assert2::assert!(perft_fen(PERFT_TEST_3, 1)?.nodes == 14);
                assert2::assert!(perft_fen(PERFT_TEST_3, 2)?.nodes == 191);
                assert2::assert!(perft_fen(PERFT_TEST_3, 3)?.nodes == 2812);
                assert2::assert!(perft_fen(PERFT_TEST_3, 4)?.nodes == 43_238);
                assert2::assert!(perft_fen(PERFT_TEST_3, 5)?.nodes == 674_624);
                Ok(())
        }

        #[test]
        fn perft_4() -> anyhow::Result<()>
        {
                eprintln!("{}", PERFT_TEST_4);
                assert2::assert!(perft_fen(PERFT_TEST_4, 1)?.nodes == 6);
                assert2::assert!(perft_fen(PERFT_TEST_4, 2)?.nodes == 264);
                assert2::assert!(perft_fen(PERFT_TEST_4, 3)?.nodes == 9467);
                assert2::assert!(perft_fen(PERFT_TEST_4, 4)?.nodes == 422_333);
                assert2::assert!(perft_fen(PERFT_TEST_4, 5)?.nodes == 15_833_292);
                Ok(())
        }

        #[test]
        fn perft_5() -> anyhow::Result<()>
        {
                eprintln!("{}", PERFT_TEST_5);
                assert2::assert!(perft_fen(PERFT_TEST_5, 1)?.nodes == 44);
                assert2::assert!(perft_fen(PERFT_TEST_5, 2)?.nodes == 1486);
                assert2::assert!(perft_fen(PERFT_TEST_5, 3)?.nodes == 62379);
                assert2::assert!(perft_fen(PERFT_TEST_5, 4)?.nodes == 2_103_487);
                assert2::assert!(perft_fen(PERFT_TEST_5, 5)?.nodes == 89_941_194);
                Ok(())
        }

        #[test]
        fn perft_6() -> anyhow::Result<()>
        {
                eprintln!("{}", PERFT_TEST_6);
                assert2::assert!(perft_fen(PERFT_TEST_6, 1)?.nodes == 34);
                assert2::assert!(perft_fen(PERFT_TEST_6, 2)?.nodes == 861);
                assert2::assert!(perft_fen(PERFT_TEST_6, 3)?.nodes == 28_492);
                assert2::assert!(perft_fen(PERFT_TEST_6, 4)?.nodes == 743_130);
                assert2::assert!(perft_fen(PERFT_TEST_6, 5)?.nodes == 23_968_807);
                Ok(())
        }

        #[test]
        fn perft_7() -> anyhow::Result<()>
        {
                eprintln!("{}", PERFT_TEST_7);
                assert2::assert!(perft_fen(PERFT_TEST_7, 1)?.nodes == 3);
                assert2::assert!(perft_fen(PERFT_TEST_7, 2)?.nodes == 189);
                assert2::assert!(perft_fen(PERFT_TEST_7, 3)?.nodes == 6_426);
                assert2::assert!(perft_fen(PERFT_TEST_7, 4)?.nodes == 329_838);
                assert2::assert!(perft_fen(PERFT_TEST_7, 5)?.nodes == 11_083_918);
                Ok(())
        }

        #[test]
        fn perft_8() -> anyhow::Result<()>
        {
                eprintln!("{}", PERFT_TEST_8);
                assert2::assert!(perft_fen(PERFT_TEST_8, 1)?.nodes == 36);
                assert2::assert!(perft_fen(PERFT_TEST_8, 2)?.nodes == 851);
                assert2::assert!(perft_fen(PERFT_TEST_8, 3)?.nodes == 29_061);
                assert2::assert!(perft_fen(PERFT_TEST_8, 4)?.nodes == 768_770);
                assert2::assert!(perft_fen(PERFT_TEST_8, 5)?.nodes == 25_251_451);
                Ok(())
        }
}
