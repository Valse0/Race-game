//! Puan, risk ve kasa kuralları.
use crate::road::{Road, ROAD_HALF, WIDTH};

pub const RUN_SECONDS: f32 = 90.0;
pub const CAR_HALF: f32 = 17.0;
const START_SPEED: f32 = 250.0;
const TOP_SPEED: f32 = 500.0;
const STEER_SPEED: f32 = 380.0;
const STEER_ACCEL: f32 = 2600.0;
const STATION_GAP: f32 = 4200.0;
/// İstasyon cebinin yol ortasından uzaklığı: araba bundan öteyse kasaya koyar.
pub const BAY_OFFSET: f32 = 35.0;
pub const DIM_BONUS: f32 = 3.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum End {
    Crash,
    TimeUp,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    Banked(u32),
    Passed,
    Ended(End),
}

#[derive(Clone, Copy)]
pub struct Station {
    pub distance: f32,
    /// -1 sol, 1 sağ
    pub side: f32,
}

pub struct Game {
    pub road: Road,
    pub car_x: f32,
    pub velocity: f32,
    pub distance: f32,
    pub time_left: f32,
    pub dim: bool,
    pub banked: u32,
    pub pot: f32,
    pub multiplier: u32,
    pub station: Station,
    pub over: Option<End>,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let mut road = Road::new(seed);
        road.extend(2000.0, 0.0);
        let side = if road.random() < 0.5 { -1.0 } else { 1.0 };
        Game {
            road,
            car_x: WIDTH / 2.0,
            velocity: 0.0,
            distance: 0.0,
            time_left: RUN_SECONDS,
            dim: false,
            banked: 0,
            pot: 0.0,
            multiplier: 1,
            station: Station { distance: STATION_GAP, side },
            over: None,
        }
    }

    pub fn speed(&self) -> f32 {
        let progress = 1.0 - self.time_left / RUN_SECONDS;
        START_SPEED + (TOP_SPEED - START_SPEED) * progress.clamp(0.0, 1.0)
    }

    /// `steer`: -1 sol, 0 düz, 1 sağ.
    pub fn update(&mut self, dt: f32, steer: f32) -> Option<Event> {
        if self.over.is_some() {
            return None;
        }
        let target = steer.clamp(-1.0, 1.0) * STEER_SPEED;
        let step = STEER_ACCEL * dt;
        self.velocity += (target - self.velocity).clamp(-step, step);
        self.car_x += self.velocity * dt;

        let travelled = self.speed() * dt;
        self.distance += travelled;
        self.time_left -= dt;
        self.road.extend(self.distance + 2000.0, self.distance - 400.0);

        if (self.car_x - self.road.center(self.distance)).abs() > ROAD_HALF - CAR_HALF {
            return Some(self.finish(End::Crash));
        }

        let bonus = if self.dim { DIM_BONUS } else { 1.0 };
        self.pot += travelled * 0.1 * self.multiplier as f32 * bonus;

        let mut event = None;
        if self.distance >= self.station.distance {
            let offset = self.car_x - self.road.center(self.distance);
            if offset * self.station.side > BAY_OFFSET {
                let amount = self.pot as u32;
                self.banked += amount;
                self.pot = 0.0;
                self.multiplier = 1;
                event = Some(Event::Banked(amount));
            } else {
                self.multiplier += 1;
                event = Some(Event::Passed);
            }
            self.station.distance += STATION_GAP;
            self.station.side = if self.road.random() < 0.5 { -1.0 } else { 1.0 };
        }

        if self.time_left <= 0.0 {
            self.time_left = 0.0;
            return Some(self.finish(End::TimeUp));
        }
        event
    }

    /// Kasaya konmamış puan her iki bitişte de yanar.
    fn finish(&mut self, end: End) -> Event {
        self.over = Some(end);
        Event::Ended(end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// Biraz ileriye bakan basit sürücü. `bank`: istasyona girsin mi.
    fn drive(game: &mut Game, bank: bool) -> Vec<Event> {
        let mut events = Vec::new();
        while game.over.is_none() {
            let near = game.station.distance - game.distance < 500.0;
            let offset = if bank && near { game.station.side * 55.0 } else { 0.0 };
            let target = game.road.center(game.distance + game.speed() * 0.12) + offset;
            let predicted = game.car_x + game.velocity * 0.07;
            let steer = ((target - predicted) / 20.0).clamp(-1.0, 1.0);
            events.extend(game.update(DT, steer));
        }
        events
    }

    #[test]
    fn road_is_drivable_for_many_seeds() {
        for seed in 1..200 {
            let mut game = Game::new(seed * 7919);
            drive(&mut game, false);
            assert_eq!(game.over, Some(End::TimeUp), "seed {seed}, mesafe {}", game.distance);
        }
    }

    #[test]
    fn stations_bank_points() {
        for seed in 1..200 {
            let mut game = Game::new(seed * 104_729);
            let events = drive(&mut game, true);
            assert_eq!(game.over, Some(End::TimeUp), "seed {seed}");
            assert!(game.banked > 0, "seed {seed}");
            assert!(events.iter().any(|e| matches!(e, Event::Banked(_))));
        }
    }

    #[test]
    fn passing_raises_multiplier_and_banks_nothing() {
        let mut game = Game::new(42);
        game.station.side = 1.0;
        drive(&mut game, false);
        assert!(game.multiplier > 1);
        assert_eq!(game.banked, 0);
    }

    #[test]
    fn no_steering_crashes_and_pot_is_not_banked() {
        let mut game = Game::new(42);
        while game.over.is_none() {
            game.update(DT, 0.0);
        }
        assert_eq!(game.over, Some(End::Crash));
        assert_eq!(game.banked, 0);
    }

    #[test]
    fn dim_lights_triple_points() {
        let (mut bright, mut dim) = (Game::new(5), Game::new(5));
        dim.dim = true;
        bright.update(DT, 0.0);
        dim.update(DT, 0.0);
        assert!((dim.pot - bright.pot * DIM_BONUS).abs() < 0.001);
    }
}
