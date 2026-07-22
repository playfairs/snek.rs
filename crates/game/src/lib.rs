use std::time::{SystemTime, UNIX_EPOCH};

use common::{
    DISPLAY_WIDTH, Difficulty, GAME_AREA_HEIGHT, GAME_AREA_TOP, GameMode, GameSettings, GameStats,
    GameStatus, ItemType, POWERUP_INITIAL_SPAWN_DELAY, POWERUP_ITEM_LIFETIME,
    POWERUP_SPAWN_DELAY_VARIANCE, Position, PowerupType, SNAKE_BLOCK, TIME_ATTACK_DURATION,
};
use items::{collision_with_food, random_fruit_type, spawn_food};
use powerups::{
    apply_powerup_effect, random_powerup_type, recalculate_speed, spawn_powerup,
    update_active_powerups,
};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use snake::{GameContext, InputAction, Snake};

#[derive(Default)]
pub struct Game {
    pub context: GameContext,
}

impl Game {
    pub fn init(&mut self, settings: &GameSettings, stats: &mut GameStats) {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let mut rng = StdRng::seed_from_u64(seed);

        self.context.snake = Snake::new(
            settings.current_skin,
            DISPLAY_WIDTH / 2,
            GAME_AREA_TOP + (GAME_AREA_HEIGHT / 2),
        );
        self.context.powerup.active = false;
        self.context.powerup_spawn_time = 0.0;
        self.context.powerup_count = 0;
        self.context.secondary_food.active = false;
        self.context.frozen = false;
        self.context.last_powerup_text.clear();
        self.context.last_powerup_display_time = 0.0;
        self.context.mode = settings.mode;
        self.context.start_time = current_time();
        self.context.powerup_spawn_time = self.context.start_time
            + POWERUP_INITIAL_SPAWN_DELAY
            + rng.random_range(0..POWERUP_SPAWN_DELAY_VARIANCE) as f64;
        self.context.food = spawn_food(
            random_position(&mut rng),
            random_fruit_type(rng.random_range(0..100) as u8),
        );
        self.context.secondary_food.active = false;
        self.context.score = 0;
        self.context.apples_eaten = 0;
        self.context.mode_end_time = if self.context.mode == GameMode::TimeAttack {
            self.context.start_time + TIME_ATTACK_DURATION
        } else {
            0.0
        };
        self.context.base_speed = base_speed(settings.difficulty)
            + if self.context.mode == GameMode::Challenge {
                2
            } else {
                0
            };
        self.context.current_speed = self.context.base_speed;
        self.context.status = GameStatus::Running;
        stats.games_played += 1;
        recalculate_speed(&mut self.context);
    }

    pub fn tick(
        &mut self,
        input: InputAction,
        current_time: f64,
        _settings: &GameSettings,
    ) -> bool {
        match input {
            InputAction::Quit => {
                self.context.status = GameStatus::Quit;
                return false;
            }
            InputAction::Pause => {
                return true;
            }
            InputAction::Up | InputAction::Down | InputAction::Left | InputAction::Right => {
                self.context.snake.update_direction(input);
            }
            InputAction::None => {}
        }

        if self.context.status != GameStatus::Running {
            return false;
        }

        if !self.context.powerup.active && current_time > self.context.powerup_spawn_time {
            self.context.powerup =
                spawn_powerup(random_position_for_spawn(), random_powerup_type(0));
            self.context.powerup_spawn_time = current_time + POWERUP_INITIAL_SPAWN_DELAY + 0.0;
        }

        update_active_powerups(&mut self.context, current_time);

        if self.context.powerup.active
            && current_time - self.context.powerup.spawn_time > POWERUP_ITEM_LIFETIME
        {
            self.context.powerup.active = false;
        }

        if !self.context.food.active {
            self.context.food = spawn_food(random_position_for_spawn(), random_fruit_type(50));
        }

        if self.context.mode == GameMode::TimeAttack && current_time >= self.context.mode_end_time {
            self.context.status = GameStatus::Over;
            return false;
        }

        let mut frozen = false;
        for active in self.context.active_powerups.iter().flatten() {
            if active.powerup_type == PowerupType::Freeze {
                frozen = true;
                break;
            }
        }
        self.context.frozen = frozen;
        if !frozen {
            self.context.snake.update_position();
        }

        if self.context.snake.check_self_collision() {
            self.context.status = GameStatus::Over;
            return false;
        }

        if collision_with_food(self.context.snake.head(), &self.context.food) {
            self.context.food.active = false;
            self.context.snake.length += 1;
            self.context.snake.segments[self.context.snake.length.saturating_sub(1)] =
                self.context.snake.segments[self.context.snake.length.saturating_sub(2)];
            self.context.apples_eaten += 1;
            let mut points = if self.context.food.item_type == ItemType::Banana {
                15
            } else {
                10
            };
            for active in self.context.active_powerups.iter().flatten() {
                if active.powerup_type == PowerupType::DoublePoints {
                    points *= 2;
                    break;
                }
            }
            self.context.score += points;
            self.context.food = spawn_food(random_position_for_spawn(), random_fruit_type(50));
        }

        if self.context.powerup.active
            && self.context.snake.head().x == self.context.powerup.pos.x
            && self.context.snake.head().y == self.context.powerup.pos.y
        {
            let powerup_type = self.context.powerup.powerup_type;
            apply_powerup_effect(&mut self.context, powerup_type);
            self.context.powerup.active = false;
        }

        if self.context.mode == GameMode::TimeAttack
            && self.context.start_time > self.context.mode_end_time
        {
            self.context.status = GameStatus::Over;
        }

        true
    }
}

pub fn current_time() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs_f64()
}

fn base_speed(difficulty: Difficulty) -> i32 {
    match difficulty {
        Difficulty::Easy => 8,
        Difficulty::Hard => 15,
        _ => 10,
    }
}

fn random_position(rng: &mut StdRng) -> Position {
    Position {
        x: (rng.random_range(0..(DISPLAY_WIDTH / SNAKE_BLOCK))) * SNAKE_BLOCK,
        y: GAME_AREA_TOP + (rng.random_range(0..(GAME_AREA_HEIGHT / SNAKE_BLOCK))) * SNAKE_BLOCK,
    }
}

fn random_position_for_spawn() -> Position {
    Position {
        x: (rand::random::<i32>().rem_euclid(DISPLAY_WIDTH / SNAKE_BLOCK)) * SNAKE_BLOCK,
        y: GAME_AREA_TOP
            + (rand::random::<i32>().rem_euclid(GAME_AREA_HEIGHT / SNAKE_BLOCK)) * SNAKE_BLOCK,
    }
}
