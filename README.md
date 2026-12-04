# Tint Town

Gri şehri boyayan arabalar. Dikey ekran döngü bulmacası (Rust + macroquad).

- 60 İstanbul bölümü (8×8'den 22×22'ye; son 10'u çok zor), her biri albüme bir kartpostal bırakır
- 7 dil: Türkçe, English, Español, हिन्दी, Português, Indonesia, Tiếng Việt (cihaz diline göre, Ayarlar'dan değişir)
- Modlar: Yolculuk, Günün Çinisi, Trafik Saati, Sakin
- Jokerler, "damla" para birimi; mağazada 8 araba, 7 yol, 4 ses paketi, joker paketleri ve günlük hediye (+40 damla)
- Ödüllü reklam (Android'de AdMob; web ve masaüstünde test reklamı) ve "yakında" ürünleri (gerçek ödeme yok)
- Cam görünüm, açık ve koyu tema, tarayıcıda üretilen sesler (Android APK sessizdir)

**Oyna:** https://valse0.github.io/Tint-Town/

Kurallar ve plan: [docs/TASARIM.md](docs/TASARIM.md) · Yayın rehberi: [docs/YAYIN.md](docs/YAYIN.md) · [Gizlilik](https://valse0.github.io/Tint-Town/gizlilik.html)

## Çalıştırma
    cargo run --release
    cargo test

## Derlemeler
- Web: `main` güncellenince GitHub Pages'e gider. itch.io için Actions'taki `tint-town-web` dosyası kullanılır.
- Android (test, Google test reklamları): [tint-town.apk](https://github.com/Valse0/Tint-Town/releases/download/test/tint-town.apk)

İlk deneme olan "Kör Viraj" git geçmişindedir.

Yazı tipleri: DM Sans, Noto Sans, Noto Sans Devanagari (SIL Open Font License; `assets/DMSans-OFL.txt`, `assets/Noto-OFL.txt`).
