//! Renkler: açık ve koyu görünüm, yol temaları, boya renkleri.
use macroquad::prelude::*;

use crate::draw::{fade, hex, mix};

/// P pembe, Y sarı, B mavi, G yeşil, V mor, O turuncu (levels.rs sırası).
const PAINTS: [u32; 6] = [0xF2557F, 0xF7C443, 0x5B7BE0, 0x2FB394, 0x9460C8, 0xF5834A];

pub fn paint(color: u8) -> Color {
    hex(PAINTS[color as usize % PAINTS.len()])
}

/// Boya renginin üstüne yazılan sayının rengi.
pub fn number_color(color: u8) -> Color {
    if color == 1 {
        hex(0x332E4A)
    } else {
        WHITE
    }
}

pub const GOLD: Color = Color::new(0.97, 0.77, 0.26, 1.0);
pub const ROSE: Color = Color::new(0.95, 0.33, 0.50, 1.0);

const ROADS: [[u32; 3]; 7] = [
    [0xF4A6BF, 0xBFA3D9, 0x8C9FDF],
    [0xFFC49B, 0xF59AA8, 0xA98BD3],
    [0xA8E6C4, 0x86D0D2, 0x8FB0E4],
    [0x93D8EE, 0x7AA6E8, 0x9189D8],
    [0xD9C2F0, 0xB9A0E6, 0x9C8CE0],
    [0xFFB3D1, 0xFFD6A5, 0xF7E88F],
    [0x7DE8F2, 0xA98BFF, 0xFF7FB0],
];

#[derive(Clone, Copy)]
pub struct Theme {
    pub dark: bool,
    pub base: Color,
    pub ink: Color,
    pub soft: Color,
    /// Arkadaki renk bulutları.
    pub blobs: [Color; 4],
    pub glass: (Color, Color),
    pub edge: (Color, Color),
    pub shadow: Color,
    pub tile: Color,
    road: [Color; 3],
}

impl Theme {
    pub fn new(dark: bool, road: usize) -> Self {
        let stops = ROADS[road % ROADS.len()].map(hex);
        let white = |a: f32| Color::new(1.0, 1.0, 1.0, a);
        if dark {
            Theme {
                dark,
                base: hex(0x15132B),
                ink: hex(0xF1EEFF),
                soft: hex(0xB0ABD2),
                blobs: [0x8A2F73, 0x4736A8, 0x1F5A99, 0x7A4030].map(|c| fade(hex(c), 0.55)),
                glass: (white(0.15), white(0.07)),
                edge: (white(0.38), white(0.08)),
                shadow: Color::new(0.0, 0.0, 0.05, 0.38),
                tile: hex(0x34314F),
                road: stops.map(|c| mix(c, hex(0x1C1940), 0.34)),
            }
        } else {
            Theme {
                dark,
                base: hex(0xF3F2F9),
                ink: hex(0x332E4A),
                soft: hex(0x716D8C),
                blobs: [0xF7ADC9, 0xC6ADF2, 0xA6C0FF, 0xFFD4AC].map(|c| fade(hex(c), 0.55)),
                glass: (white(0.80), white(0.50)),
                edge: (white(1.0), white(0.55)),
                shadow: Color::new(0.24, 0.16, 0.43, 0.13),
                tile: hex(0xE2DFEC),
                road: stops,
            }
        }
    }

    /// `t`: 0 sol alt, 1 sağ üst.
    pub fn road(&self, t: f32) -> Color {
        if t < 0.5 {
            mix(self.road[0], self.road[1], t * 2.0)
        } else {
            mix(self.road[1], self.road[2], t * 2.0 - 1.0)
        }
    }

    /// Dolu (vurgulu) düğmelerin zemini ve yazısı.
    pub fn solid(&self) -> (Color, Color) {
        if self.dark {
            (hex(0xEDE9FF), hex(0x232044))
        } else {
            (hex(0x332E4A), WHITE)
        }
    }
}
