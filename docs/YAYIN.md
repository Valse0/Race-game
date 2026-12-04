# Tint Town: yayın ve reklam rehberi

Durum: Android APK'sı **gerçek AdMob SDK'sı** ile derlenir (Gradle + `android/`). Debug APK Google test
reklamlarını, release APK gerçek kimlikleri kullanır. [x] yapıldı, [ ] sende.

## 1. Oyun tarafı

- [x] Ad: Tint Town, paket: `com.valse0.tinttown`
- [x] 60 bölüm, 7 dil (TR, EN, ES, HI, PT, ID, VI), kalp simgesi (Ko-fi + anket)
- [x] Mağaza: araçlar, yollar, sesler, joker paketleri, günlük hediye (+40 damla) ve ödüllü reklam
- [x] Gizlilik sayfası: https://valse0.github.io/Tint-Town/gizlilik.html
- [x] Simge: `android/app/src/main/res/mipmap-*`, mağaza için `docs/store/store_512.png` ve `store_1024.png`
- [x] AdMob: uygulama ve üç ödüllü birim (Mağaza 40 damla, Bölüm sonu 2×, Kaybedince devam et)

## 2. Derleme hattı

`cargo-quad-apk` Rust kitaplığını (`librace-game.so`) üretir; `android/` Gradle projesi onu Java kodu
(`MainActivity`, `AdBridge`) ve AdMob/UMP SDK'sıyla paketler. CI (`.github/workflows/build.yml`):

- Debug APK → test reklam kimlikleri ve hata ayıklama imzası
- Release APK → gerçek AdMob kimlikleri ve **senin yayın anahtarınla imzalı**
- Yayın anahtarı veya parola eksikse release derlemesi hata verir; debug anahtarına sessizce geri dönmez.
- Yalnızca `main` dalı sürüm yayımlar; diğer dallar derler ve yapıt (artifact) bırakır.

### İmza anahtarı

Anahtar (`tinttown.jks`, takma ad `tinttown`) repoda **durmaz**. GitHub > Settings > Secrets and variables >
Actions altında şu iki gizli değer bulunmalıdır:

- `KEYSTORE_B64`: `tinttown.jks` dosyasının base64 metni
- `KEYSTORE_PASSWORD`: anahtar parolası

GitHub Actions yayın derlemesi dosyayı geçici alana çıkarır, parolayı ve `tinttown` takma adını doğrular,
ardından üretilen APK'nın sertifika parmak izini anahtarla karşılaştırır. Anahtarı ve parolayı güvenli
iki ayrı yerde yedekle: kaybedersen uygulamayı aynı imzayla güncellemek zorlaşır.

## 3. AdMob

- Uygulamayı mağaza yayını sonrasında AdMob'da ilgili mağaza kaydıyla ilişkilendir; yeni uygulamalar inceleme
  ve `app-ads.txt` denetiminden geçebilir.
- Hesabının reklam sunmaya uygun durumunu AdMob Politika merkezi / Ödemeler bölümünden izle.
- AB/İngiltere için UMP onay formu (Gizlilik ve mesajlaşma) açık olmalı; uygulama onay penceresini gösterir.
- Test ederken **kendi gerçek reklamına tıklama**. Debug derlemesi test reklam kimliklerini, release derlemesi
  gerçek reklam birimlerini kullanır.

## 4. İlk mağaza: OPPO

- Geliştirici portalı: https://developers.oppomobile.com
- İlk hedef OPPO App Market. Geliştirici hesabı ve uygulama kaydı açıldıktan sonra portalın istediği
  paket, imza, gizlilik, yaş derecesi ve görsel koşullarını kontrol edeceğiz.
- İkinci hedef Xiaomi GetApps: https://global.developer.mi.com

Ortak hazırlık: uygulama simgesi, 2-4 gerçek oyun ekran görüntüsü, kısa/uzun açıklama ve gizlilik bağlantısı
`https://valse0.github.io/Tint-Town/gizlilik.html`. Oyun 7 dil içerdiğinden mağaza metinlerini önce
İngilizce ve Türkçe hazırlamak; diğer dilleri portalın gereksinimine göre eklemek yeterli olabilir.

## Dürüst notlar

- Android'de reklam köprüsü (JNI), kalp kartı bağlantısı ve dil algılama gerçek cihazda doğrulanmalı.
- Web sürümü iPhone emülasyonuyla denendi, gerçek iPhone'da değil.
- Android için Macroquad ses altyapısı etkinleştirildi; dört ses paketi, efektler, fon müziği ve motor sesi prosedürel olarak üretiliyor. Derleme ve gerçek cihaz testi henüz yapılmadı; OPPO cihazında doğrulanmadan sesin çalıştığı kabul edilmemeli.
- Mağazadaki "yakında" ürünleri gerçek satış değildir; fiyatlar yer tutucudur.
