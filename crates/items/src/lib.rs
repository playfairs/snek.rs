use common::{ItemType, Position, SNAKE_BLOCK};
use snake::Food;

pub fn spawn_food(position: Position, item_type: ItemType) -> Food {
    Food::new(position, item_type)
}

pub fn random_fruit_type(random: u8) -> ItemType {
    if random < 55 {
        ItemType::Apple
    } else {
        ItemType::Banana
    }
}

pub fn collision_with_food(snake_head: Position, food: &Food) -> bool {
    food.active
        && (snake_head.x - food.pos.x).abs() < SNAKE_BLOCK
        && (snake_head.y - food.pos.y).abs() < SNAKE_BLOCK
}
