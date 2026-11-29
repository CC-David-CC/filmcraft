// A Rust panic (or an out-of-memory abort) inside a frame stops the app for good: eframe logs
// "panicked at …" with console.error, then the wasm traps ("RuntimeError: unreachable") and
// the canvas freezes or goes blank. Show what happened instead of a dead page.
window.filmcraftLoad = {};
let lastPanic = null;
const consoleError = console.error.bind(console);
console.error = (...a) => {
  const m = a.map(String).join(" ");
  if (/panicked at|memory allocation of/.test(m)) lastPanic = m;
  consoleError(...a);
};
window.filmcraftFatal = (what) => {
  if (window.filmcraftLoad.fatal) return;
  const msg = lastPanic || String(what && (what.stack || what.message) || what);
  window.filmcraftLoad.fatal = msg;
  const el = document.getElementById("fatal");
  document.getElementById("fatal-msg").textContent = msg.split("\n\nStack:")[0];
  el.classList.add("on");
};
document.getElementById("fatal-reload").onclick = () => location.reload();
const isFatal = (e) => e instanceof WebAssembly.RuntimeError || /panicked at|unreachable|memory access out of bounds/.test(String(e && e.message || e));
// only after start-up: a failed start is shown in #loading below
addEventListener("error", (ev) => { if (window.filmcraftLoad.readyMs && isFatal(ev.error || ev.message)) window.filmcraftFatal(ev.error || ev.message); });
addEventListener("unhandledrejection", (ev) => { if (window.filmcraftLoad.readyMs && isFatal(ev.reason)) window.filmcraftFatal(ev.reason); });
