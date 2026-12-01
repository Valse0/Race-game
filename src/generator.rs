//! Otopark sırası ve çini deseni üretici.
//!
//! Önce şehri cebi hiç kullanmadan bitiren bir araba dizisi kurulur, sonra
//! sıralar karıştırılır. Çözücü ile hâlâ bitirilebildiği denetlenir.
use std::collections::VecDeque;

use crate::game::{Board, Car, Game, Rules, COLUMNS};
use crate::solver::{careless_win_rate, solve_within};

/// Boya renklerinin sayısı.
pub const COLORS: usize = 6;

/// Tekrarlanabilir küçük rastgele sayı üreteci (xorshift).
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng((seed ^ 0x9E37_79B9_7F4A_7C15).wrapping_mul(0xBF58_476D_1CE4_E5B9) | 1)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    pub fn below(&mut self, n: usize) -> usize {
        ((self.next_u64() >> 11) % n.max(1) as u64) as usize
    }
}

type Columns = Vec<Vec<(u8, u32)>>;

/// Sırayla gönderilince her biri boyasını bitiren arabalar.
fn solution(board: &Board, rng: &mut Rng) -> Vec<(u8, u32)> {
    let mut board = board.clone();
    let mut cars = Vec::new();
    // Büyük şehirlerde arabalar daha dolu gelir; sıralar aşırı uzamasın.
    let most = if board.size >= 14 { 20 } else { 10 };
    while board.left() > 0 {
        let options: Vec<(u8, u32)> = (0..COLORS as u8)
            .map(|color| (color, board.clone().lap(color, most)))
            .filter(|o| o.1 > 0)
            .collect();
        let big: Vec<(u8, u32)> = options.iter().copied().filter(|o| o.1 >= 4).collect();
        let pool = if big.is_empty() { &options } else { &big };
        let (color, reach) = pool[rng.below(pool.len())];
        let paint = if reach > 5 && rng.below(3) == 0 { 4 + rng.below(reach as usize - 4) as u32 } else { reach };
        board.lap(color, paint);
        cars.push((color, paint));
    }
    cars
}

fn distribute(cars: &[(u8, u32)], rng: &mut Rng) -> Columns {
    let mut columns: Columns = vec![Vec::new(); COLUMNS];
    for &car in cars {
        let shortest = columns.iter().map(Vec::len).min().unwrap_or(0);
        let open: Vec<usize> = (0..COLUMNS).filter(|&c| columns[c].len() <= shortest + 1).collect();
        columns[open[rng.below(open.len())]].push(car);
    }
    columns
}

fn shuffle(columns: &mut Columns, swaps: usize, rng: &mut Rng) {
    for _ in 0..swaps {
        let column = &mut columns[rng.below(COLUMNS)];
        if column.len() < 2 {
            continue;
        }
        let i = rng.below(column.len() - 1);
        let j = (i + 1 + rng.below(3)).min(column.len() - 1);
        column.swap(i, j);
    }
}

pub fn queues_from(columns: &[Vec<(u8, u32)>]) -> Vec<VecDeque<Car>> {
    let mut id = 0;
    columns
        .iter()
        .map(|column| {
            column
                .iter()
                .map(|&(color, paint)| {
                    id += 1;
                    Car { id, color, paint }
                })
                .collect()
        })
        .collect()
}

/// Zorluk hedefine en yakın, çözülebilir sıraları arar.
/// `target`: düşünmeden oynayanın istenen kazanma yüzdesi.
pub fn arrange(board: &Board, seed: u64, target: u32, attempts: u32, samples: u32, budget: usize) -> Columns {
    let mut rng = Rng::new(seed);
    let mut best: Option<(u32, Columns)> = None;
    for _ in 0..attempts {
        let cars = solution(board, &mut rng);
        let mut columns = distribute(&cars, &mut rng);
        let swaps = rng.below(cars.len() + 1);
        shuffle(&mut columns, swaps, &mut rng);
        let game = Game::new(board.clone(), queues_from(&columns));
        if solve_within(&game, budget).is_none() {
            continue;
        }
        let miss = careless_win_rate(&game, samples).abs_diff(target);
        if best.as_ref().is_none_or(|b| miss < b.0) {
            best = Some((miss, columns));
        }
        if miss <= 5 {
            break;
        }
    }
    // Hiçbiri olmazsa karıştırılmamış sıra her zaman çözülür.
    best.map(|b| b.1).unwrap_or_else(|| {
        let cars = solution(board, &mut rng);
        distribute(&cars, &mut rng)
    })
}

/// Sekiz yöne simetrik çini deseni. `size` çift olmalı.
pub fn tile_art(seed: u64, size: usize, colors: usize) -> Vec<u8> {
    let mut rng = Rng::new(seed);
    let mut palette: Vec<u8> = (0..COLORS as u8).collect();
    for i in (1..palette.len()).rev() {
        palette.swap(i, rng.below(i + 1));
    }
    palette.truncate(colors);
    let half = size / 2;
    loop {
        // quad[a][b]: merkeze uzaklığı a >= b olan binanın rengi.
        let mut quad = vec![vec![0u8; half]; half];
        for a in 0..half {
            for b in 0..=a {
                quad[a][b] = if b > 0 && rng.below(100) < 35 {
                    quad[a][b - 1]
                } else if a > 0 && b < a && rng.below(100) < 20 {
                    quad[a - 1][b]
                } else {
                    palette[rng.below(palette.len())]
                };
            }
        }
        let from_centre = |i: usize| if i < half { half - 1 - i } else { i - half };
        let art: Vec<u8> = (0..size * size)
            .map(|cell| {
                let (x, y) = (from_centre(cell % size), from_centre(cell / size));
                quad[x.max(y)][x.min(y)]
            })
            .collect();
        if palette.iter().all(|c| art.contains(c)) {
            return art;
        }
    }
}

fn tile_game(seed: u64, size: usize, colors: usize, target: u32) -> Game {
    let board = Board::new(size, tile_art(seed, size, colors));
    let columns = arrange(&board, seed, target, 10, 60, 1500);
    Game::new(board, queues_from(&columns))
}

/// Günün Çinisi: aynı gün herkeste aynıdır.
pub fn daily(day: u32) -> Game {
    tile_game(day as u64 * 7919 + 17, 14, 5, 20)
}

/// Trafik Saati'nin `round`. çinisi (0'dan başlar).
pub fn rush(seed: u64, round: u32) -> Game {
    let colors = if round < 3 { 3 } else { 4 };
    let target = 80u32.saturating_sub(round * 8).max(40);
    tile_game(seed.wrapping_add(round as u64 * 104_729), 10, colors, target).with_rules(Rules::RUSH)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solver::solve;

    fn balanced(game: &Game) -> bool {
        (0..COLORS as u8).all(|color| {
            let wanted = (0..game.board.cells()).filter(|&c| game.board.color(c) == color).count();
            let paint: u32 = game.queues.iter().flatten().filter(|c| c.color == color).map(|c| c.paint).sum();
            wanted == paint as usize
        })
    }

    #[test]
    fn daily_and_rush_boards_are_solvable_and_balanced() {
        for day in 0..12 {
            for game in [daily(20_000 + day), rush(day as u64, day % 6)] {
                assert!(balanced(&game), "gün {day}");
                assert!(solve(&game).is_some(), "gün {day}");
            }
        }
    }

    #[test]
    fn same_day_gives_same_board() {
        let (a, b) = (daily(20_500), daily(20_500));
        assert!(a.board == b.board && a.queues == b.queues);
    }

    #[test]
    #[ignore]
    fn sure_olc() {
        let t = std::time::Instant::now();
        for day in 0..30 {
            daily(21_000 + day);
        }
        println!("günlük ort: {:?}", t.elapsed() / 30);
        let t = std::time::Instant::now();
        for i in 0..30 {
            rush(i, i as u32 % 8);
        }
        println!("trafik ort: {:?}", t.elapsed() / 30);
    }

    #[test]
    fn tiles_are_symmetric() {
        let art = tile_art(5, 8, 4);
        for y in 0..8 {
            for x in 0..8 {
                assert_eq!(art[y * 8 + x], art[y * 8 + 7 - x]);
                assert_eq!(art[y * 8 + x], art[x * 8 + y]);
            }
        }
    }
}
