//! Ses, kayıt, tarih ve sayfa rengi.
//! Web'de bunlar `web/renk.js` ile yapılır; diğer sistemlerde kayıt dosyaya
//! yazılır ve ses yoktur.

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
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::Sfx;
    use std::path::PathBuf;

    fn path() -> PathBuf {
        if cfg!(target_os = "android") {
            PathBuf::from("/data/data/com.valse0.renkturu/files/renk-turu.save")
        } else {
            PathBuf::from("renk-turu.save")
        }
    }

    pub fn sound(_: Sfx, _: u32) {}
    pub fn audio(_: bool, _: bool) {}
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
    pub fn pack(_: usize) {}
    pub fn preview(_: usize) {}
    pub fn engine(_: usize) {}
    pub fn report(text: &str) -> &'static str {
        let file = path().with_file_name("renk-turu-rapor.txt");
        match std::fs::write(file, text) {
            Ok(()) => "Rapor dosyaya yazıldı.",
            Err(_) => "Rapor yazılamadı.",
        }
    }
}

pub use imp::*;
