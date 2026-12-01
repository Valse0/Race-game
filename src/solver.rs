//! Çözüm arayıcı (testler) ve basit ipucu.
use std::collections::HashSet;

use crate::game::{Board, Car, Game, Tap, COLUMNS};

#[derive(Clone)]
struct Node {
    board: Board,
    next: [usize; COLUMNS],
    pocket: Vec<Car>,
}

type Seen = HashSet<(Board, [usize; COLUMNS], Vec<(u32, u32)>)>;

/// İpucu: boyasını bitirecek, yoksa en çok boyayacak araba.
pub fn best_tap(game: &Game) -> Option<Tap> {
    (0..COLUMNS)
        .map(Tap::Queue)
        .chain((0..game.pocket.len()).map(Tap::Pocket))
        .filter_map(|tap| {
            let car = game.car_at(tap)?;
            let used = game.board.clone().lap(car.color, car.paint);
            (used > 0).then_some((tap, (used == car.paint, used)))
        })
        .max_by_key(|&(_, score)| score)
        .map(|(tap, _)| tap)
}

/// Döngü boşken çağrılır. Kazandıran araba numaralarını gönderme sırasıyla döner.
pub fn solve(game: &Game) -> Option<Vec<u32>> {
    solve_within(game, usize::MAX)
}

/// En fazla `budget` durum dener. Telefonda bölüm üretirken takılmamak için.
pub fn solve_within(game: &Game, mut budget: usize) -> Option<Vec<u32>> {
    let queues = columns(game);
    let start = Node { board: game.board.clone(), next: [0; COLUMNS], pocket: game.pocket.clone() };
    let mut path = Vec::new();
    search(start, &queues, game.capacity, &mut budget, &mut Seen::new(), &mut path).then_some(path)
}

fn columns(game: &Game) -> Vec<Vec<Car>> {
    game.queues.iter().map(|q| q.iter().copied().collect()).collect()
}

fn search(
    mut node: Node,
    queues: &[Vec<Car>],
    capacity: usize,
    budget: &mut usize,
    seen: &mut Seen,
    path: &mut Vec<u32>,
) -> bool {
    // Cepteki boyayabilen arabayı göndermek hiçbir zaman zarar vermez.
    while let Some(i) = node.pocket.iter().position(|c| node.board.clone().lap(c.color, 1) > 0) {
        let mut car = node.pocket.remove(i);
        car.paint -= node.board.lap(car.color, car.paint);
        path.push(car.id);
        if car.paint > 0 {
            node.pocket.push(car);
        }
    }
    if node.board.left() == 0 {
        return true;
    }
    let mut waiting: Vec<(u32, u32)> = node.pocket.iter().map(|c| (c.id, c.paint)).collect();
    waiting.sort_unstable();
    if *budget == 0 || !seen.insert((node.board.clone(), node.next, waiting)) {
        return false;
    }
    *budget -= 1;
    // Cep doluysa sıradan araba çıkamaz.
    if node.pocket.len() >= capacity {
        return false;
    }
    for column in 0..COLUMNS {
        let Some(&car) = queues[column].get(node.next[column]) else { continue };
        let mut child = node.clone();
        child.next[column] += 1;
        let left = car.paint - child.board.lap(car.color, car.paint);
        if left > 0 {
            child.pocket.push(Car { paint: left, ..car });
        }
        let mark = path.len();
        path.push(car.id);
        if search(child, queues, capacity, budget, seen, path) {
            return true;
        }
        path.truncate(mark);
    }
    false
}

/// Düşünmeden, boyayabilen herhangi bir arabayı gönderen oyuncunun kazanma yüzdesi.
/// Zorluk ölçüsü olarak kullanılır.
pub fn careless_win_rate(game: &Game, games: u32) -> u32 {
    let queues = columns(game);
    let mut rng = crate::generator::Rng::new(12345);
    let wins = (0..games)
        .filter(|_| {
            let mut node = Node { board: game.board.clone(), next: [0; COLUMNS], pocket: Vec::new() };
            for _ in 0..400 {
                if node.board.left() == 0 {
                    return true;
                }
                // (sütun mu, sıra numarası)
                let fronts = (0..COLUMNS)
                    .filter_map(|c| queues[c].get(node.next[c]).map(|&car| (true, c, car)))
                    .filter(|_| node.pocket.len() < game.capacity);
                let parked = node.pocket.iter().enumerate().map(|(i, &car)| (false, i, car));
                let all: Vec<(bool, usize, Car)> = fronts.chain(parked).collect();
                let mut pool: Vec<(bool, usize, Car)> =
                    all.iter().copied().filter(|m| node.board.clone().lap(m.2.color, 1) > 0).collect();
                if pool.is_empty() {
                    pool = all.into_iter().filter(|m| m.0).collect();
                }
                if pool.is_empty() {
                    return false;
                }
                let (queued, index, mut car) = pool[rng.below(pool.len())];
                if queued {
                    node.next[index] += 1;
                } else {
                    node.pocket.remove(index);
                }
                car.paint -= node.board.lap(car.color, car.paint);
                if car.paint > 0 {
                    node.pocket.push(car);
                }
            }
            false
        })
        .count();
    wins as u32 * 100 / games.max(1)
}

/// "Her şeye hızlı hızlı dokun" taktiği, gerçek zamanlı oynatılır.
/// Kazandığı oyunların yüzdesini döner; zorluk testinde sıfıra yakın olmalı.
pub fn spam_win_rate(make: impl Fn() -> Game, games: u32) -> u32 {
    use crate::game::Status;
    let mut rng = crate::generator::Rng::new(777);
    let mut wins = 0;
    for g in 0..games {
        let mut game = make();
        // İnsan parmağı: saniyede 4 ile 10 dokunuş arası.
        let interval = 0.1 + 0.15 * (g % 5) as f32 / 4.0;
        let (mut wait, mut turn) = (0.0, 0usize);
        for _ in 0..60 * 600 {
            wait -= 1.0 / 30.0;
            if wait <= 0.0 {
                wait = interval;
                let taps: Vec<Tap> =
                    (0..COLUMNS).map(Tap::Queue).chain((0..game.pocket.len()).map(Tap::Pocket)).collect();
                // Çoğunlukla sırayla, arada rastgele.
                turn += if rng.below(4) == 0 { rng.below(taps.len()) } else { 1 };
                for k in 0..taps.len() {
                    if game.tap(taps[(turn + k) % taps.len()]).is_ok() {
                        break;
                    }
                }
            }
            game.update(1.0 / 30.0);
            if game.status != Status::Playing {
                break;
            }
        }
        wins += (game.status == Status::Won) as u32;
    }
    wins * 100 / games.max(1)
}
#[cfg(test)]
mod spam_olcum {
    #[test]
    #[ignore]
    fn spam_olc() {
        use crate::levels::{build, COUNT};
        let spam: Vec<u32> = (0..COUNT).map(|i| super::spam_win_rate(|| build(i), 100)).collect();
        let careless: Vec<u32> = (0..COUNT).map(|i| super::careless_win_rate(&build(i), 400)).collect();
        println!("spam: {spam:?}\ncareless: {careless:?}");
    }

    /// Kardeş testi: hızlı hızlı dokunarak orta ve ileri bölümler geçilememeli.
    #[test]
    fn rapid_tapping_does_not_beat_the_levels() {
        use crate::levels::{build, COUNT};
        let rates: Vec<u32> = (4..COUNT).map(|i| super::spam_win_rate(|| build(i), 20)).collect();
        assert!(rates.iter().all(|&r| r <= 35), "{rates:?}");
        assert!(rates.iter().sum::<u32>() / rates.len() as u32 <= 15, "{rates:?}");
    }
}
