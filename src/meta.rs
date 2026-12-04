//! İlerleme, para (damla), jokerler, mağaza ve kayıt biçimi.
use crate::i18n::t;
use crate::levels::{COUNT, LEVELS};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Joker {
    Slot,
    Crane,
    Rain,
}

impl Joker {
    pub const ALL: [Joker; 3] = [Joker::Slot, Joker::Crane, Joker::Rain];

    pub fn name(self) -> &'static str {
        t(["Ek Cep", "Vinç", "Yağmur"][self as usize])
    }
    pub fn price(self) -> u32 {
        [60, 80, 100][self as usize]
    }
    pub fn about(self) -> &'static str {
        t([
            "Cebe bir yer daha açar.",
            "Sırada arkada bekleyen arabayı gönderir.",
            "Cepteki arabanın boyası şehre yağar.",
        ][self as usize])
    }
}

pub const REVIVE_PRICE: u32 = 90;
const POSTCARD_SET: u32 = 5;
const SET_GIFT: u32 = 150;

/// Ödüllü reklam başına damla ve günlük sınır.
pub const AD_DROPS: u32 = 40;
pub const AD_CAP: u32 = 5;
pub const DAILY_GIFT: u32 = 40;

/// Satışa açılmamış ürünler: ad, açıklama, düşünülen fiyat.
/// Gerçek ödeme yoktur; yalnızca ilgi sayılır.
pub const PRODUCTS: [(&str, &str, &str); 3] = [
    ("Başlangıç Paketi", "500 damla + her jokerden 3", "49,99 TL"),
    ("Damla Kavanozu", "1500 damla", "99,99 TL"),
    ("Reklamsız", "Ödüller reklam izlemeden gelir", "129,99 TL"),
];

pub struct Item {
    pub name: &'static str,
    pub price: u32,
}

pub const CARS: [Item; 8] = [
    Item { name: "Klasik", price: 0 },
    Item { name: "Taksi", price: 150 },
    Item { name: "Spor", price: 250 },
    Item { name: "Tramvay", price: 400 },
    Item { name: "Dolmuş", price: 600 },
    Item { name: "Çiçekli", price: 750 },
    Item { name: "Gökkuşağı", price: 950 },
    Item { name: "Altın", price: 1500 },
];

pub const ROADS: [Item; 7] = [
    Item { name: "Pastel", price: 0 },
    Item { name: "Gün Batımı", price: 200 },
    Item { name: "Nane", price: 300 },
    Item { name: "Okyanus", price: 400 },
    Item { name: "Lavanta", price: 450 },
    Item { name: "Şeker", price: 550 },
    Item { name: "Neon", price: 700 },
];

/// Joker paketleri: her jokerden kaç tane, fiyat. Tek tek almaktan ucuzdur.
pub const BUNDLES: [(u32, u32); 2] = [(1, 200), (3, 520)];

pub const SOUNDS: [Item; 4] = [
    Item { name: "Kalimba", price: 0 },
    Item { name: "Cam Çan", price: 200 },
    Item { name: "Piyano", price: 300 },
    Item { name: "Retro", price: 350 },
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shelf {
    Car,
    Road,
    Sound,
}

impl Shelf {
    pub fn items(self) -> &'static [Item] {
        match self {
            Shelf::Car => &CARS,
            Shelf::Road => &ROADS,
            Shelf::Sound => &SOUNDS,
        }
    }
}

pub struct Reward {
    pub drops: u32,
    /// Yeni kartpostal kazanıldı mı?
    pub new_postcard: bool,
    /// Kartpostal seti armağanı (0: yok).
    pub gift: u32,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Save {
    pub drops: u32,
    pub stars: [u8; COUNT],
    pub jokers: [u32; 3],
    /// Sahip olunan stillerin bit maskesi.
    cars_owned: u32,
    roads_owned: u32,
    pub car: usize,
    pub road: usize,
    pub sound: bool,
    pub music: bool,
    pub dark: bool,
    /// 0: sistem dili, 1..=7: `i18n::ALL` sırası.
    pub lang: u32,
    /// Günün çinisinin en son bitirildiği gün (0: hiç).
    pub daily_day: u32,
    streak: u32,
    pub rush_best: u32,
    sounds_owned: u32,
    pub pack: usize,
    /// Hediyenin son alındığı gün.
    gift_day: u32,
    ad_day: u32,
    ads_today: u32,
    pub ads_watched: u32,
    /// Satıştaki olmayan ürünlere dokunma sayısı.
    pub interest: [u32; 3],
    /// Bölüm başına deneme ve kazanma: denge ayarı için ölçüm.
    pub plays: [u32; COUNT],
    pub wins: [u32; COUNT],
}

impl Default for Save {
    fn default() -> Self {
        Save {
            drops: 120,
            stars: [0; COUNT],
            jokers: [1; 3],
            cars_owned: 1,
            roads_owned: 1,
            car: 0,
            road: 0,
            sound: true,
            music: true,
            dark: false,
            lang: 0,
            daily_day: 0,
            streak: 0,
            rush_best: 0,
            sounds_owned: 1,
            pack: 0,
            gift_day: 0,
            ad_day: 0,
            ads_today: 0,
            ads_watched: 0,
            interest: [0; 3],
            plays: [0; COUNT],
            wins: [0; COUNT],
        }
    }
}

impl Save {
    /// İlerlemeyi siler; ses ve görünüm ayarları kalır.
    pub fn reset(&mut self) {
        *self = Save { sound: self.sound, music: self.music, dark: self.dark, ..Save::default() };
    }

    pub fn unlocked(&self, level: usize) -> bool {
        level == 0 || (level < COUNT && (self.stars[level - 1] > 0 || self.stars[level] > 0))
    }

    /// Sıradaki bitirilmemiş bölüm.
    pub fn next_level(&self) -> usize {
        self.stars.iter().position(|&s| s == 0).unwrap_or(COUNT - 1)
    }

    pub fn postcards(&self) -> u32 {
        self.stars.iter().filter(|&&s| s > 0).count() as u32
    }

    pub fn record_level(&mut self, level: usize, stars: u32) -> Reward {
        let new_postcard = self.stars[level] == 0;
        let drops = if new_postcard { 50 + stars * 10 } else { 10 + stars * 5 };
        self.stars[level] = self.stars[level].max(stars as u8);
        let complete_set = new_postcard && self.postcards() % POSTCARD_SET == 0;
        let gift = if complete_set { SET_GIFT } else { 0 };
        self.drops += drops + gift;
        Reward { drops, new_postcard, gift }
    }

    pub fn daily_done(&self, day: u32) -> bool {
        self.daily_day == day
    }

    /// Kesilmemiş gün serisi.
    pub fn streak(&self, day: u32) -> u32 {
        if self.daily_day == day || self.daily_day + 1 == day {
            self.streak
        } else {
            0
        }
    }

    /// Günde bir kez ödül verir.
    pub fn record_daily(&mut self, day: u32) -> u32 {
        if self.daily_done(day) {
            return 0;
        }
        self.streak = self.streak(day) + 1;
        self.daily_day = day;
        let reward = 80 + (self.streak - 1).min(7) * 10;
        self.drops += reward;
        reward
    }

    /// Trafik Saati'nde bitirilen her çini.
    pub fn record_rush(&mut self, finished: u32) -> u32 {
        self.rush_best = self.rush_best.max(finished);
        self.drops += 12;
        12
    }

    pub fn spend(&mut self, amount: u32) -> bool {
        let enough = self.drops >= amount;
        if enough {
            self.drops -= amount;
        }
        enough
    }

    pub fn buy_joker(&mut self, joker: Joker) -> bool {
        let bought = self.spend(joker.price());
        if bought {
            self.jokers[joker as usize] += 1;
        }
        bought
    }

    /// Paket: her jokerden `BUNDLES[i].0` tane. Para yetmezse `false`.
    pub fn buy_bundle(&mut self, index: usize) -> bool {
        let (each, price) = BUNDLES[index];
        let bought = self.spend(price);
        if bought {
            for count in self.jokers.iter_mut() {
                *count += each;
            }
        }
        bought
    }

    pub fn use_joker(&mut self, joker: Joker) -> bool {
        let owned = self.jokers[joker as usize] > 0;
        if owned {
            self.jokers[joker as usize] -= 1;
        }
        owned
    }

    pub fn owns(&self, shelf: Shelf, index: usize) -> bool {
        let mask = match shelf {
            Shelf::Car => self.cars_owned,
            Shelf::Road => self.roads_owned,
            Shelf::Sound => self.sounds_owned,
        };
        mask & (1 << index) != 0
    }

    /// Sahipse seçer, değilse satın alıp seçer. Para yetmezse `false`.
    pub fn choose(&mut self, shelf: Shelf, index: usize) -> bool {
        if !self.owns(shelf, index) {
            if !self.spend(shelf.items()[index].price) {
                return false;
            }
        }
        match shelf {
            Shelf::Car => {
                self.cars_owned |= 1 << index;
                self.car = index;
            }
            Shelf::Road => {
                self.roads_owned |= 1 << index;
                self.road = index;
            }
            Shelf::Sound => {
                self.sounds_owned |= 1 << index;
                self.pack = index;
            }
        }
        true
    }

    pub fn selected(&self, shelf: Shelf) -> usize {
        match shelf {
            Shelf::Car => self.car,
            Shelf::Road => self.road,
            Shelf::Sound => self.pack,
        }
    }

    pub fn gift_ready(&self, day: u32) -> bool {
        self.gift_day != day
    }

    pub fn claim_gift(&mut self, day: u32) -> u32 {
        if !self.gift_ready(day) {
            return 0;
        }
        self.gift_day = day;
        self.drops += DAILY_GIFT;
        DAILY_GIFT
    }

    /// Mağazada bugün kalan ödüllü reklam hakkı.
    pub fn ads_left(&self, day: u32) -> u32 {
        AD_CAP - if self.ad_day == day { self.ads_today.min(AD_CAP) } else { 0 }
    }

    pub fn reward_shop_ad(&mut self, day: u32) -> u32 {
        if self.ads_left(day) == 0 {
            return 0;
        }
        if self.ad_day != day {
            (self.ad_day, self.ads_today) = (day, 0);
        }
        self.ads_today += 1;
        self.drops += AD_DROPS;
        AD_DROPS
    }

    /// Kopyalanıp gönderilebilen oyun testi özeti.
    pub fn report(&self) -> String {
        let mut lines = vec![
            "Tint Town v3 test raporu".to_owned(),
            format!("damla {} · izlenen test reklamı {}", self.drops, self.ads_watched),
            format!(
                "ürün ilgisi: başlangıç {} · kavanoz {} · reklamsız {}",
                self.interest[0], self.interest[1], self.interest[2]
            ),
            format!("trafik saati rekoru {}", self.rush_best),
            "bölüm: deneme/kazanma, yıldız".to_owned(),
        ];
        for (i, level) in LEVELS.iter().enumerate() {
            if self.plays[i] > 0 || self.stars[i] > 0 {
                lines.push(format!("{} {}: {}/{}, {}", i + 1, level.name, self.plays[i], self.wins[i], self.stars[i]));
            }
        }
        lines.join("\n")
    }

    pub fn encode(&self) -> String {
        let join = |values: &[u32]| values.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
        let stars: Vec<u32> = self.stars.iter().map(|&s| s as u32).collect();
        [
            format!("drops={}", self.drops),
            format!("stars={}", join(&stars)),
            format!("jokers={}", join(&self.jokers)),
            format!("styles={}", join(&[self.cars_owned, self.roads_owned, self.car as u32, self.road as u32])),
            format!("settings={}", join(&[self.sound as u32, self.music as u32, self.dark as u32])),
            format!("daily={}", join(&[self.daily_day, self.streak])),
            format!("rush={}", self.rush_best),
            format!("lang={}", self.lang),
            format!("packs={}", join(&[self.sounds_owned, self.pack as u32])),
            format!("shop={}", join(&[self.gift_day, self.ad_day, self.ads_today, self.ads_watched])),
            format!("interest={}", join(&self.interest)),
            format!("plays={}", join(&self.plays)),
            format!("wins={}", join(&self.wins)),
        ]
        .join("\n")
    }

    /// Bozuk ya da eksik satırlar varsayılan değerde kalır.
    pub fn decode(text: &str) -> Save {
        let mut save = Save::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let Ok(values) = value.split(',').map(|v| v.trim().parse::<u32>()).collect::<Result<Vec<_>, _>>() else {
                continue;
            };
            match (key, values.as_slice()) {
                ("packs", &[owned, pack]) => {
                    save.sounds_owned = owned | 1;
                    if (pack as usize) < SOUNDS.len() && save.owns(Shelf::Sound, pack as usize) {
                        save.pack = pack as usize;
                    }
                }
                ("shop", &[gift, day, today, watched]) => {
                    (save.gift_day, save.ad_day, save.ads_today, save.ads_watched) = (gift, day, today, watched);
                }
                ("interest", &[a, b, c]) => save.interest = [a, b, c],
                ("plays", values) => save.plays.iter_mut().zip(values).for_each(|(slot, &v)| *slot = v),
                ("wins", values) => save.wins.iter_mut().zip(values).for_each(|(slot, &v)| *slot = v),
                ("drops", &[drops]) => save.drops = drops,
                ("stars", stars) => {
                    for (slot, &s) in save.stars.iter_mut().zip(stars) {
                        *slot = s.min(3) as u8;
                    }
                }
                ("jokers", &[a, b, c]) => save.jokers = [a, b, c],
                ("styles", &[cars, roads, car, road]) => {
                    save.cars_owned = cars | 1;
                    save.roads_owned = roads | 1;
                    if (car as usize) < CARS.len() && save.owns(Shelf::Car, car as usize) {
                        save.car = car as usize;
                    }
                    if (road as usize) < ROADS.len() && save.owns(Shelf::Road, road as usize) {
                        save.road = road as usize;
                    }
                }
                ("settings", &[sound, music, dark]) => {
                    (save.sound, save.music, save.dark) = (sound != 0, music != 0, dark != 0);
                }
                ("daily", &[day, streak]) => (save.daily_day, save.streak) = (day, streak),
                ("rush", &[best]) => save.rush_best = best,
                ("lang", &[lang]) if lang <= 7 => save.lang = lang,
                _ => {}
            }
        }
        save
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_round_trips_and_survives_garbage() {
        let mut save = Save::default();
        save.drops = 1000;
        save.record_level(0, 3);
        assert!(save.choose(Shelf::Car, 3) && save.choose(Shelf::Road, 1));
        save.record_daily(20_000);
        save.record_rush(4);
        save.dark = true;
        assert_eq!(Save::decode(&save.encode()), save);
        assert_eq!(Save::decode("çöp\nstars=a,b\nstyles=0,0,99,99"), Save::default());
    }

    #[test]
    fn levels_unlock_in_order_and_replays_pay_less() {
        let mut save = Save::default();
        assert!(save.unlocked(0) && !save.unlocked(1));
        let first = save.record_level(0, 2);
        assert!(save.unlocked(1) && first.new_postcard);
        let again = save.record_level(0, 3);
        assert!(!again.new_postcard && again.drops < first.drops);
        assert_eq!(save.stars[0], 3);
    }

    #[test]
    fn every_fifth_postcard_brings_a_gift() {
        let mut save = Save::default();
        let gifts: Vec<u32> = (0..10).map(|level| save.record_level(level, 1).gift).collect();
        assert_eq!(gifts, [0, 0, 0, 0, 150, 0, 0, 0, 0, 150]);
    }

    #[test]
    fn daily_pays_once_and_counts_streaks() {
        let mut save = Save::default();
        assert_eq!(save.record_daily(100), 80);
        assert_eq!(save.record_daily(100), 0);
        assert_eq!(save.record_daily(101), 90);
        assert_eq!(save.streak(102), 2);
        assert_eq!(save.streak(103), 0);
        assert_eq!(save.record_daily(105), 80);
    }

    #[test]
    fn bundles_are_cheaper_than_single_jokers() {
        let single: u32 = Joker::ALL.iter().map(|j| j.price()).sum();
        for (each, price) in BUNDLES {
            assert!(price < single * each, "paket tek tek almaktan ucuz olmalı");
        }
        let mut save = Save::default();
        save.drops = BUNDLES[0].1;
        let before = save.jokers;
        assert!(save.buy_bundle(0));
        assert_eq!(save.jokers, before.map(|n| n + BUNDLES[0].0));
        assert!(!save.buy_bundle(0), "para bitti");
    }

    #[test]
    fn cannot_buy_without_enough_drops() {
        let mut save = Save::default();
        assert!(!save.choose(Shelf::Car, 4));
        assert_eq!((save.car, save.drops), (0, 120));
        assert!(save.buy_joker(Joker::Rain) && !save.buy_joker(Joker::Rain));
        assert_eq!(save.jokers[Joker::Rain as usize], 2);
    }

    #[test]
    fn gift_is_daily_and_shop_ads_are_capped() {
        let mut save = Save::default();
        assert_eq!((save.claim_gift(5), save.claim_gift(5), save.claim_gift(6)), (40, 0, 40));
        for _ in 0..AD_CAP {
            assert_eq!(save.reward_shop_ad(5), AD_DROPS);
        }
        assert_eq!((save.reward_shop_ad(5), save.ads_left(6)), (0, AD_CAP));
    }

    #[test]
    fn new_fields_survive_a_round_trip_and_old_saves_load() {
        let mut save = Save { drops: 900, pack: 0, ..Save::default() };
        save.choose(Shelf::Sound, 2);
        save.claim_gift(9);
        save.plays[20] = 4;
        save.interest = [1, 0, 2];
        assert_eq!(Save::decode(&save.encode()), save);
        // v2 kaydı: 15 bölümlük yıldız listesi.
        let old = Save::decode("drops=300\nstars=3,2,1,0,0,0,0,0,0,0,0,0,0,0,0");
        assert_eq!((old.drops, old.stars[2], old.next_level()), (300, 1, 3));
    }
}
