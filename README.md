# Kör Viraj

Rust + macroquad ile dikey ekran gece sürüşü. Bir tur 90 saniye.

## Kurallar
- Ekranın sağına / soluna basılı tut (klavye: ok tuşları veya A / D).
- **Far kıs** (alttaki düğme veya boşluk): 3 kat puan, kısa görüş.
- **İstasyon:** parlayan cebe girersen riskteki puan kasaya geçer, geçip gidersen çarpan büyür.
- Çarparsan ya da süre biterse yalnızca kasadaki puan kalır.

## Çalıştırma
    cargo run --release
    cargo test

## Derlemeler
GitHub > Actions > son "build" çalışması > Artifacts:
- `kor-viraj-web`: zip dosyasını itch.io'ya "HTML" olarak yükle.
- `kor-viraj-apk`: telefona kurulacak APK.

Yazı tipi: DejaVu Sans Bold (lisans: `assets/DejaVu-LICENSE.txt`).
