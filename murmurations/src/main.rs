use rand::prelude::*;
use raylib::prelude::*;

const W: i32 = 2048;
const H: i32 = 1562;
const RANGE: f32 = 30.0;
const BASE_SPEED: f32 = 5.0;
const TURN_RATE: f32 = 0.05;
const POPULATION: usize = 1500;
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

/// Uniform grid with cells of size RANGE: every birb within RANGE of a point
/// lies in the point's cell or one of the 8 surrounding ones.
struct Grid {
    cols: usize,
    rows: usize,
    // birb indices of cell c are items[cell_start[c]..cell_start[c + 1]]
    cell_start: Vec<usize>,
    items: Vec<usize>,
}

impl Grid {
    fn new() -> Self {
        let cols = (W as f32 / RANGE).ceil() as usize;
        let rows = (H as f32 / RANGE).ceil() as usize;
        Grid {
            cols,
            rows,
            cell_start: vec![0; cols * rows + 1],
            items: Vec::new(),
        }
    }

    fn cell_of(&self, p: Vector2) -> (usize, usize) {
        let cx = ((p.x / RANGE) as usize).min(self.cols - 1);
        let cy = ((p.y / RANGE) as usize).min(self.rows - 1);
        (cx, cy)
    }

    fn rebuild(&mut self, birbs: &[Birb]) {
        // counting sort of birb indices by cell
        self.cell_start.fill(0);
        for b in birbs {
            let (cx, cy) = self.cell_of(b.pos);
            self.cell_start[cy * self.cols + cx + 1] += 1;
        }
        for c in 1..self.cell_start.len() {
            self.cell_start[c] += self.cell_start[c - 1];
        }
        let mut next = self.cell_start.clone();
        self.items.resize(birbs.len(), 0);
        for (i, b) in birbs.iter().enumerate() {
            let (cx, cy) = self.cell_of(b.pos);
            let c = cy * self.cols + cx;
            self.items[next[c]] = i;
            next[c] += 1;
        }
    }

    fn neighbors(&self, p: Vector2) -> impl Iterator<Item = usize> + '_ {
        let (cx, cy) = self.cell_of(p);
        let x0 = cx.saturating_sub(1);
        let x1 = (cx + 1).min(self.cols - 1);
        let y0 = cy.saturating_sub(1);
        let y1 = (cy + 1).min(self.rows - 1);
        // cells x0..=x1 of a row are contiguous in items
        (y0..=y1).flat_map(move |y| {
            let row = y * self.cols;
            self.items[self.cell_start[row + x0]..self.cell_start[row + x1 + 1]]
                .iter()
                .copied()
        })
    }
}

fn update(birbs: &mut Vec<Birb>, grid: &mut Grid, _: f64) {
    grid.rebuild(birbs);
    for i in 0..birbs.len() {
        let birb = &birbs[i];
        let delta: f32 = grid
            .neighbors(birb.pos)
            .filter_map(|j| {
                if i == j {
                    return None;
                }
                let b = &birbs[j];
                if b.pos.distance(birb.pos) > RANGE {
                    return None;
                }
                if b.speed.normalize().dot((b.pos - birb.pos).normalize()) >= COS_HALF_FOV {
                    Some(b.speed.angle(birb.speed) * TURN_RATE)
                } else {
                    None
                }
            })
            .sum();
        birbs[i].delta = delta;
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

    let mut grid = Grid::new();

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
        update(&mut birbs, &mut grid, t);
        for b in &birbs {
            b.render(&mut dh);
        }
    }
}
