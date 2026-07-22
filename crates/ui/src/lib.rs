use common::GameStats;
use game::Game;

pub fn status_summary(game: &Game, stats: &GameStats) -> Vec<String> {
    vec![
        format!("Score: {}", game.context.score),
        format!("Length: {}", game.context.snake.length),
        format!("High: {}", stats.high_score),
        format!("Apples: {}", game.context.apples_eaten),
    ]
}
