//! Dünyanın çizimi: döngü yol, şehir, arabalar, otopark ve efektler.
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use macroquad::prelude::*;
use race_game::game::{Car, Event, Game, Status, Tap, Track, LOOP_LIMIT, POCKET_SIZE};

use crate::draw::{fade, hex, mix, round_points, Canvas, Weight, WIDTH};

const BOARD: Vec2 = Vec2::new(24.0, 100.0);
const BOARD_SIZE: f32 = 432.0;
const ROAD: f32 = 46.0;
/// Şehir ile yolun kenarı arasındaki boşluk.
const GAP: f32 = 8.0;
const GRID_MIN: Vec2 = Vec2::new(BOARD.x + ROAD + GAP, BOARD.y + ROAD + GAP);
const GRID: f32 = BOARD_SIZE - 2.0 * (ROAD + GAP);
const GRID_MAX: Vec2 = Vec2::new(GRID_MIN.x + GRID, GRID_MIN.y + GRID);
/// Yolun orta çizgisinin şehre uzaklığı.
const D: f32 = ROAD / 2.0 + GAP;

pub const INK: Color = Color::new(0.20, 0.18, 0.29, 1.0);
pub const SOFT: Color = Color::new(0.52, 0.50, 0.60, 1.0);

/// P pembe, Y sarı, B mavi, G yeşil, V mor, O turuncu (levels.rs sırası).
const PAINTS: [u32; 6] = [0xF2557F, 0xF7C443, 0x5B7BE0, 0x2FB394, 0x9460C8, 0xF5834A];

pub fn paint(color: u8) -> Color {
    hex(PAINTS[color as usize % PAINTS.len()])
}

fn number_color(color: u8) -> Color {
    if color == 1 {
        INK
    } else {
        WHITE
    }
}

pub fn background(progress: f32) -> Color {
    mix(hex(0xF6F6F9), hex(0xFCF4EE), progress)
}

/// Yolun renk geçişi: sol alttan sağ üste pembe, leylak, mavi.
pub fn road_color(p: Vec2) -> Color {
    let t = ((p.x - BOARD.x) + (BOARD.y + BOARD_SIZE - p.y)) / (2.0 * BOARD_SIZE);
    if t < 0.5 {
        mix(hex(0xF4A6BF), hex(0xBFA3D9), t * 2.0)
    } else {
        mix(hex(0xBFA3D9), hex(0x8C9FDF), (t - 0.5) * 2.0)
    }
}

/// Yoldaki mesafenin ekrandaki yeri ve arabanın yönü.
pub fn path_point(track: Track, progress: f32) -> (Vec2, f32) {
    let n = track.n as f32;
    let cell = GRID / n;
    let (left, top, right, bottom) = (GRID_MIN.x, GRID_MIN.y, GRID_MAX.x, GRID_MAX.y);
    if progress < 0.0 {
        // Başlangıçtan önce: sol alt köşe, gerisi sol kenarda sıra bekler.
        let t = -progress / track.entry();
        if t > 1.0 {
            return (vec2(left - D, bottom - (t - 1.0) * track.entry() * cell), FRAC_PI_2);
        }
        let a = FRAC_PI_2 + t * FRAC_PI_2;
        return (vec2(left, bottom) + Vec2::from_angle(a) * D, a - FRAC_PI_2);
    }
    for side in 0..4 {
        let along = progress - track.side_start(side);
        if along <= n {
            let u = along * cell;
            return match side {
                0 => (vec2(left + u, bottom + D), 0.0),
                1 => (vec2(right + D, bottom - u), -FRAC_PI_2),
                2 => (vec2(right - u, top - D), PI),
                _ => (vec2(left - D, top + u), FRAC_PI_2),
            };
        }
        if side < 3 && along < n + track.corner() {
            let t = (along - n) / track.corner();
            let (center, from) = match side {
                0 => (vec2(right, bottom), FRAC_PI_2),
                1 => (vec2(right, top), 0.0),
                _ => (vec2(left, top), -FRAC_PI_2),
            };
            let a = from - t * FRAC_PI_2;
            return (center + Vec2::from_angle(a) * D, a - FRAC_PI_2);
        }
    }
    // Tur sol kenarın altında biter.
    (vec2(left - D, bottom), FRAC_PI_2)
}

/// Döngünün orta çizgisi (nokta, dışa bakan yön), kapalı halka.
fn ring_samples() -> Vec<(Vec2, Vec2)> {
    let (left, top, right, bottom) = (GRID_MIN.x, GRID_MIN.y, GRID_MAX.x, GRID_MAX.y);
    let mut samples = Vec::new();
    let sides = [
        (vec2(left, bottom), vec2(right, bottom), vec2(0.0, 1.0)),
        (vec2(right, bottom), vec2(right, top), vec2(1.0, 0.0)),
        (vec2(right, top), vec2(left, top), vec2(0.0, -1.0)),
        (vec2(left, top), vec2(left, bottom), vec2(-1.0, 0.0)),
    ];
    for (from, to, normal) in sides {
        for i in 0..=12 {
            samples.push((from.lerp(to, i as f32 / 12.0) + normal * D, normal));
        }
        // Kenarın sonundaki köşe.
        let start = normal.y.atan2(normal.x);
        for i in 1..12 {
            let n = Vec2::from_angle(start - i as f32 / 12.0 * FRAC_PI_2);
            samples.push((to + n * D, n));
        }
    }
    samples.push(samples[0]);
    samples
}

pub fn draw_road(canvas: &Canvas) {
    let samples = ring_samples();

    let half = ROAD / 2.0;
    for pair in samples.windows(2) {
        let ((p, n), (q, m)) = (pair[0], pair[1]);
        let corners = [p - n * half, p + n * half, q + m * half, q - m * half];
        canvas.quad(corners, corners.map(road_color));
    }

    // Kesik orta çizgi.
    let white = Color::new(1.0, 1.0, 1.0, 0.7);
    let mut travelled = 0.0;
    for pair in samples.windows(2) {
        let (p, q) = (pair[0].0, pair[1].0);
        let length = p.distance(q);
        let mut s = 0.0;
        while s < length {
            let phase = (travelled + s) % 22.0;
            let step = (if phase < 10.0 { 10.0 - phase } else { 22.0 - phase }).min(length - s).max(0.05);
            if phase < 10.0 {
                canvas.line(p.lerp(q, s / length), p.lerp(q, (s + step) / length), 1.6, white);
            }
            s += step;
        }
        travelled += length;
    }

    // Başlangıç çizgisi.
    let x = GRID_MIN.x + 2.0;
    let mid_y = GRID_MAX.y + D;
    for dx in [0.0, 5.0] {
        canvas.line(vec2(x + dx, mid_y - half + 5.0), vec2(x + dx, mid_y + half - 5.0), 2.0, WHITE);
    }

    // Yön okları.
    let mid = (GRID_MIN + GRID_MAX) / 2.0;
    for (at, dir) in [
        (vec2(mid.x, GRID_MAX.y + D), vec2(1.0, 0.0)),
        (vec2(GRID_MAX.x + D, mid.y), vec2(0.0, -1.0)),
        (vec2(mid.x, GRID_MIN.y - D), vec2(-1.0, 0.0)),
        (vec2(GRID_MIN.x - D, mid.y), vec2(0.0, 1.0)),
    ] {
        let tip = at + dir * 11.0;
        let side = dir.perp() * 5.0;
        canvas.circle(at, 15.0, road_color(at));
        canvas.line(at - dir * 11.0, tip, 2.2, WHITE);
        canvas.line(tip + dir * 1.0, tip - dir * 6.0 + side, 2.2, WHITE);
        canvas.line(tip + dir * 1.0, tip - dir * 6.0 - side, 2.2, WHITE);
    }
}

/// Efektler ve geçiş animasyonları. Kuralları etkilemez.
pub struct Fx {
    /// Her binanın boyandığı an.
    born: Vec<f32>,
    flights: HashMap<u32, (Vec2, f32)>,
    drops: Vec<(Vec2, Vec2, u8, f32)>,
    poofs: Vec<(Vec2, f32, Car, f32)>,
    /// Yumuşatılmış ilerleme; güneş buna göre döner.
    pub day: f32,
    pub won_at: Option<f32>,
}

const DROP_TIME: f32 = 0.13;
const FLIGHT_TIME: f32 = 0.32;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn cell_center(n: usize, cell: usize) -> Vec2 {
    let size = GRID / n as f32;
    GRID_MIN + vec2((cell % n) as f32 + 0.5, (cell / n) as f32 + 0.5) * size
}

impl Fx {
    pub fn new(game: &Game) -> Self {
        Fx {
            born: vec![f32::NEG_INFINITY; game.board.cells()],
            flights: HashMap::new(),
            drops: Vec::new(),
            poofs: Vec::new(),
            day: 0.0,
            won_at: None,
        }
    }

    /// Dokunulan arabanın eski yerinden yola kayması.
    pub fn launch(&mut self, car: Car, from: Vec2, now: f32) {
        self.flights.insert(car.id, (from, now));
    }

    pub fn handle(&mut self, game: &Game, events: &[Event], now: f32) {
        let track = game.track();
        for &event in events {
            match event {
                Event::Painted { car, slot, cell } => {
                    let from = path_point(track, track.slot_at(slot)).0;
                    self.drops.push((from, cell_center(track.n, cell), car.color, now));
                    self.born[cell] = now + DROP_TIME;
                }
                Event::Spent { car, progress } => {
                    let (at, angle) = path_point(track, progress);
                    self.poofs.push((at, angle, car, now));
                }
                Event::Parked { car, .. } => {
                    let from = path_point(track, track.length()).0;
                    self.flights.insert(car.id, (from, now));
                }
                Event::Won => {
                    self.won_at = Some(now);
                    // Yolda kalan arabalar kutlamadan önce kaybolur.
                    for runner in &game.runners {
                        let (at, angle) = path_point(track, runner.progress);
                        self.poofs.push((at, angle, runner.car, now));
                    }
                }
                Event::Lost => {}
            }
        }
    }

    pub fn update(&mut self, game: &Game, dt: f32, now: f32) {
        let progress = 1.0 - game.board.left() as f32 / game.board.cells() as f32;
        self.day += (progress - self.day) * (dt * 3.0).min(1.0);
        self.drops.retain(|d| now - d.3 < DROP_TIME);
        self.poofs.retain(|p| now - p.3 < 0.3);
        self.flights.retain(|_, f| now - f.1 < FLIGHT_TIME);
    }

    fn place(&self, id: u32, target: Vec2, now: f32) -> Vec2 {
        match self.flights.get(&id) {
            Some(&(from, born)) => from.lerp(target, ease((now - born) / FLIGHT_TIME)),
            None => target,
        }
    }

    /// Sabah sağ üste, akşam sol üste düşen gölgenin yönü.
    pub fn sun(&self) -> Vec2 {
        Vec2::from_angle(-(0.25 + 0.5 * self.day) * PI)
    }
}

pub fn draw_car(canvas: &Canvas, at: Vec2, angle: f32, car: Car, scale: f32, alpha: f32, sun: Vec2) {
    let body = round_points(at, vec2(33.0, 23.0) * scale, 7.0 * scale, angle);
    canvas.shadow(&body, sun * 26.0 * scale, 0.24 * alpha);
    canvas.fill(&body, fade(WHITE, alpha));
    let roof = round_points(at, vec2(24.0, 18.0) * scale, 5.0 * scale, angle);
    canvas.fill(&roof, fade(paint(car.color), alpha));
    canvas.text(
        &car.paint.to_string(),
        at + vec2(0.0, 4.8 * scale),
        14.0 * scale,
        fade(number_color(car.color), alpha),
        Weight::Bold,
    );
}

pub fn draw_city(canvas: &Canvas, game: &Game, fx: &Fx, now: f32) {
    let board = &game.board;
    let n = board.size;
    let cell = GRID / n as f32;
    let tile = Vec2::splat(cell - 3.0);
    let radius = cell * 0.18;
    let lift = vec2(0.0, cell * 0.16);

    canvas.round_rect((GRID_MIN + GRID_MAX) / 2.0, Vec2::splat(GRID + 8.0), 12.0, hex(0xEBE9F1));

    let painted = |c: usize| board.is_painted(c) && now >= fx.born[c];
    for c in (0..board.cells()).filter(|&c| !painted(c)) {
        let at = cell_center(n, c);
        canvas.round_rect(at, tile, radius, hex(0xDEDBE6));
        canvas.round_rect(at, Vec2::splat(cell * 0.44), cell * 0.13, mix(paint(board.color(c)), WHITE, 0.12));
    }

    // Binanın boyanınca zıplaması ve bölüm sonu dalgası.
    let scale_of = |c: usize| {
        let age = now - fx.born[c];
        let mut scale = if age < 0.18 {
            0.55 + 0.65 * age / 0.18
        } else if age < 0.36 {
            1.2 - 0.2 * (age - 0.18) / 0.18
        } else {
            1.0
        };
        if let Some(won) = fx.won_at {
            let wave = (now - won) * 11.0 - cell_center(n, c).distance(GRID_MAX - vec2(GRID, 0.0)) / cell * 0.8;
            if (0.0..PI).contains(&wave) {
                scale += 0.22 * wave.sin();
            }
        }
        scale
    };

    let sun = fx.sun();
    for c in (0..board.cells()).filter(|&c| painted(c)) {
        let base = round_points(cell_center(n, c), tile * scale_of(c), radius, 0.0);
        canvas.shadow(&base, sun * cell * 0.9, 0.2);
    }
    for c in (0..board.cells()).filter(|&c| painted(c)) {
        let at = cell_center(n, c);
        let s = scale_of(c);
        let color = paint(board.color(c));
        canvas.round_rect(at, tile * s, radius, mix(color, INK, 0.28));
        let roof = at - lift * s;
        canvas.round_rect(roof, tile * s, radius, color);
        // Çatı ayrıntıları; her binada biraz farklı.
        let light = mix(color, WHITE, 0.42);
        let u = cell * s;
        match (c * 7 + c / n * 3) % 4 {
            0 => canvas.round_rect(roof, Vec2::splat(u * 0.34), u * 0.08, light),
            1 => {
                for dx in [-0.17, 0.17] {
                    canvas.round_rect(roof + vec2(dx * u, 0.0), vec2(u * 0.18, u * 0.36), u * 0.05, light);
                }
            }
            2 => canvas.circle(roof, u * 0.15, light),
            _ => canvas.round_rect(roof + vec2(-0.14, -0.14) * u, Vec2::splat(u * 0.22), u * 0.06, light),
        }
    }
}

/// Yoldaki arabalar, boya damlaları ve kaybolan arabalar.
pub fn draw_traffic(canvas: &Canvas, game: &Game, fx: &Fx, now: f32) {
    let track = game.track();
    let sun = fx.sun();
    let on_road = if game.status == Status::Won { &[][..] } else { &game.runners[..] };
    for runner in on_road.iter().rev() {
        let (target, angle) = path_point(track, runner.progress);
        let at = fx.place(runner.car.id, target, now);
        draw_car(canvas, at, angle, runner.car, 1.0, 1.0, sun);
    }
    for &(from, to, color, born) in &fx.drops {
        let t = ((now - born) / DROP_TIME).clamp(0.0, 1.0);
        let head = from.lerp(to, t);
        let tail = from.lerp(to, (t - 0.35).max(0.0));
        canvas.line(tail, head, 4.0, fade(paint(color), 0.55));
        canvas.circle(head, 5.5, paint(color));
    }
    for c in 0..game.board.cells() {
        let age = now - fx.born[c];
        if (0.0..0.35).contains(&age) {
            let at = cell_center(track.n, c);
            let size = GRID / track.n as f32;
            canvas.ring(at, 6.0 + age / 0.35 * size, 2.5, fade(paint(game.board.color(c)), 1.0 - age / 0.35));
        }
    }
    for &(at, angle, car, born) in &fx.poofs {
        let t = (now - born) / 0.3;
        draw_car(canvas, at, angle, car, 1.0 - 0.4 * t, 1.0 - t, sun);
        canvas.ring(at, 12.0 + 18.0 * t, 2.0, fade(WHITE, 1.0 - t));
    }
}

const POCKET_Y: f32 = 604.0;
const QUEUE_X: [f32; 3] = [126.0, 240.0, 354.0];
const QUEUE_Y: [f32; 3] = [706.0, 759.0, 802.0];

pub fn pocket_center(index: usize) -> Vec2 {
    vec2(WIDTH / 2.0 + (index as f32 - 2.0) * 74.0, POCKET_Y)
}

pub fn tap_center(tap: Tap) -> Vec2 {
    match tap {
        Tap::Queue(column) => vec2(QUEUE_X[column], QUEUE_Y[0]),
        Tap::Pocket(index) => pocket_center(index),
    }
}

/// Dokunulan nokta hangi arabaya denk geliyor?
pub fn tap_at(p: Vec2) -> Option<Tap> {
    for index in 0..POCKET_SIZE {
        let d = p - pocket_center(index);
        if d.x.abs() <= 37.0 && d.y.abs() <= 32.0 {
            return Some(Tap::Pocket(index));
        }
    }
    (0..QUEUE_X.len())
        .find(|&c| (p.x - QUEUE_X[c]).abs() <= 56.0 && p.y > 664.0 && p.y < 842.0)
        .map(Tap::Queue)
}

/// Bekleme cebi ve otopark. `hint`: parlatılacak dokunuş.
pub fn draw_dock(canvas: &Canvas, game: &Game, fx: &Fx, now: f32, hint: Option<Tap>, back: Color) {
    let sun = fx.sun();
    let full = game.pocket.len() >= POCKET_SIZE - 1;
    let pulse = 0.5 + 0.5 * (now * 7.0).sin();

    let label = format!("CEP {}/{POCKET_SIZE}", game.pocket.len());
    let warn = if full { mix(SOFT, hex(0xF2557F), 0.5 + pulse / 2.0) } else { SOFT };
    canvas.spaced(&label, vec2(87.0, 562.0), 14.0, 2.0, warn, Weight::Bold);
    let loops = format!("DÖNGÜ {}/{LOOP_LIMIT}", game.runners.len());
    let width = canvas.spaced_width(&loops, 14.0, 2.0, Weight::Bold);
    canvas.spaced(&loops, vec2(423.0 - width, 562.0), 14.0, 2.0, SOFT, Weight::Bold);

    for index in 0..POCKET_SIZE {
        let at = pocket_center(index);
        let border = if full { mix(hex(0xDAD6E4), hex(0xF58BA6), pulse) } else { hex(0xDAD6E4) };
        canvas.round_rect(at, vec2(66.0, 48.0), 12.0, border);
        canvas.round_rect(at, vec2(62.0, 44.0), 10.0, mix(back, WHITE, 0.4));
    }
    for (index, &car) in game.pocket.iter().enumerate() {
        let at = fx.place(car.id, pocket_center(index), now);
        draw_car(canvas, at, 0.0, car, 1.5, 1.0, sun * 0.35);
    }

    for (column, queue) in game.queues.iter().enumerate() {
        let x = QUEUE_X[column];
        canvas.round_rect(vec2(x, 752.0), vec2(104.0, 156.0), 18.0, fade(WHITE, 0.55));
        for (depth, &car) in queue.iter().take(3).enumerate().rev() {
            let (scale, alpha) = [(2.3, 1.0), (1.65, 0.85), (1.45, 0.55)][depth];
            draw_car(canvas, vec2(x, QUEUE_Y[depth]), 0.0, car, scale, alpha, sun * 0.3);
        }
        if queue.len() > 3 {
            canvas.text(&format!("+{}", queue.len() - 3), vec2(x, 848.0), 14.0, SOFT, Weight::Bold);
        }
    }

    if let Some(tap) = hint {
        let at = tap_center(tap);
        let t = (now * 1.4) % 1.0;
        canvas.ring(at, 36.0 + 18.0 * t, 3.0, fade(hex(0xF2557F), 1.0 - t));
        canvas.ring(at, 44.0, 2.0, fade(hex(0xF2557F), 0.55));
    }
}

/// Beş köşeli yıldız.
pub fn draw_star(canvas: &Canvas, at: Vec2, radius: f32, color: Color) {
    let point = |i: usize| {
        let r = if i % 2 == 0 { radius } else { radius * 0.46 };
        at + Vec2::from_angle(i as f32 / 10.0 * TAU - FRAC_PI_2) * r
    };
    for i in 0..10 {
        canvas.fill(&[at, point(i), point(i + 1)], color);
    }
}
