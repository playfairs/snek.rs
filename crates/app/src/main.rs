use common::{
    DISPLAY_HEIGHT, DISPLAY_WIDTH, Difficulty, GAME_AREA_HEIGHT, GAME_AREA_TOP, GameMode,
    GameSettings, GameStats, GameStatus, ItemType, Position, PowerupType, SNAKE_BLOCK, SnakeSkin,
};
use game::{Game, current_time};
use macroquad::prelude::*;
use snake::{Food, InputAction, Powerup};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AppScreen {
    Menu,
    Play,
    Paused,
    Settings,
    Stats,
    GameOver,
    Quit,
}

#[macroquad::main("Snek")]
async fn main() {
    let mut stats = GameStats::default();
    let mut game = Game::default();
    let mut settings = GameSettings::default();
    let mut screen = AppScreen::Menu;
    let mut paused = false;
    let mut accumulator = 0.0;

    loop {
        let delta = get_frame_time();
        accumulator += delta;

        let screen_w = screen_width();
        let screen_h = screen_height();
        handle_input(
            &mut screen,
            &mut paused,
            &mut settings,
            &mut game,
            &mut stats,
            screen_w,
            screen_h,
        );

        if screen == AppScreen::Play && !paused && accumulator >= 0.08 {
            let action = keyboard_action();
            let _ = game.tick(action, current_time(), &settings);
            if game.context.status == GameStatus::Over {
                stats.high_score = stats.high_score.max(game.context.score);
                screen = AppScreen::GameOver;
                paused = false;
            }
            accumulator = 0.0;
        }

        clear_background(BLACK);
        draw_ui(&game, &stats, &settings, &mut screen, &mut paused);

        if screen == AppScreen::Quit {
            break;
        }

        next_frame().await;
    }
}

fn handle_input(
    screen: &mut AppScreen,
    paused: &mut bool,
    settings: &mut GameSettings,
    game: &mut Game,
    stats: &mut GameStats,
    screen_w: f32,
    screen_h: f32,
) {
    let mouse_clicked = is_mouse_button_released(MouseButton::Left);
    let mouse = mouse_position();
    let (mx, my) = mouse;

    if *screen == AppScreen::Menu {
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
            *screen = AppScreen::Play;
            *paused = false;
            game.init(settings, stats);
        }
        let shell = panel_rect(
            screen_w * 0.08,
            screen_h * 0.1,
            screen_w * 0.84,
            screen_h * 0.76,
        );
        let button_w = (screen_w * 0.22).clamp(180.0, 240.0);
        let button_h = (screen_h * 0.07).clamp(44.0, 54.0);
        let x = shell.x + shell.w * 0.06;
        let play_rect = Rect::new(x, shell.y + 140.0, button_w, button_h);
        let settings_rect = Rect::new(x, shell.y + 200.0, button_w, button_h);
        let stats_rect = Rect::new(x, shell.y + 260.0, button_w, button_h);
        let quit_rect = Rect::new(x, shell.y + 320.0, button_w, button_h);

        if button_hit(mx, my, play_rect.x, play_rect.y, play_rect.w, play_rect.h) && mouse_clicked {
            *screen = AppScreen::Play;
            *paused = false;
            game.init(settings, stats);
        }
        if button_hit(
            mx,
            my,
            settings_rect.x,
            settings_rect.y,
            settings_rect.w,
            settings_rect.h,
        ) && mouse_clicked
        {
            *screen = AppScreen::Settings;
        }
        if button_hit(
            mx,
            my,
            stats_rect.x,
            stats_rect.y,
            stats_rect.w,
            stats_rect.h,
        ) && mouse_clicked
        {
            *screen = AppScreen::Stats;
        }
        if button_hit(mx, my, quit_rect.x, quit_rect.y, quit_rect.w, quit_rect.h) && mouse_clicked {
            *screen = AppScreen::Quit;
        }
    }

    if *screen == AppScreen::Settings {
        let shell = panel_rect(
            screen_w * 0.08,
            screen_h * 0.08,
            screen_w * 0.84,
            screen_h * 0.8,
        );
        let button_w = (screen_w * 0.22).clamp(180.0, 240.0);
        let button_h = (screen_h * 0.06).clamp(40.0, 48.0);
        let x = shell.x + shell.w * 0.08;
        let sfx_rect = Rect::new(x, shell.y + 140.0, button_w, button_h);
        let music_rect = Rect::new(x, shell.y + 200.0, button_w, button_h);
        let skin_rect = Rect::new(x, shell.y + 260.0, button_w, button_h);
        let difficulty_rect = Rect::new(x, shell.y + 320.0, button_w, button_h);
        let mode_rect = Rect::new(x, shell.y + 380.0, button_w, button_h);
        let back_rect = Rect::new(x, shell.y + 440.0, button_w, button_h);

        if button_hit(mx, my, sfx_rect.x, sfx_rect.y, sfx_rect.w, sfx_rect.h) && mouse_clicked {
            settings.sound_enabled = !settings.sound_enabled;
        }
        if button_hit(
            mx,
            my,
            music_rect.x,
            music_rect.y,
            music_rect.w,
            music_rect.h,
        ) && mouse_clicked
        {
            settings.music_enabled = !settings.music_enabled;
        }
        if button_hit(mx, my, skin_rect.x, skin_rect.y, skin_rect.w, skin_rect.h) && mouse_clicked {
            settings.current_skin = next_skin(settings.current_skin);
        }
        if button_hit(
            mx,
            my,
            difficulty_rect.x,
            difficulty_rect.y,
            difficulty_rect.w,
            difficulty_rect.h,
        ) && mouse_clicked
        {
            settings.difficulty = next_difficulty(settings.difficulty);
        }
        if button_hit(mx, my, mode_rect.x, mode_rect.y, mode_rect.w, mode_rect.h) && mouse_clicked {
            settings.mode = next_mode(settings.mode);
        }
        if button_hit(mx, my, back_rect.x, back_rect.y, back_rect.w, back_rect.h) && mouse_clicked {
            *screen = AppScreen::Menu;
        }
    }

    if *screen == AppScreen::Stats {
        let shell = panel_rect(
            screen_w * 0.14,
            screen_h * 0.18,
            screen_w * 0.72,
            screen_h * 0.58,
        );
        let back_rect = Rect::new(shell.x + 24.0, shell.y + shell.h - 72.0, 220.0, 46.0);
        if button_hit(mx, my, back_rect.x, back_rect.y, back_rect.w, back_rect.h) && mouse_clicked {
            *screen = AppScreen::Menu;
        }
    }

    if *screen == AppScreen::Paused {
        let overlay = panel_rect(
            screen_w * 0.28,
            screen_h * 0.3,
            screen_w * 0.44,
            screen_h * 0.24,
        );
        let resume_rect = Rect::new(overlay.x + 24.0, overlay.y + 122.0, 170.0, 46.0);
        let menu_rect = Rect::new(overlay.x + 214.0, overlay.y + 122.0, 170.0, 46.0);
        if button_hit(
            mx,
            my,
            resume_rect.x,
            resume_rect.y,
            resume_rect.w,
            resume_rect.h,
        ) && mouse_clicked
        {
            *paused = false;
            *screen = AppScreen::Play;
        }
        if button_hit(mx, my, menu_rect.x, menu_rect.y, menu_rect.w, menu_rect.h) && mouse_clicked {
            *screen = AppScreen::Menu;
            *paused = false;
        }
    }

    if *screen == AppScreen::GameOver {
        let shell = panel_rect(
            screen_w * 0.2,
            screen_h * 0.24,
            screen_w * 0.6,
            screen_h * 0.4,
        );
        let play_rect = Rect::new(shell.x + 24.0, shell.y + 170.0, 220.0, 54.0);
        let menu_rect = Rect::new(shell.x + 260.0, shell.y + 170.0, 220.0, 54.0);
        if button_hit(mx, my, play_rect.x, play_rect.y, play_rect.w, play_rect.h) && mouse_clicked {
            game.init(settings, stats);
            *screen = AppScreen::Play;
            *paused = false;
        }
        if button_hit(mx, my, menu_rect.x, menu_rect.y, menu_rect.w, menu_rect.h) && mouse_clicked {
            *screen = AppScreen::Menu;
            *paused = false;
        }
    }

    if *screen == AppScreen::Play {
        if is_key_pressed(KeyCode::Escape) {
            *paused = true;
            *screen = AppScreen::Paused;
        }
        if is_key_pressed(KeyCode::P) {
            *paused = !*paused;
            if *paused {
                *screen = AppScreen::Paused;
            } else {
                *screen = AppScreen::Play;
            }
        }
    } else if *screen == AppScreen::Paused {
        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) {
            *paused = false;
            *screen = AppScreen::Play;
        }
    }
}

fn keyboard_action() -> InputAction {
    if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) {
        return InputAction::Up;
    }
    if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
        return InputAction::Down;
    }
    if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
        return InputAction::Left;
    }
    if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
        return InputAction::Right;
    }
    InputAction::None
}

fn draw_ui(
    game: &Game,
    stats: &GameStats,
    settings: &GameSettings,
    screen: &mut AppScreen,
    paused: &mut bool,
) {
    let screen_w = screen_width();
    let screen_h = screen_height();

    draw_rectangle(0.0, 0.0, screen_w, screen_h, color_u8!(8, 12, 18, 255));
    draw_rectangle(0.0, 0.0, screen_w, 72.0, color_u8!(16, 24, 35, 255));
    draw_rectangle_lines(0.0, 0.0, screen_w, 72.0, 2.0, color_u8!(76, 112, 154, 255));
    draw_text("SNEK", 28.0, 26.0, 48.0, color_u8!(120, 220, 180, 255));
    draw_text(
        "responsive arcade survival",
        28.0,
        56.0,
        20.0,
        color_u8!(170, 182, 196, 255),
    );

    match screen {
        AppScreen::Menu => draw_menu(screen_w, screen_h, stats, settings),
        AppScreen::Settings => draw_settings(screen_w, screen_h, settings),
        AppScreen::Stats => draw_stats(screen_w, screen_h, stats),
        AppScreen::Play | AppScreen::Paused => {
            draw_play_screen(game, stats, settings, screen_w, screen_h, paused)
        }
        AppScreen::GameOver => draw_game_over(screen_w, screen_h, game, stats),
        AppScreen::Quit => {}
    }
}

fn draw_menu(screen_w: f32, screen_h: f32, stats: &GameStats, settings: &GameSettings) {
    let shell = panel_rect(
        screen_w * 0.08,
        screen_h * 0.1,
        screen_w * 0.84,
        screen_h * 0.76,
    );
    draw_panel(
        shell,
        color_u8!(22, 30, 41, 255),
        color_u8!(78, 108, 132, 255),
    );
    draw_text(
        "MAIN MENU",
        shell.x + 24.0,
        shell.y + 32.0,
        36.0,
        color_u8!(255, 212, 110, 255),
    );
    draw_text(
        "Fast, clean arcade survival with polished panels and responsive controls.",
        shell.x + 24.0,
        shell.y + 72.0,
        22.0,
        color_u8!(180, 192, 206, 255),
    );

    let button_w = (screen_w * 0.22).clamp(180.0, 240.0);
    let button_h = (screen_h * 0.07).clamp(44.0, 54.0);
    let x = shell.x + shell.w * 0.06;
    let play_rect = Rect::new(x, shell.y + 140.0, button_w, button_h);
    let settings_rect = Rect::new(x, shell.y + 200.0, button_w, button_h);
    let stats_rect = Rect::new(x, shell.y + 260.0, button_w, button_h);
    let quit_rect = Rect::new(x, shell.y + 320.0, button_w, button_h);

    draw_button(play_rect, "PLAY GAME", false, false);
    draw_button(settings_rect, "SETTINGS", false, false);
    draw_button(stats_rect, "STATS", false, false);
    draw_button(quit_rect, "QUIT", false, false);

    let preview = panel_rect(
        shell.x + shell.w * 0.44,
        shell.y + 140.0,
        shell.w * 0.5,
        shell.h * 0.62,
    );
    draw_panel(
        preview,
        color_u8!(13, 18, 26, 255),
        color_u8!(56, 82, 104, 255),
    );
    draw_text(
        "CURRENT SETUP",
        preview.x + 16.0,
        preview.y + 24.0,
        22.0,
        color_u8!(255, 200, 120, 255),
    );
    draw_text(
        &format!("Skin: {:?}", settings.current_skin),
        preview.x + 16.0,
        preview.y + 60.0,
        24.0,
        WHITE,
    );
    draw_text(
        &format!("Mode: {:?}", settings.mode),
        preview.x + 16.0,
        preview.y + 92.0,
        24.0,
        WHITE,
    );
    draw_text(
        &format!("High Score: {}", stats.high_score),
        preview.x + 16.0,
        preview.y + 124.0,
        24.0,
        WHITE,
    );
    draw_text(
        "WASD / arrows move, P pauses, ESC backs out",
        preview.x + 16.0,
        preview.y + 170.0,
        20.0,
        color_u8!(168, 180, 196, 255),
    );
}

fn draw_settings(screen_w: f32, screen_h: f32, settings: &GameSettings) {
    let shell = panel_rect(
        screen_w * 0.08,
        screen_h * 0.08,
        screen_w * 0.84,
        screen_h * 0.8,
    );
    draw_panel(
        shell,
        color_u8!(20, 27, 37, 255),
        color_u8!(76, 108, 132, 255),
    );
    draw_text(
        "SETTINGS",
        shell.x + 24.0,
        shell.y + 32.0,
        36.0,
        color_u8!(124, 221, 188, 255),
    );
    draw_text(
        "Changes apply instantly for the current run.",
        shell.x + 24.0,
        shell.y + 70.0,
        20.0,
        color_u8!(176, 188, 202, 255),
    );

    let button_w = (screen_w * 0.22).clamp(180.0, 240.0);
    let button_h = (screen_h * 0.06).clamp(40.0, 48.0);
    let x = shell.x + shell.w * 0.08;
    let sfx_rect = Rect::new(x, shell.y + 140.0, button_w, button_h);
    let music_rect = Rect::new(x, shell.y + 200.0, button_w, button_h);
    let skin_rect = Rect::new(x, shell.y + 260.0, button_w, button_h);
    let difficulty_rect = Rect::new(x, shell.y + 320.0, button_w, button_h);
    let mode_rect = Rect::new(x, shell.y + 380.0, button_w, button_h);
    let back_rect = Rect::new(x, shell.y + 440.0, button_w, button_h);

    draw_button(sfx_rect, "SFX", false, false);
    draw_button(music_rect, "MUSIC", false, false);
    draw_button(skin_rect, "SKIN", false, false);
    draw_button(difficulty_rect, "DIFFICULTY", false, false);
    draw_button(mode_rect, "MODE", false, false);
    draw_button(back_rect, "BACK", false, false);

    draw_text(
        &format!("Sound: {}", bool_text(settings.sound_enabled)),
        shell.x + shell.w * 0.54,
        shell.y + 156.0,
        22.0,
        WHITE,
    );
    draw_text(
        &format!("Music: {}", bool_text(settings.music_enabled)),
        shell.x + shell.w * 0.54,
        shell.y + 216.0,
        22.0,
        WHITE,
    );
    draw_text(
        &format!("Skin: {:?}", settings.current_skin),
        shell.x + shell.w * 0.54,
        shell.y + 276.0,
        22.0,
        WHITE,
    );
    draw_text(
        &format!("Difficulty: {:?}", settings.difficulty),
        shell.x + shell.w * 0.54,
        shell.y + 336.0,
        22.0,
        WHITE,
    );
    draw_text(
        &format!("Mode: {:?}", settings.mode),
        shell.x + shell.w * 0.54,
        shell.y + 396.0,
        22.0,
        WHITE,
    );
}

fn draw_stats(screen_w: f32, screen_h: f32, stats: &GameStats) {
    let shell = panel_rect(
        screen_w * 0.14,
        screen_h * 0.18,
        screen_w * 0.72,
        screen_h * 0.58,
    );
    draw_panel(
        shell,
        color_u8!(20, 28, 40, 255),
        color_u8!(92, 134, 182, 255),
    );
    draw_text(
        "STATISTICS",
        shell.x + 24.0,
        shell.y + 32.0,
        36.0,
        color_u8!(150, 225, 255, 255),
    );
    let y = shell.y + 90.0;
    draw_text(
        &format!("High Score: {}", stats.high_score),
        shell.x + 24.0,
        y,
        24.0,
        WHITE,
    );
    draw_text(
        &format!("Games Played: {}", stats.games_played),
        shell.x + 24.0,
        y + 36.0,
        24.0,
        WHITE,
    );
    draw_text(
        &format!("Apples Eaten: {}", stats.total_apples),
        shell.x + 24.0,
        y + 72.0,
        24.0,
        WHITE,
    );
    draw_text(
        &format!("Powerups Collected: {}", stats.powerups_collected),
        shell.x + 24.0,
        y + 108.0,
        24.0,
        WHITE,
    );
    draw_text(
        &format!("Best Time: {:.1}s", stats.best_time),
        shell.x + 24.0,
        y + 144.0,
        24.0,
        color_u8!(170, 184, 198, 255),
    );
    draw_button(
        Rect::new(shell.x + 24.0, shell.y + shell.h - 72.0, 220.0, 46.0),
        "BACK",
        false,
        false,
    );
}

fn draw_game_over(screen_w: f32, screen_h: f32, game: &Game, stats: &GameStats) {
    let shell = panel_rect(
        screen_w * 0.2,
        screen_h * 0.24,
        screen_w * 0.6,
        screen_h * 0.4,
    );
    draw_panel(
        shell,
        color_u8!(20, 24, 34, 255),
        color_u8!(104, 152, 204, 255),
    );
    draw_text(
        "GAME OVER",
        shell.x + 24.0,
        shell.y + 32.0,
        36.0,
        color_u8!(255, 132, 132, 255),
    );
    draw_text(
        &format!("Final Score: {}", game.context.score),
        shell.x + 24.0,
        shell.y + 86.0,
        24.0,
        WHITE,
    );
    draw_text(
        &format!("Best Score: {}", stats.high_score),
        shell.x + 24.0,
        shell.y + 120.0,
        24.0,
        WHITE,
    );
    draw_button(
        Rect::new(shell.x + 24.0, shell.y + 170.0, 220.0, 54.0),
        "PLAY AGAIN",
        false,
        false,
    );
    draw_button(
        Rect::new(shell.x + 260.0, shell.y + 170.0, 220.0, 54.0),
        "MAIN MENU",
        false,
        false,
    );
}

fn draw_play_screen(
    game: &Game,
    stats: &GameStats,
    settings: &GameSettings,
    screen_w: f32,
    screen_h: f32,
    paused: &mut bool,
) {
    let board = board_rect_for_screen(screen_w, screen_h);
    draw_panel(
        board,
        color_u8!(12, 18, 28, 255),
        color_u8!(72, 98, 122, 255),
    );
    draw_panel(
        panel_rect(
            board.x + 12.0,
            board.y + 12.0,
            board.w - 24.0,
            board.h - 24.0,
        ),
        color_u8!(7, 10, 16, 255),
        color_u8!(38, 54, 74, 255),
    );

    let step_x = (DISPLAY_WIDTH as f32 / SNAKE_BLOCK as f32).max(1.0);
    let step_y = (GAME_AREA_HEIGHT as f32 / SNAKE_BLOCK as f32).max(1.0);
    for x in (0..=DISPLAY_WIDTH).step_by(SNAKE_BLOCK as usize) {
        let x_px = board.x + (x as f32 / DISPLAY_WIDTH as f32) * board.w;
        draw_line(
            x_px,
            board.y,
            x_px,
            board.y + board.h,
            1.0,
            color_u8!(30, 42, 56, 255),
        );
    }
    for y in (GAME_AREA_TOP..=DISPLAY_HEIGHT).step_by(SNAKE_BLOCK as usize) {
        let y_px = board.y + ((y - GAME_AREA_TOP) as f32 / GAME_AREA_HEIGHT as f32) * board.h;
        draw_line(
            board.x,
            y_px,
            board.x + board.w,
            y_px,
            1.0,
            color_u8!(30, 42, 56, 255),
        );
    }

    if game.context.food.active {
        draw_food_on_board(&game.context.food, board);
    }
    if game.context.secondary_food.active {
        draw_food_on_board(&game.context.secondary_food, board);
    }
    if game.context.powerup.active {
        draw_powerup_on_board(&game.context.powerup, board);
    }

    for index in 0..game.context.snake.length {
        let segment = game.context.snake.segments[index];
        let (x, y) = world_to_screen(segment, board);
        let size = (board.w / step_x).min(board.h / step_y);
        draw_rectangle(x, y, size, size, snake_color(index, game));
        draw_rectangle_lines(x, y, size, size, 1.0, color_u8!(14, 20, 30, 255));
    }

    let right_panel = panel_rect(screen_w - 272.0, 92.0, 240.0, screen_h - 140.0);
    draw_panel(
        right_panel,
        color_u8!(18, 24, 32, 255),
        color_u8!(74, 110, 144, 255),
    );
    draw_text(
        "HUD",
        right_panel.x + 16.0,
        right_panel.y + 24.0,
        24.0,
        color_u8!(255, 210, 112, 255),
    );
    draw_text(
        &format!("Score: {}", game.context.score),
        right_panel.x + 16.0,
        right_panel.y + 70.0,
        24.0,
        WHITE,
    );
    draw_text(
        &format!("High: {}", stats.high_score),
        right_panel.x + 16.0,
        right_panel.y + 104.0,
        24.0,
        WHITE,
    );
    draw_text(
        &format!("Length: {}", game.context.snake.length),
        right_panel.x + 16.0,
        right_panel.y + 138.0,
        24.0,
        WHITE,
    );
    draw_text(
        &format!("Apples: {}", game.context.apples_eaten),
        right_panel.x + 16.0,
        right_panel.y + 172.0,
        24.0,
        WHITE,
    );
    draw_text(
        &format!("Mode: {:?}", settings.mode),
        right_panel.x + 16.0,
        right_panel.y + 206.0,
        24.0,
        WHITE,
    );
    draw_text(
        &format!("Difficulty: {:?}", settings.difficulty),
        right_panel.x + 16.0,
        right_panel.y + 240.0,
        24.0,
        WHITE,
    );
    draw_text(
        &format!("Skin: {:?}", settings.current_skin),
        right_panel.x + 16.0,
        right_panel.y + 274.0,
        24.0,
        WHITE,
    );
    draw_text(
        "P pauses • ESC returns",
        right_panel.x + 16.0,
        right_panel.y + right_panel.h - 46.0,
        20.0,
        color_u8!(170, 188, 206, 255),
    );

    if *paused {
        let overlay = panel_rect(
            screen_w * 0.28,
            screen_h * 0.3,
            screen_w * 0.44,
            screen_h * 0.24,
        );
        draw_panel(
            overlay,
            color_u8!(8, 12, 18, 220),
            color_u8!(84, 128, 184, 255),
        );
        draw_text(
            "PAUSED",
            overlay.x + 24.0,
            overlay.y + 32.0,
            36.0,
            color_u8!(124, 220, 176, 255),
        );
        draw_text(
            "resume or head back to menu",
            overlay.x + 24.0,
            overlay.y + 78.0,
            20.0,
            WHITE,
        );
        draw_button(
            Rect::new(overlay.x + 24.0, overlay.y + 122.0, 170.0, 46.0),
            "RESUME",
            false,
            false,
        );
        draw_button(
            Rect::new(overlay.x + 214.0, overlay.y + 122.0, 170.0, 46.0),
            "MENU",
            false,
            false,
        );
    }
}

fn draw_food_on_board(food: &Food, board: Rect) {
    let (x, y) = world_to_screen(food.pos, board);
    let size = block_size(board);
    draw_rectangle(x, y, size, size, food_color(food));
}

fn draw_powerup_on_board(powerup: &Powerup, board: Rect) {
    let (x, y) = world_to_screen(powerup.pos, board);
    let size = block_size(board);
    draw_rectangle(x, y, size, size, powerup_color(powerup));
}

fn food_color(food: &Food) -> Color {
    match food.item_type {
        ItemType::Apple => color_u8!(214, 68, 74, 255),
        ItemType::Banana => color_u8!(242, 224, 92, 255),
        ItemType::Bomb => color_u8!(92, 24, 24, 255),
        ItemType::None => WHITE,
    }
}

fn powerup_color(powerup: &Powerup) -> Color {
    match powerup.powerup_type {
        PowerupType::SpeedBoost => color_u8!(126, 188, 255, 255),
        PowerupType::SlowMo => color_u8!(170, 118, 255, 255),
        PowerupType::DoublePoints => color_u8!(255, 224, 96, 255),
        PowerupType::Invincible => color_u8!(255, 126, 184, 255),
        PowerupType::Pathfind => color_u8!(128, 255, 128, 255),
        PowerupType::Frenzy => color_u8!(255, 176, 80, 255),
        PowerupType::Magnet => color_u8!(220, 70, 70, 255),
        PowerupType::Freeze => color_u8!(120, 220, 255, 255),
        PowerupType::Shrink => color_u8!(152, 44, 72, 255),
        PowerupType::Grow => color_u8!(244, 228, 122, 255),
        PowerupType::Teleport => color_u8!(148, 220, 255, 255),
        PowerupType::Split => color_u8!(176, 76, 66, 255),
        PowerupType::None => WHITE,
    }
}

fn snake_color(index: usize, game: &Game) -> Color {
    let is_head = index + 1 == game.context.snake.length;
    if is_head {
        color_u8!(88, 220, 120, 255)
    } else {
        color_u8!(72, 170, 100, 255)
    }
}

fn draw_button(rect: Rect, label: &str, _hovered: bool, _pressed: bool) {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, color_u8!(30, 44, 58, 255));
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        2.0,
        color_u8!(92, 124, 160, 255),
    );
    draw_text(
        label,
        rect.x + 18.0,
        rect.y + 18.0 + 8.0,
        24.0,
        color_u8!(240, 244, 248, 255),
    );
}

fn panel_rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x, y, w, h)
}

fn draw_panel(rect: Rect, fill: Color, border: Color) {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2.0, border);
}

fn block_size(board: Rect) -> f32 {
    let size_w = board.w / (DISPLAY_WIDTH as f32 / SNAKE_BLOCK as f32);
    let size_h = board.h / (GAME_AREA_HEIGHT as f32 / SNAKE_BLOCK as f32);
    size_w.min(size_h)
}

fn board_rect_for_screen(screen_w: f32, screen_h: f32) -> Rect {
    let max_board_w = (screen_w - 320.0).max(360.0);
    let max_board_h = (screen_h - 140.0).max(320.0);
    let board_w = max_board_w.min(max_board_h * (DISPLAY_WIDTH as f32 / GAME_AREA_HEIGHT as f32));
    let board_h = board_w * (GAME_AREA_HEIGHT as f32 / DISPLAY_WIDTH as f32);
    let x = 24.0;
    let y = 92.0 + ((max_board_h - board_h) * 0.5).min(40.0);
    Rect::new(x, y, board_w, board_h)
}

fn world_to_screen(pos: Position, board: Rect) -> (f32, f32) {
    let x = board.x + (pos.x as f32 / DISPLAY_WIDTH as f32) * board.w;
    let y = board.y + ((pos.y - GAME_AREA_TOP) as f32 / GAME_AREA_HEIGHT as f32) * board.h;
    (x, y)
}

fn button_hit(mx: f32, my: f32, x: f32, y: f32, w: f32, h: f32) -> bool {
    mx >= x && mx <= x + w && my >= y && my <= y + h
}

fn bool_text(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}

fn next_skin(current: SnakeSkin) -> SnakeSkin {
    let skins = SnakeSkin::all();
    let index = skins.iter().position(|skin| *skin == current).unwrap_or(0);
    let next = (index + 1) % skins.len();
    skins[next]
}

fn next_difficulty(current: Difficulty) -> Difficulty {
    match current {
        Difficulty::Easy => Difficulty::Normal,
        Difficulty::Normal => Difficulty::Hard,
        Difficulty::Hard => Difficulty::Easy,
    }
}

fn next_mode(current: GameMode) -> GameMode {
    match current {
        GameMode::Classic => GameMode::Challenge,
        GameMode::Challenge => GameMode::TimeAttack,
        GameMode::TimeAttack => GameMode::Endless,
        GameMode::Endless => GameMode::Berserk,
        GameMode::Berserk => GameMode::Maze,
        GameMode::Maze => GameMode::Survival,
        GameMode::Survival => GameMode::GhostRun,
        GameMode::GhostRun => GameMode::Inverse,
        GameMode::Inverse => GameMode::RainbowRun,
        GameMode::RainbowRun => GameMode::Classic,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_rect_keeps_the_game_area_visible() {
        let rect = board_rect_for_screen(1400.0, 900.0);
        assert!(rect.w > 0.0);
        assert!(rect.h > 0.0);
    }

    #[test]
    fn world_to_screen_stays_inside_the_board() {
        let board = board_rect_for_screen(1200.0, 800.0);
        let (x, y) = world_to_screen(
            Position {
                x: 0,
                y: GAME_AREA_TOP,
            },
            board,
        );
        assert!(x >= board.x && x <= board.x + board.w);
        assert!(y >= board.y && y <= board.y + board.h);
    }
}
