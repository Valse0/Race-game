//! Mağaza: tek kaydırmalı sayfa. Bölümler sırayla gelir; en altta ücretsiz damla
//! (günlük hediye ve ödüllü reklam) vardır, böylece önce tüm teklifler görülür.
use macroquad::prelude::*;
use race_game::i18n::tf;
use race_game::game::Car;
use race_game::meta::{Joker, Save, Shelf, AD_DROPS, BUNDLES, DAILY_GIFT, PRODUCTS};

use crate::ads::Purpose;
use crate::draw::{fade, hex, mix, Weight};
use crate::platform::{self, Sfx};
use crate::scene::draw_car;
use crate::screens::{price_button, road_swatch, Toast};
use crate::theme::{paint, ROSE};
use crate::ui::{area, badge, draw_icon, Icon, Ui};
use crate::Nav;

const TOP: f32 = 156.0;
const BOTTOM: f32 = 812.0;
const TABS: [&str; 4] = ["ARAÇLAR", "YOLLAR", "SESLER", "JOKER"];

/// Kaydırma durumu. Dokunuş bırakılınca (sürüklenmediyse) tıklama sayılır.
pub struct Scroll {
    offset: f32,
    velocity: f32,
    down: Option<Press>,
    /// Bölüm başlıklarının içerik konumları (sekmeler için).
    marks: [f32; 5],
    max: f32,
    jump: Option<usize>,
}

struct Press {
    start: Vec2,
    last: f32,
    moved: bool,
}

impl Scroll {
    /// `tab`: açılışta hangi bölüme inileceği (4: en alt, ücretsiz damla).
    pub fn new(tab: usize) -> Self {
        Scroll { offset: 0.0, velocity: 0.0, down: None, marks: [0.0; 5], max: 0.0, jump: Some(tab) }
    }

    /// Bu karedeki sonuç: içerik koordinatında tıklama.
    fn gesture(&mut self, ui: &mut Ui) -> Option<Vec2> {
        let mut click = None;
        if let Some(p) = ui.tap {
            if p.y >= TOP && p.y <= BOTTOM {
                ui.tap = None;
                self.down = Some(Press { start: p, last: p.y, moved: false });
                self.velocity = 0.0;
            }
        }
        if let Some(press) = &mut self.down {
            match ui.held {
                Some(h) => {
                    if !press.moved && (h.y - press.start.y).abs() > 10.0 {
                        press.moved = true;
                    }
                    if press.moved {
                        let dy = h.y - press.last;
                        self.offset -= dy;
                        self.velocity = -dy;
                    }
                    press.last = h.y;
                }
                None => {
                    if !press.moved {
                        click = Some(press.start + vec2(0.0, self.offset));
                    }
                    self.down = None;
                }
            }
        } else {
            self.offset += self.velocity;
            self.velocity *= 0.92;
            if self.velocity.abs() < 0.2 {
                self.velocity = 0.0;
            }
        }
        self.offset = self.offset.clamp(0.0, self.max.max(0.0));
        click
    }

    fn section(&self) -> usize {
        let probe = self.offset + TOP + 60.0;
        (0..4).rev().find(|&i| probe >= self.marks[i]).unwrap_or(0)
    }
}

pub fn shop(ui: &mut Ui, save: &mut Save, scroll: &mut Scroll, toast: &mut Toast) -> Option<Nav> {
    let mut nav = None;
    let press = ui.tap;
    // Üst şerit: basınca çalışır.
    ui.tap = press.filter(|p| p.y < TOP);
    if ui.header("MAĞAZA", save.drops) {
        nav = Some(Nav::Home);
    }
    let current = scroll.section();
    for (i, label) in TABS.into_iter().enumerate() {
        let at = area(60.0 + 90.0 * i as f32, 124.0, 85.0, 44.0);
        let selected = i == current;
        let ink = if selected {
            let (fill, ink) = ui.theme.solid();
            ui.canvas.shade_rect(at.0, at.1, 22.0, mix(fill, WHITE, 0.16), fill);
            ink
        } else {
            ui.canvas.glass(&ui.theme, at.0, at.1, 22.0);
            ui.theme.ink
        };
        ui.canvas.text(label, at.0 + vec2(0.0, 5.0), 13.0, ink, Weight::Bold);
        if ui.hit(at) {
            scroll.jump = Some(i);
        }
    }

    ui.tap = press;
    let click = scroll.gesture(ui);
    if let Some(i) = scroll.jump.take() {
        scroll.offset = if i >= 4 { scroll.max } else { (scroll.marks[i] - TOP - 8.0).max(0.0) };
        scroll.velocity = 0.0;
        scroll.offset = scroll.offset.clamp(0.0, scroll.max.max(0.0));
    }

    let canvas = ui.canvas;
    canvas.clip(vec2(0.0, TOP), vec2(480.0, BOTTOM - TOP));
    ui.tap = click;
    ui.held = None;
    let offset = scroll.offset;
    let mut end = 0.0;
    canvas.with_view(Vec2::ZERO, vec2(0.0, -offset), 1.0, || {
        end = content(ui, save, scroll, toast, &mut nav);
    });
    canvas.unclip();
    scroll.max = end - BOTTOM + 24.0;

    // Alt not: kısa ömürlü bildirim ya da sabit not.
    let shown = ui.now < toast.until;
    let (text, color) = if shown { (toast.text, ROSE) } else { ("Damla, şehir boyadıkça kazanılır.", ui.theme.soft) };
    ui.canvas.text(text, vec2(240.0, 836.0), 15.0, color, Weight::Light);
    nav
}

fn title(ui: &Ui, y: f32, text: &str, hint: &str) {
    ui.canvas.spaced_center(text, vec2(240.0, y), 15.0, 4.0, ui.theme.ink, Weight::Bold);
    if !hint.is_empty() {
        ui.canvas.text(hint, vec2(240.0, y + 22.0), 13.0, ui.theme.soft, Weight::Light);
    }
}

/// Tüm içeriği çizer; bittiği y'yi döndürür.
fn content(ui: &mut Ui, save: &mut Save, scroll: &mut Scroll, toast: &mut Toast, nav: &mut Option<Nav>) -> f32 {
    let mut y = TOP + 36.0;

    scroll.marks[0] = y - 20.0;
    title(ui, y, "ARAÇLAR", "");
    y += 38.0;
    y = shelf(ui, save, toast, Shelf::Car, y);

    y += 12.0;
    scroll.marks[1] = y - 20.0;
    title(ui, y, "YOLLAR", "");
    y += 38.0;
    y = shelf(ui, save, toast, Shelf::Road, y);

    y += 12.0;
    scroll.marks[2] = y - 20.0;
    title(ui, y, "SESLER", "");
    y += 38.0;
    y = shelf(ui, save, toast, Shelf::Sound, y);

    y += 12.0;
    scroll.marks[3] = y - 20.0;
    title(ui, y, "JOKERLER", "Zorlanınca yardım eder.");
    y += 46.0;
    y = jokers(ui, save, toast, y);
    y = bundles(ui, save, toast, y + 4.0);

    y += 16.0;
    y = soon(ui, save, toast, y);

    y += 20.0;
    scroll.marks[4] = y - 20.0;
    y = free_drops(ui, save, toast, nav, y);
    y + 20.0
}

fn shelf(ui: &mut Ui, save: &mut Save, toast: &mut Toast, shelf: Shelf, top: f32) -> f32 {
    let (ink, soft) = (ui.theme.ink, ui.theme.soft);
    let step = if shelf == Shelf::Car { 100.0 } else { 94.0 };
    for (i, item) in shelf.items().iter().enumerate() {
        let y = top + step * i as f32 + step / 2.0 - 6.0;
        ui.canvas.glass(&ui.theme, vec2(240.0, y), vec2(440.0, step - 10.0), 24.0);
        match shelf {
            Shelf::Car => {
                let car = Car { id: 0, color: [0, 2, 1, 3, 4, 5, 0, 1][i], paint: 8 };
                draw_car(ui.canvas, i, vec2(92.0, y), 0.0, car, 2.2, 1.0, vec2(0.18, 0.2));
            }
            Shelf::Road => road_swatch(ui, i, vec2(96.0, y)),
            Shelf::Sound => {
                ui.canvas.circle(vec2(96.0, y), 28.0, fade(paint(i as u8), 0.55));
                draw_icon(ui.canvas, Icon::SoundOn, vec2(96.0, y), 1.4, ink);
            }
        }
        let title_y = if shelf == Shelf::Sound { y - 2.0 } else { y + 7.0 };
        ui.canvas.text_left(item.name, vec2(164.0, title_y), 19.0, ink, Weight::Bold);
        if shelf == Shelf::Sound {
            ui.canvas.text_left("dinlemek için dokun", vec2(164.0, y + 20.0), 13.0, soft, Weight::Light);
            if ui.hit(area(172.0, y, 290.0, step - 12.0)) {
                platform::preview(i);
                if !save.sound {
                    toast.say("Sesi ana menüden aç.", ui.now);
                }
            }
        }
        let at = area(386.0, y, 112.0, 44.0);
        let clicked = if save.selected(shelf) == i {
            ui.canvas.pane(&ui.theme, at.0, at.1, 22.0, Some(hex(0x7FE0B8)));
            ui.canvas.text("SEÇİLİ", at.0 + vec2(0.0, 5.0), 14.0, ink, Weight::Bold);
            false
        } else if save.owns(shelf, i) {
            ui.button(at, "SEÇ", false)
        } else {
            price_button(ui, at, item.price, save.drops >= item.price)
        };
        if clicked {
            let bought = !save.owns(shelf, i);
            if !save.choose(shelf, i) {
                toast.poor(ui.now);
            } else if bought {
                platform::sound(Sfx::Coin, 0);
            }
        }
    }
    top + step * shelf.items().len() as f32
}

fn jokers(ui: &mut Ui, save: &mut Save, toast: &mut Toast, top: f32) -> f32 {
    let (ink, soft) = (ui.theme.ink, ui.theme.soft);
    for (joker, icon) in Joker::ALL.into_iter().zip([Icon::Slot, Icon::Crane, Icon::Rain]) {
        let y = top + 70.0 + 140.0 * joker as usize as f32;
        ui.canvas.glass(&ui.theme, vec2(240.0, y), vec2(440.0, 128.0), 26.0);
        ui.canvas.circle(vec2(66.0, y - 28.0), 24.0, fade(ui.theme.road(0.5), 0.45));
        draw_icon(ui.canvas, icon, vec2(66.0, y - 28.0), 1.3, ink);
        ui.canvas.text_left(joker.name(), vec2(104.0, y - 21.0), 21.0, ink, Weight::Bold);
        ui.canvas.text_left(joker.about(), vec2(42.0, y + 16.0), 15.0, soft, Weight::Light);
        let owned = tf("Sende: {}", &[&save.jokers[joker as usize]]);
        ui.canvas.text_left(&owned, vec2(42.0, y + 46.0), 15.0, ink, Weight::Bold);
        let at = area(386.0, y + 38.0, 112.0, 42.0);
        if price_button(ui, at, joker.price(), save.drops >= joker.price()) {
            if save.buy_joker(joker) {
                platform::sound(Sfx::Coin, 0);
            } else {
                toast.poor(ui.now);
            }
        }
    }
    top + 140.0 * 3.0
}

/// Joker paketleri: tek tek almaktan ucuz.
fn bundles(ui: &mut Ui, save: &mut Save, toast: &mut Toast, top: f32) -> f32 {
    let (ink, soft) = (ui.theme.ink, ui.theme.soft);
    let single: u32 = Joker::ALL.iter().map(|j| j.price()).sum();
    for (i, (each, price)) in BUNDLES.into_iter().enumerate() {
        let y = top + 52.0 + 104.0 * i as f32;
        ui.canvas.glass(&ui.theme, vec2(240.0, y), vec2(440.0, 92.0), 24.0);
        ui.canvas.round_rect(vec2(70.0, y), vec2(56.0, 56.0), 18.0, fade(hex(0xF7C443), 0.55));
        ui.canvas.text("×", vec2(52.0, y + 8.0), 22.0, ink, Weight::Bold);
        ui.canvas.text(&each.to_string(), vec2(78.0, y + 9.0), 28.0, ink, Weight::Bold);
        let name = if i == 0 { "Joker Paketi" } else { "Büyük Joker Paketi" };
        ui.canvas.text_left(name, vec2(118.0, y - 8.0), 18.0, ink, Weight::Bold);
        ui.canvas.text_left(&tf("Her jokerden {} tane", &[&each]), vec2(118.0, y + 14.0), 13.0, soft, Weight::Light);
        let full = single * each;
        let off = (full - price) * 100 / full;
        badge(ui.canvas, vec2(128.0, y + 36.0), &tf("-%{}", &[&off]), ROSE, WHITE);
        if price_button(ui, area(386.0, y, 112.0, 44.0), price, save.drops >= price) {
            if save.buy_bundle(i) {
                platform::sound(Sfx::Coin, 0);
                toast.say("Paket jokerlerine eklendi.", ui.now);
            } else {
                toast.poor(ui.now);
            }
        }
    }
    top + 104.0 * BUNDLES.len() as f32 + 4.0
}

fn card_row(ui: &Ui, y: f32, title: &str, about: &str) {
    ui.canvas.glass(&ui.theme, vec2(240.0, y), vec2(440.0, 84.0), 24.0);
    ui.canvas.text_left(title, vec2(40.0, y - 5.0), 19.0, ui.theme.ink, Weight::Bold);
    ui.canvas.text_left(about, vec2(40.0, y + 20.0), 14.0, ui.theme.soft, Weight::Light);
}

/// Henüz satışta olmayan ürünler: yalnızca ilgi ölçülür.
fn soon(ui: &mut Ui, save: &mut Save, toast: &mut Toast, top: f32) -> f32 {
    let (ink, soft) = (ui.theme.ink, ui.theme.soft);
    ui.canvas.spaced_center("YAKINDA", vec2(240.0, top + 14.0), 15.0, 4.0, ink, Weight::Bold);
    ui.canvas.text("İlgini çekene dokun; ücret alınmaz.", vec2(240.0, top + 38.0), 14.0, soft, Weight::Light);
    for (i, (name, about, price)) in PRODUCTS.into_iter().enumerate() {
        let y = top + 96.0 + 96.0 * i as f32;
        card_row(ui, y, name, about);
        let at = area(386.0, y - 12.0, 112.0, 38.0);
        let pressed = ui.button(at, price, false);
        let sub = if save.interest[i] > 0 { "not edildi" } else { "yakında" };
        ui.canvas.text(sub, vec2(386.0, y + 26.0), 12.0, soft, Weight::Bold);
        if pressed {
            save.interest[i] += 1;
            toast.say("Henüz satışta değil, ücret alınmadı.", ui.now);
        }
    }
    top + 96.0 * PRODUCTS.len() as f32 + 56.0
}

/// En alt: ücretsiz damla.
fn free_drops(ui: &mut Ui, save: &mut Save, toast: &mut Toast, nav: &mut Option<Nav>, top: f32) -> f32 {
    let ink = ui.theme.ink;
    let today = platform::today();
    ui.canvas.spaced_center("ÜCRETSİZ DAMLA", vec2(240.0, top + 14.0), 15.0, 4.0, ink, Weight::Bold);

    let y = top + 76.0;
    let ready = save.gift_ready(today);
    let about = if ready { tf("+{} damla seni bekliyor", &[&DAILY_GIFT]) } else { "Yarın yine gel".to_owned() };
    card_row(ui, y, "Günlük hediye", &about);
    let at = area(386.0, y, 112.0, 44.0);
    if ready {
        if ui.button(at, "AL", true) {
            save.claim_gift(today);
            platform::sound(Sfx::Coin, 0);
        }
    } else {
        draw_icon(ui.canvas, Icon::Check, at.0, 1.3, hex(0x2FB394));
    }

    let y = y + 96.0;
    let left = save.ads_left(today);
    card_row(ui, y, "Reklam izle", &tf("+{} damla · bugün {} hakkın var", &[&AD_DROPS, &left]));
    if ui.button(area(386.0, y, 112.0, 44.0), "İZLE", left > 0) {
        if left > 0 {
            *nav = Some(Nav::Ad(Purpose::Shop));
        } else {
            platform::sound(Sfx::Refuse, 0);
            toast.say("Bugünlük bu kadar.", ui.now);
        }
    }
    y + 70.0
}
