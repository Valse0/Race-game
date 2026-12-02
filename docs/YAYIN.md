# Tint Town: yayın ve reklam rehberi

Durum: oyun, test reklamıyla çalışır. Gerçek reklam SDK'sı **henüz bağlı değil**.
Aşağıdaki sıra, yayına kadar yapılacakları söyler. [x] yapıldı, [ ] sende ya da sırada.

## 1. Oyun tarafı (hazır)

- [x] Ad: Tint Town, paket: `com.valse0.tinttown`, kayıt dosyası `tint-town.save`
- [x] 50 bölüm, kalp simgesi (Ko-fi + anket), "Tek kişi yaptı" kartı
- [x] Gizlilik sayfası: https://valse0.github.io/Race-game/gizlilik.html
- [x] Reklam akışı `src/ads.rs` içinde: izle → ödül, vazgeç → ödül yok. `Provider::Test`
- [ ] Gerçek reklam SDK'sı (bölüm 4)

## 2. AdMob hesabı (sende)

AdMob hesabın "reklam kazanmaya uygun değil" görünüyor. Nedenini AdMob'da
**Politika merkezi / Ödemeler** sayfasında oku. Sık nedenler: ödeme bilgisi ve adres eksik,
hesap doğrulaması bekliyor, politika ihlali.
Bu çözülmeden gerçek reklam gelir getirmez; ama **örnek (test) kimlikler hesap uygunluğu
istemeden çalışır** (`src/ads.rs` içindeki `admob_test`).

Uygulama eklerken:
1. AdMob > Uygulamalar > Uygulama ekle > Android. Mağazada yayınlanmadıysa "Hayır" seç; sonra bağlarsın.
2. Uygulama KİMLİĞİ (`ca-app-pub-...~...`) ve bir **Ödüllü** reklam birimi kimliği (`ca-app-pub-.../...`) oluştur.
3. Yeni uygulamalar yayından sonra inceleme ve **app-ads.txt** kontrolünden geçer. app-ads.txt, geliştirici
   sitenin kök dizininde durmalıdır (github.io proje sayfası kök değildir; kullanıcı sayfası ya da kendi alan adı gerekir).
4. AB/İngiltere kullanıcıları için AdMob **UMP onay** formunu (Gizlilik ve mesajlaşma) aç.

## 3. Mağazalar (sende)

- **Xiaomi GetApps**: global.developer.mi.com adresinde geliştirici hesabı. Kimlik/şirket doğrulaması ister.
  Xiaomi'nin kendi reklam/gelir araçları var; AdMob kimliği ayrıca kullanılabilir.
- **OPPO**: developers.oppomobile.com (hesabın var). Yayın için imzalı APK, gizlilik politikası bağlantısı,
  ekran görüntüleri ve yaş derecesi ister.
- İsteğe bağlı: Google Play (tek seferlik kayıt ücreti, AAB istiyor; şu an APK üretiyoruz).

Hepsi için ortak: simge (512×512), 2-4 ekran görüntüsü, kısa açıklama, gizlilik bağlantısı.
Gizlilik bağlantısı: `https://valse0.github.io/Race-game/gizlilik.html`

## 4. Gerçek reklam SDK'sı (sıradaki iş)

Neden ayrı bir iş: APK'yı `cargo-quad-apk` üretiyor; Gradle/AAR bağımlılığı ve Java kodu desteklemiyor.
AdMob SDK'sı ise AAR ve Java ister. Yollar:

1. **Java eklentisi + elle Gradle adımı**: AdMob'u çağıran küçük bir Java sınıfı, APK'ya ekleme.
   En az değişiklikli yol; ama CI'da özel bir yapı adımı gerekir. Önce küçük bir deneme (spike) yapılır.
2. **Başka derleyiciye geçiş** (Gradle ile Android projesi, Rust kitaplık olarak): sağlam ama büyük iş.
3. **Alternatif ağlar**: Unity LevelPlay, AppLovin MAX (yine SDK gerektirir); web için CrazyGames SDK.

Gerekenler benden: AdMob uygulama kimliği + ödüllü reklam birimi kimliği (gerçek ve ilk denemede test).
Test sırasında **her zaman test birimi** kullan; kendi reklamına tıklamak hesabı kapattırır.

## 5. APK yayın adımları

1. Kimlikler bağlanıp test edilince `main`e gönder; CI `tint-town.apk` üretir (release etiketi `test`).
2. Yayın için **kendi anahtarınla imzala** (şu an hata ayıklama imzası). Anahtarı kaybetme.
3. Mağaza formlarını doldur, APK'yı yükle, gizlilik bağlantısını ekle.

## Dürüst notlar

- Android'de kalp kartının bağlantı açması (JNI) yalnızca CI'da derlenir; gerçek cihazda denenmedi.
- Web sürümü iPhone emülasyonuyla denendi, gerçek iPhone'da değil.
- Android APK sessizdir (ses yalnızca web'de).
