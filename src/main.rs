use ::rand;
use macroquad::prelude::*;

/* --------------- DATA DIVISION --------------- */

const PADDLE_SIZE: Vec2 = Vec2::new(10.0, 50.0);
const SCREEN_SIZE: Vec2 = Vec2::new(800.0, 600.0);

/* --------------- PROCEDURE DIVISION --------------- */

fn window_conf() -> Conf {
    Conf {
        window_title: "Diplocar-pong".to_owned(),
        window_width: SCREEN_SIZE.x as i32,
        window_height: SCREEN_SIZE.y as i32,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut pong_game: Diplocarpong = Diplocarpong::new(
        PADDLE_SIZE,
        10.0,
        3.0,
        3.5,
        || {
            let center = if rand::random() { 0.0 } else { 180.0 };
            // Within 70 degrees (NO to softlocks)
            center + rand::random_range(-70.0..70.0)
        },
        load_ttf_font("fonts/press-start.ttf")
            .await
            .unwrap_or(Font::default()),
    );
    //    pong_game.ui_state = UIState::Gaming;
    loop {
        clear_background(BLACK);
        match pong_game.ui_state {
            UIState::MainMenu {
                counter: _,
                ref mut current_button,
            } => {
                pong_game.ball.pos = vec2(300.0, 200.0);
                pong_game.paddle1.pos.y = SCREEN_SIZE.y / 2.0 - 150.0;
                pong_game.paddle2.pos.y = SCREEN_SIZE.y / 2.0 + 100.0;
                // Only two buttons, so swap selected on input
                if is_key_pressed(KeyCode::Up)
                    || is_key_pressed(KeyCode::Down)
                    || is_key_pressed(KeyCode::W)
                    || is_key_pressed(KeyCode::S)
                {
                    if let MenuButton::Play = current_button {
                        *current_button = MenuButton::Settings;
                    } else if let MenuButton::Settings = current_button {
                        *current_button = MenuButton::Play;
                    }
                }
                // Draw preview
                pong_game.draw_game();
                pong_game.draw_menu();
            }
            UIState::Gaming => {
                let dt = get_frame_time() * 60.0;
                pong_game.update_game(dt).draw_game();
            }
            UIState::Settings => todo!(),
            UIState::ExitPrompt => todo!(),
            UIState::Player1Scored => todo!(),
            UIState::Player2Scored => todo!(),
        }
        next_frame().await
    }
}

fn draw_centered_text(string: &str, pos: Vec2, font: &Font, font_size: u16, color: Color) {
    let dims = measure_text(string, Some(font), font_size, 1.0);
    draw_text_ex(
        string,
        pos.x - dims.width / 2.0,
        pos.y + dims.height / 2.0 - (dims.height - dims.offset_y),
        TextParams {
            font: Some(font),
            font_size,
            color,
            ..Default::default()
        },
    );
}

/* --------------- DECLARATIVE DIVISION --------------- */

struct Diplocarpong {
    paddle1: Paddle,
    paddle2: Paddle,
    ball: Ball,
    paddle_speed: f32,
    ball_direction_fn: fn() -> f32,
    font: Font,
    ui_state: UIState,
}

enum UIState {
    MainMenu {
        counter: f32,
        current_button: MenuButton,
    },
    Gaming,
    Settings,
    ExitPrompt,
    Player1Scored,
    Player2Scored,
}
enum MenuButton {
    Play,
    Settings,
}

#[derive(Default)]
struct Paddle {
    pos: Vec2,
    size: Vec2,
    score: i32,
}
#[derive(Default)]
struct Ball {
    pos: Vec2,
    radius: f32,
    direction: f32, // Degrees
    speed: f32,
}

impl Diplocarpong {
    fn new(
        paddle_size: Vec2,
        ball_radius: f32,
        paddle_speed: f32,
        ball_speed: f32,
        ball_direction_fn: fn() -> f32,
        font: Font,
    ) -> Self {
        Self {
            paddle1: Paddle::new(vec2(50.0, 300.0) - paddle_size / 2.0, paddle_size),
            paddle2: Paddle::new(vec2(750.0, 300.0) - paddle_size / 2.0, paddle_size),
            ball: Ball::new(
                SCREEN_SIZE / 2.0,
                ball_radius,
                ball_direction_fn(),
                ball_speed,
            ),
            paddle_speed,
            ball_direction_fn,
            ui_state: UIState::MainMenu {
                counter: 0.0,
                current_button: MenuButton::Play,
            },
            font,
        }
    }

    fn update_game(&mut self, dt: f32) -> &mut Self {
        self.ball.pos.x += self.ball.direction.to_radians().cos() * self.ball.speed * dt;
        self.ball.pos.y += self.ball.direction.to_radians().sin() * self.ball.speed * dt;
        // Controls = W/S for paddle 1, Up/Down for paddle 2
        if is_key_down(KeyCode::W) {
            self.paddle1.pos.y -= self.paddle_speed * dt;
        } else if is_key_down(KeyCode::S) {
            self.paddle1.pos.y += self.paddle_speed * dt;
        }
        if is_key_down(KeyCode::Up) {
            self.paddle2.pos.y -= self.paddle_speed * dt;
        } else if is_key_down(KeyCode::Down) {
            self.paddle2.pos.y += self.paddle_speed * dt;
        }
        // Paddle out of bounds
        self.paddle1.pos.y = self
            .paddle1
            .pos
            .y
            .clamp(0.0, SCREEN_SIZE.y - self.paddle1.size.y);
        self.paddle2.pos.y = self
            .paddle2
            .pos
            .y
            .clamp(0.0, SCREEN_SIZE.y - self.paddle2.size.y);

        let mut bounce = |paddle: &Paddle| {
            // AABB
            let circle_left = self.ball.pos.x - self.ball.radius;
            let circle_right = self.ball.pos.x + self.ball.radius;
            let circle_down = self.ball.pos.y - self.ball.radius;
            let circle_up = self.ball.pos.y + self.ball.radius;
            if circle_left <= paddle.pos.x + paddle.size.x
                && circle_right >= paddle.pos.x
                && circle_down <= paddle.pos.y + paddle.size.y
                && circle_up >= paddle.pos.y
            {
                // Bounce from the center out
                let offset = self.ball.pos - (paddle.pos + paddle.size / 2.0);
                self.ball.direction = offset.y.atan2(offset.x).to_degrees();
            }
        };
        bounce(&self.paddle1);
        bounce(&self.paddle2);
        if self.ball.pos.y - self.ball.radius < 0.0 {
            self.ball.pos.y = self.ball.radius;
            self.ball.direction = -self.ball.direction;
        } else if self.ball.pos.y + self.ball.radius > SCREEN_SIZE.y {
            self.ball.pos.y = SCREEN_SIZE.y - self.ball.radius;
            self.ball.direction = -self.ball.direction;
        }
        // Handle scores
        let scorer = if self.ball.pos.x - self.ball.radius < 0.0 {
            self.paddle1.score += 1;
            self.ball.pos = SCREEN_SIZE / 2.0;
            self.ball.direction = (self.ball_direction_fn)();
            Some(&self.paddle2)
        } else if self.ball.pos.x + self.ball.radius > SCREEN_SIZE.x {
            self.paddle2.score += 1;
            self.ball.pos = SCREEN_SIZE / 2.0;
            self.ball.direction = (self.ball_direction_fn)();
            Some(&self.paddle1)
        } else {
            None
        };
        if scorer.is_some() {
            // Trust me bro
            let scorer = unsafe { scorer.unwrap_unchecked() };
            self.ui_state = if std::ptr::eq(scorer, &self.paddle1) {
                UIState::Player1Scored
            } else if std::ptr::eq(scorer, &self.paddle2) {
                UIState::Player2Scored
            } else {
                panic!("Invalid scorer");
            }
        }
        self
    }

    fn draw_game(&self) -> &Self {
        draw_circle(self.ball.pos.x, self.ball.pos.y, self.ball.radius, WHITE);
        let draw_paddle = |paddle: &Paddle| {
            draw_rectangle(
                paddle.pos.x,
                paddle.pos.y,
                paddle.size.x,
                paddle.size.y,
                WHITE,
            );
        };
        draw_paddle(&self.paddle1);
        draw_paddle(&self.paddle2);
        if !matches!(self.ui_state, UIState::Gaming) {
            // Don't draw score if not gaming
            return self;
        }
        draw_centered_text(
            &format!("Score: {}", self.paddle1.score),
            vec2(200.0, 40.0),
            &self.font,
            20,
            WHITE,
        );
        draw_centered_text(
            &format!("Score: {}", self.paddle2.score),
            vec2(600.0, 40.0),
            &self.font,
            20,
            WHITE,
        );
        self
    }

    fn draw_menu(&mut self) -> &mut Self {
        draw_centered_text(
            "DIPLOCAR-PONG",
            vec2(SCREEN_SIZE.x / 2.0, 75.0),
            &self.font,
            35,
            WHITE,
        );
        const PLAY_POS: Vec2 = Vec2::new(SCREEN_SIZE.x / 2.0, SCREEN_SIZE.y / 2.0);
        const SETTINGS_POS: Vec2 = Vec2::new(PLAY_POS.x, PLAY_POS.y + 50.0);
        draw_centered_text("Play", PLAY_POS, &self.font, 20, WHITE);
        draw_centered_text("Settings", SETTINGS_POS, &self.font, 20, WHITE);
        let UIState::MainMenu {
            ref mut counter,
            ref current_button,
        } = self.ui_state
        else {
            panic!("Expected MainMenu UIState");
        };

        // Draw triangle selectors
        let draw_menu_triangle = |pos: Vec2, x_direction: f32| {
            let new_pos = vec2(pos.x + counter.sin() * 25.0 * x_direction, pos.y);
            draw_triangle(
                new_pos,
                vec2(new_pos.x + 40.0 * x_direction, new_pos.y + 15.0),
                vec2(new_pos.x + 40.0 * x_direction, new_pos.y - 15.0),
                WHITE,
            );
        };
        let selected_button_pos = if let MenuButton::Play = current_button {
            PLAY_POS
        } else if let MenuButton::Settings = current_button {
            SETTINGS_POS
        } else {
            panic!("bruh")
        };
        draw_menu_triangle(
            vec2(selected_button_pos.x + 120.0, selected_button_pos.y),
            1.0,
        );
        draw_menu_triangle(
            vec2(selected_button_pos.x - 120.0, selected_button_pos.y),
            -1.0,
        );
        const BOBBING_SPEED: f32 = 0.02;
        *counter += BOBBING_SPEED;
        self
    }
}

impl Paddle {
    fn new(pos: Vec2, size: Vec2) -> Self {
        Self {
            pos,
            size,
            ..Default::default()
        }
    }
}
impl Ball {
    fn new(pos: Vec2, radius: f32, direction: f32, speed: f32) -> Self {
        Self {
            pos,
            radius,
            direction,
            speed,
        }
    }
}
