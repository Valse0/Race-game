# Tint Town: tasarım ve plan (v3)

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
9. **Yoldaki her arabanın cepte yeri ayrılıdır** (v3). Boş yer yoksa sıradan araba çıkamaz.
10. Cep dolu, yol boş ve cepteki hiçbir araba boyayamıyorsa oyun biter.
11. Yıldız: cepte en çok 0-2 araba beklediyse 3, 3-4 ise 2, daha çoksa 1.

### Kural 9 neden eklendi?

Gerçek bir oyuncu, düşünmeden sıralara ve cebe hızlı hızlı dokunarak 6-7 bölüm geçti.
Yoldaki arabalar cepte yer kaplamadığı için cep fiilen 10 arabalıktı.
Hızlı dokunan bir botla (`solver::spam_win_rate`) ölçüm, kazanma oranı (%):

| Bölüm | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 |
|-------|---|---|---|---|---|---|---|---|---|----|----|----|----|----|----|
| v2 | 100 | 100 | 100 | 93 | 98 | 90 | 90 | 46 | 65 | 62 | 93 | 47 | 77 | 20 | 30 |
| v3 | 100 | 100 | 45 | 20 | 13 | 14 | 6 | 2 | 6 | 13 | 6 | 1 | 4 | 0 | 3 |

16-50. bölümler: 0-7. İlk iki bölüm bilerek serbesttir (öğrenme).
`rapid_tapping_does_not_beat_the_levels` testi bu sınırı korur.

## Bölümler

60 bölüm: 8×8'den 22×22'ye. Bölüm haritası ve albüm dört sayfadır (sayfa başına 15). 51-60. bölümler "çok zor" gruptur (sıra arama hedefi 0-2 serbest tur).
Her bölümün sırası `sira_ara` testiyle hesaplanır; zorluk eğrisi `TARGET` dizisindedir.
Bölüm 25-50 aynı dengeyle yeni resimler getirir (Kız Kulesi, tramvay, uçurtma, ördek...).

## Oyun modları

| Mod | Ne oynanır | Fark | Ödül (damla) |
|-----|-----------|------|--------------|
| Yolculuk | 60 İstanbul bölümü, sırayla açılır | Temel kurallar | ilk geçiş 50 + yıldız × 10; tekrar 10 + yıldız × 5 |
| Günün Çinisi | Her gün yeni, simetrik 14×14 çini, 5 renk | Herkese aynı, günde bir ödül | 80 + seri × 10 (en çok +70) |
| Trafik Saati | Peş peşe 10×10 çiniler, süreye karşı | 80 sn; her çini +24 sn; arabalar hızlı | her çini 12 |
| Sakin | Açtığın bölümler | Kaybetmek yok: araba sıraya döner | yok |

## Jokerler

| Joker | Etki | Fiyat |
|-------|------|-------|
| Ek Cep | O oyunda cebe 1 yer daha (bir kez) | 60 |
| Vinç | Sıradaki arkadaki arabalardan birini gönder | 80 |
| Yağmur | Cepteki bir arabanın tüm boyası şehre yağar | 100 |

Kaybedince bir kez **devam**: 90 damla ya da test reklamı. Cebe bir yer eklenir,
yoldaki arabalar sıraların başına döner. (Trafik Saati'nde yoktur.)

## Para kazanma planı

**Şu an her şey test modudur: gerçek ödeme ve gerçek reklam yoktur.**

- Damla: bölüm ödülleri, günlük hediye (40, mağazanın en altında), ödüllü reklam (40, günde 5).
- Ödüllü reklam yerleri: mağaza, bölüm ödülünü 2×, kaybedince devam.
- Geçiş (zorunlu) reklam yok: erken testte oyuncuyu kaçırır.
- Can sistemi yok.
- "Yakında" ürünleri: Başlangıç Paketi, Damla Kavanozu, Reklamsız. Fiyatlar
  deneme amaçlıdır; dokunuşlar ilgi olarak sayılır.
- Mağaza: 8 araba (Çiçekli, Gökkuşağı, Altın yeni), 7 yol (Lavanta, Şeker, Neon yeni), 4 ses paketi, 3 joker ve iki joker paketi (1 ya da 3 adet her jokerden, indirimli). Günlük hediye ve reklam bölümü en altta, tüm tekliflerin sonunda.

Aşamalar:

1. **Şimdi:** aile ve arkadaş testi, test raporuyla.
2. **Web portalı:** ör. CrazyGames. Yalnızca kendi reklam SDK'ları kullanılabilir
   (ödüllü + oyun arası), gelir paylaşımlıdır. `ads.rs` bu SDK'ya bağlanır.
3. **Mobil mağaza:** reklam SDK'sı, uygulama içi satın alma, geliştirici hesabı,
   gizlilik metni ve yaş derecelendirmesi gerekir.

## Ölçerek karar verme

Büyük casual stüdyoların ortak yöntemi: küçük bir kitleye aç, bölüm başına
başarısızlık ve geri dönüş oranlarını ölç, zorluğu veriye göre ayarla.

- Ayarlar > **Test raporunu göster**: bölüm başına deneme/kazanma/yıldız,
  izlenen test reklamı, ürün ilgisi, Trafik Saati rekoru. Rapor cihazda tutulur,
  hiçbir yere gönderilmez.
- Önerilen hedefler (deneme başına kazanma): 1-3. bölüm %90+, 4-10 %40-70,
  11 ve sonrası %20-50.
- Karar kuralı: bir bölümde kazanmak ortalama 5+ deneme istiyorsa kolaylaştır;
  herkes ilk denemede geçiyorsa zorlaştır.
- Yayından sonra: geri dönüş (1. gün, 7. gün). Casual/puzzle Android için anılan
  kaba kıyas: 1. gün %28-32, 7. gün %9-12. Bunu ölçmek analitik eklemeyi gerektirir.

## Görsel dil: pastel cam

- Arkada yavaşça süzülen yumuşak renk bulutları.
- Buzlu cam paneller, cam gibi parlayan yol, binalar ve araba tavanları.
- Hareket eden arabanın arkasında renkli iz ve puflar; boyanan binadan kıvılcım.
- Cepte, yoldaki arabaya ayrılan yer o renkte boş yuva olarak görünür.
- Şehir boyandıkça gölgeler döner (gün akar).

## Ses

- Boyama melodisi 16 notalık bir tur. Paketler: Kalimba, Cam Çan, Piyano, Retro.
- Yolda araba varken hafif motor uğultusu.
- Sesler dosya değil, tarayıcıda üretilir (`web/renk.js`). **Android APK sessizdir.**

## Teknik

- Rust + macroquad. Web (WASM), Android, bilgisayar.
- Mantık (testli, çizimden bağımsız): `game.rs`, `levels.rs`, `solver.rs`, `generator.rs`, `meta.rs`.
- Ekran: `main.rs`, `screens.rs`, `play.rs`, `scene.rs`, `ui.rs`, `draw.rs`, `theme.rs`, `ads.rs`.
- `platform.rs`: ses, kayıt, tarih, rapor. Web'de `web/renk.js` ile.
- `main` güncellenince GitHub Actions web sürümünü GitHub Pages'e, APK'yı "test" sürümüne koyar.

### Yeni bölüm eklemek

`levels.rs` içine kare resim ve üç araba sırası yazılır. Sıraları bulmak için:

    cargo test --release --lib -- --ignored --nocapture sira_ara

Zorluk tablosu için: `cargo test --release --lib -- --ignored --nocapture spam_olc`

## Sonraki adımlar

- [ ] İnsan testi: yeni cep kuralı anlaşılıyor mu? 3-6. bölümler fazla sert mi?
- [ ] Web portalına başvuru ve gerçek reklam SDK'sı
- [ ] Android'de ses
- [ ] Daha çok kartpostal paketi (Kapadokya, İzmir...)
- [ ] Başarımlar ve paylaşılabilir günlük sonuç

## Destek kartı (kalp)

Ana ekranda sol üstteki kalp, "Tek kişi yaptı" kartını açar: Ko-fi'de destek ol ve anketi doldur.
Web'de kart sayfa üzerinde gerçek bağlantılarla açılır (iOS bağlantıyı yalnızca gerçek dokunuşla açar);
Android'de Intent ile tarayıcı açılır. Ankette ödül yoktur, oyunu etkilemez.

## Yayın

Reklam ve mağaza adımları: [YAYIN.md](YAYIN.md).

## Diller

7 dil: Türkçe (kaynak), English, Español, हिन्दी, Português, Indonesia, Tiếng Việt. Türkçe metin çeviri anahtarıdır;
tablolar `assets/lang/ui.tsv` ve `levels.tsv` (sütunlar `Lang` sırasındadır). Çizimde `Canvas` metni otomatik çevirir;
sayı içeren metinler `tf("... {} ...", &[..])` kullanır. Dil, Ayarlar'dan değişir; ilk açılışta cihaz dili
(web: `navigator.language`, Android: sistem özelliği) kullanılır, desteklenmiyorsa İngilizce. Hintçe için
yazı şekillendirme (`src/shaped.rs`, rustybuzz + fontdue) gerekir; Vietnamca Noto Sans ile çizilir.
Bölge adları (MODA, BALAT...) çevrilmez. Yeni metin eklerken `cargo test` eksik çeviriyi yakalar;
`TINT_I18N_TRACE=1` ile çalıştırınca çevirisi olmayan metinler yazdırılır.
