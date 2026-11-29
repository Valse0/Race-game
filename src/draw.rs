//! 480x860 sanal ekran ve temel şekiller.
use macroquad::prelude::*;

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
    light: Font,
    bold: Font,
}

/// Döndürülmüş, köşeleri yuvarlak dikdörtgenin köşe noktaları.
pub fn round_points(center: Vec2, size: Vec2, radius: f32, angle: f32) -> Vec<Vec2> {
    let r = radius.min(size.x / 2.0).min(size.y / 2.0).max(0.0);
    let (hx, hy) = (size.x / 2.0 - r, size.y / 2.0 - r);
    let turn = Vec2::from_angle(angle);
    let steps = if r < 3.0 { 2 } else { 5 };
    let mut points = Vec::with_capacity(4 * (steps + 1));
    for (quarter, corner) in [vec2(hx, hy), vec2(-hx, hy), vec2(-hx, -hy), vec2(hx, -hy)].iter().enumerate() {
        for k in 0..=steps {
            let a = (quarter as f32 + k as f32 / steps as f32) * std::f32::consts::FRAC_PI_2;
            points.push(center + turn.rotate(*corner + Vec2::from_angle(a) * r));
        }
    }
    points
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
            light: load(include_bytes!("../assets/DMSans-Light.ttf")),
            bold: load(include_bytes!("../assets/DMSans-Bold.ttf")),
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

    fn screen(&self, p: Vec2) -> Vec2 {
        self.origin + p * self.scale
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

    pub fn quad(&self, corners: [Vec2; 4], colors: [Color; 4]) {
        self.mesh(corners.into_iter().zip(colors), vec![0, 1, 2, 0, 2, 3]);
    }

    pub fn round_rect(&self, center: Vec2, size: Vec2, radius: f32, color: Color) {
        self.fill(&round_points(center, size, radius, 0.0), color);
    }

    pub fn circle(&self, center: Vec2, radius: f32, color: Color) {
        self.round_rect(center, Vec2::splat(radius * 2.0), radius, color);
    }

    pub fn ring(&self, center: Vec2, radius: f32, thickness: f32, color: Color) {
        let steps = 28;
        for i in 0..steps {
            let a = Vec2::from_angle(i as f32 / steps as f32 * std::f32::consts::TAU);
            let b = Vec2::from_angle((i + 1) as f32 / steps as f32 * std::f32::consts::TAU);
            let (inner, outer) = (radius - thickness / 2.0, radius + thickness / 2.0);
            self.quad([center + a * inner, center + a * outer, center + b * outer, center + b * inner], [color; 4]);
        }
    }

    pub fn line(&self, a: Vec2, b: Vec2, thickness: f32, color: Color) {
        let side = (b - a).normalize_or_zero().perp() * (thickness / 2.0);
        self.quad([a + side, b + side, b - side, a - side], [color; 4]);
    }

    /// Referanstaki gibi uzaklaştıkça kaybolan uzun gölge. Çokgen dışbükey olmalı.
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
        match weight {
            Weight::Light => &self.light,
            Weight::Bold => &self.bold,
        }
    }

    fn size(&self, size: f32) -> u16 {
        (size * self.scale).round().max(1.0) as u16
    }

    fn width_of(&self, text: &str, size: f32, weight: Weight) -> f32 {
        measure_text(text, Some(self.font(weight)), self.size(size), 1.0).width / self.scale
    }

    /// `at`: yazının sol ucu ve taban çizgisi.
    pub fn text_left(&self, text: &str, at: Vec2, size: f32, color: Color, weight: Weight) {
        let p = self.screen(at);
        let params = TextParams { font: Some(self.font(weight)), font_size: self.size(size), color, ..Default::default() };
        draw_text_ex(text, p.x, p.y, params);
    }

    /// `at`: yazının ortası ve taban çizgisi.
    pub fn text(&self, text: &str, at: Vec2, size: f32, color: Color, weight: Weight) {
        let width = self.width_of(text, size, weight);
        self.text_left(text, at - vec2(width / 2.0, 0.0), size, color, weight);
    }

    pub fn spaced_width(&self, text: &str, size: f32, spacing: f32, weight: Weight) -> f32 {
        let letters: f32 = text.chars().map(|c| self.width_of(&c.to_string(), size, weight)).sum();
        letters + spacing * text.chars().count().saturating_sub(1) as f32
    }

    /// Harf aralıklı yazı; `at` sol uç ve taban çizgisi.
    pub fn spaced(&self, text: &str, at: Vec2, size: f32, spacing: f32, color: Color, weight: Weight) {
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
