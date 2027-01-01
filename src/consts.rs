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

pub const ZOBRIST_SEED: u64 = 67;

pub const MILLIPSEC: u64 = 1_000;
pub const MICROPSEC: u64 = 1_000_000;
pub const NANOPSEC: u64 = 1_000_000_000;

pub const MOVETIME_BUFFER: u64 = 10;

pub const SEARCH_STOP_CHECK: u32 = 1 << 12;

pub const BPKBYTE: u64 = 1 << 10;
pub const BPMBYTE: u64 = 1 << 20;
pub const BPGBYTE: u64 = 1 << 30;

pub const TTABLE_SIZE: u64 = 256 * BPMBYTE;

pub const SEARCH_INF: i32 = 1e9 as i32;
pub const SEARCH_CMED: i32 = -SEARCH_INF + 1;
pub const SEARCH_CMED_BOUND: i32 = SEARCH_CMED + MAX_UNDOS as i32;

pub const DEFAULT_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
