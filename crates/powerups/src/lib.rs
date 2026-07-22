use common::{
    GAME_AREA_TOP, POWERUP_DURATION_DOUBLE_POINTS, POWERUP_DURATION_FREEZE,
    POWERUP_DURATION_FRENZY, POWERUP_DURATION_INVINCIBLE, POWERUP_DURATION_MAGNET,
    POWERUP_DURATION_PATHFIND, POWERUP_DURATION_SLOW_MO, POWERUP_DURATION_SPEED_BOOST, Position,
    PowerupType, SNAKE_BLOCK,
};
use snake::{ActivePowerup, GameContext, Powerup};

pub fn spawn_powerup(position: Position, powerup_type: PowerupType) -> Powerup {
    Powerup::new(position, powerup_type)
}

pub fn powerup_duration(powerup_type: PowerupType) -> f64 {
    match powerup_type {
        PowerupType::SpeedBoost => POWERUP_DURATION_SPEED_BOOST,
        PowerupType::SlowMo => POWERUP_DURATION_SLOW_MO,
        PowerupType::DoublePoints => POWERUP_DURATION_DOUBLE_POINTS,
        PowerupType::Invincible => POWERUP_DURATION_INVINCIBLE,
        PowerupType::Pathfind => POWERUP_DURATION_PATHFIND,
        PowerupType::Frenzy => POWERUP_DURATION_FRENZY,
        PowerupType::Magnet => POWERUP_DURATION_MAGNET,
        PowerupType::Freeze => POWERUP_DURATION_FREEZE,
        _ => 0.0,
    }
}

pub fn recalculate_speed(game: &mut GameContext) {
    let mut speed = game.base_speed as f64;
    for active in game.active_powerups.iter().flatten() {
        match active.powerup_type {
            PowerupType::SpeedBoost => speed *= 1.3,
            PowerupType::Frenzy => speed *= 1.5,
            PowerupType::SlowMo => speed -= 3.0,
            _ => {}
        }
    }
    speed = speed.max(5.0);
    game.current_speed = speed as i32;
}

pub fn apply_powerup_effect(game: &mut GameContext, powerup_type: PowerupType) {
    if powerup_type == PowerupType::None {
        return;
    }

    if powerup_duration(powerup_type) <= 0.0 {
        game.last_powerup_text = format!("{:?} PICKED UP", powerup_type);
        game.last_powerup_display_time = game.start_time;
        recalculate_speed(game);
        return;
    }

    if let Some(existing) = game
        .active_powerups
        .iter_mut()
        .find(|slot| matches!(slot, Some(active) if active.powerup_type == powerup_type))
    {
        *existing = Some(ActivePowerup {
            powerup_type,
            end_time: game.start_time + powerup_duration(powerup_type),
        });
        return;
    }

    if game.powerup_count < common::MAX_POWERUPS {
        game.active_powerups[game.powerup_count] = Some(ActivePowerup {
            powerup_type,
            end_time: game.start_time + powerup_duration(powerup_type),
        });
        game.powerup_count += 1;
    }
    recalculate_speed(game);
}

pub fn update_active_powerups(game: &mut GameContext, current_time: f64) {
    let mut write_index = 0;
    for index in 0..game.powerup_count {
        if let Some(active) = game.active_powerups[index] {
            if current_time > active.end_time {
                let _ = game.active_powerups[index].take();
            } else {
                game.active_powerups[write_index] = game.active_powerups[index];
                write_index += 1;
            }
        }
    }
    game.powerup_count = write_index;
    recalculate_speed(game);
}

pub fn random_powerup_type(random: u8) -> PowerupType {
    match random % 12 {
        0 => PowerupType::SpeedBoost,
        1 => PowerupType::SlowMo,
        2 => PowerupType::DoublePoints,
        3 => PowerupType::Invincible,
        4 => PowerupType::Pathfind,
        5 => PowerupType::Frenzy,
        6 => PowerupType::Magnet,
        7 => PowerupType::Freeze,
        8 => PowerupType::Shrink,
        9 => PowerupType::Grow,
        10 => PowerupType::Teleport,
        _ => PowerupType::Split,
    }
}

pub fn powerup_position(random_x: i32, random_y: i32) -> Position {
    Position {
        x: random_x * SNAKE_BLOCK,
        y: GAME_AREA_TOP + random_y * SNAKE_BLOCK,
    }
}

pub fn is_powerup_target(powerup_type: PowerupType) -> bool {
    matches!(
        powerup_type,
        PowerupType::Pathfind | PowerupType::DoublePoints | PowerupType::Frenzy
    )
}

pub fn pathfind_target(game: &GameContext) -> Option<Position> {
    if game.food.active {
        return Some(game.food.pos);
    }
    if game.powerup.active && is_powerup_target(game.powerup.powerup_type) {
        return Some(game.powerup.pos);
    }
    None
}
