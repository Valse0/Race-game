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

pub const COUNT: usize = 24;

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
            "V2 O5 O3 Y4 P1",
            "G4 P7 G4 V10 V4",
            "G4 P6 V10",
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
            "O5 Y5 B10 B8 G7 B6",
            "Y5 Y8 B10 G3 B10 B6",
            "O6 P1 P9 O1",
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
            "Y4 O7 O4 B10",
            "O9 Y2 B5 O4 B10 B6 B10 B9",
            "B6 O5 O5 B4",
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
            "B1 Y2 V1",
            "O10 O9 O7 O4 O3 B10 B10 B6 B10 B10",
            "O8 G8 G1",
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
            "G5 V3 P10",
            "V10 V7 B4",
            "Y8 O4 B10 Y1 P3 P10 P9 B6 P10",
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
            "O5 Y4 P1 V8 V10 V3 V10 B10",
            "O6 O7 G2 V9",
            "V6 O9 O10",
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
            "O5 V5 Y2 G4 B4 V10",
            "O2 P1 O5 Y4 V4 P5 G6 P4 B9 V5 P4 V10 V10",
            "Y4 Y5 O10 B7 V10 P5 G4",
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
            "V4 B5 V4 Y5 P10 P3",
            "Y7 G8 B4 O9 P4 O6 P5",
            "Y4 Y2 P4 P10 V2 B10 P10 O10 P10 B8",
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
            "Y8 G5 Y4 O4 P4 V5 B10 B10 G4 B9 V10 G3 V10 V10",
            "P4 P10 B10 V5",
            "O10 P4 B5",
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
            "G10 V8 Y4 P5 B10 V4 B10",
            "P5 O4 B4 P8 B4 P4 B4 B6 V1 G2",
            "P5 O4 B5 P5 B5 V5 B10 Y4 G8",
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
            "G10 O4 V4 P4 B10 B10 Y5 B10",
            "P4 B1 P9 G4 Y10 B9 G2 Y4",
            "P4 G4 O4 Y1 O4 P5 B6 B10 B6",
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
            "O6 G4 B4 B8 B5 G10 Y8",
            "O5 O4 O5 P6 G10 G9 G8 G10 G9 G8 Y4 V3",
            "G10 G1 B7",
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
            "Y4 Y2 G10 P2 P5 G3 B18 P8 O10 V10 V12",
            "V5 B1 P9 Y11 O6 G6 O6",
            "Y4 V3 O7 Y4 Y5 B19 O4 O9 O5 B8",
        ],
    },
    Level {
        name: "RUMELİ",
        title: "Yelkenli",
        note: "Hisarın önünden rüzgârla.",
        art: &[
            "GGGGGGGGGGGGGG",
            "GGGGGGVGGGYYGG",
            "GGGGGGVGGGYYGG",
            "GGGGGPVOGGYYGG",
            "GGGGPPVOOGGGGG",
            "GGGGPPVOOGGGGG",
            "GGGPPPVOOOGGGG",
            "GGGPPPVOOOOGGG",
            "GGPPPPVOOOOGGG",
            "GGVVVVVVVVVVGG",
            "BBBVVVVVVVVVBB",
            "BBBBVVVVVVBBBB",
            "BGBBGGBBGGBBGG",
            "BBBBBBBBBBBBBB",
        ],
        queues: [
            "G16 V7 O4 B5 B10 V4 Y2",
            "V14 O6 V8 G20 B19 G20 G20 G9 P3",
            "Y4 P4 P4 G7 O6 P4",
        ],
    },
    Level {
        name: "BELGRAD",
        title: "Kelebek",
        note: "Ormanda bir mola.",
        art: &[
            "GGGGGGGGGGGGGGGG",
            "GGGGGGGGGGGGGGGG",
            "GGPPPPPBBPPPPPGG",
            "GPPYYPPBBPPYYPPG",
            "GPYYYYPBBPYYYYPG",
            "GPYYYYPBBPYYYYPP",
            "GPPYYPPBBPPYYPPG",
            "GPPPPPPBBPPPPPPG",
            "GGGVVVGBBGVVVGGG",
            "GGVVVVVBBVVVVVGG",
            "GGVVOOVBBVOOVVGG",
            "GGVVOOVBBVOOVVGG",
            "GGVVOVVBBVVOVVGG",
            "GGGVVVVBBVVVVGGG",
            "GGGGGGGGGGGGGGGG",
            "GGGGGGGGGGGGGGGG",
        ],
        queues: [
            "P3 P15 P9 Y3 Y7 B11 B5 G8",
            "Y14 V2 B4 G20 V4 V10 P9 O8 V7",
            "V14 O2 G20 G20 B4 P5 V7 G14 P6 G20 G5",
        ],
    },
    Level {
        name: "ŞİLE",
        title: "Deniz Feneri",
        note: "Karadeniz'e göz kırpar.",
        art: &[
            "YVVVVVVVVVVVVVVY",
            "YYYYVVVPPVVVYYYY",
            "YYYYYYYYYYYYYYYY",
            "YYYYYYYYYYYYYYYY",
            "YYYYVVPPPPVVYYYY",
            "YVVVVVPPPPVVVVVY",
            "VVVVVVOOOOVVVVVV",
            "VVVVVVOOOOVVVVVV",
            "VVVVVPPPPPPVVVVV",
            "VVVVVPPPPPPVVVVV",
            "VVVVVOOOOOOVVVVV",
            "VVVVVPOOOOPVVVVV",
            "VVVVVPPPPPPVVVVV",
            "VVGGGGGGGGGGGGVV",
            "BBBBGGGGGGGGGBBB",
            "BBBBGGGGGGGGGBBB",
        ],
        queues: [
            "O4 B11 Y6 V20 V2 B3 G16 P5 O6 Y15",
            "V17 O4 P10 Y5 V5 P7 G5 Y12 V4 V19 G2 V17",
            "G7 Y4 V8 P8 Y2 Y8 O4 V20",
        ],
    },
    Level {
        name: "ARNAVUTKÖY",
        title: "Karpuz",
        note: "Yaz, sahilde dilim dilim.",
        art: &[
            "BBBBBBBBBBBBBBBB",
            "BBBBBBBBBBBBBBBB",
            "BBBBBBBBBBBBBBBB",
            "BBBBBBBBBBBBBBBB",
            "BBBBBBBBBBBBBBBB",
            "BGYPPPPPPPPPPYGB",
            "BGYPVVPVVPVVPYGB",
            "BGYPPPPPPPPPPYGB",
            "BGGYPPVPPVPPYGGB",
            "BBGYYPVPPVPYYGBB",
            "BBGGYYPPPPYYGGBB",
            "BBBGGYYYYYYGGBBB",
            "BBBBGGGGGGGGBBBB",
            "BBBBBBGGGGBBBBBB",
            "BBBBBBBBBBBBBBBB",
            "BBBBBBBBBBBBBBBB",
        ],
        queues: [
            "B17 B20 G5 B20 G11 B1 P6 P4 V3",
            "B20 P7 P5 P8 G4 B20 B20 B6 Y12",
            "B20 V7 P4 Y4 G7 G5 B10 Y4 Y2 P4",
        ],
    },
    Level {
        name: "KAPALIÇARŞI",
        title: "Nazar",
        note: "Dükkânın kapısında asılı.",
        art: &[
            "PPPPPPVVVVPPPPPP",
            "PPPPVVBBBBVVPPPP",
            "PPPVBBBBBBBBVPPP",
            "PPVBBBYYYYBBBVPP",
            "PVBBYYYYYYYYBBVP",
            "PVBBYYGGGGYYBBVP",
            "VBBYYGGVVOGYYBBV",
            "VBBYYGVVVVGGYBBV",
            "VBBYYGVVVVGGYBBV",
            "VBBYYGGVVGGYYBBV",
            "PVBBYYGGGGYYBBVP",
            "PVBBYYYGGYYYBBVP",
            "PPVBBBYYYYBBBVPP",
            "PPPVBBBBBBBBVPPP",
            "PPPPVVBBBBVVPPPP",
            "PPPPPPVVVVPPPPPP",
        ],
        queues: [
            "Y11 P20 Y12 B10 Y6 G4 B3 B20",
            "G7 V16 Y4 V18 V17 B16 G2 G6 P3",
            "P20 P20 Y11 P5 G4 O1 V1 B4 B15",
        ],
    },
    Level {
        name: "BEYKOZ",
        title: "Baykuş",
        note: "Gece nöbeti onda.",
        art: &[
            "BBBBBBBBBBBBBBBBBB",
            "BBBBOBBBBBBBBOOBBB",
            "BBBOOOBBBBBBOOOBBB",
            "BBBOOOOOOOOOOOOBBB",
            "BBBOOOOOOOOOOOOBBB",
            "BBBBYYYYOOYYYYBBBB",
            "BBBBYVVYYYYVVYBBBB",
            "BBBOYVVVYYVVVYOBBB",
            "BBBOYYYYYYYYYYOBBB",
            "BBBOOYYYYYYYYOOBBB",
            "BBBOOOPPPPPPOOOBBB",
            "BBBOOPPPPPPPPOOBBB",
            "BBBOOPPPPPPPPOOBBB",
            "BBBBOPPPPPPPPOBBBB",
            "BBBBOOPPPPPPOOBBBB",
            "BBBBBOOYPPPYOBBBBB",
            "GVVVVVVYVVVYVVVVVG",
            "GGGGGGGGGGGGGGGGGG",
        ],
        queues: [
            "V10 O5 P6 B20 B10 P5 Y8 B5 P4 O1",
            "P4 B20 Y8 V4 G5 P8 B20 B20 Y20 O20",
            "O4 Y4 P6 P6 G15 B20 O6 B20 O5 V10 O20 O5",
        ],
    },
    Level {
        name: "SARIYER",
        title: "Yunus",
        note: "Boğaz'da gören şanslıdır.",
        art: &[
            "PPPPPPPPPPPPPPPPPP",
            "PPPPPPPPPPPPPPPPPP",
            "PPPPPPPPPVVPPPPPPP",
            "PPPPPPPPPVVVPPPPPP",
            "PPPPPPVVVVVVVPPPPP",
            "PPPPPVVVVVVVYVVPPP",
            "PPPPVVVVVVVVVVVVPP",
            "PPPPVVVVPPPYOOVVVP",
            "PPPVVVVPPYYYYOPPPP",
            "PPPVVVPPYYYYYOOPPP",
            "PPPVVVPYYYYYYOPPPP",
            "PPVVVVYYYYYYBOBPPP",
            "BBVVVVBBBBBBBBBBBB",
            "BBVVVVBBBBBBBBBBBB",
            "BVBBBBBBBBBBBBBBBB",
            "BGGBBBGBBBGGBBGGBB",
            "GGGGBGGGBGGGGGGGGB",
            "BBBBBBBBBBBBBBBBBB",
        ],
        queues: [
            "V9 Y8 O3 B6 P20 V5 P20 V7 P20 G5 P4 P16",
            "B11 Y4 Y4 P5 V4 Y5 B12 V5 P18 P20 Y2",
            "P7 V9 G17 V10 B6 O4 B4 V4 B20 V4 B20 V6",
        ],
    },
    Level {
        name: "PİERRE LOTİ",
        title: "Ay Işığı",
        note: "Tepeden Haliç uyurken.",
        art: &[
            "BBBBBBBBBBBBBBBBBB",
            "BBBBBBBBBBBBBYBBPB",
            "BBBPBBBBPBBBBBYBPB",
            "BBBBBBBBBBBBBBYYBB",
            "BBBBBBBBBBBBBBYYBB",
            "BBBBBBBBBBBBBYYYBB",
            "BBBBBBBBBBBBYYYBBB",
            "BBPBPBBBBBYYYYYBBB",
            "BBPPPPBBBBBBBBBBBB",
            "BBBOOOBBBBBBBBBBPB",
            "BBBOYOBBBBBBBBBBBB",
            "BVVOYOBBBBBBBBBBBB",
            "VVVVVVVVVPPBGGGGGB",
            "VVVVVVVVVOOGGGGGGG",
            "VVVVVVVVGOOGGGGGGG",
            "VVVVVVVGGGGGGGGGGG",
            "VVVVVVVGGGGGGGGGGG",
            "VVVVVVVGGGGGGGGGGG",
        ],
        queues: [
            "V4 Y4 O5 O4 B20 V10 O2 B20 B20 V8 V7",
            "B20 P5 Y5 G20 B20 P5 G11 V5 B20 B6 V5",
            "Y5 B13 B20 V10 G3 G19 Y5 P3 B20",
        ],
    },
    Level {
        name: "SÜLEYMANİYE",
        title: "Minareler",
        note: "Gün batarken siluet.",
        art: &[
            "BBBVVVVVVVVVVVVVVBBB",
            "BBVVVVVVVVVVVVVVVVBB",
            "VVVVVVVVVPPVVVVVVVVV",
            "VVVVGPPPPPPPPPPGVVVV",
            "VVGVGPPPPPPPPPPGVVGV",
            "VVGPGPPPPPPPPPPGPPGV",
            "VVGPGPPOOOOOOPPGPPGV",
            "VPGPGPOOOOYOOOPGPPGV",
            "PPGPGOOOGGGGGOOGPPGP",
            "PPBPBOOGGGGGGOOBPPBP",
            "PPGOGOGGGGGGGGOGOPGP",
            "PPGOGGGGGGGGGGGGOPGP",
            "PPGOGGGGGGGGGGGGOPGP",
            "PPGOGGGGGGGGGGGGOPGP",
            "PPGOGGYGYGGGGYGGGPGP",
            "PPGOGGYGYGYYGYGGGPGP",
            "BBBBGBBGYBBBBYGGBBBB",
            "BBBBBBBBBBBBBOOBBBBB",
            "BBBOBBBBBBBBBBBBBBBB",
            "BBBBBBBBOOBBBBBBBOOB",
        ],
        queues: [
            "G13 O10 G12 O4 P8 B11 G2 P20 O6 O8 B20 P4 V7 Y1",
            "O4 G5 G17 B16 G16 B20 G7 G13 P20 B9 G4 O3 G9 P12",
            "V20 Y4 V20 P20 G15 Y6 V20 B5 O6 V3",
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
    use crate::solver::{careless_win_rate, solve, solve_within, spam_win_rate};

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
        assert!(rates[0] >= 95 && rates[1] >= 95, "ilk bölümler öğretici olmalı: {rates:?}");
        assert!(rates[6..].iter().all(|&r| r <= 25), "{rates:?}");
        assert!(rates[COUNT - 3..].iter().all(|&r| r <= 20), "son bölümler zor olmalı: {rates:?}");
    }

    /// Yeni resim için otopark sırası bulur (boş sırası olan bölümler için).
    /// Çözülebilir bir sıradan başlar, hedef zorluğa doğru küçük değişiklikler dener.
    /// cargo test --release --lib -- --ignored --nocapture sira_ara
    #[test]
    #[ignore]
    fn sira_ara() {
        // Dalgalı eğri: zor bölümlerden sonra bir nefes.
        const TARGET: [u32; COUNT] =
            [100, 90, 65, 35, 28, 22, 14, 18, 8, 12, 6, 9, 4, 6, 3, 12, 6, 4, 8, 3, 5, 2, 3, 1];
        // ARA="3,5,7" mevcut sıraları da baştan iyileştirir.
        let asked: Vec<usize> = std::env::var("ARA").map_or(Vec::new(), |v| v.split(',').filter_map(|x| x.parse().ok()).collect());
        let empty: Vec<usize> =
            (0..COUNT).filter(|&i| LEVELS[i].queues[0].is_empty() || asked.contains(&i)).collect();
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
        eprintln!("basla {index}");
        if !LEVELS[index].queues[0].is_empty() {
            columns = build(index).queues.iter().map(|q| q.iter().map(|c| (c.color, c.paint)).collect()).collect();
        }
        let miss = |columns: &[Vec<(u8, u32)>]| {
            let game = Game::new(board.clone(), queues_from(columns));
            solve_within(&game, 6000)?;
            // Hızlı hızlı dokunan oyuncu da hedefi aşmamalı.
            let spam = spam_win_rate(|| Game::new(board.clone(), queues_from(columns)), 25);
            let cap = if index < 3 { 60 } else { target.clamp(5, 25) };
            Some(careless_win_rate(&game, 300).abs_diff(target) + spam.saturating_sub(cap))
        };
        let mut best = miss(&columns).unwrap_or(u32::MAX);
        let started = std::time::Instant::now();
        while best > 3 && started.elapsed().as_secs() < 100 {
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
