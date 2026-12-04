//! Ana menü, bölüm haritası, albüm, mağaza ve ayarlar.
use macroquad::prelude::*;
use race_game::i18n::{self, tf};
use race_game::game::{Game, Status};
use race_game::levels::{self, COUNT, LEVELS};
use race_game::meta::Save;
use race_game::solver::best_tap;

use crate::draw::{fade, hex, mix, round_points, Weight};
use crate::platform::{self, Sfx};
use crate::play::Mode;
use crate::scene::*;
use crate::theme::{paint, Theme, GOLD, ROSE};
use crate::ui::{area, badge, draw_icon, Area, Icon, Ui};
use crate::Nav;

const DROP_BLUE: u32 = 0x4FA8F5;
const DEMO_SCALE: f32 = 0.62;
/// Harita ve albümde bir sayfadaki bölüm sayısı.
pub const PAGE: usize = 15;

/// Menüdeki kendi kendine oynayan küçük şehir.
pub struct Demo {
    /// Hangi bölümün resmi gösteriliyor.
    picture: usize,
    game: Game,
    pub fx: Fx,
    next_tap: f32,
}

impl Demo {
    pub fn new(picture: usize, now: f32) -> Self {
        let game = levels::build(picture);
        let fx = Fx::new(&game);
        Demo { picture, game, fx, next_tap: now + 0.4 }
    }

    /// Yalnızca ilk resim ve kazanılan kartpostallar döner; sürpriz bozulmaz.
    pub fn step(&mut self, save: &Save, dt: f32, now: f32) {
        if now >= self.next_tap && self.game.runners.len() < 3 {
            if let Some(tap) = best_tap(&self.game) {
                if let Ok(car) = self.game.tap(tap) {
                    let track = self.game.track();
                    let start = path_point(track, -track.entry()).0;
                    self.fx.launch(car, start, now);
                }
            }
            self.next_tap = now + 0.8;
        }
        let events = self.game.update(dt);
        self.fx.handle(&self.game, &events, now);
        self.fx.update(&self.game, dt, now);
        let finished = self.fx.won_at.is_some_and(|at| now - at > 3.5);
        let stuck = self.game.runners.is_empty() && best_tap(&self.game).is_none();
        if finished || self.game.status == Status::Lost || (stuck && self.game.status == Status::Playing) {
            let next = (self.picture + 1..COUNT).chain(0..=self.picture).find(|&i| i == 0 || save.stars[i] > 0);
            *self = Demo::new(next.unwrap_or(0), now);
        }
    }
}

/// Damla simgeli fiyat düğmesi.
pub(crate) fn price_button(ui: &mut Ui, at: Area, price: u32, affordable: bool) -> bool {
    let clicked = ui.button(at, "", affordable);
    let ink = if affordable { ui.theme.solid().1 } else { ui.theme.soft };
    let text = price.to_string();
    let width = ui.canvas.width_of(&text, 17.0, Weight::Bold) + 20.0;
    let left = at.0.x - width / 2.0;
    draw_icon(ui.canvas, Icon::Drop, vec2(left + 6.0, at.0.y), 0.8, hex(DROP_BLUE));
    ui.canvas.text_left(&text, vec2(left + 20.0, at.0.y + 6.0), 17.0, ink, Weight::Bold);
    clicked
}

pub fn home(ui: &mut Ui, save: &mut Save, demo: &Demo) -> Option<Nav> {
    let mut nav = None;
    let (ink, soft) = (ui.theme.ink, ui.theme.soft);
    let now = ui.now;

    if ui.icon_button(vec2(42.0, 46.0), if save.dark { Icon::Sun } else { Icon::Moon }) {
        save.dark = !save.dark;
    }
    if ui.icon_button(vec2(98.0, 46.0), if save.sound { Icon::SoundOn } else { Icon::SoundOff }) {
        save.sound = !save.sound;
        save.music = save.sound;
    }
    if ui.icon_button(vec2(154.0, 46.0), Icon::Heart) {
        nav = Some(Nav::Support);
    }
    ui.drops(vec2(418.0, 46.0), save.drops);

    ui.canvas.spaced_center("TINT TOWN", vec2(240.0, 114.0), 42.0, 7.0, ink, Weight::Light);
    ui.canvas.text("İstanbul'u yeniden boya", vec2(240.0, 142.0), 16.0, soft, Weight::Light);

    ui.canvas.with_view(BOARD_CENTER, vec2(240.0, 296.0), DEMO_SCALE, || {
        draw_road(ui.canvas, &ui.theme);
        draw_city(ui.canvas, &ui.theme, &demo.game, &demo.fx, now);
        draw_traffic(ui.canvas, save.car, &demo.game, &demo.fx, now);
    });

    // Yolculuk: ana düğme.
    let next = save.next_level();
    let main = area(240.0, 488.0, 432.0, 78.0);
    let (fill, text) = ui.theme.solid();
    ui.canvas.soft_shadow(main.0, main.1, 26.0, 24.0, vec2(0.0, 10.0), ui.theme.shadow);
    ui.canvas.shade_rect(main.0, main.1, 26.0, mix(fill, WHITE, 0.16), fill);
    ui.canvas.spaced_center("YOLCULUK", vec2(240.0, 483.0), 24.0, 5.0, text, Weight::Bold);
    let sub = tf("Bölüm {} · {}", &[&(next + 1), &LEVELS[next].name]);
    ui.canvas.text(&sub, vec2(240.0, 509.0), 15.0, fade(text, 0.75), Weight::Light);
    // Sağdaki kareler bölüm haritasını açar; ana düğmeden önce bakılmalı.
    if ui.hit(area(420.0, 488.0, 66.0, 74.0)) {
        nav = Some(Nav::Map { zen: false });
    }
    if ui.hit(main) {
        nav = Some(Nav::Start(Mode::Journey(next)));
    }
    let map = vec2(420.0, 488.0);
    ui.canvas.circle(map, 17.0, fade(text, 0.16));
    for (i, j) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        let at = map + vec2(i as f32 * 9.0 - 4.5, j as f32 * 9.0 - 4.5);
        ui.canvas.round_rect(at, Vec2::splat(6.0), 1.5, text);
    }

    // Günün Çinisi ve Trafik Saati.
    let today = platform::today();
    let done = save.daily_done(today);
    let daily = area(132.0, 596.0, 214.0, 112.0);
    let rush = area(348.0, 596.0, 214.0, 112.0);
    if ui.card(daily, 24.0, Some(hex(0xF7ADC9))) {
        nav = Some(Nav::Start(Mode::Daily(today)));
    }
    draw_icon(ui.canvas, Icon::Calendar, vec2(132.0, 566.0), 1.15, ink);
    ui.canvas.text("GÜNÜN ÇİNİSİ", vec2(132.0, 604.0), 15.0, ink, Weight::Bold);
    let status = if done { "Bugün tamamlandı" } else { "Her gün yeni desen" };
    ui.canvas.text(status, vec2(132.0, 625.0), 13.0, soft, Weight::Light);
    let streak = save.streak(today);
    if streak > 0 {
        badge(ui.canvas, vec2(214.0, 552.0), &tf("{} gün", &[&streak]), ROSE, WHITE);
    }
    if done {
        draw_icon(ui.canvas, Icon::Check, vec2(52.0, 564.0), 0.9, hex(0x2FB394));
    }
    if ui.card(rush, 24.0, Some(hex(0xA6C0FF))) {
        let seed = (macroquad::miniquad::date::now() * 1000.0) as u64;
        nav = Some(Nav::Start(Mode::Rush { seed, round: 0 }));
    }
    draw_icon(ui.canvas, Icon::Clock, vec2(348.0, 566.0), 1.15, ink);
    ui.canvas.text("TRAFİK SAATİ", vec2(348.0, 604.0), 15.0, ink, Weight::Bold);
    let best = if save.rush_best > 0 { tf("Rekor: {} çini", &[&save.rush_best]) } else { "Süreye karşı boya".into() };
    ui.canvas.text(&best, vec2(348.0, 625.0), 13.0, soft, Weight::Light);

    let zen = area(240.0, 692.0, 432.0, 58.0);
    if ui.card(zen, 22.0, Some(hex(0xA8E6C4))) {
        nav = Some(Nav::Map { zen: true });
    }
    draw_icon(ui.canvas, Icon::Leaf, vec2(112.0, 692.0), 1.0, ink);
    ui.canvas.text_left("SAKİN MOD", vec2(134.0, 697.0), 15.0, ink, Weight::Bold);
    let label_width = ui.canvas.width_of("SAKİN MOD", 15.0, Weight::Bold);
    ui.canvas.text_left("kaybetmek yok", vec2(134.0 + label_width + 12.0, 697.0), 14.0, soft, Weight::Light);

    // Hediye bekliyorsa mağaza doğrudan o sekmeyle açılır.
    let gift = save.gift_ready(today);
    let shortcuts: [(&str, Icon, f32, Nav); 3] = [
        ("ALBÜM", Icon::Album, 96.0, Nav::Album(None)),
        ("MAĞAZA", Icon::Garage, 240.0, Nav::Shop(if gift { DROPS_TAB } else { 0 })),
        ("AYARLAR", Icon::Gear, 384.0, Nav::Settings),
    ];
    for (label, icon, x, to) in shortcuts {
        if ui.card(area(x, 786.0, 134.0, 82.0), 24.0, None) {
            nav = Some(to);
        }
        draw_icon(ui.canvas, icon, vec2(x, 773.0), 1.15, ink);
        ui.canvas.text(label, vec2(x, 811.0), 13.0, ink, Weight::Bold);
    }
    ui.canvas.text(&format!("{}/{COUNT}", save.postcards()), vec2(144.0, 764.0), 12.0, soft, Weight::Bold);
    if gift {
        badge(ui.canvas, vec2(292.0, 752.0), "HEDİYE", ROSE, WHITE);
    }
    nav
}

fn grid_center(index: usize) -> Vec2 {
    let index = index % PAGE;
    vec2(90.0 + 150.0 * (index % 3) as f32, 176.0 + 136.0 * (index / 3) as f32)
}

/// Alttaki sayfa okları.
fn pager(ui: &mut Ui, page: &mut usize) {
    let pages = COUNT.div_ceil(PAGE);
    *page = (*page).min(pages - 1);
    if *page > 0 && ui.icon_button(vec2(150.0, 822.0), Icon::Back) {
        *page -= 1;
    }
    if *page + 1 < pages && ui.icon_button(vec2(330.0, 822.0), Icon::Forward) {
        *page += 1;
    }
    let text = format!("{} / {pages}", *page + 1);
    ui.canvas.text(&text, vec2(240.0, 828.0), 17.0, ui.theme.ink, Weight::Bold);
}

fn on_page(page: usize) -> impl Iterator<Item = (usize, &'static levels::Level)> {
    LEVELS.iter().enumerate().skip(page * PAGE).take(PAGE)
}

/// Bölümün küçük resmi.
fn thumb(ui: &Ui, level: usize, at: Vec2, size: f32) {
    let board = levels::board(level);
    let n = board.size;
    let cell = size / n as f32;
    let corner = at - Vec2::splat(size / 2.0);
    for c in 0..board.cells() {
        let p = corner + vec2((c % n) as f32, (c / n) as f32) * cell;
        let color = paint(board.color(c));
        let s = cell - 0.5;
        let top = mix(color, WHITE, 0.2);
        ui.canvas.quad([p, p + vec2(s, 0.0), p + vec2(s, s), p + vec2(0.0, s)], [top, top, color, color]);
    }
}

pub fn map(ui: &mut Ui, save: &Save, zen: bool, page: &mut usize) -> Option<Nav> {
    let mut nav = None;
    if ui.header(if zen { "SAKİN" } else { "YOLCULUK" }, save.drops) {
        nav = Some(Nav::Home);
    }
    let (ink, soft) = (ui.theme.ink, ui.theme.soft);
    let about = if zen {
        "Kaybetmek yok. Sadece boya.".to_owned()
    } else {
        tf("{} durak, her biri bir kartpostal", &[&COUNT])
    };
    ui.canvas.text(&about, vec2(240.0, 96.0), 15.0, soft, Weight::Light);
    pager(ui, page);

    for (i, level) in on_page(*page) {
        let at = grid_center(i);
        let open = save.unlocked(i);
        let stars = save.stars[i];
        if ui.card((at, vec2(138.0, 126.0)), 22.0, None) {
            if open {
                nav = Some(Nav::Start(if zen { Mode::Zen(i) } else { Mode::Journey(i) }));
            } else {
                platform::sound(Sfx::Refuse, 0);
            }
        }
        if !zen && open && i == save.next_level() && stars == 0 {
            let pulse = 0.5 + 0.5 * (ui.now * 4.0).sin();
            ui.canvas.border(at, vec2(138.0, 126.0), 22.0, 2.5, |_| fade(ROSE, 0.4 + 0.6 * pulse));
        }
        let middle = at - vec2(0.0, 22.0);
        if stars > 0 {
            thumb(ui, i, middle, 60.0);
        } else if open {
            ui.canvas.text(&(i + 1).to_string(), middle + vec2(0.0, 14.0), 40.0, ui.theme.road(i as f32 / (COUNT - 1) as f32), Weight::Bold);
        } else {
            draw_icon(ui.canvas, Icon::Lock, middle, 1.3, fade(soft, 0.7));
        }
        let name = if open { ink } else { fade(soft, 0.7) };
        ui.canvas.text(level.name, at + vec2(0.0, 31.0), 13.0, name, Weight::Bold);
        // Sakin modda yıldız kazanılmaz.
        for star in 0..if zen { 0 } else { 3 } {
            let color = if star < stars { GOLD } else { fade(soft, 0.25) };
            draw_star(ui.canvas, at + vec2(-17.0 + 17.0 * star as f32, 46.0), 6.5, color);
        }
    }
    nav
}

/// Albüm. `open`: büyütülen kartpostal.
pub fn album(ui: &mut Ui, save: &Save, open: Option<usize>, page: &mut usize) -> Option<Nav> {
    let mut nav = None;
    if ui.header("ALBÜM", save.drops) {
        nav = Some(if open.is_some() { Nav::Album(None) } else { Nav::Home });
    }
    let (ink, soft) = (ui.theme.ink, ui.theme.soft);
    if let Some(i) = open {
        return postcard(ui, save, i).or(nav);
    }
    let have = save.postcards() as usize;
    let about = if have == COUNT {
        "Bütün kartpostallar sende!".to_owned()
    } else if have >= COUNT / 5 * 5 {
        tf("{}/{} kartpostal", &[&have, &COUNT])
    } else {
        tf("{}/{} kartpostal · armağana {} kaldı", &[&have, &COUNT, &(5 - have % 5)])
    };
    ui.canvas.text(&about, vec2(240.0, 96.0), 15.0, soft, Weight::Light);
    pager(ui, page);
    for (i, level) in on_page(*page) {
        let at = grid_center(i);
        if save.stars[i] > 0 {
            if ui.card((at, vec2(138.0, 126.0)), 16.0, None) {
                nav = Some(Nav::Album(Some(i)));
            }
            thumb(ui, i, at - vec2(0.0, 13.0), 80.0);
            ui.canvas.text(level.title, at + vec2(0.0, 49.0), 13.0, ink, Weight::Bold);
        } else {
            ui.canvas.pane(&ui.theme, at, vec2(138.0, 126.0), 16.0, None);
            ui.canvas.text("?", at + vec2(0.0, 12.0), 40.0, fade(soft, 0.45), Weight::Light);
            ui.canvas.text(level.name, at + vec2(0.0, 45.0), 12.0, fade(soft, 0.6), Weight::Bold);
        }
    }
    nav
}

fn postcard(ui: &mut Ui, save: &Save, index: usize) -> Option<Nav> {
    let level = &LEVELS[index];
    let (ink, soft) = (ui.theme.ink, ui.theme.soft);
    ui.canvas.glass(&ui.theme, vec2(240.0, 454.0), vec2(436.0, 700.0), 32.0);
    ui.canvas.spaced_center(level.name, vec2(240.0, 156.0), 30.0, 5.0, ink, Weight::Light);
    ui.canvas.text(level.title, vec2(240.0, 184.0), 17.0, soft, Weight::Bold);

    let board = levels::board(index);
    let n = board.size;
    let cell = 336.0 / n as f32;
    let corner = vec2(240.0 - 168.0, 378.0 - 168.0);
    ui.canvas.round_rect(vec2(240.0, 378.0), Vec2::splat(350.0), 16.0, fade(ui.theme.tile, 0.6));
    for c in 0..board.cells() {
        let at = corner + vec2((c % n) as f32 + 0.5, (c / n) as f32 + 0.5) * cell;
        // Kartpostalda da küçük bir dalga.
        let wave = (ui.now * 2.4 - (c % n + n - c / n) as f32 * 0.35).sin();
        let scale = 1.0 + 0.05 * wave.max(0.0);
        draw_building(ui.canvas, &ui.theme, at, cell, paint(board.color(c)), scale, c * 7 + c / n * 3);
    }

    ui.canvas.text(level.note, vec2(240.0, 598.0), 17.0, ink, Weight::Light);
    for star in 0..3 {
        let color = if star < save.stars[index] { GOLD } else { fade(soft, 0.28) };
        draw_star(ui.canvas, vec2(204.0 + 36.0 * star as f32, 636.0), 14.0, color);
    }
    if ui.button(area(240.0, 700.0, 260.0, 52.0), "YENİDEN BOYA", true) {
        return Some(Nav::Start(Mode::Journey(index)));
    }
    if ui.button(area(240.0, 762.0, 160.0, 44.0), "KAPAT", false) {
        return Some(Nav::Album(None));
    }
    None
}

pub const DROPS_TAB: usize = 4;

/// Mağazanın altındaki kısa ömürlü not.
#[derive(Default)]
pub struct Toast {
    pub text: &'static str,
    pub until: f32,
}

impl Toast {
    pub fn say(&mut self, text: &'static str, now: f32) {
        (self.text, self.until) = (text, now + 2.4);
    }

    pub fn poor(&mut self, now: f32) {
        platform::sound(Sfx::Refuse, 0);
        self.say("Yeterli damlan yok.", now);
    }
}

pub(crate) fn road_swatch(ui: &Ui, road: usize, at: Vec2) {
    let theme = Theme::new(ui.theme.dark, road);
    let size = vec2(100.0, 64.0);
    let corner = at - size / 2.0;
    let points = round_points(at, size, 20.0, 0.0);
    ui.canvas.gradient(&points, |p| {
        let d = (p - corner) / size;
        theme.road((d.x + 1.0 - d.y) / 2.0)
    });
    for k in 0..4 {
        let x = corner.x + 14.0 + k as f32 * 20.0;
        ui.canvas.line(vec2(x, at.y), vec2(x + 11.0, at.y), 2.2, fade(WHITE, 0.85));
    }
    ui.canvas.border(at, size, 20.0, 1.5, |_| ui.theme.edge.0);
}

/// Ayarlar. `confirm`: sıfırlama için ikinci dokunuş bekleniyor.
pub fn settings(ui: &mut Ui, save: &mut Save, confirm: &mut bool, note: &mut &'static str) -> Option<Nav> {
    let mut nav = None;
    if ui.header("AYARLAR", save.drops) {
        nav = Some(Nav::Home);
    }
    let (ink, soft) = (ui.theme.ink, ui.theme.soft);
    let rows: [(&str, &mut bool); 3] =
        [("Ses efektleri", &mut save.sound), ("Fon müziği", &mut save.music), ("Gece görünümü", &mut save.dark)];
    for (i, (label, value)) in rows.into_iter().enumerate() {
        let y = 140.0 + 68.0 * i as f32;
        if ui.card(area(240.0, y, 440.0, 58.0), 22.0, None) {
            *value = !*value;
        }
        ui.canvas.text_left(label, vec2(48.0, y + 6.0), 18.0, ink, Weight::Bold);
        ui.switch(vec2(414.0, y), *value);
    }
    // Dil: dokundukça sıradaki dile geçer.
    let y = 140.0 + 68.0 * 3.0;
    if ui.card(area(240.0, y, 440.0, 58.0), 22.0, None) {
        let next = (i18n::current().index() + 1) % i18n::ALL.len();
        save.lang = next as u32 + 1;
    }
    ui.canvas.text_left("Dil", vec2(48.0, y + 6.0), 18.0, ink, Weight::Bold);
    let name = i18n::current().native();
    let width = ui.canvas.width_of(name, 18.0, Weight::Bold);
    ui.canvas.text_left(name, vec2(432.0 - width, y + 6.0), 18.0, ui.theme.soft, Weight::Bold);

    ui.canvas.glass(&ui.theme, vec2(240.0, 523.0), vec2(440.0, 270.0), 26.0);
    ui.canvas.spaced_center("NASIL OYNANIR?", vec2(240.0, 413.0), 15.0, 3.0, ink, Weight::Bold);
    let lines = [
        "Öndeki arabaya dokun, şehrin çevresini dönsün.",
        "Yalnızca önü açık, kendi rengindeki binayı boyar.",
        "Boyası kalan araba cebe girer.",
        "Yoldaki her arabaya da cepte yer ayrılır.",
        "Cep dolar, hiçbiri boyayamazsa kaybedersin.",
        "Cebi ne kadar boş tutarsan o kadar çok yıldız.",
        "",
        "Ek Cep: cebe bir yer daha açar.",
        "Vinç: arkada bekleyen arabayı gönderir.",
        "Yağmur: cepteki arabanın boyası şehre yağar.",
    ];
    for (i, line) in lines.into_iter().enumerate() {
        ui.canvas.text(line, vec2(240.0, 441.0 + 22.0 * i as f32), 14.5, ink, Weight::Light);
    }

    if ui.button(area(240.0, 692.0, 320.0, 50.0), "TEST RAPORUNU GÖSTER", true) {
        *note = platform::report(&save.report());
    }
    let label = if *confirm { "EMİN MİSİN? TEKRAR DOKUN" } else { "İLERLEMEYİ SIFIRLA" };
    if ui.button(area(240.0, 756.0, 320.0, 46.0), label, *confirm) {
        if *confirm {
            save.reset();
        }
        *confirm = !*confirm;
    }
    let footer = if note.is_empty() { "iPhone'da ses gelmiyorsa sessiz modu kapat." } else { *note };
    ui.canvas.text(footer, vec2(240.0, 818.0), 14.0, soft, Weight::Light);
    nav
}

pub const KOFI: &str = "https://ko-fi.com/hepyek";
pub const SURVEY: &str = "https://tally.so/r/aO9QkW";

/// Destek kartı (web dışında). `true`: kapatıldı.
pub fn support_card(ui: &mut Ui) -> bool {
    ui.canvas.round_rect(vec2(240.0, 430.0), vec2(1600.0, 2200.0), 1.0, Color::new(0.06, 0.05, 0.13, 0.82));
    let card = if ui.theme.dark { hex(0x1E1B3A) } else { hex(0xF8F7FD) };
    ui.canvas.round_rect(vec2(240.0, 430.0), vec2(420.0, 440.0), 30.0, card);
    let (ink, soft) = (ui.theme.ink, ui.theme.soft);
    draw_icon(ui.canvas, Icon::Heart, vec2(240.0, 252.0), 2.2, hex(0xF2709C));
    ui.canvas.text("Tek kişi yaptı", vec2(240.0, 308.0), 24.0, ink, Weight::Bold);
    ui.canvas.text("Tint Town'ı tek başıma, severek yaptım.", vec2(240.0, 340.0), 15.0, soft, Weight::Light);
    ui.canvas.text("Beğendiysen destek olabilir ya da", vec2(240.0, 362.0), 15.0, soft, Weight::Light);
    ui.canvas.text("fikrini söyleyebilirsin.", vec2(240.0, 384.0), 15.0, soft, Weight::Light);
    if ui.button(area(240.0, 436.0, 300.0, 52.0), "KO-FI'DE DESTEK OL", true) {
        platform::open_url(KOFI);
    }
    if ui.button(area(240.0, 500.0, 300.0, 52.0), "ANKETİ DOLDUR", false) {
        platform::open_url(SURVEY);
    }
    ui.button(area(240.0, 560.0, 140.0, 40.0), "KAPAT", false)
}
