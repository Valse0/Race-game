package com.valse0.tinttown;

import android.app.Activity;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;

import com.google.android.gms.ads.AdError;
import com.google.android.gms.ads.AdRequest;
import com.google.android.gms.ads.FullScreenContentCallback;
import com.google.android.gms.ads.LoadAdError;
import com.google.android.gms.ads.MobileAds;
import com.google.android.gms.ads.rewarded.RewardItem;
import com.google.android.gms.ads.rewarded.RewardedAd;
import com.google.android.gms.ads.rewarded.RewardedAdLoadCallback;
import com.google.android.ump.ConsentInformation;
import com.google.android.ump.ConsentRequestParameters;
import com.google.android.ump.UserMessagingPlatform;

/**
 * Ödüllü reklam köprüsü. Rust tarafı {@code adRequest(anahtar)} ile ister,
 * {@code adStatus()} ile durumu yoklar (JNI geri çağrısı gerekmez).
 *
 * Durum: 0 boşta, 1 yükleniyor, 2 gösteriliyor, 3 ödül kazanıldı,
 * 4 ödülsüz kapandı, 5 reklam yok / hata.
 */
final class AdBridge {
    static volatile int status = 0;
    // Her istek yeni bir numara alır; vazgeçilen isteğin sonucu yok sayılır.
    private static volatile int generation = 0;

    private static final String TAG = "TintTownAds";
    private static final Handler MAIN = new Handler(Looper.getMainLooper());
    private static volatile boolean ready = false;
    private static String pendingKey = null;
    private static Activity pendingActivity = null;

    // Google'ın herkese açık örnek ödüllü birimi (hata ayıklama derlemesi).
    private static final String TEST_UNIT = "ca-app-pub-3940256099942544/5224354917";

    private static String unitFor(String key) {
        if (BuildConfig.TEST_ADS) return TEST_UNIT;
        switch (key) {
            case "shop":   return "ca-app-pub-1274844116579701/7621741547"; // Magaza_40_Damla
            case "double": return "ca-app-pub-1274844116579701/5925516494"; // Bolum_Sonu_2x
            case "revive": return "ca-app-pub-1274844116579701/7262648894"; // Kaybedince_Devam_Et
            default:       return null;
        }
    }

    static void init(final Activity activity) {
        final ConsentInformation info = UserMessagingPlatform.getConsentInformation(activity);
        ConsentRequestParameters params = new ConsentRequestParameters.Builder().build();
        info.requestConsentInfoUpdate(
            activity,
            params,
            () -> UserMessagingPlatform.loadAndShowConsentFormIfRequired(activity, formError -> startSdk(activity, info)),
            requestError -> startSdk(activity, info));
        // Onay hiç dönmezse de oyun açık kalır; SDK onaydan sonra başlatılır.
    }

    private static synchronized void startSdk(final Activity activity, ConsentInformation info) {
        if (ready || !info.canRequestAds()) return;
        new Thread(() -> {
            MobileAds.initialize(activity, initStatus -> {
                ready = true;
                MAIN.post(AdBridge::loadPending);
            });
        }).start();
    }

    private static void loadPending() {
        if (pendingKey != null && pendingActivity != null) {
            String key = pendingKey;
            Activity activity = pendingActivity;
            pendingKey = null;
            pendingActivity = null;
            load(activity, key, generation);
        }
    }

    static void cancel() {
        generation++;
        pendingKey = null;
        pendingActivity = null;
        status = 0;
    }

    static void request(final Activity activity, final String key) {
        final int mine = ++generation;
        status = 1;
        MAIN.post(() -> {
            if (mine != generation) return;
            if (!ready) {
                pendingKey = key;
                pendingActivity = activity;
                // SDK 12 sn içinde hazır olmazsa vazgeç.
                MAIN.postDelayed(() -> {
                    if (mine == generation && pendingKey != null) {
                        pendingKey = null;
                        pendingActivity = null;
                        status = 5;
                    }
                }, 12000);
            } else {
                load(activity, key, mine);
            }
        });
    }

    private static void load(final Activity activity, String key, final int mine) {
        String unit = unitFor(key);
        if (unit == null) {
            status = 5;
            return;
        }
        RewardedAd.load(activity, unit, new AdRequest.Builder().build(), new RewardedAdLoadCallback() {
            @Override
            public void onAdLoaded(final RewardedAd ad) {
                if (mine != generation) return;
                ad.setFullScreenContentCallback(new FullScreenContentCallback() {
                    @Override
                    public void onAdDismissedFullScreenContent() {
                        if (status == 2) status = 4;
                    }

                    @Override
                    public void onAdFailedToShowFullScreenContent(AdError error) {
                        Log.w(TAG, "show failed: " + error);
                        status = 5;
                    }
                });
                status = 2;
                ad.show(activity, (RewardItem reward) -> status = 3);
            }

            @Override
            public void onAdFailedToLoad(LoadAdError error) {
                Log.w(TAG, "load failed: " + error);
                if (mine == generation) status = 5;
            }
        });
    }
}
