pub const DISPLAY_WIDTH: i32 = 1000;
pub const DISPLAY_HEIGHT: i32 = 800;
pub const HEADER_HEIGHT: i32 = 70;
pub const GAME_AREA_TOP: i32 = HEADER_HEIGHT;
pub const SNAKE_BLOCK: i32 = 20;
pub const GAME_AREA_ROWS: i32 = (DISPLAY_HEIGHT - GAME_AREA_TOP) / SNAKE_BLOCK;
pub const GAME_AREA_HEIGHT: i32 = GAME_AREA_ROWS * SNAKE_BLOCK;
pub const GAME_AREA_BOTTOM: i32 = GAME_AREA_TOP + GAME_AREA_HEIGHT;
pub const SNAKE_SPEED: i32 = 10;
pub const POWERUP_DURATION: f64 = 10.0;
pub const POWERUP_ITEM_LIFETIME: f64 = 10.0;
pub const POWERUP_INITIAL_SPAWN_DELAY: f64 = 5.0;
pub const POWERUP_SPAWN_DELAY_VARIANCE: i32 = 10;
pub const POWERUP_DURATION_SPEED_BOOST: f64 = 10.0;
pub const POWERUP_DURATION_SLOW_MO: f64 = 10.0;
pub const POWERUP_DURATION_DOUBLE_POINTS: f64 = 30.0;
pub const POWERUP_DURATION_INVINCIBLE: f64 = 10.0;
pub const POWERUP_DURATION_PATHFIND: f64 = 15.0;
pub const POWERUP_DURATION_FRENZY: f64 = 20.0;
pub const POWERUP_DURATION_MAGNET: f64 = 10.0;
pub const POWERUP_DURATION_FREEZE: f64 = 5.0;
pub const POWERUP_DURATION_SHRINK: f64 = 0.0;
pub const POWERUP_DURATION_GROW: f64 = 0.0;
pub const POWERUP_DURATION_TELEPORT: f64 = 0.0;
pub const POWERUP_DURATION_SPLIT: f64 = 0.0;
pub const POWERUP_DURATION_RANDOM: f64 = 0.0;
pub const FRENZY_FOOD_SPAWN_INTERVAL: f64 = 4.0;
pub const TIME_ATTACK_DURATION: f64 = 60.0;
pub const MAX_SNAKE_LENGTH: usize = 1000;
pub const MAX_POWERUPS: usize = 6;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PowerupType {
    SpeedBoost,
    SlowMo,
    DoublePoints,
    Invincible,
    Pathfind,
    Frenzy,
    Magnet,
    Freeze,
    Shrink,
    Grow,
    Teleport,
    Split,
    None,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ItemType {
    Apple,
    Banana,
    Bomb,
    None,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameMode {
    Classic,
    Challenge,
    TimeAttack,
    Endless,
    Berserk,
    Maze,
    Survival,
    GhostRun,
    Inverse,
    RainbowRun,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Difficulty {
    Easy,
    Normal,
    Hard,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameStatus {
    Running,
    Over,
    Quit,
    Menu,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Clone, Debug)]
pub struct GameStats {
    pub high_score: i32,
    pub total_apples: i32,
    pub games_played: i32,
    pub powerups_collected: i32,
    pub best_time: f64,
}

impl Default for GameStats {
    fn default() -> Self {
        Self {
            high_score: 0,
            total_apples: 0,
            games_played: 0,
            powerups_collected: 0,
            best_time: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GameSettings {
    pub sound_enabled: bool,
    pub music_enabled: bool,
    pub volume: f64,
    pub current_skin: SnakeSkin,
    pub difficulty: Difficulty,
    pub mode: GameMode,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            sound_enabled: true,
            music_enabled: true,
            volume: 1.0,
            current_skin: SnakeSkin::Default,
            difficulty: Difficulty::Normal,
            mode: GameMode::Classic,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SnakeSkin {
    Default,
    Blue,
    Red,
    Rainbow,
    Purple,
    Gold,
    Cyan,
    Neon,
    Holographic,
    Monochrome,
    Chromatic,
    Cosmic,
    Chrome,
    Bubble,
    Shadow,
    Solar,
    Aqua,
    Midnight,
}

impl SnakeSkin {
    pub const fn all() -> [Self; 18] {
        [
            Self::Default,
            Self::Blue,
            Self::Red,
            Self::Rainbow,
            Self::Purple,
            Self::Gold,
            Self::Cyan,
            Self::Neon,
            Self::Holographic,
            Self::Monochrome,
            Self::Chromatic,
            Self::Cosmic,
            Self::Chrome,
            Self::Bubble,
            Self::Shadow,
            Self::Solar,
            Self::Aqua,
            Self::Midnight,
        ]
    }
}
