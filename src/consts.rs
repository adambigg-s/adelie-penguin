pub const BOARD_RANK: usize = 8;
pub const BOARD_FILE: usize = 8;
pub const BOARD_SIZE: usize = 64;

pub const BOARD_PIECE_COUNT: usize = 32;
pub const SIDE_PIECE_COUNT: usize = 16;

pub const HFMV_START: usize = 0;
pub const FLMV_START: usize = 1;

pub const MAX_MOVES: usize = 256;
pub const MAX_UNDOS: usize = 128;

pub const UNIQUE_CLASSES: usize = 6;
pub const UNIQUE_SIDES: usize = 2;
pub const UNIQUE_CASTLES: usize = 4;

pub const DEFAULT_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

pub const ZOBRIST_SEED: u64 = 67;

pub const MILLIPSEC: u128 = 1e3 as u128;
pub const MICROPSEC: u128 = 1e6 as u128;
pub const NANOPSEC: u128 = 1e9 as u128;
