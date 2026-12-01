# Renk Turu

Gri şehri boyayan arabalar. Dikey ekran döngü bulmacası (Rust + macroquad).

- 24 İstanbul bölümü (8×8'den 20×20'ye), her biri albüme bir kartpostal bırakır
- Modlar: Yolculuk, Günün Çinisi, Trafik Saati, Sakin
- Jokerler, "damla" para birimi, mağazada araba, yol ve ses paketleri
- Test modunda para kazanma: ödüllü test reklamı ve "yakında" ürünleri (gerçek ödeme yok)
- Cam görünüm, açık ve koyu tema, tarayıcıda üretilen sesler (Android APK sessizdir)

**Oyna:** https://valse0.github.io/Race-game/

Kurallar ve plan: [docs/TASARIM.md](docs/TASARIM.md)

## Çalıştırma
    cargo run --release
    cargo test

## Derlemeler
- Web: `main` güncellenince GitHub Pages'e gider. itch.io için Actions'taki `renk-turu-web` dosyası kullanılır.
- Android: [renk-turu.apk](https://github.com/Valse0/Race-game/releases/download/test/renk-turu.apk)

İlk deneme olan "Kör Viraj" git geçmişindedir.

Yazı tipi: DM Sans (SIL Open Font License, `assets/DMSans-OFL.txt`).
