//! Dünyanın çizimi: arka plan, döngü yol, şehir, arabalar, otopark ve efektler.
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use macroquad::prelude::*;
use race_game::i18n::tf;
use race_game::game::{Car, Event, Game, Status, Tap, Track, LOOP_LIMIT};

use crate::draw::{fade, hex, mix, round_points, Canvas, Weight, HEIGHT, WIDTH};
use crate::theme::{number_color, paint, Theme, GOLD, ROSE};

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
pub const BOARD_CENTER: Vec2 = Vec2::new(BOARD.x + BOARD_SIZE / 2.0, BOARD.y + BOARD_SIZE / 2.0);

/// 0..1 arası, sıraya bağlı sabit "rastgele" sayı.
fn noise(i: usize, salt: u32) -> f32 {
    let mut x = (i as u32).wrapping_mul(0x9E37_79B1) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 13;
    (x % 10_000) as f32 / 10_000.0
}

/// Yavaşça süzülen renk bulutları; gece yıldızlar da görünür.
pub fn draw_background(canvas: &Canvas, theme: &Theme, now: f32, warmth: f32) {
    let warm = if theme.dark { hex(0x1F1636) } else { hex(0xFBF3F0) };
    clear_background(mix(theme.base, warm, warmth));
    let spots = [vec2(30.0, 110.0), vec2(470.0, 330.0), vec2(40.0, 650.0), vec2(430.0, 850.0)];
    for (i, (spot, color)) in spots.into_iter().zip(theme.blobs).enumerate() {
        let k = i as f32;
        let drift = vec2((now * 0.17 + k * 2.1).sin(), (now * 0.13 + k * 1.3).cos()) * 46.0;
        canvas.glow(spot + drift, 330.0, color, 36);
    }
    if theme.dark {
        for i in 0..46 {
            let at = vec2(noise(i, 1) * (WIDTH + 80.0) - 40.0, noise(i, 2) * HEIGHT);
            let twinkle = 0.35 + 0.3 * (now * (0.6 + noise(i, 3)) + i as f32).sin();
            canvas.circle(at, 0.8 + noise(i, 4), fade(WHITE, twinkle));
        }
    }
}

/// Yolun renk geçişi: sol alttan sağ üste.
fn road_color(theme: &Theme, p: Vec2) -> Color {
    theme.road(((p.x - BOARD.x) + (BOARD.y + BOARD_SIZE - p.y)) / (2.0 * BOARD_SIZE))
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

pub fn draw_road(canvas: &Canvas, theme: &Theme) {
    let samples = ring_samples();
    let half = ROAD / 2.0;
    let color = |p: Vec2| road_color(theme, p);
    canvas.soft_shadow(BOARD_CENTER, Vec2::splat(BOARD_SIZE), D + half, 30.0, vec2(0.0, 12.0), theme.shadow);
    // `from`..`to`: yolun ortasından dışa doğru uzaklık.
    let strip = |from: f32, to: f32, a: &dyn Fn(Vec2) -> Color, b: &dyn Fn(Vec2) -> Color| {
        for pair in samples.windows(2) {
            let ((p, n), (q, m)) = (pair[0], pair[1]);
            let corners = [p + n * from, p + n * to, q + m * to, q + m * from];
            canvas.quad(corners, [a(corners[0]), b(corners[1]), b(corners[2]), a(corners[3])]);
        }
    };
    strip(-half, half, &color, &color);
    // Cam parlaması: dış kenarda geniş ışık, iki kenarda ince çizgi.
    let gloss = if theme.dark { 0.10 } else { 0.26 };
    strip(half - 15.0, half - 1.0, &|_| fade(WHITE, 0.0), &|_| fade(WHITE, gloss));
    strip(half - 1.6, half, &|_| fade(WHITE, gloss * 2.6), &|_| fade(WHITE, gloss * 2.6));
    strip(-half, -half + 1.4, &|_| fade(WHITE, gloss * 1.8), &|_| fade(WHITE, gloss * 1.8));

    // Kesik orta çizgi.
    let white = fade(WHITE, if theme.dark { 0.55 } else { 0.75 });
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
        canvas.line(vec2(x + dx, mid_y - half + 5.0), vec2(x + dx, mid_y + half - 5.0), 2.0, white);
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
        canvas.circle(at, 15.0, color(at));
        canvas.line(at - dir * 11.0, tip, 2.2, white);
        canvas.line(tip + dir * 1.0, tip - dir * 6.0 + side, 2.2, white);
        canvas.line(tip + dir * 1.0, tip - dir * 6.0 - side, 2.2, white);
    }
}

struct Drop {
    from: Vec2,
    to: Vec2,
    color: u8,
    start: f32,
    time: f32,
    arc: f32,
}

/// Efektler ve geçiş animasyonları. Kuralları etkilemez.
pub struct Fx {
    /// Her binanın boyandığı an.
    born: Vec<f32>,
    flights: HashMap<u32, (Vec2, f32)>,
    drops: Vec<Drop>,
    poofs: Vec<(Vec2, f32, Car, f32)>,
    /// Yumuşatılmış ilerleme; güneş buna göre döner.
    pub day: f32,
    pub won_at: Option<f32>,
}

const DROP_TIME: f32 = 0.13;
const RAIN_TIME: f32 = 0.42;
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

    /// Yağmur jokeri: damlalar yay çizerek binalara düşer.
    pub fn rain(&mut self, n: usize, car: Car, from: Vec2, cells: &[usize], now: f32) {
        for (i, &cell) in cells.iter().enumerate() {
            let start = now + i as f32 * 0.07;
            self.drops.push(Drop { from, to: cell_center(n, cell), color: car.color, start, time: RAIN_TIME, arc: 80.0 });
            self.born[cell] = start + RAIN_TIME;
        }
    }

    pub fn handle(&mut self, game: &Game, events: &[Event], now: f32) {
        let track = game.track();
        let finish = path_point(track, track.length()).0;
        for &event in events {
            match event {
                Event::Painted { car, slot, cell } => {
                    let from = path_point(track, track.slot_at(slot)).0;
                    let to = cell_center(track.n, cell);
                    self.drops.push(Drop { from, to, color: car.color, start: now, time: DROP_TIME, arc: 0.0 });
                    self.born[cell] = now + DROP_TIME;
                }
                Event::Spent { car, progress } => {
                    let (at, angle) = path_point(track, progress);
                    self.poofs.push((at, angle, car, now));
                }
                Event::Parked { car, .. } | Event::Requeued { car, .. } => {
                    self.flights.insert(car.id, (finish, now));
                }
                Event::Won => {
                    // Kutlama, havadaki son damla düştükten sonra başlar.
                    self.won_at = Some(self.born.iter().copied().fold(now, f32::max));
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
        self.drops.retain(|d| now < d.start + d.time);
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

/// `skin`: meta::CARS sırası.
#[allow(clippy::too_many_arguments)]
pub fn draw_car(canvas: &Canvas, skin: usize, at: Vec2, angle: f32, car: Car, scale: f32, alpha: f32, sun: Vec2) {
    let turn = Vec2::from_angle(angle);
    let local = |x: f32, y: f32| at + turn.rotate(vec2(x, y) * scale);
    let line = |a: Vec2, b: Vec2, width: f32, color: Color| canvas.line(a, b, width * scale, fade(color, alpha));
    let skin = skin.min(7);
    let length = if skin == 3 { 37.0 } else { 33.0 };
    let radius = [7.0, 7.0, 8.0, 5.0, 11.0, 10.0, 8.0, 9.0][skin];
    let body = round_points(at, vec2(length, 23.0) * scale, radius * scale, angle);
    canvas.shadow(&body, sun * 26.0 * scale, 0.24 * alpha);
    let tone = hex([0xFAF9FF, 0xFFD13F, 0x302C48, 0xF6E9CF, 0xCBEAF6, 0xFFE3EF, 0xFFFFFF, 0xF4C94A][skin]);
    canvas.gradient(&body, |p| fade(mix(mix(tone, WHITE, 0.35), tone, (p.y - at.y) / (23.0 * scale) + 0.6), alpha));
    match skin {
        // Taksi: iki yanda dama.
        1 => {
            for i in -3..=3 {
                let x = i as f32 * 4.4;
                let y = if i % 2 == 0 { 10.2 } else { 8.4 };
                for side in [-y, y] {
                    line(local(x - 1.2, side), local(x + 1.2, side), 1.9, hex(0x2B2740));
                }
            }
        }
        // Spor: boydan boya iki beyaz şerit.
        2 => {
            for y in [-3.2, 3.2] {
                line(local(-16.0, y), local(16.0, y), 2.6, WHITE);
            }
        }
        // Tramvay: kırmızı kuşaklar ve far.
        3 => {
            for y in [-10.0, 10.0] {
                line(local(-16.0, y), local(16.0, y), 2.4, hex(0xD64560));
            }
            canvas.circle(local(16.4, 0.0), 2.0 * scale, fade(GOLD, alpha));
        }
        // Dolmuş: sarı ve mor yan çizgiler.
        4 => {
            for y in [-10.0, 10.0] {
                line(local(-13.0, y), local(13.0, y), 2.0, hex(0xF7C443));
            }
            line(local(14.8, -6.0), local(14.8, 6.0), 2.0, hex(0x9460C8));
        }
        // Çiçekli: yanlarda pembe ve sarı çiçekler.
        5 => {
            for (i, x) in [-12.0, -4.0, 4.0, 12.0].into_iter().enumerate() {
                let y = if i % 2 == 0 { 9.4 } else { -9.4 };
                let c = if i % 2 == 0 { hex(0xF2709C) } else { hex(0xF7C443) };
                canvas.circle(local(x, y), 2.7 * scale, fade(c, alpha));
                canvas.circle(local(x, y), 1.1 * scale, fade(WHITE, alpha));
            }
        }
        // Gökkuşağı: kaporta boyunca renk şeritleri.
        6 => {
            for (i, c) in [0u8, 5, 1, 3, 2].into_iter().enumerate() {
                let y = -10.0 + i as f32 * 5.0;
                line(local(-15.0, y), local(15.0, y), 2.6, paint(c));
            }
        }
        // Altın: koyu altın çerçeve ve parlama.
        7 => {
            for y in [-10.4, 10.4] {
                line(local(-14.0, y), local(14.0, y), 1.8, hex(0xB8862B));
            }
            line(local(-12.0, -7.6), local(2.0, -7.6), 1.4, fade(WHITE, 0.8));
            canvas.circle(local(15.4, 0.0), 2.0 * scale, fade(WHITE, alpha));
        }
        _ => {}
    }
    // Cam tavan: üstü açık renk, ince parlama.
    let roof = round_points(at, vec2(24.0, 17.0) * scale, 5.0 * scale, angle);
    let color = paint(car.color);
    let top = mix(color, WHITE, 0.34);
    canvas.gradient(&roof, |p| fade(mix(top, color, (p.y - at.y) / (17.0 * scale) * 1.4 + 0.65), alpha));
    line(local(-7.5, -6.4), local(5.0, -6.4), 1.5, fade(WHITE, 0.6));
    canvas.text(
        &car.paint.to_string(),
        at + vec2(0.0, 4.8 * scale),
        14.0 * scale,
        fade(number_color(car.color), alpha),
        Weight::Bold,
    );
}

/// Boyanmış bina: cam gibi parlayan çatı; gece pencereleri yanar.
pub fn draw_building(canvas: &Canvas, theme: &Theme, at: Vec2, cell: f32, color: Color, scale: f32, variant: usize) {
    let tile = Vec2::splat((cell - 3.0) * scale);
    let radius = cell * 0.19;
    let u = cell * scale;
    canvas.round_rect(at, tile, radius, mix(color, hex(0x241C44), 0.32));
    let roof = at - vec2(0.0, u * 0.15);
    let body = if theme.dark { mix(color, hex(0x241C44), 0.12) } else { color };
    canvas.shade_rect(roof, tile, radius, mix(body, WHITE, 0.30), body);
    // Camdaki ışık.
    canvas.round_rect(roof - vec2(u * 0.12, u * 0.27), vec2(u * 0.42, u * 0.08), u * 0.04, fade(WHITE, 0.55));
    let light = if theme.dark { hex(0xFFEBA8) } else { mix(color, WHITE, 0.55) };
    let roof = roof + vec2(0.0, u * 0.05);
    match variant % 4 {
        0 => canvas.round_rect(roof, Vec2::splat(u * 0.32), u * 0.08, light),
        1 => {
            for dx in [-0.16, 0.16] {
                canvas.round_rect(roof + vec2(dx * u, 0.0), vec2(u * 0.17, u * 0.34), u * 0.05, light);
            }
        }
        2 => canvas.circle(roof, u * 0.15, light),
        _ => {
            for dx in [-0.15, 0.15] {
                canvas.round_rect(roof + vec2(dx, -dx) * u, Vec2::splat(u * 0.2), u * 0.05, light);
            }
        }
    }
}

pub fn draw_city(canvas: &Canvas, theme: &Theme, game: &Game, fx: &Fx, now: f32) {
    let board = &game.board;
    let n = board.size;
    let cell = GRID / n as f32;
    let tile = Vec2::splat(cell - 3.0);
    let radius = cell * 0.19;

    let plate = (GRID_MIN + GRID_MAX) / 2.0;
    canvas.round_rect(plate, Vec2::splat(GRID + 9.0), 13.0, if theme.dark { hex(0x221F40) } else { hex(0xEEEDF6) });
    canvas.border(plate, Vec2::splat(GRID + 9.0), 13.0, 1.4, |_| theme.edge.0);

    let painted = |c: usize| board.is_painted(c) && now >= fx.born[c];
    for c in (0..board.cells()).filter(|&c| !painted(c)) {
        let at = cell_center(n, c);
        canvas.shade_rect(at, tile, radius, mix(theme.tile, WHITE, if theme.dark { 0.07 } else { 0.45 }), theme.tile);
        let mut bead = paint(board.color(c));
        bead = if theme.dark { mix(bead, theme.tile, 0.38) } else { mix(bead, WHITE, 0.08) };
        canvas.round_rect(at, Vec2::splat(cell * 0.44), cell * 0.15, bead);
        canvas.circle(at - Vec2::splat(cell * 0.09), cell * 0.055, fade(WHITE, if theme.dark { 0.35 } else { 0.75 }));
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
        let at = cell_center(n, c);
        if theme.dark {
            canvas.glow(at, cell * 1.05, fade(paint(board.color(c)), 0.30), 12);
        } else {
            let base = round_points(at, tile * scale_of(c), radius, 0.0);
            canvas.shadow(&base, sun * cell * 0.9, 0.2);
        }
    }
    for c in (0..board.cells()).filter(|&c| painted(c)) {
        draw_building(canvas, theme, cell_center(n, c), cell, paint(board.color(c)), scale_of(c), c * 7 + c / n * 3);
    }
}

/// Yoldaki arabalar, boya damlaları, halkalar ve kaybolan arabalar.
pub fn draw_traffic(canvas: &Canvas, skin: usize, game: &Game, fx: &Fx, now: f32) {
    let track = game.track();
    let sun = fx.sun();
    let on_road = if game.status == Status::Won { &[][..] } else { &game.runners[..] };
    // Hız izi: arabanın arkasında yolu izleyen boya şeridi ve egzoz pufları.
    let unit = GRID / track.n as f32;
    for runner in on_road.iter().filter(|r| !fx.flights.contains_key(&r.car.id)) {
        let behind = |px: f32| path_point(track, (runner.progress - px / unit).max(-track.entry())).0;
        let color = mix(paint(runner.car.color), WHITE, 0.2);
        for k in 0..6 {
            let (a, b) = (behind(15.0 + 8.0 * k as f32), behind(23.0 + 8.0 * k as f32));
            let t = k as f32 / 6.0;
            canvas.line(a, b, 15.0 - 10.0 * t, fade(color, 0.5 * (1.0 - t)));
        }
        for k in 0..3 {
            let t = (now * 2.6 + k as f32 / 3.0 + runner.car.id as f32 * 0.17).fract();
            let side = (noise(k + runner.car.id as usize * 3, 21) - 0.5) * 18.0;
            let at = behind(18.0 + 40.0 * t) + vec2(side * t, side * t * 0.6);
            canvas.circle(at, 1.5 + 3.5 * t, fade(WHITE, 0.55 * (1.0 - t)));
        }
    }
    for runner in on_road.iter().rev() {
        let (target, angle) = path_point(track, runner.progress);
        let at = fx.place(runner.car.id, target, now);
        draw_car(canvas, skin, at, angle, runner.car, 1.0, 1.0, sun);
    }
    for drop in fx.drops.iter().filter(|d| now >= d.start) {
        let at = |t: f32| drop.from.lerp(drop.to, t) - vec2(0.0, drop.arc * 4.0 * t * (1.0 - t));
        let t = ((now - drop.start) / drop.time).clamp(0.0, 1.0);
        let (head, tail) = (at(t), at((t - 0.3).max(0.0)));
        canvas.line(tail, head, 4.0, fade(paint(drop.color), 0.55));
        canvas.circle(head, 5.5, paint(drop.color));
        canvas.circle(head - vec2(1.5, 1.5), 1.6, fade(WHITE, 0.8));
    }
    for c in 0..game.board.cells() {
        let age = now - fx.born[c];
        if (0.0..0.35).contains(&age) {
            let at = cell_center(track.n, c);
            let size = GRID / track.n as f32;
            let t = age / 0.35;
            canvas.ring(at, 6.0 + t * size, 2.5, fade(paint(game.board.color(c)), 1.0 - t));
            for k in 0..4 {
                let turn = k as f32 / 4.0 * TAU + noise(c, 22) * TAU;
                let spark = at + Vec2::from_angle(turn) * (size * 0.4 + t * size * 0.9);
                canvas.circle(spark, 2.6 * (1.0 - t), fade(mix(paint(game.board.color(c)), WHITE, 0.4), 1.0 - t));
            }
        }
    }
    for &(at, angle, car, born) in &fx.poofs {
        let t = (now - born) / 0.3;
        draw_car(canvas, skin, at, angle, car, 1.0 - 0.4 * t, 1.0 - t, sun);
        canvas.ring(at, 12.0 + 18.0 * t, 2.0, fade(WHITE, 1.0 - t));
    }
}

/// Bölüm sonunda dökülen renkli kâğıtlar.
pub fn draw_confetti(canvas: &Canvas, age: f32) {
    if !(0.0..3.2).contains(&age) {
        return;
    }
    for i in 0..90 {
        let start = vec2(noise(i, 11) * WIDTH, -20.0 - noise(i, 12) * 260.0);
        let speed = 240.0 + noise(i, 13) * 220.0;
        let sway = (age * (2.0 + noise(i, 14) * 3.0) + i as f32).sin();
        let at = start + vec2(sway * 22.0, speed * age);
        if at.y < -10.0 || at.y > HEIGHT {
            continue;
        }
        let size = vec2(7.0, 11.0) * (0.7 + noise(i, 15) * 0.6);
        let spin = age * (3.0 + noise(i, 16) * 5.0) + i as f32;
        let flake = round_points(at, size, 2.0, spin);
        canvas.fill(&flake, fade(paint((i % 6) as u8), (3.2 - age).min(1.0)));
    }
}

const LABEL_Y: f32 = 556.0;
const POCKET_Y: f32 = 592.0;
pub const MESSAGE_Y: f32 = 640.0;
const QUEUE_X: [f32; 3] = [126.0, 240.0, 354.0];
const QUEUE_Y: [f32; 3] = [686.0, 733.0, 767.0];

fn pocket_spacing(capacity: usize) -> f32 {
    (430.0 / capacity as f32).min(74.0)
}

pub fn pocket_center(index: usize, capacity: usize) -> Vec2 {
    let offset = index as f32 - (capacity as f32 - 1.0) / 2.0;
    vec2(WIDTH / 2.0 + offset * pocket_spacing(capacity), POCKET_Y)
}

pub fn tap_center(tap: Tap, capacity: usize) -> Vec2 {
    match tap {
        Tap::Queue(column) => vec2(QUEUE_X[column], QUEUE_Y[0]),
        Tap::Pocket(index) => pocket_center(index, capacity),
    }
}

pub fn queue_center(column: usize, depth: usize) -> Vec2 {
    vec2(QUEUE_X[column], QUEUE_Y[depth.min(2)])
}

/// Sıradaki hangi sütunun kaçıncı arabasına dokunuldu?
pub fn queue_at(p: Vec2) -> Option<(usize, usize)> {
    if p.y < 654.0 || p.y > 792.0 {
        return None;
    }
    let column = (0..QUEUE_X.len()).find(|&c| (p.x - QUEUE_X[c]).abs() <= 56.0)?;
    let depth = if p.y < 714.0 { 0 } else if p.y < 752.0 { 1 } else { 2 };
    Some((column, depth))
}

/// Dokunulan nokta hangi arabaya denk geliyor?
pub fn tap_at(p: Vec2, capacity: usize) -> Option<Tap> {
    let half = pocket_spacing(capacity) / 2.0;
    for index in 0..capacity {
        let d = p - pocket_center(index, capacity);
        if d.x.abs() <= half && d.y.abs() <= 30.0 {
            return Some(Tap::Pocket(index));
        }
    }
    queue_at(p).map(|(column, _)| Tap::Queue(column))
}

/// Otoparkta neyin vurgulanacağı.
#[derive(Clone, Copy, Default)]
pub struct Marks {
    /// Parlatılacak dokunuş (ipucu).
    pub hint: Option<Tap>,
    pub crane: bool,
    pub rain: bool,
}

/// Bekleme cebi ve otopark.
#[allow(clippy::too_many_arguments)]
pub fn draw_dock(canvas: &Canvas, theme: &Theme, skin: usize, game: &Game, fx: &Fx, now: f32, marks: Marks) {
    let sun = fx.sun();
    let capacity = game.capacity;
    let full = game.pocket.len() + 1 >= capacity && !game.rules.requeue;
    let pulse = 0.5 + 0.5 * (now * 7.0).sin();

    // Yoldaki arabaların yeri de dolu sayılır.
    let label = tf("CEP {}/{}", &[&(capacity - game.free_slots()), &capacity]);
    let warn = if full { mix(theme.soft, ROSE, 0.5 + pulse / 2.0) } else { theme.soft };
    let width = canvas.spaced_width(&label, 13.0, 2.0, Weight::Bold);
    let left = pocket_center(0, capacity.max(5)).x - 30.0;
    canvas.spaced(&label, vec2(left, LABEL_Y), 13.0, 2.0, warn, Weight::Bold);
    let loops = tf("DÖNGÜ {}/{}", &[&game.runners.len(), &LOOP_LIMIT]);
    let other = canvas.spaced_width(&loops, 13.0, 2.0, Weight::Bold);
    canvas.spaced(&loops, vec2((WIDTH - left - other).max(left + width), LABEL_Y), 13.0, 2.0, theme.soft, Weight::Bold);

    let slot = vec2(pocket_spacing(capacity) - 8.0, 48.0);
    for index in 0..capacity {
        let at = pocket_center(index, capacity);
        canvas.pane(theme, at, slot, 13.0, None);
        if full {
            canvas.border(at, slot, 13.0, 2.0, |_| fade(ROSE, 0.35 + 0.6 * pulse));
        }
    }
    // Ayrılmış yerler: o arabanın renginde boş bir yuva.
    let reserved = if game.status == Status::Won { &[][..] } else { &game.runners[..] };
    for (k, runner) in reserved.iter().enumerate() {
        let index = game.pocket.len() + k;
        if index < capacity {
            let at = pocket_center(index, capacity);
            let color = paint(runner.car.color);
            let size = vec2(slot.x - 14.0, 28.0);
            canvas.round_rect(at, size, 8.0, fade(color, 0.20));
            canvas.border(at, size, 8.0, 2.0, |_| fade(color, 0.85));
            for dx in [-8.0, 0.0, 8.0] {
                canvas.circle(at + vec2(dx, 0.0), 2.0, fade(color, 0.9));
            }
        }
    }
    for (index, &car) in game.pocket.iter().enumerate() {
        let at = fx.place(car.id, pocket_center(index, capacity), now);
        draw_car(canvas, skin, at, 0.0, car, 1.45, 1.0, sun * 0.35);
        if marks.rain {
            canvas.border(pocket_center(index, capacity), slot + Vec2::splat(4.0 * pulse), 15.0, 2.5, |_| hex(0x5B9CF0));
        }
    }

    for (column, queue) in game.queues.iter().enumerate() {
        let x = QUEUE_X[column];
        canvas.glass(theme, vec2(x, 722.0), vec2(104.0, 134.0), 20.0);
        for (depth, &car) in queue.iter().take(3).enumerate().rev() {
            let (scale, alpha) = [(2.15, 1.0), (1.55, 0.9), (1.35, 0.6)][depth];
            let alpha = if marks.crane { 1.0 } else { alpha };
            // Cepte yer yoksa sıradakiler soluk durur.
            let alpha = if game.free_slots() == 0 { alpha * 0.4 } else { alpha };
            let at = fx.place(car.id, vec2(x, QUEUE_Y[depth]), now);
            draw_car(canvas, skin, at, 0.0, car, scale, alpha, sun * 0.3);
        }
        if queue.len() > 3 {
            canvas.text(&format!("+{}", queue.len() - 3), vec2(x + 38.0, 782.0), 12.0, theme.soft, Weight::Bold);
        }
        if marks.crane && !queue.is_empty() {
            canvas.border(vec2(x, 722.0), vec2(108.0, 138.0) + Vec2::splat(3.0 * pulse), 22.0, 2.5, |_| GOLD);
        }
    }

    if let Some(tap) = marks.hint {
        let at = tap_center(tap, capacity);
        let t = (now * 1.4) % 1.0;
        canvas.ring(at, 36.0 + 18.0 * t, 3.0, fade(ROSE, 1.0 - t));
        canvas.ring(at, 44.0, 2.0, fade(ROSE, 0.55));
    }
}

/// Beş köşeli yıldız.
pub fn draw_star(canvas: &Canvas, at: Vec2, radius: f32, color: Color) {
    let point = |i: usize| {
        let r = if i % 2 == 0 { radius } else { radius * 0.48 };
        at + Vec2::from_angle(i as f32 / 10.0 * TAU - FRAC_PI_2) * r
    };
    for i in 0..10 {
        canvas.fill(&[at, point(i), point(i + 1)], color);
    }
}
