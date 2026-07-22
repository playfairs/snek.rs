use common::{
    DISPLAY_WIDTH, GAME_AREA_BOTTOM, GAME_AREA_TOP, GameMode, GameStatus, ItemType, MAX_POWERUPS,
    MAX_SNAKE_LENGTH, Position, PowerupType, SNAKE_BLOCK, SNAKE_SPEED, SnakeSkin,
};

#[derive(Clone, Debug)]
pub struct Snake {
    pub segments: [Position; MAX_SNAKE_LENGTH],
    pub length: usize,
    pub dx: i32,
    pub dy: i32,
    pub skin: SnakeSkin,
}

impl Default for Snake {
    fn default() -> Self {
        Self {
            segments: [Position { x: 0, y: 0 }; MAX_SNAKE_LENGTH],
            length: 1,
            dx: 0,
            dy: 0,
            skin: SnakeSkin::Default,
        }
    }
}

impl Snake {
    pub fn new(skin: SnakeSkin, start_x: i32, start_y: i32) -> Self {
        Self {
            skin,
            segments: [Position { x: 0, y: 0 }; MAX_SNAKE_LENGTH],
            length: 1,
            dx: 0,
            dy: 0,
        }
        .with_head(Position {
            x: start_x,
            y: start_y,
        })
    }

    fn with_head(mut self, head: Position) -> Self {
        self.segments[0] = head;
        self
    }

    pub fn head(&self) -> Position {
        self.segments[self.length.saturating_sub(1)]
    }

    pub fn update_direction(&mut self, action: InputAction) {
        if action == InputAction::Up && self.dy == 0 {
            self.dx = 0;
            self.dy = -SNAKE_BLOCK;
        } else if action == InputAction::Down && self.dy == 0 {
            self.dx = 0;
            self.dy = SNAKE_BLOCK;
        } else if action == InputAction::Left && self.dx == 0 {
            self.dx = -SNAKE_BLOCK;
            self.dy = 0;
        } else if action == InputAction::Right && self.dx == 0 {
            self.dx = SNAKE_BLOCK;
            self.dy = 0;
        }
    }

    pub fn update_position(&mut self) {
        let head = self.head();
        let mut new_head = head;
        new_head.x += self.dx;
        new_head.y += self.dy;

        if new_head.y < GAME_AREA_TOP {
            new_head.y = GAME_AREA_BOTTOM - SNAKE_BLOCK;
        } else if new_head.y >= GAME_AREA_BOTTOM {
            new_head.y = GAME_AREA_TOP;
        }
        if new_head.x < 0 {
            new_head.x = DISPLAY_WIDTH - SNAKE_BLOCK;
        } else if new_head.x >= DISPLAY_WIDTH {
            new_head.x = 0;
        }

        for index in 0..self.length.saturating_sub(1) {
            self.segments[index] = self.segments[index + 1];
        }
        self.segments[self.length.saturating_sub(1)] = new_head;
    }

    pub fn check_self_collision(&self) -> bool {
        let head = self.head();
        (0..self.length.saturating_sub(1))
            .any(|index| self.segments[index].x == head.x && self.segments[index].y == head.y)
    }

    pub fn collides_with(&self, position: Position) -> bool {
        let head = self.head();
        head.x == position.x && head.y == position.y
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InputAction {
    Up,
    Down,
    Left,
    Right,
    Pause,
    Quit,
    None,
}

pub fn resolve_input(action: Option<InputAction>, _snake: &Snake) -> InputAction {
    action.unwrap_or(InputAction::None)
}

#[derive(Clone, Debug)]
pub struct Food {
    pub pos: Position,
    pub item_type: ItemType,
    pub active: bool,
    pub spawn_time: f64,
    pub lifetime: f64,
}

impl Food {
    pub fn new(pos: Position, item_type: ItemType) -> Self {
        Self {
            pos,
            item_type,
            active: true,
            spawn_time: 0.0,
            lifetime: if item_type == ItemType::Bomb {
                5.0
            } else {
                0.0
            },
        }
    }
}

#[derive(Clone, Debug)]
pub struct Powerup {
    pub pos: Position,
    pub powerup_type: PowerupType,
    pub active: bool,
    pub spawn_time: f64,
}

impl Powerup {
    pub fn new(pos: Position, powerup_type: PowerupType) -> Self {
        Self {
            pos,
            powerup_type,
            active: true,
            spawn_time: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ActivePowerup {
    pub powerup_type: PowerupType,
    pub end_time: f64,
}

#[derive(Clone, Debug)]
pub struct GameContext {
    pub snake: Snake,
    pub food: Food,
    pub secondary_food: Food,
    pub powerup: Powerup,
    pub active_powerups: [Option<ActivePowerup>; MAX_POWERUPS],
    pub powerup_count: usize,
    pub mode_end_time: f64,
    pub mode: GameMode,
    pub score: i32,
    pub apples_eaten: i32,
    pub start_time: f64,
    pub powerup_spawn_time: f64,
    pub base_speed: i32,
    pub current_speed: i32,
    pub frozen: bool,
    pub last_powerup_text: String,
    pub last_powerup_display_time: f64,
    pub status: GameStatus,
}

impl Default for GameContext {
    fn default() -> Self {
        Self {
            snake: Snake::default(),
            food: Food::new(Position { x: 0, y: 0 }, ItemType::Apple),
            secondary_food: Food::new(Position { x: 0, y: 0 }, ItemType::Bomb),
            powerup: Powerup::new(Position { x: 0, y: 0 }, PowerupType::None),
            active_powerups: std::array::from_fn(|_| None),
            powerup_count: 0,
            mode_end_time: 0.0,
            mode: GameMode::Classic,
            score: 0,
            apples_eaten: 0,
            start_time: 0.0,
            powerup_spawn_time: 0.0,
            base_speed: SNAKE_SPEED,
            current_speed: SNAKE_SPEED,
            frozen: false,
            last_powerup_text: String::new(),
            last_powerup_display_time: 0.0,
            status: GameStatus::Menu,
        }
    }
}
