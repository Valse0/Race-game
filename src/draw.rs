//! 480x860 sanal ekran, temel şekiller ve buzlu cam.
use std::cell::Cell;
use std::f32::consts::{FRAC_PI_2, TAU};

use macroquad::prelude::*;

use race_game::i18n::{self, Lang};
use crate::shaped::{needs_shaping, Shaper};
use crate::theme::Theme;

pub const WIDTH: f32 = 480.0;
pub const HEIGHT: f32 = 860.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Weight {
    Light,
    Bold,
}

pub struct Canvas {
    scale: f32,
    origin: Vec2,
    /// Geçici kaydırma ve küçültme (ör. menüdeki küçük şehir).
    view: Cell<(Vec2, f32)>,
    light: Font,
    bold: Font,
    /// Vietnamca yığılmış aksanlar için Noto Sans.
    wide_light: Font,
    wide_bold: Font,
    shaper: Shaper,
}

/// Döndürülmüş, köşeleri yuvarlak dikdörtgenin köşe noktaları.
fn outline(center: Vec2, size: Vec2, radius: f32, angle: f32, steps: usize) -> Vec<Vec2> {
    let r = radius.min(size.x / 2.0).min(size.y / 2.0).max(0.0);
    let (hx, hy) = (size.x / 2.0 - r, size.y / 2.0 - r);
    let turn = Vec2::from_angle(angle);
    let mut points = Vec::with_capacity(4 * (steps + 1));
    for (quarter, corner) in [vec2(hx, hy), vec2(-hx, hy), vec2(-hx, -hy), vec2(hx, -hy)].iter().enumerate() {
        for k in 0..=steps {
            let a = (quarter as f32 + k as f32 / steps as f32) * FRAC_PI_2;
            points.push(center + turn.rotate(*corner + Vec2::from_angle(a) * r));
        }
    }
    points
}

fn steps_for(radius: f32) -> usize {
    ((radius / 3.0) as usize).clamp(2, 9)
}

pub fn round_points(center: Vec2, size: Vec2, radius: f32, angle: f32) -> Vec<Vec2> {
    outline(center, size, radius, angle, steps_for(radius))
}

pub fn fade(color: Color, alpha: f32) -> Color {
    Color::new(color.r, color.g, color.b, color.a * alpha.clamp(0.0, 1.0))
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}

pub fn hex(value: u32) -> Color {
    Color::from_rgba((value >> 16) as u8, (value >> 8) as u8, value as u8, 255)
}

impl Canvas {
    pub fn new() -> Self {
        let load = |bytes| load_ttf_font_from_bytes(bytes).expect("yazı tipi yüklenemedi");
        Canvas {
            scale: 1.0,
            origin: Vec2::ZERO,
            view: Cell::new((Vec2::ZERO, 1.0)),
            light: load(include_bytes!("../assets/DMSans-Light.ttf")),
            bold: load(include_bytes!("../assets/DMSans-Bold.ttf")),
            wide_light: load(include_bytes!("../assets/NotoSans-Regular.ttf")),
            wide_bold: load(include_bytes!("../assets/NotoSans-Bold.ttf")),
            shaper: Shaper::new(),
        }
    }

    /// Sanal ekranı pencereye ortalayarak sığdırır.
    pub fn fit(&mut self) {
        self.scale = (screen_width() / WIDTH).min(screen_height() / HEIGHT);
        self.origin = vec2(screen_width() - WIDTH * self.scale, screen_height() - HEIGHT * self.scale) / 2.0;
    }

    /// Parmağın / farenin sanal konumu. Ekran ölçeği (DPI) macroquad'da hesaba katılır.
    pub fn pointer(&self) -> Vec2 {
        (Vec2::from(mouse_position()) - self.origin) / self.scale
    }

    /// `from` noktasını `to` noktasına taşıyıp `k` ile ölçekleyerek çizer.
    pub fn with_view(&self, from: Vec2, to: Vec2, k: f32, draw: impl FnOnce()) {
        let before = self.view.get();
        self.view.set((to - from * k, k));
        draw();
        self.view.set(before);
    }

    /// Çizimi sanal bir dikdörtgenle sınırlar (kaydırmalı listeler için).
    pub fn clip(&self, top_left: Vec2, size: Vec2) {
        let from = self.origin + top_left * self.scale;
        let k = screen_dpi_scale();
        let (x, y, w, h) = (from.x * k, from.y * k, size.x * self.scale * k, size.y * self.scale * k);
        unsafe { get_internal_gl().quad_gl.scissor(Some((x as i32, y as i32, w.ceil() as i32, h.ceil() as i32))) };
    }

    pub fn unclip(&self) {
        unsafe { get_internal_gl().quad_gl.scissor(None) };
    }

    fn screen(&self, p: Vec2) -> Vec2 {
        let (offset, k) = self.view.get();
        self.origin + (offset + p * k) * self.scale
    }

    fn mesh(&self, points: impl Iterator<Item = (Vec2, Color)>, indices: Vec<u16>) {
        let vertices = points
            .map(|(p, color)| {
                let s = self.screen(p);
                Vertex::new(s.x, s.y, 0.0, 0.0, 0.0, color)
            })
            .collect();
        draw_mesh(&Mesh { vertices, indices, texture: None });
    }

    /// Dışbükey çokgen.
    pub fn fill(&self, points: &[Vec2], color: Color) {
        let indices = (1..points.len() as u16 - 1).flat_map(|i| [0, i, i + 1]).collect();
        self.mesh(points.iter().map(|&p| (p, color)), indices);
    }

    /// Her noktanın rengi ayrı hesaplanan dışbükey çokgen.
    pub fn gradient(&self, points: &[Vec2], color: impl Fn(Vec2) -> Color) {
        let centre = points.iter().copied().sum::<Vec2>() / points.len() as f32;
        let n = points.len() as u16;
        let indices = (0..n).flat_map(|i| [n, i, (i + 1) % n]).collect();
        self.mesh(points.iter().chain([&centre]).map(|&p| (p, color(p))), indices);
    }

    /// Aynı sayıda noktalı iki kapalı çizgi arasındaki şerit.
    fn band(&self, inner: &[Vec2], outer: &[Vec2], inner_color: impl Fn(Vec2) -> Color, outer_color: impl Fn(Vec2) -> Color) {
        let n = inner.len() as u16;
        let indices = (0..n)
            .flat_map(|i| {
                let j = (i + 1) % n;
                [i, n + i, n + j, i, n + j, j]
            })
            .collect();
        let points = inner.iter().map(|&p| (p, inner_color(p))).chain(outer.iter().map(|&p| (p, outer_color(p))));
        self.mesh(points, indices);
    }

    pub fn quad(&self, corners: [Vec2; 4], colors: [Color; 4]) {
        self.mesh(corners.into_iter().zip(colors), vec![0, 1, 2, 0, 2, 3]);
    }

    pub fn round_rect(&self, center: Vec2, size: Vec2, radius: f32, color: Color) {
        self.fill(&round_points(center, size, radius, 0.0), color);
    }

    /// Yukarıdan aşağıya renk geçişli yuvarlak dikdörtgen.
    pub fn shade_rect(&self, center: Vec2, size: Vec2, radius: f32, top: Color, bottom: Color) {
        let points = round_points(center, size, radius, 0.0);
        self.gradient(&points, |p| mix(top, bottom, (p.y - center.y) / size.y + 0.5));
    }

    pub fn circle(&self, center: Vec2, radius: f32, color: Color) {
        let steps = ((radius * 0.8) as usize).clamp(10, 40);
        let points: Vec<Vec2> =
            (0..steps).map(|i| center + Vec2::from_angle(i as f32 / steps as f32 * TAU) * radius).collect();
        self.fill(&points, color);
    }

    /// Ortadan dışa doğru kaybolan yumuşak ışık lekesi.
    pub fn glow(&self, center: Vec2, radius: f32, color: Color, steps: usize) {
        let ring = |r: f32| -> Vec<Vec2> {
            (0..steps).map(|i| center + Vec2::from_angle(i as f32 / steps as f32 * TAU) * r).collect()
        };
        let mid = fade(color, 0.55);
        let inner = ring(radius * 0.5);
        self.gradient(&inner, |p| if p.distance_squared(center) < 1.0 { color } else { mid });
        self.band(&inner, &ring(radius), |_| mid, |_| fade(color, 0.0));
    }

    pub fn arc(&self, center: Vec2, radius: f32, from: f32, to: f32, thickness: f32, color: Color) {
        let steps = ((to - from).abs() * 5.0).ceil().max(3.0) as usize;
        let at = |i: usize, r: f32| center + Vec2::from_angle(from + (to - from) * i as f32 / steps as f32) * r;
        let (inner, outer) = (radius - thickness / 2.0, radius + thickness / 2.0);
        for i in 0..steps {
            self.quad([at(i, inner), at(i, outer), at(i + 1, outer), at(i + 1, inner)], [color; 4]);
        }
    }

    pub fn ring(&self, center: Vec2, radius: f32, thickness: f32, color: Color) {
        self.arc(center, radius, 0.0, TAU, thickness, color);
    }

    pub fn line(&self, a: Vec2, b: Vec2, thickness: f32, color: Color) {
        let side = (b - a).normalize_or_zero().perp() * (thickness / 2.0);
        self.quad([a + side, b + side, b - side, a - side], [color; 4]);
    }

    /// Yuvarlak uçlu kalın çizgi (simgeler için).
    pub fn stroke(&self, a: Vec2, b: Vec2, thickness: f32, color: Color) {
        self.line(a, b, thickness, color);
        self.circle(a, thickness / 2.0, color);
        self.circle(b, thickness / 2.0, color);
    }

    /// Köşeli yuvarlak çerçeve; renk noktaya göre değişebilir.
    pub fn border(&self, center: Vec2, size: Vec2, radius: f32, thickness: f32, color: impl Fn(Vec2) -> Color) {
        let steps = steps_for(radius);
        let outer = outline(center, size, radius, 0.0, steps);
        let inner = outline(center, size - Vec2::splat(thickness * 2.0), radius - thickness, 0.0, steps);
        self.band(&inner, &outer, &color, &color);
    }

    /// Kenarları dağılan yumuşak gölge.
    pub fn soft_shadow(&self, center: Vec2, size: Vec2, radius: f32, blur: f32, offset: Vec2, color: Color) {
        let steps = steps_for(radius + blur);
        let at = center + offset;
        let inner = outline(at, size - Vec2::splat(blur), radius, 0.0, steps);
        let outer = outline(at, size + Vec2::splat(blur), radius + blur, 0.0, steps);
        self.fill(&inner, color);
        self.band(&inner, &outer, |_| color, |_| fade(color, 0.0));
    }

    /// Buzlu cam levha: gölge, yarı saydam dolgu, üstte parlama ve ışıklı kenar.
    pub fn glass(&self, theme: &Theme, center: Vec2, size: Vec2, radius: f32) {
        self.soft_shadow(center, size, radius, 22.0, vec2(0.0, 9.0), theme.shadow);
        self.pane(theme, center, size, radius, None);
    }

    /// Gölgesiz cam; `tint` verilirse camı o renge boyar.
    pub fn pane(&self, theme: &Theme, center: Vec2, size: Vec2, radius: f32, tint: Option<Color>) {
        let (mut top, mut bottom) = theme.glass;
        if let Some(tint) = tint {
            top = mix(top, Color { a: 0.55, ..tint }, 0.55);
            bottom = mix(bottom, Color { a: 0.40, ..tint }, 0.65);
        }
        self.shade_rect(center, size, radius, top, bottom);
        let corner = center - size / 2.0;
        // Sol üstten gelen ışık.
        self.border(center, size, radius, 1.5, |p| {
            let t = ((p - corner) / size).dot(vec2(0.35, 0.65));
            mix(theme.edge.0, theme.edge.1, t * 1.4)
        });
        let sheen = Color::new(1.0, 1.0, 1.0, if theme.dark { 0.07 } else { 0.35 });
        let band = vec2(size.x - radius, (size.y * 0.30).min(22.0));
        let at = vec2(center.x, corner.y + 2.0 + band.y / 2.0);
        self.shade_rect(at, band, (radius * 0.6).min(band.y / 2.0), sheen, fade(sheen, 0.0));
    }

    /// Uzaklaştıkça kaybolan uzun gölge. Çokgen dışbükey olmalı.
    pub fn shadow(&self, points: &[Vec2], offset: Vec2, alpha: f32) {
        let near = Color::new(0.16, 0.12, 0.28, alpha);
        let far = fade(near, 0.0);
        for i in 0..points.len() {
            let (a, b) = (points[i], points[(i + 1) % points.len()]);
            let edge = b - a;
            if vec2(edge.y, -edge.x).dot(offset) > 0.0 {
                self.quad([a, b, b + offset, a + offset], [near, near, far, far]);
            }
        }
    }

    fn font(&self, weight: Weight) -> &Font {
        match (weight, i18n::current() == Lang::Vi) {
            (Weight::Light, false) => &self.light,
            (Weight::Bold, false) => &self.bold,
            (Weight::Light, true) => &self.wide_light,
            (Weight::Bold, true) => &self.wide_bold,
        }
    }

    fn size(&self, size: f32) -> u16 {
        (size * self.scale * self.view.get().1).round().max(1.0) as u16
    }

    pub fn width_of(&self, text: &str, size: f32, weight: Weight) -> f32 {
        let text = i18n::translate(text);
        if needs_shaping(text) {
            let line = self.shaper.line(text, self.size(size), weight == Weight::Bold);
            return line.width / (self.scale * self.view.get().1);
        }
        let pixels = measure_text(text, Some(self.font(weight)), self.size(size), 1.0).width;
        pixels / (self.scale * self.view.get().1)
    }

    /// `at`: yazının sol ucu ve taban çizgisi.
    pub fn text_left(&self, text: &str, at: Vec2, size: f32, color: Color, weight: Weight) {
        let text = i18n::translate(text);
        let p = self.screen(at);
        if needs_shaping(text) {
            self.shaper.line(text, self.size(size), weight == Weight::Bold).draw(p.x, p.y, color);
            return;
        }
        let params = TextParams { font: Some(self.font(weight)), font_size: self.size(size), color, ..Default::default() };
        draw_text_ex(text, p.x, p.y, params);
    }

    /// `at`: yazının ortası ve taban çizgisi.
    pub fn text(&self, text: &str, at: Vec2, size: f32, color: Color, weight: Weight) {
        // Uzun çeviriler ekrana sığsın diye küçülür.
        let full = self.width_of(text, size, weight);
        let size = if full > WIDTH - 32.0 { size * (WIDTH - 32.0) / full } else { size };
        let width = self.width_of(text, size, weight);
        self.text_left(text, at - vec2(width / 2.0, 0.0), size, color, weight);
    }

    pub fn spaced_width(&self, text: &str, size: f32, spacing: f32, weight: Weight) -> f32 {
        let text = i18n::translate(text);
        if needs_shaping(text) {
            return self.width_of(text, size, weight);
        }
        let letters: f32 = text.chars().map(|c| self.width_of(&c.to_string(), size, weight)).sum();
        letters + spacing * text.chars().count().saturating_sub(1) as f32
    }

    /// Harf aralıklı yazı; `at` sol uç ve taban çizgisi.
    pub fn spaced(&self, text: &str, at: Vec2, size: f32, spacing: f32, color: Color, weight: Weight) {
        let text = i18n::translate(text);
        if needs_shaping(text) {
            // Harf aralığı Devanagari birleşimlerini bozar.
            return self.text_left(text, at, size, color, weight);
        }
        let mut x = at.x;
        for c in text.chars() {
            let letter = c.to_string();
            self.text_left(&letter, vec2(x, at.y), size, color, weight);
            x += self.width_of(&letter, size, weight) + spacing;
        }
    }

    pub fn spaced_center(&self, text: &str, at: Vec2, size: f32, spacing: f32, color: Color, weight: Weight) {
        let width = self.spaced_width(text, size, spacing, weight);
        self.spaced(text, at - vec2(width / 2.0, 0.0), size, spacing, color, weight);
    }
}
