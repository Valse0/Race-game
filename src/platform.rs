//! Ses, kayıt, tarih ve sayfa rengi.
//! Web sesleri `web/renk.js` ile, Android sesleri `audio.rs` ve Macroquad ile üretilir.
//! Diğer yerel platformlarda ses kapalıdır; kayıt dosyaya yazılır.

#[derive(Clone, Copy)]
pub enum Sfx {
    Click,
    Launch,
    Paint,
    Spent,
    Park,
    Warn,
    Win,
    Lose,
    Joker,
    Coin,
    Refuse,
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::Sfx;

    // İsimler `web/renk.js`ten gelir; bu satır olmadan wasm bağlayıcı hata verir.
    #[link(wasm_import_module = "env")]
    extern "C" {
        fn renk_sound(id: u32, step: u32);
        fn renk_audio(sound: u32, music: u32);
        fn renk_store(ptr: *const u8, len: u32);
        fn renk_load(ptr: *mut u8, cap: u32) -> u32;
        fn renk_today() -> u32;
        fn renk_theme(dark: u32);
        fn renk_pack(pack: u32);
        fn renk_preview(pack: u32);
        fn renk_engine(cars: u32);
        fn renk_report(ptr: *const u8, len: u32);
        fn renk_support(lang: u32);
        fn renk_locale(ptr: *mut u8, cap: u32) -> u32;
    }

    /// `web/renk.js` eklentisinin sürüm denetimi.
    #[no_mangle]
    pub extern "C" fn renk_crate_version() -> u32 {
        1
    }

    /// `step`: boyama sesinde dizideki nota.
    pub fn sound(sfx: Sfx, step: u32) {
        unsafe { renk_sound(sfx as u32, step) }
    }
    pub fn audio(sound: bool, music: bool) {
        unsafe { renk_audio(sound as u32, music as u32) }
    }
    pub fn store(text: &str) {
        unsafe { renk_store(text.as_ptr(), text.len() as u32) }
    }
    pub fn load() -> Option<String> {
        let mut buffer = vec![0u8; 4096];
        let length = unsafe { renk_load(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
        buffer.truncate(length);
        (length > 0).then(|| String::from_utf8_lossy(&buffer).into_owned())
    }
    /// Yerel takvim günü (1970'ten beri).
    pub fn today() -> u32 {
        unsafe { renk_today() }
    }
    pub fn theme(dark: bool) {
        unsafe { renk_theme(dark as u32) }
    }
    /// Boyama melodisinin ses paketi.
    pub fn pack(pack: usize) {
        unsafe { renk_pack(pack as u32) }
    }
    /// Mağazada bir paketi dinletir.
    pub fn preview(pack: usize) {
        unsafe { renk_preview(pack as u32) }
    }
    /// Yoldaki araba sayısına göre motor uğultusu.
    pub fn engine(cars: usize) {
        unsafe { renk_engine(cars as u32) }
    }
    /// Test raporunu kopyalanabilir bir kutuda gösterir.
    pub fn report(text: &str) -> &'static str {
        unsafe { renk_report(text.as_ptr(), text.len() as u32) }
        ""
    }
    /// Destek kartını sayfa üzerinde açar (iOS bağlantıyı yalnızca gerçek
    /// bir düğme dokunuşuyla açar). `true`: kart web tarafından gösterildi.
    pub fn support() -> bool {
        unsafe { renk_support(race_game::i18n::current().index() as u32) }
        true
    }
    /// Tarayıcının dil etiketi (ör. "hi-IN").
    pub fn locale() -> String {
        let mut buffer = [0u8; 32];
        let length = unsafe { renk_locale(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
        String::from_utf8_lossy(&buffer[..length.min(buffer.len())]).into_owned()
    }
    pub fn open_url(_: &str) {}
    pub fn ad_request(_: &str) {}
    pub fn ad_cancel() {}
    pub fn ad_status() -> i32 {
        0
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::Sfx;
    use std::path::PathBuf;

    fn path() -> PathBuf {
        if cfg!(target_os = "android") {
            PathBuf::from("/data/data/com.valse0.tinttown/files/tint-town.save")
        } else {
            PathBuf::from("tint-town.save")
        }
    }

    pub fn sound(sfx: Sfx, step: u32) {
        #[cfg(target_os = "android")]
        crate::audio::sound(sfx as usize, step);
        #[cfg(not(target_os = "android"))]
        let _ = (sfx, step);
    }
    pub fn audio(sound: bool, music: bool) {
        #[cfg(target_os = "android")]
        crate::audio::set_audio(sound, music);
        #[cfg(not(target_os = "android"))]
        let _ = (sound, music);
    }
    pub fn store(text: &str) {
        let path = path();
        if let Some(folder) = path.parent() {
            let _ = std::fs::create_dir_all(folder);
        }
        let _ = std::fs::write(path, text);
    }
    pub fn load() -> Option<String> {
        std::fs::read_to_string(path()).ok()
    }
    pub fn today() -> u32 {
        let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        since.map_or(0, |d| (d.as_secs() / 86_400) as u32)
    }
    pub fn theme(_: bool) {}
    pub fn pack(pack: usize) {
        #[cfg(target_os = "android")]
        crate::audio::set_pack(pack);
        #[cfg(not(target_os = "android"))]
        let _ = pack;
    }
    pub fn preview(pack: usize) {
        #[cfg(target_os = "android")]
        crate::audio::preview(pack);
        #[cfg(not(target_os = "android"))]
        let _ = pack;
    }
    pub fn engine(cars: usize) {
        #[cfg(target_os = "android")]
        crate::audio::engine(cars);
        #[cfg(not(target_os = "android"))]
        let _ = cars;
    }
    pub fn support() -> bool {
        false
    }
    /// Sistem dil etiketi: Android'de sistem özelliklerinden, masaüstünde LANG'dan.
    pub fn locale() -> String {
        #[cfg(target_os = "android")]
        return android_locale();
        #[cfg(not(target_os = "android"))]
        std::env::var("TINT_LANG").or_else(|_| std::env::var("LANG")).unwrap_or_default()
    }
    #[cfg(target_os = "android")]
    fn android_locale() -> String {
        use std::ffi::{c_char, c_int, CStr};
        extern "C" {
            fn __system_property_get(name: *const c_char, value: *mut c_char) -> c_int;
        }
        for name in [c"persist.sys.locale", c"ro.product.locale"] {
            let mut value = [0 as c_char; 92];
            let length = unsafe { __system_property_get(name.as_ptr(), value.as_mut_ptr()) };
            if length > 0 {
                let text = unsafe { CStr::from_ptr(value.as_ptr()) }.to_string_lossy().into_owned();
                if !text.is_empty() {
                    return text;
                }
            }
        }
        String::new()
    }
    /// Bağlantıyı sistemin tarayıcısında açar.
    pub fn open_url(url: &str) {
        #[cfg(target_os = "android")]
        android_open(url);
        #[cfg(not(target_os = "android"))]
        let _ = url;
    }
    /// Gerçek ödüllü reklam yalnızca Android sürümünde var.
    pub fn ad_request(key: &str) {
        #[cfg(target_os = "android")]
        android_ad_request(key);
        #[cfg(not(target_os = "android"))]
        let _ = key;
    }
    pub fn ad_cancel() {
        #[cfg(target_os = "android")]
        android_ad_cancel();
    }
    /// 0 boşta, 1 yükleniyor, 2 gösteriliyor, 3 ödül, 4 ödülsüz kapandı, 5 hata.
    pub fn ad_status() -> i32 {
        #[cfg(target_os = "android")]
        return android_ad_status();
        #[cfg(not(target_os = "android"))]
        0
    }
    #[cfg(target_os = "android")]
    fn android_ad_request(key: &str) {
        use macroquad::miniquad::native::android::{attach_jni_env, ACTIVITY};
        use std::ffi::CString;
        let Ok(key) = CString::new(key) else { return };
        unsafe {
            let activity = ACTIVITY;
            if activity.is_null() {
                return;
            }
            let env = attach_jni_env();
            if env.is_null() {
                return;
            }
            let f = &**env;
            let (Some(class_of), Some(method_id), Some(new_string), Some(call_void)) =
                (f.GetObjectClass, f.GetMethodID, f.NewStringUTF, f.CallVoidMethod)
            else {
                return;
            };
            let (Some(check), Some(clear)) = (f.ExceptionCheck, f.ExceptionClear) else { return };
            let id = method_id(env, class_of(env, activity), c"adRequest".as_ptr(), c"(Ljava/lang/String;)V".as_ptr());
            if id.is_null() {
                clear(env);
                return;
            }
            let jkey = new_string(env, key.as_ptr());
            call_void(env, activity, id, jkey);
            if check(env) != 0 {
                clear(env);
            }
        }
    }
    #[cfg(target_os = "android")]
    fn android_ad_cancel() {
        use macroquad::miniquad::native::android::{attach_jni_env, ACTIVITY};
        unsafe {
            let activity = ACTIVITY;
            if activity.is_null() {
                return;
            }
            let env = attach_jni_env();
            if env.is_null() {
                return;
            }
            let f = &**env;
            let (Some(class_of), Some(method_id), Some(call_void)) = (f.GetObjectClass, f.GetMethodID, f.CallVoidMethod) else {
                return;
            };
            let (Some(check), Some(clear)) = (f.ExceptionCheck, f.ExceptionClear) else { return };
            let id = method_id(env, class_of(env, activity), c"adCancel".as_ptr(), c"()V".as_ptr());
            if !id.is_null() {
                call_void(env, activity, id);
            }
            if check(env) != 0 {
                clear(env);
            }
        }
    }
    #[cfg(target_os = "android")]
    fn android_ad_status() -> i32 {
        use macroquad::miniquad::native::android::{attach_jni_env, ACTIVITY};
        unsafe {
            let activity = ACTIVITY;
            if activity.is_null() {
                return 5;
            }
            let env = attach_jni_env();
            if env.is_null() {
                return 5;
            }
            let f = &**env;
            let (Some(class_of), Some(method_id), Some(call_int)) = (f.GetObjectClass, f.GetMethodID, f.CallIntMethod) else {
                return 5;
            };
            let (Some(check), Some(clear)) = (f.ExceptionCheck, f.ExceptionClear) else { return 5 };
            let id = method_id(env, class_of(env, activity), c"adStatus".as_ptr(), c"()I".as_ptr());
            if id.is_null() {
                clear(env);
                return 5;
            }
            let value = call_int(env, activity, id);
            if check(env) != 0 {
                clear(env);
                return 5;
            }
            value
        }
    }
    #[cfg(target_os = "android")]
    fn android_open(url: &str) {
        use macroquad::miniquad::native::android::{attach_jni_env, ACTIVITY};
        use std::ffi::CString;
        let (Ok(url), Ok(action)) = (CString::new(url), CString::new("android.intent.action.VIEW")) else {
            return;
        };
        // Her JNI adımı boş dönüş için denetlenir; hata olursa sessizce vazgeçilir.
        unsafe {
            let activity = ACTIVITY;
            if activity.is_null() {
                return;
            }
            let env = attach_jni_env();
            if env.is_null() {
                return;
            }
            let f = &**env;
            let (Some(find_class), Some(static_id), Some(method_id), Some(class_of)) =
                (f.FindClass, f.GetStaticMethodID, f.GetMethodID, f.GetObjectClass)
            else {
                return;
            };
            let (Some(new_string), Some(call_static), Some(new_object), Some(call_void)) =
                (f.NewStringUTF, f.CallStaticObjectMethod, f.NewObject, f.CallVoidMethod)
            else {
                return;
            };
            let (Some(check), Some(clear)) = (f.ExceptionCheck, f.ExceptionClear) else {
                return;
            };
            let uri_class = find_class(env, c"android/net/Uri".as_ptr());
            let intent_class = find_class(env, c"android/content/Intent".as_ptr());
            if uri_class.is_null() || intent_class.is_null() {
                clear(env);
                return;
            }
            let parse = static_id(env, uri_class, c"parse".as_ptr(), c"(Ljava/lang/String;)Landroid/net/Uri;".as_ptr());
            let init = method_id(env, intent_class, c"<init>".as_ptr(), c"(Ljava/lang/String;Landroid/net/Uri;)V".as_ptr());
            let start = method_id(env, class_of(env, activity), c"startActivity".as_ptr(), c"(Landroid/content/Intent;)V".as_ptr());
            if parse.is_null() || init.is_null() || start.is_null() {
                clear(env);
                return;
            }
            let jurl = new_string(env, url.as_ptr());
            let jaction = new_string(env, action.as_ptr());
            let uri = call_static(env, uri_class, parse, jurl);
            if uri.is_null() || check(env) != 0 {
                clear(env);
                return;
            }
            let intent = new_object(env, intent_class, init, jaction, uri);
            if intent.is_null() || check(env) != 0 {
                clear(env);
                return;
            }
            call_void(env, activity, start, intent);
            if check(env) != 0 {
                clear(env);
            }
        }
    }
    pub fn report(text: &str) -> &'static str {
        let file = path().with_file_name("tint-town-rapor.txt");
        match std::fs::write(file, text) {
            Ok(()) => race_game::i18n::t("Rapor dosyaya yazıldı."),
            Err(_) => race_game::i18n::t("Rapor yazılamadı."),
        }
    }
}

pub use imp::*;
