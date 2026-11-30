# Renk Turu: tasarım ve plan (v2)

Rengi solmuş bir İstanbul'un çevresinde dönen arabalar binaları yeniden boyar.
Her bölümün sonunda şehirde bir resim belirir ve kartpostal olarak albüme girer.

Tür olarak döngü / konveyör bulmacalarından (ör. Pixel Flow) uyarlanmıştır.
Fark: blok yok edilmez; şehir canlanır, ses çıkarır ve hatıra bırakır.

## Temel kurallar

1. Amaç: şehirdeki her binayı boyamak.
2. Boyanmamış binanın ortasındaki küçük kare istediği rengi gösterir.
3. Otoparkta üç sıra vardır; yalnızca öndeki araba gönderilebilir.
4. Arabanın bir rengi ve boya miktarı vardır.
5. Gönderilen araba döngü yolda bir tur atar.
6. Bulunduğu noktadan içeri dik bakar: gördüğü ilk boyanmamış bina kendi rengindeyse boyar.
7. Boyası biten araba ayrılır; kalan araba 5 yerlik cebe girer.
8. Aynı anda yolda en fazla 5 araba olur.
9. Cep doluyken bir araba daha gelirse oyun biter.
10. Yıldız: cepte en çok 0-2 araba beklediyse 3, 3-4 ise 2, daha çoksa 1.

## Oyun modları

| Mod | Ne oynanır | Fark | Ödül (damla) |
|-----|-----------|------|--------------|
| Yolculuk | 15 İstanbul bölümü, sırayla açılır | Temel kurallar | ilk geçiş 50 + yıldız × 10; tekrar 10 + yıldız × 5 |
| Günün Çinisi | Her gün yeni, simetrik bir çini deseni | Herkese aynı, günde bir ödül | 80 + seri × 10 (en çok +70) |
| Trafik Saati | Peş peşe küçük çiniler, süreye karşı | 75 sn; her çini +25 sn; arabalar hızlı | her çini 12 |
| Sakin | Açtığın bölümler | Kaybetmek yok: taşan araba sıraya döner | yok |

## Jokerler

| Joker | Etki | Fiyat |
|-------|------|-------|
| Ek Cep | O oyunda cebe 1 yer daha (bir kez) | 60 |
| Vinç | Sıradaki arkadaki arabalardan birini gönder | 80 |
| Yağmur | Cepteki bir arabanın tüm boyası şehre yağar | 100 |

Kaybedince bir kez **Devam et** (90 damla): cebe bir yer eklenir, yoldaki arabalar
sıraların başına döner. (Trafik Saati'nde yoktur.)

Jokerlerin hiçbiri boya dengesini bozmaz; bölüm her zaman bitirilebilir kalır.

## Para: Damla

Başlangıç: 120 damla ve her jokerden 1 tane. Harcama: joker, araba stili, yol teması.
Her 5 yeni kartpostalda 150 damla armağan. Gerçek parayla satış yoktur.

## Stiller

- Arabalar: Klasik, Taksi, Spor, Nostaljik Tramvay, Dolmuş.
- Yollar: Pastel, Gün Batımı, Nane, Okyanus.
- Görünüm: Açık (gündüz) ve Koyu (gece; boyanan binaların pencereleri yanar).

## Görsel dil: pastel cam

- Arkada yavaşça süzülen yumuşak renk bulutları.
- Buzlu cam paneller: yarı saydam dolgu, üstte parlama, ince ışıklı kenar, yumuşak gölge.
- Cam gibi parlayan yol, binalar ve araba tavanları.
- Şehir boyandıkça gölgeler döner (gün akar).

## Ses

- Her boyanan bina beş sesli dizide bir nota çalar; art arda boyama melodi olur.
- Araba kalkışı, park, uyarı, kazanma, kaybetme, joker ve damla sesleri.
- Çok hafif bir fon müziği (ayarlardan kapatılır).
- Sesler dosya değil, tarayıcıda üretilir (`web/renk.js`). **Android APK şimdilik sessizdir.**

## Teknik

- Rust + macroquad. Web (WASM), Android, bilgisayar.
- Mantık (testli, çizimden bağımsız): `game.rs`, `levels.rs`, `solver.rs`, `generator.rs`, `meta.rs`.
- Ekran: `main.rs`, `screens.rs`, `play.rs`, `scene.rs`, `ui.rs`, `draw.rs`, `theme.rs`.
- `platform.rs`: ses, kayıt, tarih. Web'de `web/renk.js` ile; kayıt tarayıcının yerel deposunda.
- `main` güncellenince GitHub Actions web sürümünü GitHub Pages'e, APK'yı "test" sürümüne koyar.

### Yeni bölüm eklemek

`levels.rs` içine kare resim ve üç araba sırası yazılır. Sıraları bulmak için:

    cargo test --lib -- --ignored --nocapture sira_ara

`cargo test` boya dengesini ve her bölümün çözülebildiğini denetler.

## Sonraki adımlar

- [ ] İnsan testi: jokerler anlaşılıyor mu, fiyatlar ve zorluk doğru mu?
- [ ] Android'de ses (macroquad ses kütüphanesi eklenecek)
- [ ] Daha çok kartpostal paketi (Kapadokya, İzmir...)
- [ ] Başarımlar ve paylaşılabilir günlük sonuç
- [ ] itch.io sayfası ve kapak görseli
