# Renk Turu: kurallar ve plan

Rengi solmuş bir şehrin çevresinde dönen arabalar binaları yeniden boyar.
Tür olarak döngü / konveyör bulmacalarından (ör. Pixel Flow) uyarlanmıştır;
fark, blok yok etmek yerine şehrin canlanmasıdır.

## Kurallar

1. **Amaç:** Şehirdeki her binayı boyamak.
2. **Şehir:** Kare bir bina ızgarası. Boyanmamış binanın ortasındaki küçük kare istediği rengi gösterir.
3. **Otopark:** Üç sıra araba. Yalnızca her sıranın en öndeki arabasına dokunulur; arkadaki iki araba görünür.
4. **Araba:** Bir rengi ve boya miktarı (üstündeki sayı) vardır.
5. **Tur:** Dokunulan araba döngü yolda bir tur atar: alt, sağ, üst, sol.
6. **Boyama:** Araba bulunduğu noktadan şehrin içine dik bakar. Gördüğü **ilk boyanmamış** bina kendi rengindeyse onu boyar (1 boya). Değilse o bina görüşü keser. Boyanmış binalar görüşü kesmez.
7. **Boyası biten** araba yoldan ayrılır.
8. **Boyası kalan** araba tur sonunda **bekleme cebine** girer (5 yer). Cepteki arabaya dokununca yeniden tur atar.
9. **Döngü sınırı:** Aynı anda en fazla 5 araba.
10. **Kaybetme:** Cep doluyken bir araba daha gelirse.
11. **Kazanma:** Son bina boyanınca.
12. **Yıldız:** Cepte aynı anda en çok 0-2 araba beklediyse 3, 3-4 ise 2, 5 ise 1 yıldız.

Strateji **sıradadır**: Önü kapalı rengi şimdi gönderirsen cepte yer kaplar, ama
arkasındaki arabaya ulaşmanın tek yolu da bu olabilir.

## Bölümler

| # | Ad | Şehir | Renk | Düşünmeden oynayanın kazanma oranı* |
|---|----|-------|------|------|
| 1 | Moda | 8×8 | 3 | ~%100 (öğretici, ipuçlu) |
| 2 | Balat | 10×10 | 5 | ~%35 |
| 3 | Galata | 12×12 | 6 | ~%15 |

\* Bot ölçümü: boyayabilen arabalardan rastgele birine dokunur. İnsanla henüz
denenmedi. Her bölümün en az bir çözümü olduğu testlerle doğrulanır.

## Görsel dil

- Kırık beyaz zemin, bol boşluk, ince harfler (DM Sans Light).
- Pembeden leylağa ve maviye geçen yol, kesik beyaz çizgi, yön okları.
- Beyaz gövdeli, renkli çatılı arabalar; uzun yumuşak gölgeler.
- Boyanan bina zıplayarak yükselir ve gölge düşürür.
- Şehir boyandıkça "gün akar": gölgeler sağ üstten sol üste döner, zemin ısınır.
- Bölüm sonunda şehirden bir dalga geçer.

## Teknik

- Rust + macroquad. Tek kod; web (WASM), Android ve bilgisayar.
- `src/game.rs`: kurallar (çizimden bağımsız, testli).
- `src/levels.rs`: bölüm resimleri ve otopark sıraları.
- `src/solver.rs`: çözüm arayıcı ve ipucu.
- `src/scene.rs`, `src/draw.rs`: çizim. `src/main.rs`: ekranlar ve dokunma.
- Her `main` güncellemesinde GitHub Actions web sürümünü GitHub Pages'e, APK'yı "test" sürümüne koyar.

### Yeni bölüm eklemek

`src/levels.rs` içinde kare bir resim (harf = renk) ve üç araba sırası yazılır.
Her rengin toplam boyası bina sayısına eşit olmalıdır; `cargo test` bunu ve
bölümün çözülebildiğini denetler.

## Plan

- [x] Kurallar, 3 bölüm, dokunmatik arayüz, web ve APK
- [ ] İnsan testi: anlaşılıyor mu, zorluk doğru mu, tur süresi iyi mi?
- [ ] Ses (boyama, park, kazanma) ve titreşim
- [ ] İlerlemenin kaydedilmesi (şu an sayfa kapanınca yıldızlar silinir)
- [ ] Daha çok bölüm ve resim
- [ ] Yeni mekanik: döngüden şehrin içine giren kavşak kısayolu
- [ ] itch.io sayfası ve kapak görseli
