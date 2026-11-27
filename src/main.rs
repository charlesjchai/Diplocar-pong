use macroquad::prelude::*;
use std::f32::consts;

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
    let mut pong_game: Diplocarpong =
        Diplocarpong::new(PADDLE_SIZE, 10.0, 5.0, 3.0, || 0.0, UIState::Gaming);
    loop {
        clear_background(BLACK);
        match pong_game.ui_state {
            UIState::Gaming => {
                let dt = get_frame_time() * 60.0;
                pong_game.update(dt).draw();
            }
            UIState::MainMenu => todo!(),
            UIState::Settings => todo!(),
            UIState::Paused => todo!(),
            UIState::Player1Scored => todo!(),
            UIState::Player2Scored => todo!(),
        }
        next_frame().await
    }
}

/* --------------- DECLARATIVE DIVISION --------------- */

struct Diplocarpong {
    paddle1: Paddle,
    paddle2: Paddle,
    ball: Ball,
    paddle_speed: f32,
    ball_direction_fn: fn() -> f32,
    ui_state: UIState,
}
enum UIState {
    MainMenu,
    Gaming,
    Settings,
    Paused,
    Player1Scored,
    Player2Scored,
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
    direction: f32, // Radians
    speed: f32,
}

impl Diplocarpong {
    fn new(
        paddle_size: Vec2,
        ball_radius: f32,
        paddle_speed: f32,
        ball_speed: f32,
        ball_direction_fn: fn() -> f32,
        ui_state: UIState,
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
            ui_state,
        }
    }

    fn update(&mut self, dt: f32) -> &mut Self {
        self.ball.pos.x += self.ball.direction.cos() * self.ball.speed * dt;
        self.ball.pos.y += self.ball.direction.sin() * self.ball.speed * dt;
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
                self.ball.direction = offset.y.atan2(offset.x);
            }
        };
        bounce(&self.paddle1);
        bounce(&self.paddle2);
        if self.ball.pos.y - self.ball.radius < 0.0
            || self.ball.pos.y + self.ball.radius > SCREEN_SIZE.y
        {
            // Shouldn't be negative
            self.ball.direction = consts::TAU - self.ball.direction;
        }
        // Handle scores
        let scorer = if self.ball.pos.x - self.ball.radius < 0.0 {
            self.paddle1.score += 1;
            self.ball.pos = SCREEN_SIZE / 2.0;
            self.ball.direction = (self.ball_direction_fn)();
            Some(&self.paddle1)
        } else if self.ball.pos.x + self.ball.radius > SCREEN_SIZE.x {
            self.paddle2.score += 1;
            self.ball.pos = SCREEN_SIZE / 2.0;
            self.ball.direction = (self.ball_direction_fn)();
            Some(&self.paddle2)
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

    fn draw(&self) -> &Self {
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
