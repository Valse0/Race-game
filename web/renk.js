// Renk Turu web eklentisi: tarayıcıda üretilen sesler, kayıt, tarih, sayfa rengi.
(function () {
  "use strict";
  var KEY = "renk-turu";
  var ctx = null, master = null, hiss = null;
  var soundOn = true, musicOn = true;
  var stats = { effects: 0, chords: 0 };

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

  // Sıra src/platform.rs içindeki Sfx ile aynıdır.
  var EFFECTS = [
    function () { tone(660, 0, 0.07, 0.16, "sine", 500); },
    function () { whoosh(0.3, 0.16, 400, 2400); tone(170, 0, 0.2, 0.12, "triangle", 340); },
    function (step) {
      var note = step % (SCALE.length * 2 - 2);
      var freq = SCALE[note < SCALE.length ? note : SCALE.length * 2 - 2 - note];
      tone(freq, 0, 0.32, 0.15);
      tone(freq * 2, 0, 0.12, 0.04);
    },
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
    env.renk_today = function () {
      var now = new Date();
      return Math.floor((now.getTime() - now.getTimezoneOffset() * 60000) / 86400000);
    };
    env.renk_theme = function (dark) {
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
