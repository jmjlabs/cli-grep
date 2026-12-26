import init, { run_grep } from "./pkg/cli_grep.js";

const statusEl = document.getElementById("wasmStatus");
const terminalEl = document.getElementById("terminalOut");
const matchBadge = document.getElementById("matchBadge");
const patternEl = document.getElementById("patternInput");
const inputEl = document.getElementById("inputText");
const flagI = document.getElementById("flagI");
const flagV = document.getElementById("flagV");
const flagN = document.getElementById("flagN");
const flagC = document.getElementById("flagC");
let ready = false;

function run() {
  if (!ready) return;
  const res = JSON.parse(run_grep(patternEl.value, inputEl.value, flagI.checked, flagV.checked, flagN.checked, flagC.checked));
  if (!res.ok) {
    matchBadge.textContent = "Invalid Regex";
    terminalEl.textContent = `cli-grep: ${res.error}`;
    return;
  }
  matchBadge.textContent = `${res.matched} match${res.matched === 1 ? "" : "es"}`;
  terminalEl.textContent = res.output || "(no matching lines)";
}

patternEl.addEventListener("input", run);
inputEl.addEventListener("input", run);
for (const el of [flagI, flagV, flagN, flagC]) el.addEventListener("change", run);
document.getElementById("runBtn").addEventListener("click", run);

init().then(() => {
  ready = true;
  statusEl.textContent = "Rust WASM Ready";
  statusEl.classList.add("ready");
  run();
}).catch((err) => {
  statusEl.textContent = "WASM Load Error";
  terminalEl.textContent = String(err);
});
