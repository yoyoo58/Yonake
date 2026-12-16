use rand::Rng;
use raylib::prelude::*;
use std::collections::VecDeque;

const SNAKE_SIZE: i32 = 40;
const HEIGHT: i32 = 15;
const WEIGHT: i32 = 20;

#[derive(Clone, Copy, PartialEq)]
struct Pos {
    x: i32,
    y: i32,
}
fn draw(screen: &mut RaylibDrawHandle<'_>, snake: &VecDeque<Pos>, fruit: &Pos) {
    screen.clear_background(Color::CYAN);
    screen.draw_circle(
        fruit.x * SNAKE_SIZE + SNAKE_SIZE / 2,
        fruit.y * SNAKE_SIZE + SNAKE_SIZE / 2,
        (SNAKE_SIZE / 2) as f32,
        Color::RED,
    );
    for s in snake {
        screen.draw_rectangle(
            s.x * SNAKE_SIZE,
            s.y * SNAKE_SIZE,
            SNAKE_SIZE,
            SNAKE_SIZE,
            Color::GREEN,
        );
    }
}

fn get_direction(rl: &mut RaylibHandle, direction: &mut Pos) {
    if rl.is_key_pressed(KeyboardKey::KEY_UP) && direction.y != 1 {
        *direction = Pos { x: 0, y: -1 };
    } else if rl.is_key_pressed(KeyboardKey::KEY_DOWN) && direction.y != -1 {
        *direction = Pos { x: 0, y: 1 };
    } else if rl.is_key_pressed(KeyboardKey::KEY_LEFT) && direction.x != 1 {
        *direction = Pos { x: -1, y: 0 };
    } else if rl.is_key_pressed(KeyboardKey::KEY_RIGHT) && direction.x != -1 {
        *direction = Pos { x: 1, y: 0 };
    }
}

fn update(direction: &mut Pos, snake: &mut VecDeque<Pos>, fruit: &mut Pos) -> bool {
    if let Some(head) = snake.front() {
        let mut new_head = Pos {
            x: head.x + direction.x,
            y: head.y + direction.y,
        };
        if new_head.x < 0 || new_head.x >= WEIGHT {
            new_head.x = (new_head.x + WEIGHT) % WEIGHT;
        }
        if new_head.y < 0 || new_head.y >= HEIGHT {
            new_head.y = (new_head.y + HEIGHT) % HEIGHT;
        }
        if let Some(tail) = snake.back() {
            if snake.contains(&new_head) && !(new_head == *tail) {
                return true;
            }
        }
        snake.push_front(new_head);
        if new_head.x != fruit.x || new_head.y != fruit.y {
            snake.pop_back();
        } else {
            *fruit = spawn_fruit(WEIGHT, HEIGHT);
        }
    }
    return false;
}

fn spawn_fruit(cols: i32, rows: i32) -> Pos {
    let mut rng = rand::thread_rng();
    Pos {
        x: rng.gen_range(0..cols),
        y: rng.gen_range(0..rows),
    }
}

fn main() {
    let mut snake: VecDeque<Pos> = VecDeque::new();
    snake.push_back(Pos { x: 0, y: 0 });
    let mut direction: Pos = Pos { x: 1, y: (0) };
    let mut fruit: Pos = spawn_fruit(WEIGHT, HEIGHT);

    let (mut rl, thread) = raylib::init()
        .size((WEIGHT) * SNAKE_SIZE, (HEIGHT) * SNAKE_SIZE)
        .title("Snake")
        .build();

    let mut move_timer: f32 = 0.0;
    let move_delay: f32 = 0.12;

    let mut kill: bool = false;

    while !rl.window_should_close() && !kill {
        if rl.is_key_pressed(KeyboardKey::KEY_Q) {
            kill = true;
        }
        let mut d = rl.begin_drawing(&thread);
        get_direction(&mut d, &mut direction);

        move_timer += d.get_frame_time();
        if move_timer >= move_delay {
            move_timer -= move_delay;
            kill = update(&mut direction, &mut snake, &mut fruit);
        }
        draw(&mut d, &snake, &fruit);
    }
}
