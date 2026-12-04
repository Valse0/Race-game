// Tint Town web eklentisi: tarayıcıda üretilen sesler, kayıt, tarih, sayfa rengi.
(function () {
  "use strict";
  // Destek kartı ve rapor kutusu metinleri; sıra src/i18n.rs içindeki Lang ile aynıdır.
  var TEXT = [
    {
      "title": "Tek kişi yaptı",
      "text": "Tint Town'ı tek başıma, severek yaptım. Beğendiysen destek olabilir ya da fikrini söyleyebilirsin.",
      "kofi": "KO-FI'DE DESTEK OL",
      "survey": "ANKETİ DOLDUR",
      "close": "KAPAT",
      "copy": "Kopyala",
      "copied": "Kopyalandı",
      "select": "Metni seçip kopyala",
      "share": "Paylaş"
    },
    {
      "title": "Made by one person",
      "text": "I made Tint Town on my own, with love. If you liked it, you can support me or tell me what you think.",
      "kofi": "SUPPORT ON KO-FI",
      "survey": "TAKE THE SURVEY",
      "close": "CLOSE",
      "copy": "Copy",
      "copied": "Copied",
      "select": "Select the text and copy it",
      "share": "Share"
    },
    {
      "title": "Hecho por una sola persona",
      "text": "Hice Tint Town yo solo, con cariño. Si te gustó, puedes apoyarme o decirme qué piensas.",
      "kofi": "APOYAR EN KO-FI",
      "survey": "RESPONDER LA ENCUESTA",
      "close": "CERRAR",
      "copy": "Copiar",
      "copied": "Copiado",
      "select": "Selecciona el texto y cópialo",
      "share": "Compartir"
    },
    {
      "title": "एक अकेले इंसान ने बनाया",
      "text": "मैंने Tint Town अकेले, प्यार से बनाया। अगर पसंद आया तो मेरा साथ दे सकते हैं या अपनी राय बता सकते हैं।",
      "kofi": "KO-FI पर साथ दें",
      "survey": "सर्वे भरें",
      "close": "बंद करें",
      "copy": "कॉपी करें",
      "copied": "कॉपी हो गया",
      "select": "टेक्स्ट चुनकर कॉपी करें",
      "share": "शेयर करें"
    },
    {
      "title": "Feito por uma pessoa só",
      "text": "Fiz o Tint Town sozinho, com carinho. Se gostou, você pode me apoiar ou dizer o que acha.",
      "kofi": "APOIAR NO KO-FI",
      "survey": "RESPONDER À PESQUISA",
      "close": "FECHAR",
      "copy": "Copiar",
      "copied": "Copiado",
      "select": "Selecione o texto e copie",
      "share": "Compartilhar"
    },
    {
      "title": "Dibuat satu orang",
      "text": "Aku membuat Tint Town sendirian, dengan sepenuh hati. Kalau suka, kamu bisa mendukungku atau bilang pendapatmu.",
      "kofi": "DUKUNG DI KO-FI",
      "survey": "ISI SURVEI",
      "close": "TUTUP",
      "copy": "Salin",
      "copied": "Tersalin",
      "select": "Pilih teks lalu salin",
      "share": "Bagikan"
    },
    {
      "title": "Do một người làm",
      "text": "Tôi làm Tint Town một mình, bằng cả tình yêu. Nếu thích, bạn có thể ủng hộ hoặc cho tôi biết ý kiến.",
      "kofi": "ỦNG HỘ TRÊN KO-FI",
      "survey": "LÀM KHẢO SÁT",
      "close": "ĐÓNG",
      "copy": "Sao chép",
      "copied": "Đã sao chép",
      "select": "Chọn văn bản rồi sao chép",
      "share": "Chia sẻ"
    }
  ];
  var lang = 0;
  var LOCALES = ["tr", "en", "es", "hi", "pt", "id", "vi"];
  // Düğme metinleri tabloda BÜYÜK HARFLİ; sayfada cümle biçimine çevrilir.
  function tx(key) {
    var value = (TEXT[lang] || TEXT[1])[key];
    if (key === "kofi" || key === "survey" || key === "close") {
      if (lang !== 3) value = value.charAt(0) + value.slice(1).toLocaleLowerCase(LOCALES[lang] || "en");
    }
    return value;
  }

  var KEY = "renk-turu";
  var ctx = null, master = null, hiss = null;
  var soundOn = true, musicOn = true;
  var stats = { effects: 0, chords: 0, engine: 0, pack: 0 };
  var pack = 0, engine = null;

  // Telefon tarayıcıları sesi ancak bir dokunuşun içinde açar.
  function unlock() {
    var AC = window.AudioContext || window.webkitAudioContext;
    if (!AC) return;
    if (!ctx) {
      ctx = new AC();
      master = ctx.createGain();
      master.gain.value = 0.8;
      master.connect(ctx.destination);
      hiss = ctx.createBuffer(1, ctx.sampleRate, ctx.sampleRate);
      var data = hiss.getChannelData(0);
      for (var i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
      var silent = ctx.createBufferSource();
      silent.buffer = ctx.createBuffer(1, 1, ctx.sampleRate);
      silent.connect(ctx.destination);
      silent.start(0);
    }
    if (ctx.state !== "running") ctx.resume();
  }
  ["touchstart", "touchend", "pointerup", "mousedown", "keydown"].forEach(function (name) {
    window.addEventListener(name, unlock, { capture: true, passive: true });
  });

  function envelope(at, length, volume, attack) {
    var gain = ctx.createGain();
    gain.gain.setValueAtTime(0.0001, at);
    gain.gain.exponentialRampToValueAtTime(volume, at + attack);
    gain.gain.exponentialRampToValueAtTime(0.0001, at + length);
    gain.connect(master);
    return gain;
  }

  function tone(freq, delay, length, volume, type, slide, attack) {
    var at = ctx.currentTime + delay;
    var osc = ctx.createOscillator();
    osc.type = type || "sine";
    osc.frequency.setValueAtTime(freq, at);
    if (slide) osc.frequency.exponentialRampToValueAtTime(slide, at + length);
    osc.connect(envelope(at, length, volume, attack || 0.008));
    osc.start(at);
    osc.stop(at + length + 0.05);
  }

  function whoosh(length, volume, from, to) {
    var at = ctx.currentTime;
    var source = ctx.createBufferSource();
    source.buffer = hiss;
    var filter = ctx.createBiquadFilter();
    filter.type = "bandpass";
    filter.frequency.setValueAtTime(from, at);
    filter.frequency.exponentialRampToValueAtTime(to, at + length);
    source.connect(filter);
    filter.connect(envelope(at, length, volume, length * 0.4));
    source.start(at);
    source.stop(at + length + 0.05);
  }

  // Beş sesli dizi: art arda boyanan binalar melodi olur.
  var SCALE = [523.25, 587.33, 659.25, 783.99, 880, 1046.5, 1174.66, 1318.51, 1567.98, 1760];

  // Boyama melodisi: büyük pentatonikte 16 notalık bir tur.
  var NOTES = [523.25, 587.33, 659.25, 783.99, 880, 1046.5, 1174.66, 1318.51];
  var TUNE = [0, 2, 3, 5, 4, 3, 2, 4, 3, 5, 6, 7, 5, 4, 3, 1];

  // Sıra src/meta.rs içindeki SOUNDS ile aynıdır.
  var PACKS = [
    // Kalimba: yumuşak gövde ve kısa metal "tık".
    function (f, d) {
      tone(f, d, 0.5, 0.17, "sine", 0, 0.004);
      tone(f * 5.4, d, 0.06, 0.035, "sine", 0, 0.002);
      tone(f / 2, d, 0.22, 0.04, "triangle");
    },
    // Cam çan: tiz, uzun çınlama.
    function (f, d) {
      tone(f * 2, d, 0.9, 0.08, "sine", 0, 0.003);
      tone(f * 5.52, d, 0.35, 0.025, "sine", 0, 0.002);
    },
    // Piyano: bir oktav aşağıda dolgun.
    function (f, d) {
      tone(f / 2, d, 0.7, 0.16, "triangle", 0, 0.006);
      tone(f, d, 0.4, 0.06, "sine", 0, 0.006);
      tone(f * 1.5, d, 0.2, 0.015);
    },
    // Retro: eski oyun konsolu.
    function (f, d) {
      tone(f, d, 0.09, 0.06, "square", 0, 0.002);
      tone(f * 2, d + 0.05, 0.08, 0.035, "square", 0, 0.002);
    },
  ];
  function note(step, delay) {
    PACKS[pack](NOTES[TUNE[step % TUNE.length]], delay);
  }

  // Yolda araba varken hafif, pırpırlı bir motor uğultusu.
  function setEngine(cars) {
    if (!ctx || ctx.state !== "running") return;
    var want = soundOn && !document.hidden ? Math.min(cars, 5) : 0;
    if (!engine) {
      if (!want) return;
      var gain = ctx.createGain(), filter = ctx.createBiquadFilter();
      var low = ctx.createOscillator(), high = ctx.createOscillator();
      var wobble = ctx.createOscillator(), depth = ctx.createGain(), body = ctx.createGain();
      gain.gain.value = 0;
      filter.type = "lowpass";
      filter.frequency.value = 520;
      low.type = "sawtooth";
      high.type = "triangle";
      wobble.frequency.value = 13;
      depth.gain.value = 0.35;
      body.gain.value = 0.65;
      wobble.connect(depth);
      depth.connect(body.gain);
      low.connect(body);
      high.connect(body);
      body.connect(filter);
      filter.connect(gain);
      gain.connect(master);
      low.start();
      high.start();
      wobble.start();
      engine = { gain: gain, low: low, high: high, cars: 0 };
    }
    if (want === engine.cars) return;
    var at = ctx.currentTime;
    engine.gain.gain.setTargetAtTime(want ? 0.016 + 0.006 * want : 0, at, 0.09);
    engine.low.frequency.setTargetAtTime(92 + 8 * want, at, 0.15);
    engine.high.frequency.setTargetAtTime(139 + 12 * want, at, 0.15);
    engine.cars = stats.engine = want;
  }
  document.addEventListener("visibilitychange", function () {
    if (document.hidden) setEngine(0);
  });

  // Test raporu: kopyalama ancak gerçek bir düğme dokunuşuyla çalışır (iOS).
  function showReport(text) {
    var old = document.getElementById("renk-report");
    if (old) old.remove();
    var opened = Date.now();
    var box = document.createElement("div");
    box.id = "renk-report";
    box.style.cssText = "position:fixed;inset:0;z-index:9;display:flex;align-items:center;justify-content:center;" +
      "background:rgba(20,18,40,.7);font-family:-apple-system,system-ui,sans-serif";
    var card = document.createElement("div");
    card.style.cssText = "width:min(90vw,420px);background:#fff;border-radius:22px;padding:18px;display:flex;" +
      "flex-direction:column;gap:10px";
    var area = document.createElement("textarea");
    area.readOnly = true;
    area.value = text;
    area.style.cssText = "height:46vh;font:14px ui-monospace,monospace;border:1px solid #ccc;border-radius:12px;" +
      "padding:10px;resize:none;color:#222;background:#f7f6fc";
    card.appendChild(area);
    function button(label, action) {
      var b = document.createElement("button");
      b.textContent = label;
      b.style.cssText = "font-size:16px;font-weight:600;padding:12px;border:0;border-radius:999px;" +
        "background:#2f2a55;color:#fff";
      b.onclick = function () { if (Date.now() - opened > 400) action(b); };
      card.appendChild(b);
    }
    button(tx("copy"), function (b) {
      function fallback() {
        area.select();
        b.textContent = document.execCommand("copy") ? tx("copied") : tx("select");
      }
      if (navigator.clipboard) {
        navigator.clipboard.writeText(text).then(function () { b.textContent = tx("copied"); }, fallback);
      } else fallback();
    });
    if (navigator.share) {
      button(tx("share"), function () { navigator.share({ text: text }).catch(function () {}); });
    }
    button(tx("close"), function () { box.remove(); });
    box.appendChild(card);
    document.body.appendChild(box);
  }

  // Destek kartı: bağlantılar gerçek <a> dokunuşuyla açılır (iOS engellemesin diye).
  function showSupport() {
    var old = document.getElementById("renk-support");
    if (old) old.remove();
    var opened = Date.now();
    var dark = document.documentElement.dataset.dark === "1";
    var box = document.createElement("div");
    box.id = "renk-support";
    box.style.cssText = "position:fixed;inset:0;z-index:9;display:flex;align-items:center;justify-content:center;" +
      "background:rgba(20,18,40,.7);font-family:-apple-system,system-ui,sans-serif";
    var card = document.createElement("div");
    card.style.cssText = "width:min(88vw,380px);border-radius:28px;padding:24px 22px 18px;display:flex;" +
      "flex-direction:column;gap:12px;text-align:center;background:" + (dark ? "#1e1b3a" : "#f8f7fd") +
      ";color:" + (dark ? "#f2f0ff" : "#2f2a55");
    var heart = document.createElement("div");
    heart.textContent = "\u2665";
    heart.style.cssText = "font-size:44px;line-height:1;color:#f2709c";
    var title = document.createElement("div");
    title.textContent = tx("title");
    title.style.cssText = "font-size:22px;font-weight:700";
    var text = document.createElement("div");
    text.textContent = tx("text");
    text.style.cssText = "font-size:15px;line-height:1.45;opacity:.75";
    card.appendChild(heart);
    card.appendChild(title);
    card.appendChild(text);
    function link(label, href, primary) {
      var a = document.createElement("a");
      a.textContent = label;
      a.href = href;
      a.target = "_blank";
      a.rel = "noopener";
      a.style.cssText = "display:block;font-size:16px;font-weight:600;padding:14px;border-radius:999px;" +
        "text-decoration:none;" + (primary ? "background:#f2709c;color:#fff" :
        "background:" + (dark ? "#2d2a52" : "#e9e6f7") + ";color:inherit");
      card.appendChild(a);
    }
    link(tx("kofi"), "https://ko-fi.com/hepyek", true);
    link(tx("survey"), "https://tally.so/r/aO9QkW", false);
    var close = document.createElement("button");
    close.textContent = tx("close");
    close.style.cssText = "font-size:15px;padding:10px;border:0;background:none;color:inherit;opacity:.7";
    close.onclick = function () { if (Date.now() - opened > 400) box.remove(); };
    card.appendChild(close);
    box.appendChild(card);
    document.body.appendChild(box);
  }

  // Sıra src/platform.rs içindeki Sfx ile aynıdır.
  var EFFECTS = [
    function () { tone(660, 0, 0.07, 0.16, "sine", 500); },
    function () { whoosh(0.3, 0.16, 400, 2400); tone(170, 0, 0.2, 0.12, "triangle", 340); },
    function (step) { note(step, 0); },
    function () { tone(1318.5, 0, 0.14, 0.1); tone(1760, 0.07, 0.24, 0.09); },
    function () { tone(280, 0, 0.18, 0.24, "triangle", 140); },
    function () { tone(494, 0, 0.12, 0.2, "triangle"); tone(494, 0.17, 0.12, 0.2, "triangle"); },
    function () {
      [523.25, 659.25, 783.99, 1046.5, 1318.5].forEach(function (f, i) { tone(f, i * 0.09, 0.55, 0.17, "triangle"); });
      tone(1567.98, 0.48, 1.1, 0.11);
      tone(261.63, 0.45, 1.3, 0.1, "sine", 0, 0.1);
    },
    function () { [392, 329.63, 261.63].forEach(function (f, i) { tone(f, i * 0.17, 0.36, 0.2, "triangle", f * 0.94); }); },
    function () {
      for (var i = 0; i < 7; i++) tone(660 + i * 210, i * 0.045, 0.25, 0.09);
      whoosh(0.5, 0.07, 2000, 7000);
    },
    function () { tone(987.77, 0, 0.1, 0.15); tone(1318.5, 0.08, 0.32, 0.15); },
    function () { tone(180, 0, 0.17, 0.11, "sawtooth", 130); },
  ];

  // Çok hafif fon müziği: yumuşak akorlar ve arada tek bir çan.
  var CHORDS = [[261.63, 329.63, 392], [220, 261.63, 329.63], [174.61, 220, 261.63], [196, 246.94, 293.66]];
  var bar = 0;
  setInterval(function () {
    if (!musicOn || !ctx || ctx.state !== "running" || document.hidden) return;
    CHORDS[bar % CHORDS.length].forEach(function (f, i) { tone(f, i * 0.12, 4.4, 0.022, "sine", 0, 1.4); });
    if (bar % 2 === 1) tone(SCALE[(bar * 3) % SCALE.length], 1.6, 1.4, 0.025);
    bar++;
    stats.chords++;
  }, 3600);

  // Saydam WebGL tuvalinde yarı saydam katmanlar sayfa rengiyle karışıp soluyor
  // (açık temada cam görünüm kayboluyordu). Tuval load()'dan önce opak yapılır.
  var canvas = document.getElementById("glcanvas");
  var getContext = canvas.getContext;
  canvas.getContext = function (type, options) {
    return getContext.call(canvas, type, Object.assign({ alpha: false }, options));
  };

  function register(importObject) {
    var env = importObject.env;
    env.renk_sound = function (id, step) {
      if (!soundOn || !ctx || ctx.state !== "running" || !EFFECTS[id]) return;
      stats.effects++;
      EFFECTS[id](step);
    };
    env.renk_audio = function (sound, music) {
      soundOn = !!sound;
      musicOn = !!music;
    };
    env.renk_store = function (ptr, len) {
      var text = new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, ptr, len));
      try { localStorage.setItem(KEY, text); } catch (e) { /* gizli sekme */ }
    };
    env.renk_load = function (ptr, cap) {
      var text = null;
      try { text = localStorage.getItem(KEY); } catch (e) { /* gizli sekme */ }
      if (!text) return 0;
      var bytes = new TextEncoder().encode(text).subarray(0, cap);
      new Uint8Array(wasm_memory.buffer, ptr, bytes.length).set(bytes);
      return bytes.length;
    };
    env.renk_locale = function (ptr, cap) {
      var tag = (navigator.languages && navigator.languages[0]) || navigator.language || "";
      var bytes = new TextEncoder().encode(tag).subarray(0, cap);
      new Uint8Array(wasm_memory.buffer, ptr, bytes.length).set(bytes);
      return bytes.length;
    };
    env.renk_today = function () {
      var now = new Date();
      return Math.floor((now.getTime() - now.getTimezoneOffset() * 60000) / 86400000);
    };
    env.renk_pack = function (id) {
      pack = stats.pack = PACKS[id] ? id : 0;
    };
    env.renk_preview = function (id) {
      if (!soundOn || !ctx || ctx.state !== "running" || !PACKS[id]) return;
      for (var i = 0; i < 6; i++) PACKS[id](NOTES[TUNE[i]], i * 0.14);
    };
    env.renk_engine = setEngine;
    env.renk_support = function (l) { lang = l; showSupport(); };
    env.renk_report = function (ptr, len) {
      showReport(new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, ptr, len)));
    };
    env.renk_theme = function (dark) {
      document.documentElement.dataset.dark = dark ? "1" : "0";
      var color = dark ? "#15132B" : "#F3F2F9";
      document.documentElement.style.background = color;
      document.body.style.background = color;
      var meta = document.querySelector('meta[name="theme-color"]');
      if (meta) meta.setAttribute("content", color);
    };
  }

  window.renkStats = stats;
  miniquad_add_plugin({ register_plugin: register, name: "renk", version: 1 });
})();
