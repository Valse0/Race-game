//! Tint Town: uygulama döngüsü ve ekranlar arası geçiş.
mod ads;
#[cfg(target_os = "android")]
mod audio;
mod draw;
mod platform;
mod play;
mod scene;
mod shaped;
mod screens;
mod shop;
mod theme;
mod ui;

use macroquad::prelude::*;
use race_game::meta::Save;

use ads::{Ad, Outcome, Purpose};
use draw::{Canvas, HEIGHT, WIDTH};
use play::{Mode, Play};
use screens::{Demo, Toast, PAGE};
use theme::Theme;
use ui::Ui;

/// Bir ekrandan diğerine geçiş isteği.
#[derive(Clone, Copy)]
pub enum Nav {
    Home,
    Map { zen: bool },
    Album(Option<usize>),
    Shop(usize),
    Settings,
    /// Kalp: destek kartı.
    Support,
    Start(Mode),
    /// Ekranı değiştirmeden test reklamı açar.
    Ad(Purpose),
}

enum Screen {
    Home,
    Map { zen: bool },
    Album { open: Option<usize> },
    Shop { scroll: shop::Scroll, toast: Toast },
    Settings { confirm: bool, note: &'static str },
    Play(Box<Play>),
}

fn window() -> Conf {
    Conf {
        window_title: "Tint Town".to_owned(),
        window_width: WIDTH as i32,
        window_height: HEIGHT as i32,
        high_dpi: true,
        // Bazı Android cihazlar kenar yumuşatmalı yüzey açamıyor.
        sample_count: if cfg!(target_os = "android") { 1 } else { 4 },
        ..Default::default()
    }
}

#[macroquad::main(window)]
async fn main() {
    #[cfg(target_os = "android")]
    audio::init().await;

    let mut canvas = Canvas::new();
    let mut save = platform::load().map_or_else(Save::default, |text| Save::decode(&text));
    // Son yazılan kayıt; değişince yeniden yazılır.
    let mut stored: Option<Save> = None;
    let mut screen = Screen::Home;
    let mut demo = Demo::new(0, 0.0);
    // Harita ve albümün açık sayfası.
    let mut page = 0;
    let mut ad: Option<Ad> = None;
    let mut support = false;
    let system_lang = race_game::i18n::detect(&platform::locale());

    loop {
        if stored.as_ref() != Some(&save) {
            if stored.is_some() {
                platform::store(&save.encode());
            }
            platform::audio(save.sound, save.music);
            platform::theme(save.dark);
            platform::pack(save.pack);
            stored = Some(save.clone());
        }

        race_game::i18n::set(match save.lang {
            0 => system_lang,
            n => race_game::i18n::Lang::from_index(n as usize - 1),
        });
        canvas.fit();
        let now = get_time() as f32;
        // Sekme arka plandayken biriken süre arabaları sıçratmasın.
        let dt = get_frame_time().min(1.0 / 20.0);
        let pointer = canvas.pointer();
        let mut ui = Ui {
            canvas: &canvas,
            theme: Theme::new(save.dark, save.road),
            tap: is_mouse_button_pressed(MouseButton::Left).then_some(pointer),
            held: is_mouse_button_down(MouseButton::Left).then_some(pointer),
            now,
        };
        let warmth = match &screen {
            Screen::Home => demo.fx.day,
            Screen::Play(play) => play.fx.day,
            _ => 0.0,
        };
        scene::draw_background(&canvas, &ui.theme, now, warmth);
        // Reklam açıkken alttaki ekran dokunuş almaz.
        let held_back = if ad.is_some() || support { (ui.tap.take(), ui.held.take()) } else { (None, None) };

        let nav = match &mut screen {
            Screen::Home => {
                demo.step(&save, dt, now);
                screens::home(&mut ui, &mut save, &demo)
            }
            Screen::Map { zen } => screens::map(&mut ui, &save, *zen, &mut page),
            Screen::Album { open } => screens::album(&mut ui, &save, *open, &mut page),
            Screen::Shop { scroll, toast } => shop::shop(&mut ui, &mut save, scroll, toast),
            Screen::Settings { confirm, note } => screens::settings(&mut ui, &mut save, confirm, note),
            Screen::Play(play) => play.frame(&mut ui, &mut save, dt),
        };

        let mut opened = None;
        if let Some(current) = &ad {
            (ui.tap, ui.held) = held_back;
            if let Some(outcome) = current.frame(&mut ui) {
                if matches!(outcome, Outcome::Watched) {
                    save.ads_watched += 1;
                    match (current.purpose, &mut screen) {
                        (Purpose::Shop, _) => {
                            save.reward_shop_ad(platform::today());
                            platform::sound(platform::Sfx::Coin, 0);
                        }
                        (purpose, Screen::Play(play)) => play.ad_done(purpose, &mut save, now),
                        _ => {}
                    }
                }
                ad = None;
            }
        } else if let Some(Nav::Ad(purpose)) = nav {
            opened = Some(Ad::new(purpose, now));
        }
        if support {
            (ui.tap, ui.held) = held_back;
            if screens::support_card(&mut ui) {
                support = false;
            }
        } else if matches!(nav, Some(Nav::Support)) && ad.is_none() {
            support = !platform::support();
        }
        let nav = nav.filter(|n| !matches!(n, Nav::Ad(_) | Nav::Support) && ad.is_none() && opened.is_none() && !support);
        ad = ad.or(opened);

        platform::engine(match &screen {
            Screen::Play(play) if ad.is_none() => play.cars_on_road(),
            _ => 0,
        });

        if let Some(nav) = nav {
            screen = match nav {
                Nav::Home => {
                    demo = Demo::new(0, now);
                    Screen::Home
                }
                Nav::Map { zen } => {
                    page = save.next_level() / PAGE;
                    Screen::Map { zen }
                }
                Nav::Album(open) => {
                    // Kartpostaldan dönünce aynı sayfada kal.
                    if open.is_none() && !matches!(screen, Screen::Album { .. }) {
                        page = 0;
                    }
                    Screen::Album { open }
                }
                Nav::Shop(tab) => Screen::Shop { scroll: shop::Scroll::new(tab), toast: Toast::default() },
                Nav::Settings => Screen::Settings { confirm: false, note: "" },
                Nav::Ad(_) | Nav::Support => screen,
                Nav::Start(mode) => Screen::Play(Box::new(Play::new(mode, now))),
            };
        }
        next_frame().await
    }
}
