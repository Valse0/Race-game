//! Çizim ve girdi.
use macroquad::prelude::*;
use race_game::game::{End, Event, Game, BAY_OFFSET, CAR_HALF};
use race_game::road::{ROAD_HALF, WIDTH};

const HEIGHT: f32 = 800.0;
const CAR_Y: f32 = 620.0;
const BUTTON: (f32, f32, f32, f32) = (150.0, 718.0, 180.0, 62.0);

const CYAN: Color = Color::new(0.15, 0.95, 1.0, 1.0);
const PINK: Color = Color::new(1.0, 0.2, 0.6, 1.0);
const GOLD: Color = Color::new(1.0, 0.82, 0.2, 1.0);

/// 480x800 sanal ekranı pencereye sığdırır.
struct View {
    scale: f32,
    x: f32,
    y: f32,
    font: Font,
}

impl View {
    fn fit(&mut self) {
        self.scale = (screen_width() / WIDTH).min(screen_height() / HEIGHT);
        self.x = (screen_width() - WIDTH * self.scale) / 2.0;
        self.y = (screen_height() - HEIGHT * self.scale) / 2.0;
    }
    fn point(&self, x: f32, y: f32) -> Vec2 {
        vec2(self.x + x * self.scale, self.y + y * self.scale)
    }
    fn to_virtual(&self, p: Vec2) -> Vec2 {
        vec2((p.x - self.x) / self.scale, (p.y - self.y) / self.scale)
    }
    fn rect(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        let p = self.point(x, y);
        draw_rectangle(p.x, p.y, w * self.scale, h * self.scale, color);
    }
    /// `x` yazının ortasıdır.
    fn text(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        let font_size = (size * self.scale).max(1.0) as u16;
        let m = measure_text(text, Some(&self.font), font_size, 1.0);
        let p = self.point(x, y);
        let params = TextParams { font: Some(&self.font), font_size, color, ..Default::default() };
        draw_text_ex(text, p.x - m.width / 2.0, p.y, params);
    }
}

struct Input {
    steer: f32,
    lights: bool,
    tap: bool,
}

fn read_input(view: &View) -> Input {
    // (konum, bu karede mi basıldı)
    let mut pointers: Vec<(Vec2, bool)> = touches()
        .iter()
        .filter(|t| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled))
        .map(|t| (view.to_virtual(t.position), t.phase == TouchPhase::Started))
        .collect();
    if touches().is_empty() && is_mouse_button_down(MouseButton::Left) {
        let pressed = is_mouse_button_pressed(MouseButton::Left);
        pointers.push((view.to_virtual(mouse_position().into()), pressed));
    }

    let mut input = Input {
        steer: 0.0,
        lights: is_key_pressed(KeyCode::Space),
        tap: is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter),
    };
    if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
        input.steer -= 1.0;
    }
    if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
        input.steer += 1.0;
    }
    let (bx, by, bw, bh) = BUTTON;
    for (p, pressed) in pointers {
        input.tap |= pressed;
        if Rect::new(bx, by, bw, bh).contains(p) {
            input.lights |= pressed;
        } else {
            input.steer += if p.x < WIDTH / 2.0 { -1.0 } else { 1.0 };
        }
    }
    input
}

fn draw_world(view: &View, game: &Game) {
    view.rect(0.0, 0.0, WIDTH, HEIGHT, Color::new(0.015, 0.015, 0.04, 1.0));
    let sight = if game.dim { 170.0 } else { 460.0 };
    let step = 4.0;
    let mut y = 0.0;
    while y < HEIGHT {
        let ahead = CAR_Y - y;
        let d = game.distance + ahead;
        // Görüş sınırında yumuşakça kararır.
        let light = ((sight - ahead) / 90.0).clamp(0.0, 1.0);
        if light > 0.0 {
            let c = game.road.center(d);
            let shade = |color: Color| Color::new(color.r, color.g, color.b, color.a * light);
            view.rect(c - ROAD_HALF, y, ROAD_HALF * 2.0, step + 1.0, shade(Color::new(0.11, 0.11, 0.17, 1.0)));
            view.rect(c - ROAD_HALF - 4.0, y, 5.0, step + 1.0, shade(CYAN));
            view.rect(c + ROAD_HALF - 1.0, y, 5.0, step + 1.0, shade(PINK));
            if d.rem_euclid(80.0) < 40.0 {
                view.rect(c - 2.0, y, 4.0, step + 1.0, shade(Color::new(0.8, 0.8, 0.9, 0.5)));
            }
            // İstasyon cebi
            let to_station = game.station.distance - d;
            if (0.0..220.0).contains(&to_station) {
                let width = ROAD_HALF - BAY_OFFSET;
                let left = if game.station.side > 0.0 { c + BAY_OFFSET } else { c - ROAD_HALF };
                let alpha = if to_station < 12.0 { 0.9 } else { 0.35 };
                view.rect(left, y, width, step + 1.0, shade(Color::new(GOLD.r, GOLD.g, GOLD.b, alpha)));
            }
        }
        y += step;
    }

    // Araba
    let x = game.car_x;
    view.rect(x - CAR_HALF, CAR_Y - 28.0, CAR_HALF * 2.0, 56.0, Color::new(0.9, 0.92, 1.0, 1.0));
    view.rect(x - 11.0, CAR_Y - 12.0, 22.0, 22.0, Color::new(0.1, 0.15, 0.3, 1.0));
    view.rect(x - 15.0, CAR_Y + 22.0, 8.0, 6.0, RED);
    view.rect(x + 7.0, CAR_Y + 22.0, 8.0, 6.0, RED);
    let lamp = if game.dim { GRAY } else { Color::new(1.0, 1.0, 0.6, 1.0) };
    view.rect(x - 15.0, CAR_Y - 30.0, 8.0, 5.0, lamp);
    view.rect(x + 7.0, CAR_Y - 30.0, 8.0, 5.0, lamp);
}

fn draw_hud(view: &View, game: &Game, message: &str) {
    view.text(&format!("KASA {}", game.banked), 90.0, 40.0, 24.0, GOLD);
    view.text(&format!("{:.0} sn", game.time_left.ceil()), 420.0, 40.0, 24.0, WHITE);
    view.text(&format!("RİSKTE {}", game.pot as u32), 240.0, 82.0, 34.0, PINK);
    let bonus = if game.dim { " · far x3" } else { "" };
    view.text(&format!("çarpan x{}{bonus}", game.multiplier), 240.0, 110.0, 20.0, CYAN);

    // İstasyon karardayken de duyurulur ki oyuncu plan yapabilsin.
    if game.station.distance - game.distance < 1100.0 {
        let side = if game.station.side > 0.0 { "SAĞDA  >>" } else { "<<  SOLDA" };
        view.text(&format!("İSTASYON {side}"), 240.0, 148.0, 24.0, GOLD);
    }
    view.text(message, 240.0, 190.0, 26.0, WHITE);

    let (bx, by, bw, bh) = BUTTON;
    let fill = if game.dim { Color::new(0.5, 0.1, 0.35, 0.9) } else { Color::new(0.1, 0.3, 0.4, 0.9) };
    view.rect(bx, by, bw, bh, fill);
    let label = if game.dim { "FAR: KISIK" } else { "FAR: AÇIK" };
    view.text(label, bx + bw / 2.0, by + 40.0, 22.0, WHITE);
}

fn panel(view: &View, lines: &[(&str, f32, Color)]) {
    view.rect(0.0, 0.0, WIDTH, HEIGHT, Color::new(0.0, 0.0, 0.0, 0.82));
    let mut y = 220.0;
    for (text, size, color) in lines {
        view.text(text, 240.0, y, *size, *color);
        y += size + 24.0;
    }
}

fn window() -> Conf {
    Conf {
        window_title: "Kör Viraj".to_owned(),
        window_width: 480,
        window_height: 800,
        high_dpi: true,
        ..Default::default()
    }
}

enum Screen {
    Menu,
    Playing,
    Over(f32),
}

#[macroquad::main(window)]
async fn main() {
    let font = load_ttf_font_from_bytes(include_bytes!("../assets/DejaVuSans-Bold.ttf"))
        .expect("yazı tipi yüklenemedi");
    let mut view = View { scale: 1.0, x: 0.0, y: 0.0, font };
    let mut seed = macroquad::miniquad::date::now() as u64;
    let mut game = Game::new(seed);
    let mut screen = Screen::Menu;
    let mut best = 0;
    let mut message = (String::new(), 0.0_f32);

    loop {
        view.fit();
        let dt = get_frame_time().min(1.0 / 30.0);
        let input = read_input(&view);
        clear_background(BLACK);

        match screen {
            Screen::Menu => {
                draw_world(&view, &game);
                panel(&view, &[
                    ("KÖR VİRAJ", 52.0, CYAN),
                    ("Sağa / sola basılı tut: direksiyon", 19.0, WHITE),
                    ("Far kıs: 3 kat puan, az görüş", 19.0, PINK),
                    ("İstasyon cebine gir: puan kasaya", 19.0, GOLD),
                    ("Geç git: çarpan büyür", 19.0, GOLD),
                    ("Çarparsan ya da süre biterse", 19.0, WHITE),
                    ("kasada olmayan puan yanar!", 19.0, WHITE),
                    ("BAŞLAMAK İÇİN DOKUN", 24.0, CYAN),
                ]);
                if input.tap {
                    screen = Screen::Playing;
                }
            }
            Screen::Playing => {
                if input.lights {
                    game.dim = !game.dim;
                }
                match game.update(dt, input.steer) {
                    Some(Event::Banked(amount)) => message = (format!("+{amount} KASADA"), 1.5),
                    Some(Event::Passed) => message = (format!("ÇARPAN x{}", game.multiplier), 1.5),
                    Some(Event::Ended(_)) => {
                        best = best.max(game.banked);
                        screen = Screen::Over(0.0);
                    }
                    None => {}
                }
                message.1 -= dt;
                draw_world(&view, &game);
                draw_hud(&view, &game, if message.1 > 0.0 { &message.0 } else { "" });
            }
            Screen::Over(waited) => {
                draw_world(&view, &game);
                let title = if game.over == Some(End::Crash) { "ÇARPTIN!" } else { "SÜRE BİTTİ" };
                panel(&view, &[
                    (title, 46.0, PINK),
                    (&format!("Kasa: {}", game.banked), 34.0, GOLD),
                    (&format!("Yanan: {}", game.pot as u32), 24.0, GRAY),
                    (&format!("En iyi: {best}"), 24.0, WHITE),
                    ("TEKRAR İÇİN DOKUN", 24.0, CYAN),
                ]);
                // Kazara hemen geçilmesin.
                screen = Screen::Over(waited + dt);
                if waited > 0.8 && input.tap {
                    seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                    game = Game::new(seed);
                    message.1 = 0.0;
                    screen = Screen::Playing;
                }
            }
        }
        next_frame().await
    }
}
