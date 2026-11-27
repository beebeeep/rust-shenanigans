use rand::prelude::*;
use raylib::prelude::*;

const W: i32 = 2048;
const H: i32 = 1562;
const RANGE: f32 = 50.0;
const BASE_SPEED: f32 = 5.0;
const TURN_RATE: f32 = 0.03;
const POPULATION: usize = 1000;
const COS_HALF_FOV: f32 = 0.5; // FOV 120 degrees

struct Birb {
    pos: Vector2,
    speed: Vector2,
    delta: f32,
}

impl Birb {
    fn get_color(&self) -> Color {
        let hue = self.speed.angle(Vector2 { x: 0.0, y: -1.0 }).to_degrees();
        Color::color_from_hsv(hue, 0.8, 1.0)
    }

    fn render(&self, dh: &mut RaylibDrawHandle) {
        let c = self.get_color();
        dh.draw_circle_v(self.pos, 2.0, c);
        // dh.draw_circle_lines_v(self.pos, RANGE, c);
        dh.draw_line_v(self.pos, self.pos + self.speed.normalize() * 10.0, c);
    }
}

fn update(birbs: &mut Vec<Birb>, _: f64) {
    for i in 0..birbs.len() {
        let birb = &birbs[i];
        let deltas = birbs
            .iter()
            .enumerate()
            .filter_map(|(j, b)| {
                if i == j {
                    return None;
                }
                if b.pos.distance(birb.pos) > RANGE {
                    return None;
                }
                if b.speed.normalize().dot((b.pos - birb.pos).normalize()) >= COS_HALF_FOV {
                    Some(b.speed.angle(birb.speed))
                } else {
                    None
                }
            })
            .collect::<Vec<f32>>();

        birbs[i].delta = 0.0;
        for d in deltas {
            birbs[i].delta += d * TURN_RATE;
        }
    }
    for b in birbs {
        b.speed = b.speed.rotate(-b.delta);
        b.pos += b.speed;
        if b.pos.x > W as f32 {
            b.pos.x = 0.0
        }
        if b.pos.x < 0.0 {
            b.pos.x = W as f32
        }
        if b.pos.y > H as f32 {
            b.pos.y = 0.0
        }
        if b.pos.y < 0.0 {
            b.pos.y = H as f32
        }
    }
}

fn main() {
    let mut rng = rand::rng();
    let mut birbs = Vec::with_capacity(POPULATION);
    for _ in 0..birbs.capacity() {
        birbs.push(Birb {
            pos: Vector2::new(
                rng.random_range(0.0..W as f64) as f32,
                rng.random_range(0.0..H as f64) as f32,
            ),
            speed: Vector2::new(rng.random::<f32>() - 0.5, rng.random::<f32>() - 0.5).normalize()
                * BASE_SPEED,
            delta: 0.0,
        });
    }

    let (mut rl, thread) = raylib::init().size(W, H).title("Murmurations").build();
    rl.set_target_fps(60);
    // let mut birbs = vec![
    //     Birb {
    //         pos: Vector2 { x: 300.0, y: 300.0 },
    //         speed: Vector2 { x: 0.0, y: 1.0 },
    //         delta: 0.0,
    //     },
    //     Birb {
    //         pos: Vector2 { x: 400.0, y: 500.0 },
    //         speed: Vector2 { x: 0.8, y: 1.0 },
    //         delta: 0.0,
    //     },
    // ];

    while !rl.window_should_close() {
        let t = rl.get_time();
        let mut dh = rl.begin_drawing(&thread);
        dh.clear_background(Color::BLACK);
        update(&mut birbs, t);
        for b in &birbs {
            b.render(&mut dh);
        }
    }
}
