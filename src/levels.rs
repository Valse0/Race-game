//! Bölümler: şehir resmi + otopark sıraları.
//!
//! Resimde ve sıralarda harfler renktir: P pembe, Y sarı, B mavi, G yeşil,
//! V mor, O turuncu. Sıralarda harfin yanındaki sayı arabanın boyasıdır ve
//! soldaki araba en öndedir. Her rengin toplam boyası o renkteki bina sayısına
//! eşit olmalıdır (testler denetler).
use std::collections::VecDeque;

use crate::game::{Board, Car, Game, COLUMNS};

pub const PALETTE: &str = "PYBGVO";

pub struct Level {
    pub name: &'static str,
    pub art: &'static [&'static str],
    pub queues: [&'static str; COLUMNS],
}

pub const LEVELS: [Level; 3] = [
    Level {
        name: "MODA",
        art: &[
            "BBBBBBBB",
            "BPPBBPPB",
            "PYYPPPPP",
            "PYPPPPPP",
            "BPPPPPPB",
            "BBPPPPBB",
            "BBBPPBBB",
            "BBBBBBBB",
        ],
        queues: ["P9 P10 P4", "P6 B2 Y3", "B10 B10 B10"],
    },
    Level {
        name: "BALAT",
        art: &[
            "BBBBBBBBBB",
            "BBBBBBBYYB",
            "BBPBBBBYYB",
            "BPPPBBBBBB",
            "PPPPPBBOBB",
            "BYYYBBOOOB",
            "BYOYBOOOOO",
            "BYOYBBYYYB",
            "BYOYBBYPYB",
            "GGGGGGGGGG",
        ],
        queues: ["Y4 Y6 G9 B9 Y5 G1", "Y3 O1 B9 B9 B9 B9", "O6 P4 O5 P3 P3 B5"],
    },
    Level {
        name: "GALATA",
        art: &[
            "VVVVVPPVVVVV",
            "VVVVPPPPVVVV",
            "VVVPPPPPPVYY",
            "VVVVOOOOVVYY",
            "VVVVOYYOVVVV",
            "VVVVOOOOVVVV",
            "PPVVOYYOVVVV",
            "PPPVOOOOVGGV",
            "PYPVOYYOGGGG",
            "GGGGOOOOGGGG",
            "BBBBBBBBBBBB",
            "BBYYBBBBYYBB",
        ],
        queues: [
            "G5 B8 P8 O4 Y7 P1 V8",
            "O4 P5 G8 V8 V8 V8 B8 V8",
            "P5 G1 O8 O6 Y8 B4 V8 V6",
        ],
    },
];

fn color_of(letter: char) -> u8 {
    PALETTE.find(letter).expect("bilinmeyen renk harfi") as u8
}

/// Bölümü baştan kurar.
pub fn build(index: usize) -> Game {
    let level = &LEVELS[index];
    let target = level.art.iter().flat_map(|row| row.chars()).map(color_of).collect();
    let board = Board::new(level.art.len(), target);
    let mut id = 0;
    let queues = level
        .queues
        .iter()
        .map(|column| {
            column
                .split_whitespace()
                .map(|code| {
                    let mut letters = code.chars();
                    let color = color_of(letters.next().expect("boş araba"));
                    let paint = letters.as_str().parse().expect("boya sayı olmalı");
                    id += 1;
                    Car { id, color, paint }
                })
                .collect::<VecDeque<_>>()
        })
        .collect();
    Game::new(board, queues)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Status, Tap, POCKET_SIZE};
    use crate::solver::solve;

    const DT: f32 = 1.0 / 60.0;

    fn run_lap(game: &mut Game) {
        while game.status == Status::Playing && !game.runners.is_empty() {
            game.update(DT);
        }
    }

    #[test]
    fn art_is_square() {
        for level in &LEVELS {
            assert!(level.art.iter().all(|row| row.len() == level.art.len()), "{}", level.name);
        }
    }

    #[test]
    fn paint_matches_buildings_of_each_color() {
        for (index, level) in LEVELS.iter().enumerate() {
            let game = build(index);
            for color in 0..PALETTE.len() as u8 {
                let wanted = (0..game.board.cells()).filter(|&c| game.board.color(c) == color).count();
                let paint: u32 =
                    game.queues.iter().flatten().filter(|c| c.color == color).map(|c| c.paint).sum();
                assert_eq!(wanted, paint as usize, "{}, renk {color}", level.name);
            }
        }
    }

    #[test]
    fn every_level_can_be_won_with_the_real_rules() {
        for (index, level) in LEVELS.iter().enumerate() {
            let mut game = build(index);
            let solution = solve(&game).unwrap_or_else(|| panic!("{} çözülemiyor", level.name));
            for id in solution {
                if game.status != Status::Playing {
                    break;
                }
                let tap = game.locate(id).expect("çözümdeki araba önde olmalı");
                game.tap(tap).unwrap();
                run_lap(&mut game);
            }
            assert_eq!(game.status, Status::Won, "{}", level.name);
        }
    }

    /// Düşünmeden, boyayabilen herhangi bir arabaya dokunan oyuncunun kazanma yüzdesi.
    fn careless_win_rate(index: usize) -> u32 {
        let mut seed: u64 = 12345;
        let mut below = move |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as usize
        };
        let games = 300;
        let wins = (0..games)
            .filter(|_| {
                let mut game = build(index);
                for _ in 0..300 {
                    if game.status != Status::Playing {
                        break;
                    }
                    let all: Vec<Tap> = (0..COLUMNS)
                        .map(Tap::Queue)
                        .chain((0..POCKET_SIZE).map(Tap::Pocket))
                        .filter(|&t| game.car_at(t).is_some())
                        .collect();
                    let mut taps: Vec<Tap> = all
                        .iter()
                        .copied()
                        .filter(|&t| {
                            let car = game.car_at(t).unwrap();
                            game.board.clone().lap(car.color, 1) > 0
                        })
                        .collect();
                    if taps.is_empty() {
                        taps = all.into_iter().filter(|t| matches!(t, Tap::Queue(_))).collect();
                    }
                    if taps.is_empty() {
                        break;
                    }
                    game.tap(taps[below(taps.len())]).unwrap();
                    run_lap(&mut game);
                }
                game.status == Status::Won
            })
            .count();
        (wins * 100 / games) as u32
    }

    #[test]
    fn levels_get_harder() {
        let rates: Vec<u32> = (0..LEVELS.len()).map(careless_win_rate).collect();
        println!("düşünmeden oynayanın kazanma yüzdesi: {rates:?}");
        assert!(rates[0] >= 95 && rates[1] <= 55 && rates[2] <= 25, "{rates:?}");
    }
}
