//! Cam düğmeler, simgeler ve ortak parçalar.
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use macroquad::prelude::*;

use crate::draw::{fade, hex, mix, round_points, Canvas, Weight};
use crate::platform::{self, Sfx};
use crate::theme::Theme;

/// (merkez, boyut)
pub type Area = (Vec2, Vec2);

pub fn area(x: f32, y: f32, w: f32, h: f32) -> Area {
    (vec2(x, y), vec2(w, h))
}

pub fn inside(p: Vec2, (center, size): Area) -> bool {
    let d = (p - center).abs();
    d.x <= size.x / 2.0 && d.y <= size.y / 2.0
}

#[derive(Clone, Copy)]
pub enum Icon {
    Back,
    Forward,
    Restart,
    Sun,
    Moon,
    SoundOn,
    SoundOff,
    Lock,
    Drop,
    Album,
    Garage,
    Gear,
    Check,
    Slot,
    Crane,
    Rain,
    Calendar,
    Clock,
    Leaf,
    Heart,
}

pub struct Ui<'a> {
    pub canvas: &'a Canvas,
    pub theme: Theme,
    /// Bu karedeki dokunuş; bir düğme kullanınca tükenir.
    pub tap: Option<Vec2>,
    /// Parmak basılıyken konumu.
    pub held: Option<Vec2>,
    pub now: f32,
}

impl Ui<'_> {
    /// Alana dokunulduysa dokunuşu tüketir.
    pub fn hit(&mut self, area: Area) -> bool {
        let hit = self.tap.is_some_and(|p| inside(p, area));
        if hit {
            self.tap = None;
            platform::sound(Sfx::Click, 0);
        }
        hit
    }

    /// Basılıyken hafif küçülme.
    fn pressed(&self, (center, size): Area) -> Area {
        let held = self.held.is_some_and(|p| inside(p, (center, size)));
        (center, if held { size * 0.96 } else { size })
    }

    /// Cam kart düğmesi. Çizilen (basılıysa küçülmüş) boyutu da döner.
    pub fn card(&mut self, area: Area, radius: f32, tint: Option<Color>) -> bool {
        let (center, size) = self.pressed(area);
        self.canvas.soft_shadow(center, size, radius, 22.0, vec2(0.0, 9.0), self.theme.shadow);
        self.canvas.pane(&self.theme, center, size, radius, tint);
        self.hit(area)
    }

    /// Hap biçimli düğme: `primary` dolu, diğeri cam.
    pub fn button(&mut self, area: Area, label: &str, primary: bool) -> bool {
        let (center, size) = self.pressed(area);
        let text = if primary {
            let (fill, text) = self.theme.solid();
            self.canvas.soft_shadow(center, size, size.y / 2.0, 20.0, vec2(0.0, 8.0), self.theme.shadow);
            self.canvas.shade_rect(center, size, size.y / 2.0, mix(fill, WHITE, 0.16), fill);
            text
        } else {
            self.canvas.glass(&self.theme, center, size, size.y / 2.0);
            self.theme.ink
        };
        self.canvas.spaced_center(label, center + vec2(0.0, 5.5), 15.0, 2.0, text, Weight::Bold);
        self.hit(area)
    }

    pub fn icon_button(&mut self, at: Vec2, icon: Icon) -> bool {
        let hit_area = (at, Vec2::splat(54.0));
        let size = if self.held.is_some_and(|p| inside(p, hit_area)) { 42.0 } else { 45.0 };
        self.canvas.glass(&self.theme, at, Vec2::splat(size), size / 2.0);
        draw_icon(self.canvas, icon, at, 1.0, self.theme.ink);
        self.hit(hit_area)
    }

    /// Damla bakiyesi.
    pub fn drops(&self, center: Vec2, amount: u32) {
        let text = amount.to_string();
        let width = self.canvas.width_of(&text, 18.0, Weight::Bold) + 46.0;
        self.canvas.glass(&self.theme, center, vec2(width, 36.0), 18.0);
        draw_icon(self.canvas, Icon::Drop, center - vec2(width / 2.0 - 19.0, 0.0), 0.9, hex(0x4FA8F5));
        self.canvas.text_left(&text, center + vec2(-width / 2.0 + 32.0, 6.5), 18.0, self.theme.ink, Weight::Bold);
    }

    /// Alt ekranların başlığı. Geri düğmesine basıldıysa `true`.
    pub fn header(&mut self, title: &str, drops: u32) -> bool {
        let back = self.icon_button(vec2(42.0, 52.0), Icon::Back);
        self.canvas.spaced(title, vec2(80.0, 63.0), 30.0, 5.0, self.theme.ink, Weight::Light);
        self.drops(vec2(418.0, 52.0), drops);
        back
    }

    /// Açma-kapama anahtarı (yalnızca görünüm).
    pub fn switch(&self, at: Vec2, on: bool) {
        let track = if on { hex(0x34C08E) } else { fade(self.theme.soft, 0.4) };
        self.canvas.round_rect(at, vec2(54.0, 30.0), 15.0, track);
        let knob = at + vec2(if on { 12.0 } else { -12.0 }, 0.0);
        self.canvas.soft_shadow(knob, Vec2::splat(24.0), 12.0, 6.0, vec2(0.0, 2.0), self.theme.shadow);
        self.canvas.circle(knob, 12.0, WHITE);
    }
}

/// Simgeler yazı tipine bağlı kalmadan çizilir. `k = 1` yaklaşık 22 piksel.
pub fn draw_icon(canvas: &Canvas, icon: Icon, at: Vec2, k: f32, color: Color) {
    let p = |x: f32, y: f32| at + vec2(x, y) * k;
    let line = |a: Vec2, b: Vec2| canvas.stroke(a, b, 2.4 * k, color);
    let dot = |a: Vec2, r: f32| canvas.circle(a, r * k, color);
    let arc = |c: Vec2, r: f32, from: f32, to: f32| canvas.arc(c, r * k, from, to, 2.4 * k, color);
    let block = |c: Vec2, w: f32, h: f32, r: f32| canvas.round_rect(c, vec2(w, h) * k, r * k, color);
    let frame = |c: Vec2, w: f32, h: f32, r: f32| canvas.border(c, vec2(w, h) * k, r * k, 2.2 * k, |_| color);
    match icon {
        Icon::Back => {
            line(p(3.5, -8.0), p(-4.5, 0.0));
            line(p(-4.5, 0.0), p(3.5, 8.0));
        }
        Icon::Forward => {
            line(p(-3.5, -8.0), p(4.5, 0.0));
            line(p(4.5, 0.0), p(-3.5, 8.0));
        }
        Icon::Restart => {
            let (from, to) = (-0.6_f32, 4.4_f32);
            arc(at, 9.0, from, to);
            let tip = p(0.0, 0.0) + Vec2::from_angle(to) * 9.0 * k;
            let forward = Vec2::from_angle(to + FRAC_PI_2) * k;
            canvas.fill(&[tip + forward * 6.0, tip + forward.perp() * 5.0, tip - forward.perp() * 5.0], color);
        }
        Icon::Sun => {
            dot(at, 5.0);
            for i in 0..8 {
                let d = Vec2::from_angle(i as f32 / 8.0 * TAU) * k;
                line(at + d * 8.5, at + d * 11.0);
            }
        }
        Icon::Moon => {
            // Hilal: iki yay arasındaki şerit.
            let outer = |t: f32| p(0.0, 0.0) + Vec2::from_angle(0.55 + t * 4.6) * 10.0 * k;
            let (a, b) = (outer(0.0), outer(1.0));
            let bend = at + vec2(-2.0, -3.5) * k * -0.2;
            let inner = |t: f32| a.lerp(b, t) + (bend - (a + b) / 2.0) * (t * PI).sin() * 1.2;
            for i in 0..14 {
                let (s, t) = (i as f32 / 14.0, (i + 1) as f32 / 14.0);
                canvas.quad([outer(s), outer(t), inner(t), inner(s)], [color; 4]);
            }
        }
        Icon::SoundOn | Icon::SoundOff => {
            block(p(-7.0, 0.0), 6.0, 8.0, 1.5);
            canvas.fill(&[p(-6.0, -4.0), p(0.0, -9.0), p(0.0, 9.0), p(-6.0, 4.0)], color);
            if matches!(icon, Icon::SoundOn) {
                arc(p(0.0, 0.0), 5.0, -0.8, 0.8);
                arc(p(0.0, 0.0), 10.0, -0.8, 0.8);
            } else {
                line(p(4.0, -4.0), p(11.0, 4.0));
                line(p(11.0, -4.0), p(4.0, 4.0));
            }
        }
        Icon::Lock => {
            block(p(0.0, 3.5), 16.0, 12.0, 3.0);
            arc(p(0.0, -3.0), 5.0, PI, TAU);
            line(p(-5.0, -3.0), p(-5.0, 0.0));
            line(p(5.0, -3.0), p(5.0, 0.0));
        }
        Icon::Drop => {
            canvas.fill(&[p(0.0, -10.0), p(6.4, 0.0), p(-6.4, 0.0)], color);
            dot(p(0.0, 2.5), 7.0);
            canvas.circle(p(-2.4, 2.0), 1.8 * k, fade(WHITE, 0.85));
        }
        Icon::Album => {
            frame(p(2.0, -2.0), 17.0, 17.0, 3.0);
            block(p(-3.0, 3.0), 15.0, 15.0, 3.0);
        }
        Icon::Garage => {
            block(p(0.0, 2.0), 22.0, 9.0, 4.0);
            canvas.fill(&[p(-6.0, -2.0), p(-3.5, -8.0), p(4.5, -8.0), p(8.0, -2.0)], color);
            dot(p(-6.0, 7.0), 3.4);
            dot(p(6.0, 7.0), 3.4);
        }
        Icon::Gear => {
            canvas.ring(at, 6.0 * k, 3.4 * k, color);
            for i in 0..8 {
                let d = Vec2::from_angle(i as f32 / 8.0 * TAU) * k;
                canvas.line(at + d * 7.0, at + d * 11.0, 3.4 * k, color);
            }
        }
        Icon::Heart => {
            dot(p(-4.4, -3.0), 5.4);
            dot(p(4.4, -3.0), 5.4);
            canvas.fill(&[p(-9.4, -1.2), p(9.4, -1.2), p(0.0, 10.0)], color);
        }
        Icon::Check => {
            line(p(-7.0, 0.0), p(-2.0, 5.0));
            line(p(-2.0, 5.0), p(8.0, -6.0));
        }
        Icon::Slot => {
            frame(at, 22.0, 18.0, 5.0);
            line(p(-4.5, 0.0), p(4.5, 0.0));
            line(p(0.0, -4.5), p(0.0, 4.5));
        }
        Icon::Crane => {
            line(p(-7.0, 10.0), p(-7.0, -9.0));
            line(p(-7.0, -9.0), p(9.0, -9.0));
            line(p(-7.0, -2.0), p(-1.0, -9.0));
            line(p(5.0, -9.0), p(5.0, 0.0));
            block(p(5.0, 4.0), 9.0, 7.0, 2.0);
            line(p(-11.0, 10.0), p(-3.0, 10.0));
        }
        Icon::Rain => {
            dot(p(-5.0, -3.0), 5.0);
            dot(p(1.0, -6.0), 6.5);
            dot(p(6.5, -2.5), 4.5);
            block(p(0.5, -1.0), 17.0, 6.0, 3.0);
            for x in [-5.0, 1.0, 7.0] {
                line(p(x, 5.0), p(x - 2.0, 10.0));
            }
        }
        Icon::Calendar => {
            frame(p(0.0, 1.0), 21.0, 20.0, 4.0);
            block(p(0.0, -5.5), 21.0, 6.0, 3.0);
            for (x, y) in [(-5.0, 1.0), (0.0, 1.0), (5.0, 1.0), (-5.0, 6.0), (0.0, 6.0)] {
                dot(p(x, y), 1.5);
            }
        }
        Icon::Clock => {
            canvas.ring(at, 10.0 * k, 2.4 * k, color);
            line(at, p(0.0, -6.0));
            line(at, p(4.5, 2.0));
        }
        Icon::Leaf => {
            let (a, b) = (p(-5.0, 5.0), p(9.0, -9.0));
            let side = vec2(1.0, 1.0) * 4.2 * k;
            for i in 0..12 {
                let (s, t) = (i as f32 / 12.0, (i + 1) as f32 / 12.0);
                let at = |u: f32, dir: f32| a.lerp(b, u) + side * (u * PI).sin() * dir;
                canvas.quad([at(s, 1.0), at(t, 1.0), at(t, -1.0), at(s, -1.0)], [color; 4]);
            }
            canvas.line(p(-9.0, 9.0), a, 1.8 * k, color);
            canvas.line(a, p(4.0, -4.0), 1.2 * k, mix(color, WHITE, 0.75));
        }
    }
}

/// Küçük hap biçimli etiket.
pub fn badge(canvas: &Canvas, at: Vec2, text: &str, fill: Color, ink: Color) {
    let width = canvas.width_of(text, 13.0, Weight::Bold) + 16.0;
    canvas.fill(&round_points(at, vec2(width.max(22.0), 22.0), 11.0, 0.0), fill);
    canvas.text(text, at + vec2(0.0, 4.6), 13.0, ink, Weight::Bold);
}
