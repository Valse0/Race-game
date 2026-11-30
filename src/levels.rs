//! Bölümler: şehir resmi + otopark sıraları.
//!
//! Resimde ve sıralarda harfler renktir: P pembe, Y sarı, B mavi, G yeşil,
//! V mor, O turuncu. Sıralarda harfin yanındaki sayı arabanın boyasıdır ve
//! soldaki araba en öndedir. Her rengin toplam boyası o renkteki bina sayısına
//! eşit olmalıdır (testler denetler).
use crate::game::{Board, Game, COLUMNS};
use crate::generator::queues_from;

pub const PALETTE: &str = "PYBGVO";

pub struct Level {
    /// Semt adı.
    pub name: &'static str,
    /// Şehirde beliren resmin adı.
    pub title: &'static str,
    /// Kartpostalın arkasındaki not.
    pub note: &'static str,
    pub art: &'static [&'static str],
    pub queues: [&'static str; COLUMNS],
}

pub const COUNT: usize = 15;

pub const LEVELS: [Level; COUNT] = [
    Level {
        name: "MODA",
        title: "Kalp",
        note: "Moda sahilinde bir yürüyüş.",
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
        queues: [
            "P9 P10 P4",
            "P6 B2 Y3",
            "B10 B10 B10",
        ],
    },
    Level {
        name: "EMİRGAN",
        title: "Lale",
        note: "Nisanda Emirgan laleleri.",
        art: &[
            "BBBBBBBB",
            "BPBPPBPB",
            "BPPPPPPB",
            "BPPPPPPB",
            "BBPPPPBB",
            "BBBGGBBB",
            "BGBGGBGB",
            "BGGGGGGB",
        ],
        queues: [
            "B10 P3 B4 B10 G6",
            "P7 G5 B6",
            "G1 B2 P10",
        ],
    },
    Level {
        name: "KADIKÖY",
        title: "Dondurma",
        note: "Kadıköy'de bir yaz akşamı.",
        art: &[
            "VVPPPPVV",
            "VPPPPPPV",
            "VPYYPPPV",
            "VGGGGGGV",
            "VGGGGGGV",
            "VVOYOOVV",
            "VVOOYOVV",
            "VVVOOVVV",
        ],
        queues: [
            "O6 O2 Y4",
            "G10 P8 P6 V6",
            "G2 V10 V10",
        ],
    },
    Level {
        name: "BALAT",
        title: "Renkli Evler",
        note: "Balat'ın yan yana evleri.",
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
        queues: [
            "Y4 Y6 G9 B9 Y5 G1",
            "Y3 O1 B9 B9 B9 B9",
            "O6 P4 O5 P3 P3 B5",
        ],
    },
    Level {
        name: "KARAKÖY",
        title: "Simit",
        note: "Sabahın ilk susamlı simidi.",
        art: &[
            "BBBBBBBBBB",
            "BBBOOOOBBB",
            "BBOOYOOOBB",
            "BOOYBBOYOB",
            "BOOBBBBOOB",
            "BOOBBBBYOB",
            "BOYOBBOOOB",
            "BBOOOYOOBB",
            "BBBOOOOBBB",
            "BBBBBBBBBB",
        ],
        queues: [
            "Y4 B4 O4 B6",
            "O9 Y2 B10 O4 B10 B6 B10 B9",
            "B5 O5 O5 O7",
        ],
    },
    Level {
        name: "EMİNÖNÜ",
        title: "Balık",
        note: "Eminönü'nde balık ekmek.",
        art: &[
            "BBBBBBBBBB",
            "BBBBBBBBBB",
            "BBBOOOBBBO",
            "BOOOOOOBOO",
            "OOVOOYOOOO",
            "OOOOOYOOOO",
            "BOOOOOOBOO",
            "BBBOOOBBBO",
            "GBBBBBBBGB",
            "GGBGBBGGGG",
        ],
        queues: [
            "O9 G1 B1",
            "O10 O8 O7",
            "Y2 O4 O3 G8 B6 B10 B10 B10 V1 B10",
        ],
    },
    Level {
        name: "BEŞİKTAŞ",
        title: "Vapur",
        note: "Beşiktaş'tan karşıya vapur.",
        art: &[
            "PPPPPPPPPP",
            "PPPPVVPPPP",
            "PPPPOOPPPP",
            "PPPPOOPPPP",
            "PPYYYYYYPP",
            "PPYGYGYGPP",
            "VVVVVVVVVV",
            "BVVVVVVVVB",
            "BBBBBBBBBB",
            "BBGBBBBGBB",
        ],
        queues: [
            "V10 V5 O4 P10 P5 B10",
            "G5 V5 Y5 P10",
            "Y4 P7 P10 B10",
        ],
    },
    Level {
        name: "CİHANGİR",
        title: "Kedi",
        note: "Cihangir'in gerçek sahibi.",
        art: &[
            "VVVVVVVVVV",
            "VOVVVVOVVV",
            "VOOVVOOVVV",
            "VOOOOOOVVV",
            "VOGOOGOVOV",
            "VOOOPOOVOV",
            "VVOOOOVVOV",
            "VVOYYOVOOV",
            "VOOYYOOOVV",
            "BBBBBBBBBB",
        ],
        queues: [
            "O5 O3 Y4 V10 V6 B10",
            "V10 O5 P1 O5 O10 V10 V10",
            "O5 O4 G2",
        ],
    },
    Level {
        name: "GALATA",
        title: "Kule",
        note: "Yüzyıllardır şehri izliyor.",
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
    Level {
        name: "ÜSKÜDAR",
        title: "Kız Kulesi",
        note: "Denizin ortasında bir masal.",
        art: &[
            "PPPPPPVPPPPP",
            "PPPPPPVPPPPP",
            "PPPPPVVVPPPP",
            "PPPPVVVVVPPP",
            "PPPPPYYYPPPP",
            "PPPPPYBYPPPP",
            "OOOOOYYYOOOO",
            "OOOYYYYYYOOO",
            "OOOYBYBYYOOO",
            "BBGGGGGGGGBB",
            "BBBBBBBBBBBB",
            "BBOOBBBBOOBB",
        ],
        queues: [
            "Y3 Y7 O6 O4 B10 P2",
            "V5 P9 Y4 G8 P10 P10 P10 P10 B10 P5",
            "V4 O5 Y4 B7 V1 O10",
        ],
    },
    Level {
        name: "ORTAKÖY",
        title: "Boğaz Köprüsü",
        note: "İki kıta, tek köprü.",
        art: &[
            "VVVVVVVVVVVV",
            "VVOVVVVVVOVV",
            "VVOYVVVVYOVV",
            "VYOVYVVYVOYV",
            "YVOPVYYVPOVY",
            "PPOPPPPPPOPP",
            "GGGGGGGGGGGG",
            "PPOPPPPPPOPP",
            "BBOBBBBBBOBB",
            "BBBBBBBBBBBB",
            "BBBBYYBBBBBB",
            "BBBBBBBBBBBB",
        ],
        queues: [
            "P4 P10 B9",
            "P4 O10 O4 V5 G4 G3 B5 V5 B10 V10 B10 V10 B10",
            "Y8 Y4 P4 V10 G5",
        ],
    },
    Level {
        name: "İSTİKLAL",
        title: "Tramvay",
        note: "Çan sesi İstiklal'den geçiyor.",
        art: &[
            "BBBBBVVBBBBB",
            "BBBBVBBVBBBB",
            "BBBVVVVVVBBB",
            "BBPPPPPPPPBB",
            "BBPYYPPYYPBB",
            "BBPYYPPYYPBB",
            "BBPPPPPPPPBB",
            "BBOOOOOOOOBB",
            "BBPPPPPPPPBB",
            "BBBVVBBVVBBB",
            "GGGGGGGGGGGG",
            "GGVVGGGGVVGG",
        ],
        queues: [
            "G10 V8 B10 P5 O4 V4 B10",
            "P5 B4 P8 B4 P4 B4 B6 V1 G2",
            "P5 Y4 O4 B5 P5 B5 V5 B10 Y4 G8",
        ],
    },
    Level {
        name: "ÇAMLICA",
        title: "Balon",
        note: "Şehre bir de yukarıdan bak.",
        art: &[
            "BBBBPPPPBBBB",
            "BBPPYYYYPPBB",
            "BPPYYOOYYPPB",
            "BPYYOOOOYYPB",
            "BPPYYOOYYPPB",
            "BBPPYYYYPPBB",
            "BBBVPPPPVBBB",
            "BBBBVBBVBBBB",
            "BBBBBOOBBBBB",
            "GBBBBOOBBBBG",
            "GGGBBBBBBGGG",
            "GGGGGGGGGGGG",
        ],
        queues: [
            "G4 G4 O4 B9 O4 Y10",
            "O4 P9 P5 P4 B10 B6",
            "G2 B1 Y5 B10 Y1 V4 P4 P4 G10 B10 B10 Y4 B6",
        ],
    },
    Level {
        name: "KUZGUNCUK",
        title: "Demli Çay",
        note: "Boğaz'a karşı bir bardak çay.",
        art: &[
            "GGGGGGGGGGGG",
            "GGGVGGGGGGGG",
            "GGGGVGGGGGGG",
            "GGGVGGGGGGGG",
            "GGBBBBBBBBGG",
            "GGBOOOOOOBGG",
            "GGGBOOOOBGGG",
            "GGGBOOOOBGGG",
            "GGBOOOOOOBGG",
            "GGBBBBBBBBGG",
            "GYYPPPPPPYYG",
            "GGYYYYYYYYGG",
        ],
        queues: [
            "O5 V3 G8 P6 G4 G8 G10",
            "B8 O6 O4 Y4 Y8 G10 G10 G9",
            "B7 G1 O5 B5 B4 G9 G10",
        ],
    },
    Level {
        name: "ADALAR",
        title: "Gün Batımı",
        note: "Adalarda güneş batarken.",
        art: &[
            "VVVVVVVVVVVVVV",
            "VVVVVYYYYVVVVV",
            "PPPPYYYYYYPPPP",
            "PPPYYYOOYYYPPP",
            "OOOYYOOOOYYOOO",
            "OOOOYYYYYYOOOO",
            "OOOOOOGOOOPOOO",
            "OOOOOGGGOOPPOO",
            "OOOGGGGGGOPPPO",
            "OGGGGGGGGGPPPP",
            "BBBBBBBBBBVVVV",
            "BBYYBBBBBBBVVB",
            "BBBBBBBYYBBBBB",
            "BBBBBBBBBBBBBB",
        ],
        queues: [
            "Y10 G9 G6 V8 B7 B10 B10",
            "Y5 O10 Y4 P6 V3 G4 V10 B10 P2 V9",
            "P6 Y8 Y3 O9 O6 O8 O4 B9 O10 P10",
        ],
    },
];

fn color_of(letter: char) -> u8 {
    PALETTE.find(letter).expect("bilinmeyen renk harfi") as u8
}

/// Bölümün boyanmamış şehri.
pub fn board(index: usize) -> Board {
    let art = LEVELS[index].art;
    Board::new(art.len(), art.iter().flat_map(|row| row.chars()).map(color_of).collect())
}

/// Bölümü baştan kurar.
pub fn build(index: usize) -> Game {
    let columns: Vec<Vec<(u8, u32)>> = LEVELS[index]
        .queues
        .iter()
        .map(|column| {
            column
                .split_whitespace()
                .map(|code| {
                    let mut letters = code.chars();
                    let color = color_of(letters.next().expect("boş araba"));
                    (color, letters.as_str().parse().expect("boya sayı olmalı"))
                })
                .collect()
        })
        .collect();
    Game::new(board(index), queues_from(&columns))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Status;
    use crate::generator::{arrange, Rng};
    use crate::solver::{careless_win_rate, solve, solve_within};

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn art_is_square() {
        for level in &LEVELS {
            assert!(level.art.iter().all(|row| row.chars().count() == level.art.len()), "{}", level.name);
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
                while game.status == Status::Playing && !game.runners.is_empty() {
                    game.update(DT);
                }
            }
            assert_eq!(game.status, Status::Won, "{}", level.name);
        }
    }

    #[test]
    fn levels_get_harder() {
        let rates: Vec<u32> = (0..COUNT).map(|i| careless_win_rate(&build(i), 300)).collect();
        println!("düşünmeden oynayanın kazanma yüzdesi: {rates:?}");
        assert!(rates[0] >= 95 && rates[1] >= 70, "ilk bölümler öğretici olmalı: {rates:?}");
        assert!(rates[8] <= 25, "{rates:?}");
        assert!(rates[COUNT - 3..].iter().all(|&r| r <= 20), "son bölümler zor olmalı: {rates:?}");
    }

    /// Yeni resim için otopark sırası bulur (boş sırası olan bölümler için).
    /// Çözülebilir bir sıradan başlar, hedef zorluğa doğru küçük değişiklikler dener.
    /// cargo test --release --lib -- --ignored --nocapture sira_ara
    #[test]
    #[ignore]
    fn sira_ara() {
        const TARGET: [u32; COUNT] = [100, 90, 70, 35, 45, 35, 30, 25, 17, 20, 16, 14, 10, 8, 5];
        let empty: Vec<usize> = (0..COUNT).filter(|&i| LEVELS[i].queues[0].is_empty()).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let workers = std::thread::available_parallelism().map_or(2, |n| n.get());
        std::thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| {
                    while let Some(&index) = empty.get(next.fetch_add(1, std::sync::atomic::Ordering::SeqCst)) {
                        search(index, TARGET[index]);
                    }
                });
            }
        });
    }

    fn search(index: usize, target: u32) {
        let board = board(index);
        let mut rng = Rng::new(900 + index as u64);
        let mut columns = arrange(&board, 1000 + index as u64, target, 30, 60, 3000);
        let miss = |columns: &[Vec<(u8, u32)>]| {
            let game = Game::new(board.clone(), queues_from(columns));
            solve_within(&game, 6000)?;
            Some(careless_win_rate(&game, 300).abs_diff(target))
        };
        let mut best = miss(&columns).unwrap_or(u32::MAX);
        let started = std::time::Instant::now();
        while best > 4 && started.elapsed().as_secs() < 110 {
            let mut next = columns.clone();
            for _ in 0..1 + rng.below(3) {
                let (a, b) = (rng.below(COLUMNS), rng.below(COLUMNS));
                if next[a].is_empty() || next[b].is_empty() {
                    continue;
                }
                let (i, j) = (rng.below(next[a].len()), rng.below(next[b].len()));
                if rng.below(3) == 0 && next[a].len() > 3 {
                    let car = next[a].remove(i);
                    next[b].insert(j, car);
                } else {
                    let (x, y) = (next[a][i], next[b][j]);
                    next[a][i] = y;
                    next[b][j] = x;
                }
            }
            if let Some(m) = miss(&next).filter(|&m| m <= best) {
                (columns, best) = (next, m);
            }
        }
        let code = |column: &Vec<(u8, u32)>| {
            let cars: Vec<String> =
                column.iter().map(|&(c, p)| format!("{}{p}", &PALETTE[c as usize..=c as usize])).collect();
            cars.join(" ")
        };
        let codes: Vec<String> = columns.iter().map(code).collect();
        println!("SIRA|{index}|{}|{}", codes.join("|"), best);
    }
}
