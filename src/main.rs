//! Renk Turu: uygulama döngüsü ve ekranlar arası geçiş.
mod draw;
mod platform;
mod play;
mod scene;
mod screens;
mod theme;
mod ui;

use macroquad::prelude::*;
use race_game::meta::Save;

use draw::{Canvas, HEIGHT, WIDTH};
use play::{Mode, Play};
use screens::Demo;
use theme::Theme;
use ui::Ui;

/// Bir ekrandan diğerine geçiş isteği.
#[derive(Clone, Copy)]
pub enum Nav {
    Home,
    Map { zen: bool },
    Album(Option<usize>),
    Garage(usize),
    Settings,
    Start(Mode),
}

enum Screen {
    Home,
    Map { zen: bool },
    Album { open: Option<usize> },
    Garage { tab: usize, poor_at: f32 },
    Settings { confirm: bool },
    Play(Box<Play>),
}

fn window() -> Conf {
    Conf {
        window_title: "Renk Turu".to_owned(),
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
    let mut canvas = Canvas::new();
    let mut save = platform::load().map_or_else(Save::default, |text| Save::decode(&text));
    // Son yazılan kayıt; değişince yeniden yazılır.
    let mut stored: Option<Save> = None;
    let mut screen = Screen::Home;
    let mut demo = Demo::new(0, 0.0);

    loop {
        if stored.as_ref() != Some(&save) {
            if stored.is_some() {
                platform::store(&save.encode());
            }
            platform::audio(save.sound, save.music);
            platform::theme(save.dark);
            stored = Some(save.clone());
        }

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

        let nav = match &mut screen {
            Screen::Home => {
                demo.step(&save, dt, now);
                screens::home(&mut ui, &mut save, &demo)
            }
            Screen::Map { zen } => screens::map(&mut ui, &save, *zen),
            Screen::Album { open } => screens::album(&mut ui, &save, *open),
            Screen::Garage { tab, poor_at } => screens::garage(&mut ui, &mut save, *tab, poor_at),
            Screen::Settings { confirm } => screens::settings(&mut ui, &mut save, confirm),
            Screen::Play(play) => play.frame(&mut ui, &mut save, dt),
        };

        if let Some(nav) = nav {
            screen = match nav {
                Nav::Home => {
                    demo = Demo::new(0, now);
                    Screen::Home
                }
                Nav::Map { zen } => Screen::Map { zen },
                Nav::Album(open) => Screen::Album { open },
                Nav::Garage(tab) => Screen::Garage { tab, poor_at: f32::NEG_INFINITY },
                Nav::Settings => Screen::Settings { confirm: false },
                Nav::Start(mode) => Screen::Play(Box::new(Play::new(mode, now))),
            };
        }
        next_frame().await
    }
}
