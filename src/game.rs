//! Tint Town kuralları. Çizimden bağımsızdır, bu yüzden test edilebilir.
use std::collections::VecDeque;

pub const POCKET_SIZE: usize = 5;
pub const LOOP_LIMIT: usize = 5;
pub const COLUMNS: usize = 3;
/// Otoparkta görünen (Vinç jokerinin ulaşabildiği) sıra derinliği.
pub const VISIBLE: usize = 3;

/// Kare şehir. Boyanmamış binalar görüşü keser, boyanmışlar kesmez.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Board {
    pub size: usize,
    target: Vec<u8>,
    painted: Vec<bool>,
    left: usize,
}

impl Board {
    pub fn new(size: usize, target: Vec<u8>) -> Self {
        assert_eq!(target.len(), size * size, "şehir kare olmalı");
        Board { size, painted: vec![false; target.len()], left: target.len(), target }
    }

    pub fn cells(&self) -> usize {
        self.target.len()
    }

    /// Boyanmayı bekleyen bina sayısı.
    pub fn left(&self) -> usize {
        self.left
    }

    pub fn color(&self, cell: usize) -> u8 {
        self.target[cell]
    }

    pub fn is_painted(&self, cell: usize) -> bool {
        self.painted[cell]
    }

    /// Yolun `slot` noktasından içeri bakınca görülen ilk boyanmamış bina.
    /// Noktalar sırayla: alt (soldan sağa), sağ (aşağıdan yukarı),
    /// üst (sağdan sola), sol (yukarıdan aşağı).
    pub fn sight(&self, slot: usize) -> Option<usize> {
        let n = self.size;
        let (side, i) = (slot / n, slot % n);
        (0..n)
            .map(|depth| match side {
                0 => (n - 1 - depth) * n + i,
                1 => (n - 1 - i) * n + (n - 1 - depth),
                2 => depth * n + (n - 1 - i),
                _ => i * n + depth,
            })
            .find(|&cell| !self.painted[cell])
    }

    /// Görülen bina arabanın rengindeyse boyar.
    pub fn paint_from(&mut self, slot: usize, color: u8) -> Option<usize> {
        let cell = self.sight(slot).filter(|&c| self.target[c] == color)?;
        self.painted[cell] = true;
        self.left -= 1;
        Some(cell)
    }

    /// Görüşe bakmadan boyar (Yağmur jokeri).
    fn splash(&mut self, cell: usize) {
        if !self.painted[cell] {
            self.painted[cell] = true;
            self.left -= 1;
        }
    }

    /// Binanın şehrin kenarına uzaklığı.
    pub fn depth(&self, cell: usize) -> usize {
        let n = self.size;
        let (x, y) = (cell % n, cell / n);
        x.min(y).min(n - 1 - x).min(n - 1 - y)
    }

    /// Tek arabanın tam turu. Kaç bina boyadığını döner.
    pub fn lap(&mut self, color: u8, paint: u32) -> u32 {
        let mut used = 0;
        for slot in 0..4 * self.size {
            if used == paint {
                break;
            }
            if self.paint_from(slot, color).is_some() {
                used += 1;
            }
        }
        used
    }
}

/// Döngü yolunun ölçüleri. Birim bir bina genişliğidir.
#[derive(Clone, Copy)]
pub struct Track {
    pub n: usize,
}

impl Track {
    /// Köşe dönüşünün uzunluğu.
    pub fn corner(&self) -> f32 {
        self.n as f32 * 0.15
    }
    pub fn side_start(&self, side: usize) -> f32 {
        side as f32 * (self.n as f32 + self.corner())
    }
    /// Arabanın `slot` noktasına geldiği yol mesafesi.
    pub fn slot_at(&self, slot: usize) -> f32 {
        self.side_start(slot / self.n) + (slot % self.n) as f32 + 0.5
    }
    pub fn length(&self) -> f32 {
        self.side_start(3) + self.n as f32
    }
    /// Her şehir boyutunda tur süresi aynı kalır.
    pub fn speed(&self) -> f32 {
        self.n as f32 * 1.25
    }
    pub fn spacing(&self) -> f32 {
        self.n as f32 * 0.14
    }
    /// Otoparktan döngüye giriş rampası.
    pub fn entry(&self) -> f32 {
        self.n as f32 * 0.2
    }
}

/// Moddan moda değişen kurallar.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rules {
    /// Cebe sığan araba sayısı.
    pub pocket: usize,
    /// Cep doluyken gelen araba kaybettirmek yerine sıraya döner.
    pub requeue: bool,
    /// Araba hızı çarpanı.
    pub pace: f32,
}

impl Rules {
    pub const CLASSIC: Rules = Rules { pocket: POCKET_SIZE, requeue: false, pace: 1.0 };
    pub const ZEN: Rules = Rules { pocket: POCKET_SIZE, requeue: true, pace: 1.0 };
    pub const RUSH: Rules = Rules { pocket: POCKET_SIZE, requeue: false, pace: 1.35 };
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Car {
    pub id: u32,
    pub color: u8,
    pub paint: u32,
}

#[derive(Clone, Copy)]
pub struct Runner {
    pub car: Car,
    pub progress: f32,
    next_slot: usize,
    start_paint: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tap {
    /// Otopark sütununun en öndeki arabası.
    Queue(usize),
    /// Bekleme cebindeki araba.
    Pocket(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Refusal {
    LoopFull,
    /// Cepte ayrılacak yer yok.
    NoRoom,
    Nothing,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    Painted { car: Car, slot: usize, cell: usize },
    /// Boyası biten araba yoldan ayrıldı.
    Spent { car: Car, progress: f32 },
    /// Boyası kalan araba cebe girdi. `idle`: turda hiç boyayamadı.
    Parked { car: Car, idle: bool },
    /// Sakin mod: cep dolu olduğu için araba sıranın sonuna döndü.
    Requeued { car: Car, column: usize },
    Won,
    Lost,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Status {
    Playing,
    Won,
    Lost,
}

pub struct Game {
    pub board: Board,
    pub queues: Vec<VecDeque<Car>>,
    pub pocket: Vec<Car>,
    /// Döngüdeki arabalar, en öndeki ilk sırada.
    pub runners: Vec<Runner>,
    pub peak_pocket: usize,
    pub status: Status,
    pub rules: Rules,
    /// Cebin şu anki büyüklüğü; jokerle artabilir.
    pub capacity: usize,
    pub extra_used: bool,
    pub revived: bool,
}

impl Game {
    pub fn new(board: Board, queues: Vec<VecDeque<Car>>) -> Self {
        let rules = Rules::CLASSIC;
        Game {
            board,
            queues,
            pocket: Vec::new(),
            runners: Vec::new(),
            peak_pocket: 0,
            status: Status::Playing,
            rules,
            capacity: rules.pocket,
            extra_used: false,
            revived: false,
        }
    }

    pub fn with_rules(mut self, rules: Rules) -> Self {
        self.rules = rules;
        self.capacity = rules.pocket;
        self
    }

    pub fn track(&self) -> Track {
        Track { n: self.board.size }
    }

    /// Arabaya şu an hangi dokunuşla ulaşılır?
    pub fn locate(&self, id: u32) -> Option<Tap> {
        let queued = self.queues.iter().position(|q| q.front().is_some_and(|c| c.id == id));
        queued.map(Tap::Queue).or_else(|| self.pocket.iter().position(|c| c.id == id).map(Tap::Pocket))
    }

    pub fn car_at(&self, tap: Tap) -> Option<Car> {
        match tap {
            Tap::Queue(column) => self.queues.get(column)?.front().copied(),
            Tap::Pocket(index) => self.pocket.get(index).copied(),
        }
    }

    /// Ne cepte duran ne de yoldaki bir arabaya ayrılmış yer sayısı.
    pub fn free_slots(&self) -> usize {
        self.capacity.saturating_sub(self.pocket.len() + self.runners.len())
    }

    /// Cep dolu, yol boş ve cepteki hiçbir araba boyayamıyor.
    fn stuck(&self) -> bool {
        self.runners.is_empty()
            && self.pocket.len() >= self.capacity
            && self.pocket.iter().all(|c| self.board.clone().lap(c.color, 1) == 0)
    }

    /// Arabayı döngüye gönderir.
    pub fn tap(&mut self, tap: Tap) -> Result<Car, Refusal> {
        if self.status != Status::Playing || self.car_at(tap).is_none() {
            return Err(Refusal::Nothing);
        }
        if self.runners.len() >= LOOP_LIMIT {
            return Err(Refusal::LoopFull);
        }
        // Yoldaki her arabanın cepte yeri ayrılıdır; sıradan yeni araba ancak
        // boş yer varsa çıkar. Cepteki araba zaten kendi yerini taşır.
        if matches!(tap, Tap::Queue(_)) && self.free_slots() == 0 {
            return Err(Refusal::NoRoom);
        }
        let car = match tap {
            Tap::Queue(column) => self.queues[column].pop_front().ok_or(Refusal::Nothing)?,
            Tap::Pocket(index) => self.pocket.remove(index),
        };
        self.launch(car);
        Ok(car)
    }

    /// Vinç jokeri: sırada görünen herhangi bir arabayı gönderir.
    pub fn crane(&mut self, column: usize, depth: usize) -> Result<Car, Refusal> {
        if self.status != Status::Playing || depth >= VISIBLE {
            return Err(Refusal::Nothing);
        }
        if self.runners.len() >= LOOP_LIMIT {
            return Err(Refusal::LoopFull);
        }
        if self.free_slots() == 0 {
            return Err(Refusal::NoRoom);
        }
        let car = self.queues.get_mut(column).and_then(|q| q.remove(depth)).ok_or(Refusal::Nothing)?;
        self.launch(car);
        Ok(car)
    }

    /// Yağmur jokeri: cepteki arabanın boyası, en içteki binalardan başlayarak
    /// kendi rengindeki binalara yağar. Boyanan binaları döner.
    pub fn rain(&mut self, index: usize) -> Result<(Car, Vec<usize>), Refusal> {
        if self.status != Status::Playing || index >= self.pocket.len() {
            return Err(Refusal::Nothing);
        }
        let car = self.pocket.remove(index);
        let board = &mut self.board;
        let mut cells: Vec<usize> =
            (0..board.cells()).filter(|&c| !board.is_painted(c) && board.color(c) == car.color).collect();
        cells.sort_by_key(|&c| std::cmp::Reverse(board.depth(c)));
        cells.truncate(car.paint as usize);
        cells.iter().for_each(|&c| board.splash(c));
        Ok((car, cells))
    }

    /// Ek Cep jokeri: oyun başına bir kez.
    pub fn add_slot(&mut self) -> bool {
        let allowed = self.status == Status::Playing && !self.extra_used;
        if allowed {
            self.extra_used = true;
            self.capacity += 1;
        }
        allowed
    }

    /// Kaybettikten sonra bir kez: cebe yer açılır, yoldaki arabalar sıraların
    /// başına döner. Yoksa biri hemen cebi yine doldurabilirdi.
    pub fn revive(&mut self) -> bool {
        let allowed = self.status == Status::Lost && !self.revived;
        if allowed {
            self.revived = true;
            self.capacity += 1;
            self.status = Status::Playing;
            while let Some(runner) = self.runners.pop() {
                let column = self.shortest_queue();
                self.queues[column].push_front(runner.car);
            }
        }
        allowed
    }

    fn shortest_queue(&self) -> usize {
        (0..self.queues.len()).min_by_key(|&c| self.queues[c].len()).unwrap_or(0)
    }

    fn launch(&mut self, car: Car) {
        let track = self.track();
        // Arka arkaya dokunulursa arabalar rampada sıraya girer.
        let behind = self.runners.last().map_or(f32::MAX, |r| r.progress - track.spacing());
        let progress = (-track.entry()).min(behind);
        self.runners.push(Runner { car, progress, next_slot: 0, start_paint: car.paint });
    }

    pub fn update(&mut self, dt: f32) -> Vec<Event> {
        let mut events = Vec::new();
        if self.status != Status::Playing {
            return events;
        }
        // Yağmur jokeri son binayı boyamış olabilir.
        if self.board.left() == 0 {
            self.status = Status::Won;
            events.push(Event::Won);
            return events;
        }
        let track = self.track();
        let mut i = 0;
        while i < self.runners.len() {
            let mut runner = self.runners[i];
            runner.progress += track.speed() * self.rules.pace * dt;
            while runner.car.paint > 0
                && runner.next_slot < 4 * track.n
                && track.slot_at(runner.next_slot) <= runner.progress
            {
                if let Some(cell) = self.board.paint_from(runner.next_slot, runner.car.color) {
                    runner.car.paint -= 1;
                    events.push(Event::Painted { car: runner.car, slot: runner.next_slot, cell });
                }
                runner.next_slot += 1;
            }
            self.runners[i] = runner;

            if self.board.left() == 0 {
                self.status = Status::Won;
                events.push(Event::Won);
                break;
            }
            if runner.car.paint == 0 {
                self.runners.remove(i);
                events.push(Event::Spent { car: runner.car, progress: runner.progress });
            } else if runner.progress >= track.length() {
                self.runners.remove(i);
                self.pocket.push(runner.car);
                self.peak_pocket = self.peak_pocket.max(self.pocket.len());
                let idle = runner.car.paint == runner.start_paint;
                events.push(Event::Parked { car: runner.car, idle });
            } else {
                i += 1;
            }
        }
        if self.status == Status::Playing && self.stuck() {
            if self.rules.requeue {
                // Sakin mod: en eski araba sıraya döner, yer açılır.
                let car = self.pocket.remove(0);
                let column = self.shortest_queue();
                self.queues[column].push_front(car);
                events.push(Event::Requeued { car, column });
            } else {
                self.status = Status::Lost;
                events.push(Event::Lost);
            }
        }
        events
    }

    /// Cep ne kadar az dolduysa o kadar çok yıldız.
    pub fn stars(&self) -> u32 {
        if self.revived {
            return 1;
        }
        match self.peak_pocket {
            0..=2 => 3,
            3..=4 => 2,
            _ => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn car(id: u32, color: u8, paint: u32) -> Car {
        Car { id, color, paint }
    }

    /// Dış halka 0 rengi, ortadaki 2x2 ise 1 rengi.
    fn ring() -> Board {
        let target = (0..16).map(|c| u8::from([5, 6, 9, 10].contains(&c))).collect();
        Board::new(4, target)
    }

    fn finish_laps(game: &mut Game) -> Vec<Event> {
        let mut events = Vec::new();
        while game.status == Status::Playing && !game.runners.is_empty() {
            events.extend(game.update(DT));
        }
        events
    }

    #[test]
    fn unpainted_buildings_block_other_colors() {
        let mut board = ring();
        assert_eq!(board.lap(1, 99), 0, "iç renk dış halka yüzünden görünmemeli");
        assert_eq!(board.lap(0, 99), 12);
        assert_eq!(board.lap(1, 99), 4, "boyanan binaların arkası görünmeli");
        assert_eq!(board.left(), 0);
    }

    #[test]
    fn lap_never_uses_more_than_its_paint() {
        let mut board = ring();
        assert_eq!(board.lap(0, 5), 5);
        assert_eq!(board.left(), 11);
    }

    #[test]
    fn finished_car_leaves_and_unfinished_car_parks() {
        let queues = vec![VecDeque::from([car(0, 1, 4), car(1, 0, 12)]), VecDeque::new(), VecDeque::new()];
        let mut game = Game::new(ring(), queues);
        game.tap(Tap::Queue(0)).unwrap();
        let events = finish_laps(&mut game);
        assert!(events.contains(&Event::Parked { car: car(0, 1, 4), idle: true }));
        game.tap(Tap::Queue(0)).unwrap();
        assert!(finish_laps(&mut game).iter().any(|e| matches!(e, Event::Spent { .. })));
        game.tap(Tap::Pocket(0)).unwrap();
        finish_laps(&mut game);
        assert_eq!(game.status, Status::Won);
    }

    fn small_cars(count: u32) -> Game {
        let queue: VecDeque<Car> = (0..count).map(|id| car(id, 1, 1)).collect();
        Game::new(ring(), vec![queue, VecDeque::new(), VecDeque::new()])
    }

    fn send(game: &mut Game, times: usize) {
        for _ in 0..times {
            game.tap(Tap::Queue(0)).unwrap();
            finish_laps(game);
        }
    }

    #[test]
    fn pocket_full_of_blocked_cars_loses() {
        let mut game = small_cars(6);
        send(&mut game, 4);
        assert_eq!((game.status, game.pocket.len()), (Status::Playing, 4));
        send(&mut game, 1);
        assert_eq!(game.status, Status::Lost);
    }

    #[test]
    fn every_car_on_the_road_reserves_a_pocket_slot() {
        let mut game = small_cars(6);
        for _ in 0..5 {
            game.tap(Tap::Queue(0)).unwrap();
        }
        assert_eq!((game.free_slots(), game.tap(Tap::Queue(0))), (0, Err(Refusal::LoopFull)));
        let mut game = small_cars(8);
        send(&mut game, 3);
        game.tap(Tap::Queue(0)).unwrap();
        game.tap(Tap::Queue(0)).unwrap();
        assert_eq!(game.tap(Tap::Queue(0)), Err(Refusal::NoRoom));
        // Cepteki araba kendi yerini taşıdığı için çıkabilir.
        assert!(game.tap(Tap::Pocket(0)).is_ok());
    }

    #[test]
    fn extra_slot_and_revive_each_work_once() {
        let mut game = small_cars(9);
        assert!(game.add_slot());
        assert!(!game.add_slot());
        send(&mut game, 6);
        assert_eq!(game.status, Status::Lost);
        assert!(game.revive());
        assert_eq!((game.status, game.pocket.len(), game.free_slots()), (Status::Playing, 6, 1));
        assert_eq!(game.stars(), 1);
        send(&mut game, 1);
        assert_eq!(game.status, Status::Lost);
        assert!(!game.revive());
    }

    #[test]
    fn zen_sends_a_car_back_to_a_queue_instead_of_losing() {
        let mut game = small_cars(6).with_rules(Rules::ZEN);
        send(&mut game, 5);
        assert_eq!((game.status, game.pocket.len()), (Status::Playing, 4));
        assert_eq!(game.queues.iter().map(|q| q.len()).sum::<usize>(), 2);
    }

    #[test]
    fn rain_paints_blocked_buildings_and_can_win() {
        let queues = vec![VecDeque::from([car(0, 1, 4), car(1, 0, 12)]), VecDeque::new(), VecDeque::new()];
        let mut game = Game::new(ring(), queues);
        send(&mut game, 1);
        let (_, cells) = game.rain(0).unwrap();
        assert_eq!((cells.len(), game.pocket.len(), game.board.left()), (4, 0, 12));
        game.tap(Tap::Queue(0)).unwrap();
        finish_laps(&mut game);
        assert_eq!(game.status, Status::Won);
    }

    #[test]
    fn crane_takes_a_car_from_behind() {
        let queues = vec![VecDeque::from([car(0, 1, 4), car(1, 0, 12)]), VecDeque::new(), VecDeque::new()];
        let mut game = Game::new(ring(), queues);
        assert_eq!(game.crane(0, 1).unwrap().id, 1);
        assert_eq!(game.queues[0].front().unwrap().id, 0);
        assert_eq!(game.crane(0, VISIBLE), Err(Refusal::Nothing));
    }

    #[test]
    fn loop_holds_five_cars_spaced_apart() {
        let queue: VecDeque<Car> = (0..6).map(|id| car(id, 1, 1)).collect();
        let mut game = Game::new(ring(), vec![queue, VecDeque::new(), VecDeque::new()]);
        for _ in 0..LOOP_LIMIT {
            game.tap(Tap::Queue(0)).unwrap();
        }
        assert_eq!(game.tap(Tap::Queue(0)), Err(Refusal::LoopFull));
        let spacing = game.track().spacing();
        assert!(game.runners.windows(2).all(|w| w[0].progress - w[1].progress >= spacing - 0.001));
    }
}
