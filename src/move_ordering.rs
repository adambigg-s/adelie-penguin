use crate::chess::*;
use crate::consts::*;
use crate::moves::*;

const QUIET: i32 = 0;
const LOUD: i32 = 10;
const CAPOFF: i32 = 100;

#[derive(Debug)]
pub struct LazyOrdering<'r>
{
        mvs: &'r mut [Mv],
        val: [i32; MAX_MOVES],
        head: usize,
        tail: usize,
}

impl<'r> LazyOrdering<'r>
{
        pub fn new(mvs: &'r mut MvSet, pos: &Position, always_first: Option<Mv>) -> Self
        {
                let mut val = [0; MAX_MOVES];
                for (score, &mv) in val.iter_mut().zip(mvs.iter())
                {
                        *score = Self::mvv_lva(mv, pos)
                }

                let head = 0;
                let mut tail = 0;
                if let Some(first) = always_first
                        && let Some(pos) = mvs.iter().position(|&m| m == first)
                {
                        mvs.swap(head, pos);
                        val.swap(head, pos);
                        tail += 1;
                }

                Self {
                        mvs,
                        val,
                        head,
                        tail,
                }
        }

        fn lazy_selection(&mut self)
        {
                let mut i = self.head;
                for j in self.head + 1 .. self.mvs.len()
                {
                        if self.val[j] > self.val[i]
                        {
                                i = j;
                        }
                }

                if self.val[i] == QUIET
                {
                        self.tail = self.mvs.len();
                }
                else
                {
                        self.mvs.swap(self.head, i);
                        self.val.swap(self.head, i);
                }
        }

        // https://chessprogramming.org/MVV-LVA
        fn mvv_lva(mv: Mv, pos: &Position) -> i32
        {
                let a = pos.board.pieces[mv.from.as_offset()];
                let v = pos.board.pieces[mv.to.as_offset()];

                match (a, v)
                {
                        | (Some(a), Some(v)) =>
                        {
                                CAPOFF + LOUD * v.class as usize as i32 - a.class as usize as i32
                        }
                        | (Some(_), _) =>
                        {
                                match mv.kind
                                {
                                        | EnPassant | Castle => CAPOFF,
                                        | QuietPromotion(class) => CAPOFF + LOUD * class as i32,
                                        | _ => QUIET,
                                }
                        }
                        | _ => QUIET,
                }
        }
}

impl<'r> Iterator for LazyOrdering<'r>
{
        type Item = Mv;

        fn next(&mut self) -> Option<Self::Item>
        {
                if self.head == self.mvs.len()
                {
                        return None;
                }
                if self.head >= self.tail
                {
                        self.lazy_selection();
                }
                self.head += 1;
                Some(self.mvs[self.head - 1])
        }
}

#[cfg(test)]
mod tests
{
        use super::*;
        use crate::attacks::*;
        use crate::fen::*;
        use crate::search::*;
        use crate::types::*;

        #[test]
        fn mvv_lva() -> anyhow::Result<()>
        {
                MvCache::generate();
                let pos = Position::from_fen("8/8/4q3/3P1Q2/8/8/8/K7 w KQkq - 0 1")?;
                let mut search = Search {
                        pos,
                        ..Default::default()
                };
                let mut mvs = search.pos.mvs();
                let mut orderer = LazyOrdering::new(&mut mvs, &pos, None);
                assert2::assert!(
                        orderer.next()
                                == Some(Mv {
                                        from: Tile::D5,
                                        to: Tile::E6,
                                        kind: Capture
                                })
                );
                assert2::assert!(
                        orderer.next()
                                == Some(Mv {
                                        from: Tile::F5,
                                        to: Tile::E6,
                                        kind: Capture
                                })
                );
                assert2::assert!(orderer.all(|mv| mv.kind == Quiet));
                Ok(())
        }

        #[test]
        fn mvv_lva_always_first() -> anyhow::Result<()>
        {
                MvCache::generate();
                let pos = Position::from_fen("8/8/4q3/3P1Q2/8/8/8/K7 w KQkq - 0 1")?;
                let mut search = Search {
                        pos,
                        ..Default::default()
                };
                let mut mvs = search.pos.mvs();
                let kq = Mv {
                        from: Tile::A1,
                        to: Tile::A2,
                        kind: Quiet,
                };
                let mut orderer = LazyOrdering::new(&mut mvs, &pos, Some(kq));
                assert2::assert!(orderer.next() == Some(kq));
                assert2::assert!(
                        orderer.next()
                                == Some(Mv {
                                        from: Tile::D5,
                                        to: Tile::E6,
                                        kind: Capture
                                })
                );
                assert2::assert!(
                        orderer.next()
                                == Some(Mv {
                                        from: Tile::F5,
                                        to: Tile::E6,
                                        kind: Capture
                                })
                );
                assert2::assert!(orderer.all(|mv| mv.kind == Quiet));
                Ok(())
        }
}
