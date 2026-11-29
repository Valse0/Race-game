//! Çözüm arayıcı (testler) ve basit ipucu.
use std::collections::HashSet;

use crate::game::{Board, Car, Game, Tap, COLUMNS, POCKET_SIZE};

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
        .chain((0..POCKET_SIZE).map(Tap::Pocket))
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
    let queues: Vec<Vec<Car>> = game.queues.iter().map(|q| q.iter().copied().collect()).collect();
    let start = Node { board: game.board.clone(), next: [0; COLUMNS], pocket: game.pocket.clone() };
    let mut path = Vec::new();
    search(start, &queues, &mut Seen::new(), &mut path).then_some(path)
}

fn search(mut node: Node, queues: &[Vec<Car>], seen: &mut Seen, path: &mut Vec<u32>) -> bool {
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
    if !seen.insert((node.board.clone(), node.next, waiting)) {
        return false;
    }
    for column in 0..COLUMNS {
        let Some(&car) = queues[column].get(node.next[column]) else { continue };
        let mut child = node.clone();
        child.next[column] += 1;
        let left = car.paint - child.board.lap(car.color, car.paint);
        if left > 0 {
            if child.pocket.len() == POCKET_SIZE {
                continue;
            }
            child.pocket.push(Car { paint: left, ..car });
        }
        let mark = path.len();
        path.push(car.id);
        if search(child, queues, seen, path) {
            return true;
        }
        path.truncate(mark);
    }
    false
}
