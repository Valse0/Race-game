//! Hintçe (Devanagari) yazı: harfler birleşip yer değiştirdiği için önce şekillendirilir (rustybuzz),
//! sonra harfler fontdue ile çizilip tek bir dokuya konur; doku önbelleğe alınır.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;


use fontdue::{Font, FontSettings};
use macroquad::prelude::*;
use rustybuzz::{Face, UnicodeBuffer};

const REGULAR: &[u8] = include_bytes!("../assets/NotoDeva-Regular.ttf");
const BOLD: &[u8] = include_bytes!("../assets/NotoDeva-Bold.ttf");
const CACHE_LIMIT: usize = 300;

struct Style {
    face: Face<'static>,
    font: Font,
}

struct Entry {
    texture: Option<Texture2D>,
    /// Dokunun sol kenarının yazı başlangıcına uzaklığı ve tabandan yüksekliği (piksel).
    pad: f32,
    ascent: f32,
    width: f32,
    size: Vec2,
}

pub struct Shaper {
    styles: [Style; 2],
    cache: RefCell<HashMap<(String, u32, bool), Rc<Entry>>>,
}

/// Yazı tipinde olmayan Latin harfleri en yakın harfle değiştirir (örn. özel noktalı harfler).
fn clean(text: &str) -> String {
    text.chars().map(|c| if c == '\u{2007}' { ' ' } else { c }).collect()
}

fn blend(dst: &mut [u8], coverage: u8) {
    let src = coverage as u32;
    let old = dst[3] as u32;
    dst[3] = (src + old * (255 - src) / 255).min(255) as u8;
}

impl Shaper {
    pub fn new() -> Shaper {
        let make = |bytes: &'static [u8]| Style {
            face: Face::from_slice(bytes, 0).expect("Devanagari yazı tipi okunamadı"),
            font: Font::from_bytes(bytes, FontSettings::default()).expect("Devanagari yazı tipi yüklenemedi"),
        };
        Shaper { styles: [make(REGULAR), make(BOLD)], cache: RefCell::new(HashMap::new()) }
    }

    /// Şekillendirilmiş yazı; `px` fiziksel piksel boyudur.
    fn entry(&self, text: &str, px: u32, bold: bool) -> Rc<Entry> {
        let key = (text.to_owned(), px, bold);
        if let Some(found) = self.cache.borrow().get(&key) {
            return found.clone();
        }
        let entry = Rc::new(self.build(text, px, bold));
        let mut cache = self.cache.borrow_mut();
        if cache.len() >= CACHE_LIMIT {
            cache.clear();
        }
        cache.insert(key, entry.clone());
        entry
    }

    fn build(&self, text: &str, px: u32, bold: bool) -> Entry {
        let style = &self.styles[bold as usize];
        let scale = px as f32 / style.face.units_per_em() as f32;

        let mut buffer = UnicodeBuffer::new();
        buffer.push_str(&clean(text));
        buffer.guess_segment_properties();
        let shaped = rustybuzz::shape(&style.face, &[], buffer);

        let total: f32 = shaped.glyph_positions().iter().map(|p| p.x_advance as f32 * scale).sum();
        let pad = (px as f32 * 0.25).ceil();
        let ascent = (style.face.ascender() as f32 * scale).ceil() + 2.0;
        let descent = (-(style.face.descender() as f32) * scale).ceil() + 2.0;
        let (w, h) = ((total + pad * 2.0).ceil().max(1.0) as usize, (ascent + descent) as usize);
        let mut pixels = vec![0u8; w * h * 4];
        for chunk in pixels.chunks_exact_mut(4) {
            chunk[..3].fill(255);
        }

        let mut pen = pad;
        for (info, pos) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
            let (metrics, bitmap) = style.font.rasterize_indexed(info.glyph_id as u16, px as f32);
            let left = (pen + pos.x_offset as f32 * scale).round() as i32 + metrics.xmin;
            let top = (ascent - pos.y_offset as f32 * scale).round() as i32 - metrics.ymin - metrics.height as i32;
            for row in 0..metrics.height {
                let y = top + row as i32;
                if y < 0 || y >= h as i32 {
                    continue;
                }
                for col in 0..metrics.width {
                    let x = left + col as i32;
                    if x < 0 || x >= w as i32 {
                        continue;
                    }
                    let at = (y as usize * w + x as usize) * 4;
                    blend(&mut pixels[at..at + 4], bitmap[row * metrics.width + col]);
                }
            }
            pen += pos.x_advance as f32 * scale;
        }

        let texture = (!text.trim().is_empty()).then(|| {
            let texture = Texture2D::from_rgba8(w as u16, h as u16, &pixels);
            texture.set_filter(FilterMode::Linear);
            texture
        });
        Entry { texture, pad, ascent, width: total, size: vec2(w as f32, h as f32) }
    }

    /// Şekillendirilmiş satır; `size` mantıksal piksel boyudur (`measure_text` ile aynı birim).
    pub fn line(&self, text: &str, size: u16, bold: bool) -> Rc<Line> {
        let dpi = screen_dpi_scale();
        let px = (size as f32 * dpi).round().max(1.0) as u32;
        let entry = self.entry(text, px, bold);
        Rc::new(Line {
            texture: entry.texture.clone(),
            size: entry.size / dpi,
            pad: entry.pad / dpi,
            ascent: entry.ascent / dpi,
            width: entry.width / dpi,
        })
    }
}

/// Çizime hazır, şekillendirilmiş yazı (mantıksal birimlerde).
pub struct Line {
    texture: Option<Texture2D>,
    size: Vec2,
    pad: f32,
    ascent: f32,
    pub width: f32,
}

impl Line {
    /// `(x, baseline)`: yazının sol ucu ve taban çizgisi.
    pub fn draw(&self, x: f32, baseline: f32, color: Color) {
        if let Some(texture) = &self.texture {
            let params = DrawTextureParams { dest_size: Some(self.size), ..Default::default() };
            draw_texture_ex(texture, x - self.pad, baseline - self.ascent, color, params);
        }
    }
}

/// Devanagari harfi içeren yazılar şekillendirmeyle çizilir.
pub fn needs_shaping(text: &str) -> bool {
    race_game::i18n::has_devanagari(text)
}
