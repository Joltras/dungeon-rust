// Room constants
pub const MAX_DOOR_AMOUNT: u8 = 4;
pub const ROOM_WIDTH: i32 = 120;
pub const ROOM_HEIGHT: i32 = 60;

pub const JSON_SUFFIX: &str = ".json";
pub const DEFAULT_FLOOR_NAME: &str = "floor";
pub const DEFAULT_FLOOR_DIRECTORY: &str = "generation";

// Floor
pub const FLOOR_WIDTH: i32 = 9;
pub const FLOOR_HEIGHT: i32 = 8;
pub const MAX_ROOMS: i32 = 20;

pub const START_ROOM_POSITION: (i32, i32) = (4, 3);
pub const START_ROOM_RESEED_MIN_ROOMS: i32 = 16;
pub const MAX_START_ROOM_RESEEDS: i32 = 10;

/// Neighbours the secret room needs, lowered after `SECRET_ROOM_ATTEMPTS` failed attempts
pub const SECRET_ROOM_MIN_NEIGHBOURS: [usize; 2] = [3, 2];

pub const SECRET_ROOM_ATTEMPTS: i32 = 300;
pub const REQUIRED_DEAD_ENDS: i32 = 3;
pub const MAX_GENERATION_ATTEMPTS: i32 = 200;

pub const BIG_BOSS_ROOM_CHANCE: f64 = 0.1;
pub const LONG_BOSS_ROOM_CHANCE: f64 = 0.2;
pub const BOSS_ROOM_CANDIDATES: i32 = 2;
