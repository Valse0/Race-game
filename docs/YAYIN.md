# Tint Town: yayın ve reklam rehberi

Durum: Android APK'sı **gerçek AdMob SDK'sı** ile derlenir (Gradle + `android/`). Debug APK Google test
reklamlarını, release APK gerçek kimlikleri kullanır. [x] yapıldı, [ ] sende.

## 1. Oyun tarafı (hazır)

- [x] Ad: Tint Town, paket: `com.valse0.tinttown`
- [x] 60 bölüm, 7 dil (TR, EN, ES, HI, PT, ID, VI), kalp simgesi (Ko-fi + anket)
- [x] Mağaza: araçlar, yollar, sesler, joker paketleri, en altta günlük hediye (+40 damla) ve ödüllü reklam
- [x] Gizlilik sayfası: https://valse0.github.io/Tint-Town/gizlilik.html
- [x] Simge: `android/app/src/main/res/mipmap-*`, mağaza için `docs/store/store_512.png` ve `store_1024.png`
- [x] AdMob: uygulama ve üç ödüllü birim (Mağaza 40 damla, Bölüm sonu 2×, Kaybedince devam et)

## 2. Derleme hattı

`cargo-quad-apk` Rust kitaplığını (`librace-game.so`) üretir; `android/` Gradle projesi onu Java kodu
(`MainActivity`, `AdBridge`) ve AdMob/UMP SDK'sıyla paketler. CI (`.github/workflows/build.yml`):

- Debug APK → `test` sürümü (`tint-town.apk`), Google test kimlikleri, hata ayıklama imzası
- Release APK → `store` sürümü (`tint-town-release.apk`), gerçek AdMob kimlikleri, **senin anahtarınla imzalı**
- Yalnızca `main` dalı sürüm yayımlar; diğer dallar derler ve yapıt (artifact) bırakır

### İmza anahtarı

Anahtar (`tinttown.jks`, takma ad `tinttown`) repoda **durmaz**. GitHub > Settings > Secrets and variables >
Actions altına iki gizli değer ekle:

- `KEYSTORE_B64`: `tinttown.jks` dosyasının base64 metni
- `KEYSTORE_PASSWORD`: anahtar parolası

Eklenmezse release APK hata ayıklama anahtarıyla imzalanır ve **mağazaya yüklenemez**.
Anahtarı ve parolayı yedekle: kaybedersen uygulamayı güncelleyemezsin.

## 3. AdMob (sende)

- Uygulamayı AdMob'da mağaza yayınından sonra mağazaya bağla; yeni uygulamalar inceleme ve
  **app-ads.txt** denetiminden geçer (kök alan adı gerekir; github.io proje sayfası kök değildir).
- Hesabının "reklam kazanmaya uygun" durumuna geçtiğini Politika merkezi / Ödemeler'den izle.
- AB/İngiltere için UMP onay formu (Gizlilik ve mesajlaşma) açık olmalı; uygulama onay penceresini gösterir.
- Test ederken **kendi gerçek reklamına tıklama** (hesap kapanabilir). Gerçek birimler yalnızca release APK'dadır.

## 4. Mağazalar (sende)

- **OPPO**: developers.oppomobile.com. İmzalı release APK, gizlilik bağlantısı, ekran görüntüleri, yaş derecesi.
- **Xiaomi GetApps**: global.developer.mi.com. Kimlik/şirket doğrulaması ister.
- İsteğe bağlı: Google Play (AAB ister; şu an APK üretiyoruz).

Ortak: simge 512×512, 2-4 ekran görüntüsü, kısa açıklama, gizlilik bağlantısı
`https://valse0.github.io/Tint-Town/gizlilik.html`. Oyun metni 7 dilde olduğu için mağaza açıklamasını
İngilizce ve Türkçe (isteğe bağlı İspanyolca, Hintçe, Portekizce, Endonezce, Vietnamca) girmek yeterli.

## Dürüst notlar

- Android'de reklam köprüsü (JNI), kalp kartı bağlantısı ve dil algılama **gerçek cihazda denenmedi**; yalnızca derlenip doğrulandı.
- Web sürümü iPhone emülasyonuyla denendi, gerçek iPhone'da değil.
- Android APK sessizdir (ses yalnızca web'de).
- Mağazadaki "yakında" ürünleri gerçek satış değildir; fiyatlar yer tutucudur.
