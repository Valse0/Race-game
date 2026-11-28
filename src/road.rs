//! Sonsuz yol: düz parçalar ve yumuşak virajlar.

pub const WIDTH: f32 = 480.0;
pub const ROAD_HALF: f32 = 95.0;
const MIN_X: f32 = 125.0;
const MAX_X: f32 = WIDTH - MIN_X;
/// Virajın en dik yeri (yatay / ileri). Araba buna yetişebilmeli.
pub const MAX_SLOPE: f32 = 0.6;

#[derive(Clone, Copy)]
struct Segment {
    start: f32,
    len: f32,
    from: f32,
    to: f32,
}

pub struct Road {
    segments: Vec<Segment>,
    seed: u64,
}

impl Road {
    pub fn new(seed: u64) -> Self {
        let first = Segment { start: 0.0, len: 700.0, from: WIDTH / 2.0, to: WIDTH / 2.0 };
        Road { segments: vec![first], seed: seed | 1 }
    }

    /// 0..1 arası sözde rastgele sayı (xorshift).
    pub fn random(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed % 10_000) as f32 / 10_000.0
    }

    /// Yolu `distance` noktasına kadar üretir, `behind` gerisini siler.
    pub fn extend(&mut self, distance: f32, behind: f32) {
        loop {
            let last = *self.segments.last().expect("yol boş olamaz");
            let end = last.start + last.len;
            if end > distance {
                break;
            }
            let from = last.to;
            let (len, to) = if last.from != last.to && self.random() < 0.45 {
                (120.0 + self.random() * 240.0, from) // düzlük
            } else {
                let shift = 70.0 + self.random() * 130.0;
                // Kenara yakınsa ortaya doğru dön, değilse rastgele.
                let right = if from - shift < MIN_X {
                    true
                } else if from + shift > MAX_X {
                    false
                } else {
                    self.random() < 0.5
                };
                let to = (from + if right { shift } else { -shift }).clamp(MIN_X, MAX_X);
                // smoothstep eğrisinin en büyük eğimi 1.5 * fark / uzunluk
                (1.5 * (to - from).abs() / MAX_SLOPE + 20.0, to)
            };
            self.segments.push(Segment { start: end, len, from, to });
        }
        self.segments.retain(|s| s.start + s.len >= behind);
    }

    /// Verilen mesafede yolun orta noktası.
    pub fn center(&self, distance: f32) -> f32 {
        let seg = self
            .segments
            .iter()
            .find(|s| distance < s.start + s.len)
            .or(self.segments.last())
            .expect("yol boş olamaz");
        let t = ((distance - seg.start) / seg.len).clamp(0.0, 1.0);
        seg.from + (seg.to - seg.from) * t * t * (3.0 - 2.0 * t)
    }
}
