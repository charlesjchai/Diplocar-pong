use macroquad::prelude::*;

/* --------------- DATA DIVISION --------------- */

const PADDLE_SIZE: Vec2 = Vec2::new(5.0, 50.0);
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
    let mut pong_game: Diplocarpong = Diplocarpong::new(PADDLE_SIZE, 10.0, 0.0, 1.0);
    loop {
        clear_background(BLACK);
        pong_game.update().draw();
        next_frame().await
    }
}

/* --------------- DECLARATIVE DIVISION --------------- */

struct Diplocarpong {
    paddle1: Paddle,
    paddle2: Paddle,
    ball: Ball,
}

#[derive(Default)]
struct Paddle {
    rect: Rect,
    score: i32,
}
#[derive(Default)]
struct Ball {
    circle: Circle,
    direction: f32, // Radians
    speed: f32,
}

impl Diplocarpong {
    fn new(paddle_size: Vec2, ball_radius: f32, ball_direction: f32, ball_speed: f32) -> Self {
        Self {
            paddle1: Paddle::new_centered(vec2(50.0, 300.0), paddle_size),
            paddle2: Paddle::new_centered(vec2(750.0, 300.0), paddle_size),
            ball: Ball::new(SCREEN_SIZE / 2.0, ball_radius, ball_direction, ball_speed),
        }
    }

    fn update(&mut self) -> &mut Self {
        self.ball.circle.x += self.ball.direction.cos() * self.ball.speed;
        self.ball.circle.y += self.ball.direction.sin() * self.ball.speed;
        self
    }

    fn draw(&self) {
        draw_circle(
            self.ball.circle.x,
            self.ball.circle.y,
            self.ball.circle.r,
            WHITE,
        );
        draw_rectangle(
            self.paddle1.rect.x,
            self.paddle1.rect.y,
            self.paddle1.rect.w,
            self.paddle1.rect.h,
            WHITE,
        );
        draw_rectangle(
            self.paddle2.rect.x,
            self.paddle2.rect.y,
            self.paddle2.rect.w,
            self.paddle2.rect.h,
            WHITE,
        );
    }
}

impl Paddle {
    fn new_centered(pos: Vec2, size: Vec2) -> Self {
        Self {
            rect: Rect::new(pos.x - size.x / 2.0, pos.y - size.y / 2.0, size.x, size.y),
            ..Default::default()
        }
    }
}
impl Ball {
    fn new(pos: Vec2, radius: f32, direction: f32, speed: f32) -> Self {
        Self {
            circle: Circle::new(pos.x, pos.y, radius),
            direction,
            speed,
        }
    }
}