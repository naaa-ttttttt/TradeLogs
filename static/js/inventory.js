// static/js/inventory.js
// the stock list page: filter chips, search and the quick stock panel

const CHIP_ON = ["bg-primary-container", "text-on-primary"];
const CHIP_OFF = ["bg-surface-container-low", "text-text"];
const TAB_ON = ["bg-surface", "text-primary", "shadow-sm", "font-bold"];
const TAB_OFF = ["text-text-muted", "font-medium"];
const TAG_BASE = "rounded px-1.5 py-0.5 text-[10px] font-bold ";

// the words and colours of the tag in the panel, by stock state
const TAGS = {
  negative: ["Negative balance", "bg-error-container text-error"],
  out: ["Out of stock", "bg-error-container text-error"],
  low: ["Low stock", "bg-accent-soft text-warning"],
  ok: ["Healthy", "bg-success/10 text-success"],
};

const rows = document.querySelectorAll("[data-row]");
const chips = document.querySelectorAll("[data-filter]");
const tabs = document.querySelectorAll("[data-mode-tab]");
const search = document.getElementById("stock-search");
const panel = document.getElementById("stock-panel");
const form = document.getElementById("stock-form");
const qtyInput = document.getElementById("qty-input");
const qtyLabel = document.getElementById("qty-label");
const submitLabel = document.getElementById("submit-label");
const pinInput = document.getElementById("pin-input");
const pickedName = document.getElementById("picked-name");
const pickedSku = document.getElementById("picked-sku");
const pickedQty = document.getElementById("picked-qty");
const pickedTag = document.getElementById("picked-tag");

let filter = "all";
let mode = "receive";
let picked = null;
let toastTimer;

// shows a message at the bottom right for three seconds
function showToast(text) {
  const toast = document.getElementById("toast");
  document.getElementById("toast-text").textContent = text;
  toast.classList.remove("translate-y-20", "opacity-0");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => toast.classList.add("translate-y-20", "opacity-0"), 3000);
}

// hides the rows that do not match the chip or the search words
function applyFilter() {
  const query = search.value.trim().toLowerCase();
  rows.forEach((row) => {
    const stateOk = filter === "all" || row.dataset.state === filter;
    const textOk = row.dataset.search.toLowerCase().includes(query);
    row.classList.toggle("hidden", !(stateOk && textOk));
  });
}

// switches the panel between receiving stock and adjusting it
function setMode(next) {
  mode = next;
  tabs.forEach((tab) => {
    const on = tab.dataset.modeTab === next;
    tab.classList.remove(...TAB_ON, ...TAB_OFF);
    tab.classList.add(...(on ? TAB_ON : TAB_OFF));
  });
  qtyLabel.textContent = next === "receive" ? "Quantity received" : "Adjustment (+ or -)";
  submitLabel.textContent = next === "receive" ? "Confirm stock intake" : "Confirm reconciliation";
}

// loads the clicked item into the panel
function pick(row, next) {
  picked = row.dataset;
  pickedName.textContent = picked.name;
  pickedSku.textContent = picked.sku;
  pickedQty.textContent = picked.qty;
  const [label, colours] = TAGS[picked.state];
  pickedTag.textContent = label;
  pickedTag.className = TAG_BASE + colours;
  setMode(next);
  panel.scrollIntoView({ behavior: "smooth", block: "start" });
}

// clears the panel back to its empty state
function resetPanel() {
  picked = null;
  pickedName.textContent = "Pick an item from the list";
  pickedSku.textContent = "—";
  pickedQty.textContent = "—";
  pickedTag.textContent = "No item";
  pickedTag.className = TAG_BASE + "bg-surface-container text-text-muted";
  qtyInput.value = 1;
  pinInput.value = "";
}

chips.forEach((chip) => {
  chip.addEventListener("click", () => {
    filter = chip.dataset.filter;
    chips.forEach((other) => {
      other.classList.remove(...CHIP_ON, ...CHIP_OFF);
      other.classList.add(...(other === chip ? CHIP_ON : CHIP_OFF));
    });
    applyFilter();
  });
});

search.addEventListener("input", applyFilter);

tabs.forEach((tab) => tab.addEventListener("click", () => setMode(tab.dataset.modeTab)));

document.addEventListener("click", (event) => {
  const pickButton = event.target.closest("[data-pick]");
  if (pickButton) {
    pick(pickButton.closest("[data-row]"), pickButton.dataset.pick);
    return;
  }

  const openButton = event.target.closest("[data-open-panel]");
  if (openButton) {
    setMode(openButton.dataset.openPanel);
    panel.scrollIntoView({ behavior: "smooth", block: "start" });
    return;
  }

  const stepButton = event.target.closest("[data-step]");
  if (stepButton) {
    qtyInput.value = (parseInt(qtyInput.value, 10) || 0) + Number(stepButton.dataset.step);
    return;
  }

  if (event.target.closest("[data-panel-reset]")) {
    resetPanel();
  }
});

form.addEventListener("submit", (event) => {
  event.preventDefault();
  if (!picked) {
    showToast("Pick an item from the list first");
    return;
  }
  if (pinInput.value.length !== 4) {
    showToast("Enter the 4-digit manager PIN");
    return;
  }
  showToast(`Recorded ${qtyInput.value} for ${picked.name}`);
  pinInput.value = "";
});
