//! Oyun ekranı: dokunuşlar, jokerler, sesler ve bölüm sonu.
use macroquad::prelude::*;
use race_game::i18n::{t, tf};
use race_game::game::{Event, Game, Refusal, Rules, Status, Tap};
use race_game::generator;
use race_game::levels::{self, COUNT, LEVELS};
use race_game::meta::{Joker, Reward, Save, REVIVE_PRICE};
use race_game::solver::best_tap;

use crate::ads::Purpose;
use crate::draw::{fade, hex, mix, Weight};
use crate::platform::{self, Sfx};
use crate::scene::*;
use crate::theme::{GOLD, ROSE};
use crate::ui::{area, badge, draw_icon, Icon, Ui};
use crate::Nav;

#[derive(Clone, Copy)]
pub enum Mode {
    Journey(usize),
    Zen(usize),
    Daily(u32),
    /// Trafik Saati: peş peşe çiniler.
    Rush { seed: u64, round: u32 },
}

const RUSH_TIME: f32 = 80.0;
const RUSH_BONUS: f32 = 24.0;
const JOKER_Y: f32 = 826.0;
const JOKER_X: [f32; 3] = [92.0, 240.0, 388.0];

pub struct Play {
    mode: Mode,
    game: Game,
    pub fx: Fx,
    message: (String, f32),
    /// Oyunun bittiği an.
    ended: Option<f32>,
    reward: Option<Reward>,
    /// Hedef seçmeyi bekleyen joker.
    armed: Option<Joker>,
    taps: u32,
    parked_before: bool,
    /// İlk bölümde parlatılan dokunuş. `None`: henüz hesaplanmadı.
    hint: Option<Option<Tap>>,
    /// Art arda boyama melodisi.
    note: u32,
    note_at: f32,
    /// Trafik Saati: kalan süre ve biten çini sayısı.
    clock: f32,
    finished: u32,
    /// Bu deneme istatistiğe yazıldı mı?
    counted: bool,
    /// Ödül reklamla ikiye katlandı mı?
    doubled: bool,
}

fn build(mode: Mode) -> Game {
    match mode {
        Mode::Journey(level) => levels::build(level),
        Mode::Zen(level) => levels::build(level).with_rules(Rules::ZEN),
        Mode::Daily(day) => generator::daily(day),
        Mode::Rush { seed, round } => generator::rush(seed, round),
    }
}

impl Play {
    pub fn new(mode: Mode, now: f32) -> Self {
        let game = build(mode);
        let fx = Fx::new(&game);
        let message = match mode {
            Mode::Journey(0) => ("Öndeki bir arabaya dokun", f32::MAX),
            Mode::Journey(1) => ("Sıkışırsan alttaki jokerleri dene", now + 4.0),
            Mode::Journey(2) => ("Yoldaki her arabaya cepte yer ayrılır", now + 6.0),
            Mode::Zen(_) => ("Acele yok. Cep dolarsa araba sıraya döner.", now + 4.0),
            Mode::Rush { round: 0, .. } => ("Süre dolmadan çinileri boya!", now + 3.0),
            _ => ("", 0.0),
        };
        Play {
            mode,
            game,
            fx,
            message: (message.0.to_owned(), message.1),
            ended: None,
            reward: None,
            armed: None,
            taps: 0,
            parked_before: false,
            hint: None,
            note: 0,
            note_at: 0.0,
            clock: RUSH_TIME,
            finished: 0,
            counted: false,
            doubled: false,
        }
    }

    /// Motor uğultusu için yoldaki araba sayısı.
    pub fn cars_on_road(&self) -> usize {
        if self.game.status == Status::Playing && !self.timed_out() {
            self.game.runners.len()
        } else {
            0
        }
    }

    /// Test reklamı sonuna kadar izlendi.
    pub fn ad_done(&mut self, purpose: Purpose, save: &mut Save, now: f32) {
        match purpose {
            Purpose::Revive => {
                if self.game.revive() {
                    platform::sound(Sfx::Joker, 0);
                    self.ended = None;
                    self.say("Yer açıldı, yoldakiler sıraya döndü", now + 2.5);
                }
            }
            Purpose::Double => {
                if let Some(reward) = self.reward.as_ref().filter(|_| !self.doubled) {
                    save.drops += reward.drops;
                    self.doubled = true;
                    platform::sound(Sfx::Coin, 0);
                }
            }
            Purpose::Shop => {}
        }
    }

    fn no_room(&mut self, now: f32) {
        let text = if self.game.runners.is_empty() {
            "Cep dolu: cepteki bir arabayı gönder"
        } else {
            "Cepte yer yok: yoldakiler dönsün"
        };
        self.refuse(text, now);
    }

    fn say(&mut self, text: impl Into<String>, until: f32) {
        self.message = (text.into(), until);
    }

    fn rush(&self) -> bool {
        matches!(self.mode, Mode::Rush { .. })
    }

    fn zen(&self) -> bool {
        matches!(self.mode, Mode::Zen(_))
    }

    /// Süre doldu mu (yalnızca Trafik Saati).
    fn timed_out(&self) -> bool {
        self.rush() && self.clock <= 0.0
    }

    /// Sıralar boşaldı, geriye yalnızca cepte bekleyenler kaldı.
    fn only_pocket_left(&self) -> bool {
        self.game.status == Status::Playing
            && !self.timed_out()
            && self.game.runners.is_empty()
            && !self.game.pocket.is_empty()
            && self.game.queues.iter().all(|queue| queue.is_empty())
    }

    /// Bölüm sonu paneli açık mı?
    fn panel_open(&self, now: f32) -> bool {
        let wait = match self.game.status {
            Status::Won if self.rush() => return false,
            Status::Won => 1.9,
            _ => 0.6,
        };
        self.ended.is_some_and(|at| now - at > wait)
    }

    fn refuse(&mut self, text: &str, now: f32) {
        platform::sound(Sfx::Refuse, 0);
        self.say(text, now + 2.0);
    }

    fn launched(&mut self, now: f32) {
        platform::sound(Sfx::Launch, 0);
        self.taps += 1;
        self.hint = None;
        if matches!(self.mode, Mode::Journey(0)) && self.taps == 1 {
            self.say("Yalnızca önü açık, kendi rengini boyar", now + 4.0);
        }
    }

    /// Otoparka ya da cebe dokunuş.
    fn touch_dock(&mut self, p: Vec2, save: &mut Save, now: f32) {
        let capacity = self.game.capacity;
        match self.armed {
            Some(Joker::Crane) => {
                let Some((column, depth)) = queue_at(p) else { return };
                match self.game.crane(column, depth) {
                    Ok(car) => {
                        save.use_joker(Joker::Crane);
                        self.armed = None;
                        self.fx.launch(car, queue_center(column, depth), now);
                        platform::sound(Sfx::Joker, 0);
                        self.launched(now);
                    }
                    Err(Refusal::LoopFull) => self.refuse("Döngü dolu, bir araba çıksın", now),
                    Err(Refusal::NoRoom) => self.no_room(now),
                    Err(Refusal::Nothing) => {}
                }
            }
            Some(Joker::Rain) => {
                let Some(Tap::Pocket(index)) = tap_at(p, capacity) else { return };
                let from = pocket_center(index, capacity);
                if let Ok((car, cells)) = self.game.rain(index) {
                    save.use_joker(Joker::Rain);
                    self.armed = None;
                    self.fx.rain(self.game.board.size, car, from, &cells, now);
                    platform::sound(Sfx::Joker, 0);
                    self.say("", 0.0);
                }
            }
            _ => {
                let Some(tap) = tap_at(p, capacity) else { return };
                match self.game.tap(tap) {
                    Ok(car) => {
                        self.fx.launch(car, tap_center(tap, capacity), now);
                        self.launched(now);
                    }
                    Err(Refusal::LoopFull) => self.refuse("Döngü dolu, bir araba çıksın", now),
                    Err(Refusal::NoRoom) => self.no_room(now),
                    Err(Refusal::Nothing) => {}
                }
            }
        }
    }

    fn use_joker(&mut self, joker: Joker, save: &mut Save, now: f32) {
        if self.armed == Some(joker) {
            self.armed = None;
            self.say("", 0.0);
            return;
        }
        if save.jokers[joker as usize] == 0 {
            if save.buy_joker(joker) {
                platform::sound(Sfx::Coin, 0);
                self.say(tf("{} alındı. Kullanmak için tekrar dokun", &[&joker.name()]), now + 3.0);
            } else {
                self.refuse("Yeterli damlan yok", now);
            }
            return;
        }
        match joker {
            Joker::Slot => {
                if self.game.add_slot() {
                    save.use_joker(joker);
                    platform::sound(Sfx::Joker, 0);
                    self.say("Cebe bir yer eklendi", now + 2.0);
                } else {
                    self.refuse("Bu oyunda ek cep zaten açık", now);
                }
            }
            Joker::Crane => {
                self.armed = Some(joker);
                self.say("Sıradaki herhangi bir arabaya dokun", f32::MAX);
            }
            Joker::Rain => {
                if self.game.pocket.is_empty() {
                    self.refuse("Yağmur, cepte araba varken kullanılır", now);
                } else {
                    self.armed = Some(joker);
                    self.say("Cepteki bir arabaya dokun", f32::MAX);
                }
            }
        }
    }

    fn step(&mut self, save: &mut Save, dt: f32, now: f32) {
        if let (Mode::Journey(level), false, true) = (self.mode, self.counted, self.taps > 0) {
            save.plays[level] += 1;
            self.counted = true;
        }
        if self.rush() && self.game.status == Status::Playing && self.ended.is_none() {
            self.clock -= dt;
            if self.clock <= 0.0 {
                self.clock = 0.0;
                self.ended = Some(now);
                self.armed = None;
                platform::sound(Sfx::Lose, 0);
            }
        }
        let events = if self.timed_out() { Vec::new() } else { self.game.update(dt) };
        self.fx.handle(&self.game, &events, now);
        for event in events {
            match event {
                Event::Painted { .. } => {
                    if now - self.note_at > 0.06 {
                        if now - self.note_at > 0.9 {
                            self.note = 0;
                        }
                        platform::sound(Sfx::Paint, self.note);
                        self.note += 1;
                        self.note_at = now;
                    }
                }
                Event::Spent { .. } => platform::sound(Sfx::Spent, 0),
                Event::Parked { idle, .. } => {
                    let nearly_full = !self.zen() && self.game.pocket.len() + 1 >= self.game.capacity;
                    platform::sound(if nearly_full { Sfx::Warn } else { Sfx::Park }, 0);
                    if !self.parked_before && matches!(self.mode, Mode::Journey(0 | 1)) {
                        self.say("Boyası kalan cepte bekler: tekrar dokun", now + 3.5);
                    } else if idle {
                        self.say("O rengin önü henüz kapalı", now + 2.0);
                    }
                    self.parked_before = true;
                }
                Event::Requeued { .. } => {
                    platform::sound(Sfx::Park, 0);
                    self.say("Cep dolu: araba sıraya döndü", now + 2.0);
                }
                Event::Won => {
                    platform::sound(Sfx::Win, 0);
                    self.armed = None;
                    self.reward = match self.mode {
                        Mode::Journey(level) => {
                            save.wins[level] += 1;
                            Some(save.record_level(level, self.game.stars()))
                        }
                        Mode::Daily(day) => {
                            Some(Reward { drops: save.record_daily(day), new_postcard: false, gift: 0 })
                        }
                        Mode::Rush { .. } => {
                            self.finished += 1;
                            let drops = save.record_rush(self.finished);
                            self.say(tf("+{} saniye", &[&format!("{RUSH_BONUS:.0}")]), now + 1.6);
                            Some(Reward { drops, new_postcard: false, gift: 0 })
                        }
                        Mode::Zen(_) => None,
                    };
                }
                Event::Lost => {
                    platform::sound(Sfx::Lose, 0);
                    self.armed = None;
                }
            }
        }
        self.fx.update(&self.game, dt, now);
        if self.game.status != Status::Playing && self.ended.is_none() {
            self.ended = Some(now);
        }
        // Trafik Saati'nde kutlamadan sonra sıradaki çini.
        if let (Mode::Rush { seed, round }, Status::Won, Some(at)) = (self.mode, self.game.status, self.ended) {
            if now - at > 1.7 {
                self.mode = Mode::Rush { seed, round: round + 1 };
                self.game = build(self.mode);
                self.fx = Fx::new(&self.game);
                self.ended = None;
                self.reward = None;
                self.clock += RUSH_BONUS;
            }
        }
        if matches!(self.mode, Mode::Journey(0)) && self.taps < 4 && self.game.runners.is_empty() {
            if self.hint.is_none() && self.game.status == Status::Playing {
                self.hint = Some(best_tap(&self.game));
            }
        }
    }

    fn title(&self) -> String {
        match self.mode {
            Mode::Journey(level) | Mode::Zen(level) => LEVELS[level].name.to_owned(),
            Mode::Daily(_) => "GÜNÜN ÇİNİSİ".to_owned(),
            Mode::Rush { round, .. } => tf("ÇİNİ {}", &[&(round + 1)]),
        }
    }

    fn draw_hud(&mut self, ui: &mut Ui, save: &Save, now: f32) -> Option<Nav> {
        let mut nav = None;
        if ui.icon_button(vec2(40.0, 52.0), Icon::Back) {
            nav = Some(match self.mode {
                Mode::Journey(_) => Nav::Map { zen: false },
                Mode::Zen(_) => Nav::Map { zen: true },
                _ => Nav::Home,
            });
        }
        let (ink, soft) = (ui.theme.ink, ui.theme.soft);
        let title = self.title();
        let wide = ui.canvas.spaced_width(&title, 26.0, 3.0, Weight::Light);
        let size = 26.0 * (232.0 / wide).min(1.0);
        ui.canvas.spaced(&title, vec2(78.0, 52.0), size, 3.0, ink, Weight::Light);

        let progress = 1.0 - self.game.board.left() as f32 / self.game.board.cells() as f32;
        let (x, y, w) = (78.0, 69.0, 196.0);
        ui.canvas.round_rect(vec2(x + w / 2.0, y), vec2(w, 8.0), 4.0, fade(soft, 0.28));
        if progress > 0.0 {
            let fill = (w * progress).max(8.0);
            let color = ui.theme.road(0.5);
            ui.canvas.shade_rect(vec2(x + fill / 2.0, y), vec2(fill, 8.0), 4.0, mix(color, WHITE, 0.35), color);
        }
        let percent = tf("%{}", &[&((progress * 100.0).floor() as u32)]);
        ui.canvas.text_left(&percent, vec2(x + w + 8.0, y + 5.0), 14.0, soft, Weight::Bold);

        if self.rush() {
            let urgent = self.clock < 15.0;
            let color = if urgent { mix(ink, ROSE, 0.6 + 0.4 * (now * 8.0).sin()) } else { ink };
            ui.canvas.glass(&ui.theme, vec2(416.0, 52.0), vec2(96.0, 46.0), 23.0);
            let seconds = self.clock.ceil() as u32;
            let text = format!("{}:{:02}", seconds / 60, seconds % 60);
            ui.canvas.text(&text, vec2(416.0, 60.0), 24.0, color, Weight::Bold);
        } else {
            ui.drops(vec2(362.0, 52.0), save.drops);
            if ui.icon_button(vec2(440.0, 52.0), Icon::Restart) {
                nav = Some(Nav::Start(self.mode));
            }
        }
        nav
    }

    fn draw_jokers(&mut self, ui: &mut Ui, save: &mut Save, now: f32) {
        if self.zen() {
            return;
        }
        for (joker, x) in Joker::ALL.into_iter().zip(JOKER_X) {
            let armed = self.armed == Some(joker);
            let tint = armed.then_some(hex(0xF7C443));
            let clicked = ui.card(area(x, JOKER_Y, 138.0, 54.0), 18.0, tint);
            let icon = [Icon::Slot, Icon::Crane, Icon::Rain][joker as usize];
            draw_icon(ui.canvas, icon, vec2(x - 45.0, JOKER_Y), 1.05, ui.theme.ink);
            ui.canvas.text_left(joker.name(), vec2(x - 25.0, JOKER_Y + 5.0), 14.0, ui.theme.ink, Weight::Bold);
            let count = save.jokers[joker as usize];
            let corner = vec2(x + 56.0, JOKER_Y - 22.0);
            if count > 0 {
                badge(ui.canvas, corner, &count.to_string(), ui.theme.solid().0, ui.theme.solid().1);
            } else {
                badge(ui.canvas, corner - vec2(6.0, 0.0), &format!("{}", joker.price()), hex(0x4FA8F5), WHITE);
            }
            if clicked && self.game.status == Status::Playing && !self.timed_out() {
                self.use_joker(joker, save, now);
            }
        }
    }

    fn draw_end(&mut self, ui: &mut Ui, save: &mut Save, now: f32) -> Option<Nav> {
        let won = self.game.status == Status::Won;
        let since = now - self.ended.unwrap_or(now);
        let card = if ui.theme.dark { hex(0x1E1B3A) } else { hex(0xF8F7FD) };
        ui.canvas.soft_shadow(vec2(240.0, 706.0), vec2(452.0, 296.0), 30.0, 40.0, vec2(0.0, 4.0), ui.theme.shadow);
        ui.canvas.round_rect(vec2(240.0, 706.0), vec2(452.0, 296.0), 30.0, fade(card, 0.9));
        ui.canvas.pane(&ui.theme, vec2(240.0, 706.0), vec2(452.0, 296.0), 30.0, None);
        let (ink, soft) = (ui.theme.ink, ui.theme.soft);

        let title = match (won, self.mode) {
            (true, Mode::Zen(_)) => "NE GÜZEL OLDU",
            (true, Mode::Daily(_)) => "ÇİNİ TAMAM",
            (true, _) => "ŞEHİR UYANDI",
            (false, Mode::Rush { .. }) if self.timed_out() => "SÜRE DOLDU",
            _ => "CEP DOLDU",
        };
        let title_y = if won { 600.0 } else { 592.0 };
        ui.canvas.spaced_center(title, vec2(240.0, title_y), 28.0, 4.0, ink, Weight::Light);

        if won && !self.zen() {
            for i in 0..3 {
                let earned = i < self.game.stars() && since > 2.0 + 0.18 * i as f32;
                let color = if earned { GOLD } else { fade(soft, 0.28) };
                let lift = if i == 1 { 7.0 } else { 0.0 };
                draw_star(ui.canvas, vec2(192.0 + 48.0 * i as f32, 646.0 - lift), 21.0, color);
            }
        }
        let note = match (won, self.mode, &self.reward) {
            (true, Mode::Journey(level), Some(r)) if r.new_postcard => {
                tf("\"{}\" kartpostalı albümüne eklendi", &[&t(LEVELS[level].title)])
            }
            (true, Mode::Zen(level), _) => LEVELS[level].note.to_owned(),
            (true, Mode::Daily(day), Some(r)) if r.drops > 0 => tf("{} günlük seri", &[&save.streak(day)]),
            (true, Mode::Daily(_), _) => "Bugünün ödülünü zaten aldın".to_owned(),
            (true, _, _) => tf("Cepte en çok {} araba bekledi", &[&self.game.peak_pocket]),
            (false, Mode::Rush { .. }, _) => tf("{} çini · rekor {}", &[&self.finished, &save.rush_best]),
            _ => "Cep doldu ve hiçbiri boyayamıyor.".to_owned(),
        };
        let note_y = match (won, self.zen()) {
            (true, false) => 688.0,
            (true, true) => 650.0,
            (false, _) => 634.0,
        };
        ui.canvas.text(&note, vec2(240.0, note_y), 15.0, soft, Weight::Light);

        if let Some(reward) = self.reward.as_ref().filter(|r| won && r.drops > 0) {
            let total = reward.drops * if self.doubled { 2 } else { 1 };
            let shown = (total as f32 * ((since - 2.0) / 0.7).clamp(0.0, 1.0)).round() as u32;
            let mut text = tf("+{} damla", &[&shown]);
            if reward.gift > 0 {
                text += &tf(" · +{} armağan", &[&reward.gift]);
            }
            // Ödülün yanında: reklam izleyip ikiye katlama.
            let offer = !self.doubled;
            let middle = if offer { 160.0 } else { 240.0 };
            let width = ui.canvas.width_of(&text, 18.0, Weight::Bold);
            let size = 18.0 * (210.0 / width).min(1.0);
            let width = width.min(210.0);
            draw_icon(ui.canvas, Icon::Drop, vec2(middle - width / 2.0 - 8.0, 712.0), 0.9, hex(0x4FA8F5));
            ui.canvas.text_left(&text, vec2(middle - width / 2.0 + 6.0, 718.0), size, ink, Weight::Bold);
            if offer {
                let at = area(354.0, 712.0, 178.0, 38.0);
                ui.canvas.pane(&ui.theme, at.0, at.1, 19.0, Some(hex(0xF7C443)));
                ui.canvas.text(if crate::ads::test_ads() { "2× İÇİN TEST REKLAMI" } else { "2× İÇİN REKLAM İZLE" }, at.0 + vec2(0.0, 5.0), 13.0, ink, Weight::Bold);
                if ui.hit(at) {
                    return Some(Nav::Ad(Purpose::Double));
                }
            }
        }

        let top = area(240.0, 758.0, 280.0, 52.0);
        let left = area(166.0, 820.0, 136.0, 44.0);
        let right = area(314.0, 820.0, 136.0, 44.0);
        let again = Nav::Start(match self.mode {
            Mode::Rush { seed, .. } => Mode::Rush { seed: seed.wrapping_add(1), round: 0 },
            mode => mode,
        });
        let menu = match self.mode {
            Mode::Journey(_) => Nav::Map { zen: false },
            Mode::Zen(_) => Nav::Map { zen: true },
            _ => Nav::Home,
        };

        if won {
            let (label, next) = match self.mode {
                Mode::Journey(level) if level + 1 < COUNT => {
                    ("SONRAKİ BÖLÜM", Nav::Start(Mode::Journey(level + 1)))
                }
                Mode::Journey(_) => ("ALBÜMÜ AÇ", Nav::Album(None)),
                Mode::Zen(_) => ("BAŞKA RESİM", Nav::Map { zen: true }),
                _ => ("ANA MENÜ", Nav::Home),
            };
            if ui.button(top, label, true) {
                return Some(next);
            }
            // Ana düğme zaten menüye götürüyorsa ikinci bir menü düğmesi koyma.
            let only_again = matches!(self.mode, Mode::Daily(_) | Mode::Zen(_));
            let repeat = if only_again { area(240.0, 820.0, 136.0, 44.0) } else { left };
            if ui.button(repeat, "TEKRAR", false) {
                return Some(again);
            }
            if !only_again && ui.button(right, "MENÜ", false) {
                return Some(menu);
            }
            return None;
        }

        if !self.rush() && !self.game.revived {
            let affordable = save.drops >= REVIVE_PRICE;
            ui.canvas.text("Cebe bir yer açıp devam edebilirsin:", vec2(240.0, 660.0), 14.0, soft, Weight::Light);
            if ui.button(area(240.0, 696.0, 280.0, 46.0), if crate::ads::test_ads() { "TEST REKLAMI İZLE" } else { "REKLAM İZLE" }, false) {
                return Some(Nav::Ad(Purpose::Revive));
            }
            let label = tf("DEVAM ET · {} DAMLA", &[&REVIVE_PRICE]);
            if ui.button(top, &label, affordable) && save.spend(REVIVE_PRICE) && self.game.revive() {
                platform::sound(Sfx::Joker, 0);
                self.ended = None;
                self.say("Yer açıldı, yoldakiler sıraya döndü", now + 2.5);
                return None;
            }
        } else if ui.button(top, "TEKRAR DENE", true) {
            return Some(again);
        }
        if !self.rush() && !self.game.revived {
            if ui.button(left, "TEKRAR", false) {
                return Some(again);
            }
            if ui.button(right, "MENÜ", false) {
                return Some(menu);
            }
        } else if ui.button(area(240.0, 820.0, 136.0, 44.0), "MENÜ", false) {
            return Some(menu);
        }
        None
    }

    pub fn frame(&mut self, ui: &mut Ui, save: &mut Save, dt: f32) -> Option<Nav> {
        let now = ui.now;
        let panel = self.panel_open(now);
        // Panel açıkken alttaki hiçbir şey dokunuş almaz.
        let held_back = if panel { ui.tap.take() } else { None };

        if let Some(p) = ui.tap {
            if self.game.status == Status::Playing && !self.timed_out() && p.y > 560.0 && p.y < 796.0 {
                self.touch_dock(p, save, now);
                ui.tap = None;
            }
        }
        self.step(save, dt, now);

        let skin = save.car;
        draw_road(ui.canvas, &ui.theme);
        draw_city(ui.canvas, &ui.theme, &self.game, &self.fx, now);
        let marks = Marks {
            hint: self.hint.flatten(),
            crane: self.armed == Some(Joker::Crane),
            rain: self.armed == Some(Joker::Rain),
        };
        draw_dock(ui.canvas, &ui.theme, skin, &self.game, &self.fx, now, marks);
        draw_traffic(ui.canvas, skin, &self.game, &self.fx, now);
        let mut nav = self.draw_hud(ui, save, now);
        self.draw_jokers(ui, save, now);
        if now < self.message.1 && self.ended.is_none() && !self.message.0.is_empty() {
            ui.canvas.text(&self.message.0, vec2(240.0, MESSAGE_Y), 16.0, ui.theme.ink, Weight::Light);
        } else if self.rush() && self.game.status == Status::Won && now < self.message.1 {
            ui.canvas.text(&self.message.0, vec2(240.0, MESSAGE_Y), 20.0, ui.theme.ink, Weight::Bold);
        } else if self.only_pocket_left() {
            ui.canvas.text("Sıra bitti: cepteki arabalara dokun", vec2(240.0, MESSAGE_Y), 16.0, ui.theme.ink, Weight::Light);
        }
        if let (Some(won), false) = (self.fx.won_at, self.rush()) {
            draw_confetti(ui.canvas, now - won);
        }
        if self.panel_open(now) {
            ui.tap = held_back;
            nav = self.draw_end(ui, save, now).or(nav);
        }
        nav
    }
}
