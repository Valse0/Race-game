//! Test reklamı: gerçek bir reklam SDK'sı bağlanana kadar ödüllü reklamın
//! yerini tutar. Akış (izle → ödül, vazgeç → ödül yok) gerçeğiyle aynıdır.
use macroquad::prelude::*;

use crate::draw::{fade, hex, Weight};
use crate::platform;
use crate::ui::{area, draw_icon, Icon, Ui};

const SECONDS: f32 = 5.0;

/// Reklamın geldiği yer. Gerçek bir SDK bağlanınca buraya yeni bir kol eklenir;
/// ödül akışı (`Outcome`) aynı kalır. Adımlar için docs/YAYIN.md.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    Test,
}
#[allow(dead_code)]
pub const PROVIDER: Provider = Provider::Test;

/// Google'ın herkese açık örnek kimlikleri: hesap uygunluğu gerektirmez, gelir getirmez.
/// Gerçek kimlikler yalnızca yayın derlemesine konur, depoya yazılmaz.
#[allow(dead_code)]
pub mod admob_test {
    pub const APP_ID: &str = "ca-app-pub-3940256099942544~3347511713";
    pub const REWARDED_UNIT: &str = "ca-app-pub-3940256099942544/5224354917";
}

/// Reklamın ödülü neye gidecek?
#[derive(Clone, Copy)]
pub enum Purpose {
    /// Mağazada damla.
    Shop,
    /// Bölüm ödülünü ikiye katlama.
    Double,
    /// Kaybedince devam.
    Revive,
}

pub enum Outcome {
    Watched,
    Skipped,
}

impl Purpose {
    /// Java tarafındaki reklam birimi anahtarı (`AdBridge.unitFor`).
    fn key(self) -> &'static str {
        match self {
            Purpose::Shop => "shop",
            Purpose::Double => "double",
            Purpose::Revive => "revive",
        }
    }
}

pub struct Ad {
    pub purpose: Purpose,
    started: f32,
    /// Android'de gerçek reklam; diğer yerlerde test reklamı.
    real: bool,
}

impl Ad {
    pub fn new(purpose: Purpose, now: f32) -> Self {
        let real = cfg!(target_os = "android");
        if real {
            platform::ad_request(purpose.key());
        }
        Ad { purpose, started: now, real }
    }

    pub fn frame(&self, ui: &mut Ui) -> Option<Outcome> {
        if self.real {
            return self.real_frame(ui);
        }
        self.test_frame(ui)
    }

    /// Gerçek reklam Java tarafında tam ekran açılır; burada yalnızca bekleme ve sonuç var.
    fn real_frame(&self, ui: &mut Ui) -> Option<Outcome> {
        let waited = ui.now - self.started;
        let mut status = platform::ad_status();
        if status == 1 && waited > 25.0 {
            platform::ad_cancel();
            status = 5;
        }
        // İstek ilk karede henüz kaydolmamış olabilir.
        if status == 0 && waited < 1.0 {
            status = 1;
        }
        match status {
            3 => return Some(Outcome::Watched),
            4 | 0 => return Some(Outcome::Skipped),
            _ => {}
        }
        ui.canvas.round_rect(vec2(240.0, 430.0), vec2(1600.0, 2200.0), 1.0, Color::new(0.06, 0.05, 0.13, 0.82));
        if status == 2 {
            return None;
        }
        let card = if ui.theme.dark { hex(0x1E1B3A) } else { hex(0xF8F7FD) };
        ui.canvas.round_rect(vec2(240.0, 430.0), vec2(420.0, 280.0), 30.0, card);
        let (ink, soft) = (ui.theme.ink, ui.theme.soft);
        if status == 5 {
            ui.canvas.text("Şu an reklam yok", vec2(240.0, 380.0), 22.0, ink, Weight::Bold);
            ui.canvas.text("Biraz sonra tekrar dene.", vec2(240.0, 416.0), 15.0, soft, Weight::Light);
            if ui.button(area(240.0, 484.0, 200.0, 50.0), "TAMAM", true) {
                return Some(Outcome::Skipped);
            }
        } else {
            ui.canvas.text("Reklam yükleniyor", vec2(240.0, 400.0), 22.0, ink, Weight::Bold);
            let t = ui.now * 3.0;
            for i in 0..3 {
                let up = ((t - i as f32 * 0.5).sin() * 0.5 + 0.5) * 8.0;
                ui.canvas.circle(vec2(214.0 + i as f32 * 26.0, 442.0 - up), 6.0, hex(0xF2709C));
            }
            if ui.button(area(240.0, 500.0, 160.0, 44.0), "VAZGEÇ", false) {
                platform::ad_cancel();
                return Some(Outcome::Skipped);
            }
        }
        None
    }

    fn test_frame(&self, ui: &mut Ui) -> Option<Outcome> {
        let passed = ((ui.now - self.started) / SECONDS).clamp(0.0, 1.0);
        let done = passed >= 1.0;
        ui.canvas.round_rect(vec2(240.0, 430.0), vec2(1600.0, 2200.0), 1.0, Color::new(0.06, 0.05, 0.13, 0.82));
        let card = if ui.theme.dark { hex(0x1E1B3A) } else { hex(0xF8F7FD) };
        ui.canvas.round_rect(vec2(240.0, 430.0), vec2(420.0, 430.0), 30.0, card);
        let (ink, soft) = (ui.theme.ink, ui.theme.soft);
        ui.canvas.spaced_center("TEST REKLAMI", vec2(240.0, 268.0), 24.0, 4.0, ink, Weight::Light);
        ui.canvas.text("Yayında burada gerçek bir reklam oynar.", vec2(240.0, 308.0), 15.0, soft, Weight::Light);
        ui.canvas.text("Şimdilik ücret ve reklam geliri yok.", vec2(240.0, 332.0), 15.0, soft, Weight::Light);

        let left = (SECONDS * (1.0 - passed)).ceil() as u32;
        let center = vec2(240.0, 424.0);
        ui.canvas.ring(center, 46.0, 7.0, fade(soft, 0.25));
        if passed > 0.0 {
            let from = -std::f32::consts::FRAC_PI_2;
            ui.canvas.arc(center, 46.0, from, from + passed * std::f32::consts::TAU, 7.0, hex(0x34C08E));
        }
        if done {
            draw_icon(ui.canvas, Icon::Check, center, 2.6, ink);
        } else {
            ui.canvas.text(&left.to_string(), center + vec2(0.0, 11.0), 32.0, ink, Weight::Bold);
        }

        if done {
            if ui.button(area(240.0, 534.0, 280.0, 52.0), "ÖDÜLÜ AL", true) {
                return Some(Outcome::Watched);
            }
        } else {
            ui.canvas.text("Ödül sayaç bitince açılır.", vec2(240.0, 540.0), 15.0, soft, Weight::Light);
            if ui.button(area(240.0, 596.0, 180.0, 44.0), "VAZGEÇ", false) {
                return Some(Outcome::Skipped);
            }
        }
        None
    }
}

/// Gerçek reklam yalnızca Android'de oynar; diğer yerlerde sahte test reklamı gösterilir.
pub fn test_ads() -> bool {
    !cfg!(target_os = "android")
}
