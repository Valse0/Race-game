//! Renk Turu: ekranlar ve girdi.
mod draw;
mod scene;

use macroquad::prelude::*;
use race_game::game::{Event, Game, Refusal, Status, Tap};
use race_game::levels::{self, LEVELS};
use race_game::solver::best_tap;

use draw::{fade, hex, mix, round_points, Canvas, Weight, HEIGHT, WIDTH};
use scene::*;

const RESTART: Vec2 = Vec2::new(46.0, 52.0);
const MENU: Vec2 = Vec2::new(434.0, 52.0);
/// Bölüm sonu düğmeleri: (merkez, boyut).
const PRIMARY: (Vec2, Vec2) = (Vec2::new(240.0, 744.0), Vec2::new(270.0, 56.0));
const AGAIN: (Vec2, Vec2) = (Vec2::new(172.0, 810.0), Vec2::new(124.0, 44.0));
const BACK: (Vec2, Vec2) = (Vec2::new(308.0, 810.0), Vec2::new(124.0, 44.0));
const CARD_X: [f32; 3] = [98.0, 240.0, 382.0];
const CARD_Y: f32 = 702.0;

fn inside(p: Vec2, (center, size): (Vec2, Vec2)) -> bool {
    let d = (p - center).abs();
    d.x <= size.x / 2.0 && d.y <= size.y / 2.0
}

struct Play {
    level: usize,
    game: Game,
    fx: Fx,
    message: (&'static str, f32),
    ended: Option<f32>,
    taps: u32,
    parked_before: bool,
    /// İlk bölümde parlatılan dokunuş. `None`: henüz hesaplanmadı.
    hint: Option<Option<Tap>>,
}

impl Play {
    fn new(level: usize) -> Self {
        let game = levels::build(level);
        let fx = Fx::new(&game);
        let message = if level == 0 { ("Öndeki bir arabaya dokun", f32::MAX) } else { ("", 0.0) };
        Play { level, game, fx, message, ended: None, taps: 0, parked_before: false, hint: None }
    }

    fn say(&mut self, text: &'static str, until: f32) {
        self.message = (text, until);
    }

    fn tap(&mut self, tap: Tap, now: f32) {
        match self.game.tap(tap) {
            Ok(car) => {
                self.fx.launch(car, tap_center(tap), now);
                self.taps += 1;
                self.hint = None;
                if self.level == 0 && self.taps == 1 {
                    self.say("Yalnızca önü açık, kendi rengini boyar", now + 4.0);
                }
            }
            Err(Refusal::LoopFull) => self.say("Döngü dolu, bir araba çıksın", now + 1.6),
            Err(Refusal::Nothing) => {}
        }
    }

    fn step(&mut self, dt: f32, now: f32) {
        let events = self.game.update(dt);
        self.fx.handle(&self.game, &events, now);
        for event in events {
            if let Event::Parked { idle, .. } = event {
                if !self.parked_before {
                    self.say("Boyası kalan cepte bekler: tekrar dokun", now + 3.5);
                } else if idle {
                    self.say("O rengin önü henüz kapalı", now + 2.0);
                }
                self.parked_before = true;
            }
        }
        self.fx.update(&self.game, dt, now);
        if self.game.status != Status::Playing && self.ended.is_none() {
            self.ended = Some(now);
            self.hint = Some(None);
        }
        if self.level == 0 && self.taps < 4 && self.game.runners.is_empty() && self.hint.is_none() {
            self.hint = Some(best_tap(&self.game));
        }
    }

    /// Bölüm sonu paneli ne zaman açılır.
    fn panel_open(&self, now: f32) -> bool {
        let wait = if self.game.status == Status::Won { 1.6 } else { 0.5 };
        self.ended.is_some_and(|at| now - at > wait)
    }
}

/// Menüdeki kendi kendine oynayan küçük gösteri.
struct Demo {
    game: Game,
    fx: Fx,
    next_tap: f32,
}

impl Demo {
    fn new(now: f32) -> Self {
        let game = levels::build(0);
        let fx = Fx::new(&game);
        Demo { game, fx, next_tap: now + 0.5 }
    }

    fn step(&mut self, dt: f32, now: f32) {
        if now >= self.next_tap && self.game.runners.len() < 2 {
            if let Some(tap) = best_tap(&self.game) {
                if let Ok(car) = self.game.tap(tap) {
                    let start = path_point(self.game.track(), -self.game.track().entry()).0;
                    self.fx.launch(car, start, now);
                }
            }
            self.next_tap = now + 1.1;
        }
        let events = self.game.update(dt);
        self.fx.handle(&self.game, &events, now);
        self.fx.update(&self.game, dt, now);
        // Şehir bitince kısa bir kutlamadan sonra baştan.
        let finished = self.fx.won_at.is_some_and(|at| now - at > 3.0);
        let stuck = self.game.runners.is_empty() && best_tap(&self.game).is_none();
        if finished || self.game.status == Status::Lost || (stuck && self.game.status == Status::Playing) {
            *self = Demo::new(now);
        }
    }
}

fn round_button(canvas: &Canvas, at: Vec2, back: Color) {
    canvas.circle(at, 23.0, INK);
    canvas.circle(at, 21.0, back);
}

fn draw_hud(canvas: &Canvas, play: &Play, back: Color) {
    // Yeniden başlat: açık halka ve ok ucu.
    round_button(canvas, RESTART, back);
    let at = |a: f32| RESTART + Vec2::from_angle(a) * 9.5;
    let (from, to) = (-0.6_f32, 4.4_f32);
    for i in 0..18 {
        let step = (to - from) / 18.0;
        canvas.line(at(from + step * i as f32), at(from + step * (i + 1) as f32), 2.4, INK);
    }
    let tip = at(to);
    let forward = Vec2::from_angle(to + std::f32::consts::FRAC_PI_2);
    canvas.fill(&[tip + forward * 6.0, tip + forward.perp() * 5.0, tip - forward.perp() * 5.0], INK);

    round_button(canvas, MENU, back);
    for dy in [-6.0, 0.0, 6.0] {
        canvas.line(MENU + vec2(-9.0, dy), MENU + vec2(9.0, dy), 2.2, INK);
    }

    canvas.spaced(LEVELS[play.level].name, vec2(86.0, 52.0), 30.0, 4.0, INK, Weight::Light);

    let progress = 1.0 - play.game.board.left() as f32 / play.game.board.cells() as f32;
    let (x, y, w) = (86.0, 70.0, 250.0);
    canvas.round_rect(vec2(x + w / 2.0, y), vec2(w, 12.0), 6.0, INK);
    canvas.round_rect(vec2(x + w / 2.0, y), vec2(w - 3.0, 9.0), 4.5, back);
    if progress > 0.0 {
        let fill = ((w - 6.0) * progress).max(6.0);
        canvas.round_rect(vec2(x + 3.0 + fill / 2.0, y), vec2(fill, 6.0), 3.0, road_color(vec2(240.0, 316.0)));
    }
    let percent = format!("%{}", (progress * 100.0).floor() as u32);
    canvas.text_left(&percent, vec2(x + w + 10.0, y + 5.5), 16.0, SOFT, Weight::Bold);
}

fn pill(canvas: &Canvas, text: &str, (center, size): (Vec2, Vec2), primary: bool) {
    let shape = round_points(center, size, size.y / 2.0, 0.0);
    canvas.shadow(&shape, vec2(10.0, 12.0), 0.1);
    if primary {
        canvas.fill(&shape, INK);
    } else {
        canvas.fill(&shape, hex(0xECEAF2));
    }
    let color = if primary { WHITE } else { INK };
    canvas.spaced_center(text, center + vec2(0.0, 6.0), 16.0, 2.0, color, Weight::Bold);
}

fn draw_end(canvas: &Canvas, play: &Play, now: f32) {
    let won = play.game.status == Status::Won;
    let wait = if won { 1.6 } else { 0.5 };
    let t = ((now - play.ended.unwrap_or(now) - wait) / 0.3).clamp(0.0, 1.0);
    canvas.round_rect(vec2(240.0, 712.0), vec2(448.0, 296.0), 28.0, fade(WHITE, t * 0.97));
    if t < 1.0 {
        return;
    }
    let title = if won { "ŞEHİR UYANDI" } else { "CEP DOLDU" };
    canvas.spaced_center(title, vec2(240.0, 616.0), 30.0, 4.0, INK, Weight::Light);
    if won {
        for i in 0..3 {
            let earned = i < play.game.stars();
            let color = if earned { hex(0xF7C443) } else { hex(0xE3E0EA) };
            let lift = if i == 1 { 8.0 } else { 0.0 };
            draw_star(canvas, vec2(192.0 + 48.0 * i as f32, 668.0 - lift), 22.0, color);
        }
        let note = format!("Cepte en çok {} araba bekledi", play.game.peak_pocket);
        canvas.text(&note, vec2(240.0, 706.0), 15.0, SOFT, Weight::Light);
    } else {
        canvas.text("Bir araba daha sığmadı.", vec2(240.0, 658.0), 17.0, SOFT, Weight::Light);
        canvas.text("Sıradaki renklerin önü açık mı, önce ona bak.", vec2(240.0, 684.0), 15.0, SOFT, Weight::Light);
    }
    let primary = match (won, play.level + 1 < LEVELS.len()) {
        (true, true) => "SONRAKİ BÖLÜM",
        (true, false) => "BÖLÜMLER",
        (false, _) => "TEKRAR DENE",
    };
    pill(canvas, primary, PRIMARY, true);
    if won {
        pill(canvas, "TEKRAR", AGAIN, false);
        pill(canvas, "MENÜ", BACK, false);
    } else {
        pill(canvas, "MENÜ", (vec2(240.0, 810.0), BACK.1), false);
    }
}

fn draw_title(canvas: &Canvas, demo: &Demo, best: &[u32], now: f32) {
    canvas.spaced_center("RENK TURU", vec2(240.0, 60.0), 42.0, 7.0, INK, Weight::Light);
    canvas.text("gri şehri boyayan arabalar", vec2(240.0, 86.0), 15.0, SOFT, Weight::Light);

    draw_road(canvas);
    draw_city(canvas, &demo.game, &demo.fx, now);
    draw_traffic(canvas, &demo.game, &demo.fx, now);

    for (i, line) in [
        "Öndeki arabaya dokun, şehrin çevresini dönsün.",
        "Yalnızca önü açık, kendi rengindeki binayı boyar.",
        "Boyası kalan cebe girer. Cep taşarsa kaybedersin.",
    ]
    .iter()
    .enumerate()
    {
        canvas.text(line, vec2(240.0, 576.0 + 23.0 * i as f32), 16.0, INK, Weight::Light);
    }

    for (i, level) in LEVELS.iter().enumerate() {
        let center = vec2(CARD_X[i], CARD_Y);
        let shape = round_points(center, vec2(128.0, 106.0), 20.0, 0.0);
        canvas.shadow(&shape, vec2(14.0, 18.0), 0.1);
        canvas.fill(&shape, WHITE);
        let color = road_color(vec2(60.0 + 180.0 * i as f32, 316.0));
        canvas.text(&(i + 1).to_string(), center + vec2(0.0, -6.0), 38.0, mix(color, INK, 0.2), Weight::Bold);
        canvas.spaced_center(level.name, center + vec2(0.0, 18.0), 13.0, 2.0, INK, Weight::Bold);
        for star in 0..3 {
            let color = if (star as u32) < best[i] { hex(0xF7C443) } else { hex(0xE3E0EA) };
            draw_star(canvas, center + vec2(-18.0 + 18.0 * star as f32, 36.0), 7.0, color);
        }
    }
    canvas.text("Başlamak için bir bölüm seç", vec2(240.0, 798.0), 15.0, SOFT, Weight::Light);
}

fn window() -> Conf {
    Conf {
        window_title: "Renk Turu".to_owned(),
        window_width: WIDTH as i32,
        window_height: HEIGHT as i32,
        high_dpi: true,
        // Bazı Android cihazlar kenar yumuşatmalı yüzey açamıyor.
        sample_count: if cfg!(target_os = "android") { 1 } else { 4 },
        ..Default::default()
    }
}

#[macroquad::main(window)]
async fn main() {
    let mut canvas = Canvas::new();
    let mut demo = Demo::new(0.0);
    let mut play: Option<Play> = None;
    let mut best = [0; LEVELS.len()];

    loop {
        canvas.fit();
        let now = get_time() as f32;
        // Sekme arka plandayken biriken süre arabaları sıçratmasın.
        let dt = get_frame_time().min(1.0 / 20.0);
        let tapped = is_mouse_button_pressed(MouseButton::Left).then(|| canvas.pointer());
        // Dokunuşun ekran değiştirmesi bu karede çizimden sonra uygulanır.
        let mut go: Option<Option<usize>> = None;

        match &mut play {
            None => {
                demo.step(dt, now);
                let back = background(demo.fx.day);
                clear_background(back);
                draw_title(&canvas, &demo, &best, now);
                if let Some(p) = tapped {
                    let card = (0..LEVELS.len()).find(|&i| inside(p, (vec2(CARD_X[i], CARD_Y), vec2(132.0, 110.0))));
                    go = card.map(Some);
                }
            }
            Some(play) => {
                if let Some(p) = tapped {
                    if p.distance(RESTART) < 32.0 {
                        go = Some(Some(play.level));
                    } else if p.distance(MENU) < 32.0 {
                        go = Some(None);
                    } else if play.panel_open(now - 0.3) {
                        let won = play.game.status == Status::Won;
                        if inside(p, PRIMARY) {
                            go = Some(match (won, play.level + 1 < LEVELS.len()) {
                                (true, true) => Some(play.level + 1),
                                (true, false) => None,
                                (false, _) => Some(play.level),
                            });
                        } else if won && inside(p, AGAIN) {
                            go = Some(Some(play.level));
                        } else if (won && inside(p, BACK)) || (!won && inside(p, (vec2(240.0, 810.0), BACK.1))) {
                            go = Some(None);
                        }
                    } else if let Some(tap) = tap_at(p) {
                        play.tap(tap, now);
                    }
                }
                play.step(dt, now);
                if play.game.status == Status::Won {
                    best[play.level] = best[play.level].max(play.game.stars());
                }

                let back = background(play.fx.day);
                clear_background(back);
                draw_road(&canvas);
                draw_city(&canvas, &play.game, &play.fx, now);
                draw_dock(&canvas, &play.game, &play.fx, now, play.hint.flatten(), back);
                draw_traffic(&canvas, &play.game, &play.fx, now);
                draw_hud(&canvas, play, back);
                if now < play.message.1 && play.ended.is_none() {
                    canvas.text(play.message.0, vec2(240.0, 655.0), 16.0, INK, Weight::Light);
                }
                if play.panel_open(now) {
                    draw_end(&canvas, play, now);
                }
            }
        }

        match go {
            Some(Some(level)) => play = Some(Play::new(level)),
            Some(None) => {
                play = None;
                demo = Demo::new(now);
            }
            None => {}
        }
        next_frame().await
    }
}
