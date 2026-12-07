// static/js/stock_adjust.js
// the add stock or adjust page: tabs, live calculations and form checks

const TAB_ON = ["bg-primary-container", "text-on-primary", "shadow-sm"];
const TAB_OFF = ["text-text-muted", "hover:bg-surface-container-low"];
const CHIP_BASE = "rounded-full px-2 py-0.5 text-[11px] font-semibold ";
const AFTER_BASE = "font-title text-xl font-bold ";
const VALUE_BASE = "font-title text-2xl font-bold ";
const ICON_BOX_BASE = "flex h-12 w-12 shrink-0 items-center justify-center rounded-xl ";

const tabButtons = document.querySelectorAll("[data-tab]");
const addView = document.getElementById("view-add");
const adjustView = document.getElementById("view-adjust");

const addForm = document.getElementById("add-form");
const addQty = document.getElementById("add-qty");
const addCost = document.getElementById("add-cost");
const addPaid = document.getElementById("add-paid");
const addStatus = document.getElementById("add-status");

const adjustForm = document.getElementById("adjust-form");
const adjustQty = document.getElementById("adjust-qty");
const adjustNote = document.getElementById("adjust-note");
const adjustPin = document.getElementById("adjust-pin");
const pinChip = document.getElementById("pin-chip");

let toastTimer;

// shows a message at the bottom right for three seconds
function showToast(text) {
  const toast = document.getElementById("toast");
  document.getElementById("toast-text").textContent = text;
  toast.classList.remove("translate-y-20", "opacity-0");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => toast.classList.add("translate-y-20", "opacity-0"), 3000);
}

// writes a number with thousand commas and two decimals
function format(amount) {
  return amount.toLocaleString("en-US", { minimumFractionDigits: 2, maximumFractionDigits: 2 });
}

// writes an amount in naira, for example ₦615,000.00
function money(amount) {
  return "₦" + format(amount);
}

// reads a number from a text box, ignoring commas and symbols
function readNumber(input) {
  return parseFloat(input.value.replace(/[^0-9.]/g, "")) || 0;
}

// the number of whole units typed in a box
function readQty(input) {
  return parseInt(input.value, 10) || 0;
}

// shows the add view or the adjust view
function setTab(name) {
  addView.classList.toggle("hidden", name !== "add");
  adjustView.classList.toggle("hidden", name !== "adjust");
  document.querySelectorAll("button[data-tab]").forEach((button) => {
    if (!button.classList.contains("flex-1")) {
      return;
    }
    const on = button.dataset.tab === name;
    button.classList.remove(...TAB_ON, ...TAB_OFF);
    button.classList.add(...(on ? TAB_ON : TAB_OFF));
  });
}

// changes the paid chip between fully paid, part paid and unpaid
function updatePaid() {
  const total = readQty(addQty) * readNumber(addCost);
  const paid = readNumber(addPaid);
  let label = "Unpaid";
  let colours = "bg-error-container text-error";
  if (total > 0 && paid >= total) {
    label = "Fully paid";
    colours = "bg-success/10 text-success";
  } else if (paid > 0) {
    label = "Part paid";
    colours = "bg-accent-soft text-on-tertiary-fixed-variant";
  }
  addStatus.textContent = label;
  addStatus.className = CHIP_BASE + colours;
}

// works out the stock after adding and the value added
function updateAdd() {
  const base = Number(addForm.dataset.base);
  const unit = addForm.dataset.unit;
  const qty = readQty(addQty);
  const total = qty * readNumber(addCost);
  document.getElementById("add-after").textContent = `${base + qty} ${unit}`;
  document.getElementById("add-detail").textContent = `(+${qty} ${unit} recorded inbound)`;
  document.getElementById("add-value").textContent = "+" + money(total);
  addPaid.value = format(total);
  updatePaid();
}

// works out the stock after the adjustment and the value effect
function updateAdjust() {
  const base = Number(adjustForm.dataset.base);
  const unit = adjustForm.dataset.unit;
  const cost = Number(adjustForm.dataset.cost);
  const qty = readQty(adjustQty);
  const deduct = adjustForm.elements.direction.value === "deduct";
  const after = deduct ? Math.max(0, base - qty) : base + qty;
  const tone = deduct ? "text-error" : "text-success";

  document.getElementById("adjust-after").textContent = `${after} ${unit}`;
  document.getElementById("adjust-after").className = AFTER_BASE + tone;
  document.getElementById("adjust-value").textContent = (deduct ? "-" : "+") + money(qty * cost);
  document.getElementById("adjust-value").className = VALUE_BASE + tone;
  document.getElementById("adjust-detail").textContent = deduct
    ? `(-${qty} ${unit} written off)`
    : `(+${qty} ${unit} found or received)`;
  document.getElementById("adjust-icon").textContent = deduct ? "trending_down" : "trending_up";
  document.getElementById("adjust-icon-box").className =
    ICON_BOX_BASE + (deduct ? "bg-error-container text-error" : "bg-success/10 text-success");
}

tabButtons.forEach((button) => button.addEventListener("click", () => setTab(button.dataset.tab)));

addQty.addEventListener("input", updateAdd);
addCost.addEventListener("input", updateAdd);
addPaid.addEventListener("input", updatePaid);
adjustQty.addEventListener("input", updateAdjust);
adjustForm.querySelectorAll("input[name='direction']").forEach((radio) => radio.addEventListener("change", updateAdjust));
adjustPin.addEventListener("input", () => pinChip.classList.toggle("hidden", adjustPin.value.length !== 4));

addForm.addEventListener("submit", (event) => {
  event.preventDefault();
  const qty = readQty(addQty);
  if (qty < 1) {
    showToast("Enter a quantity above zero");
    return;
  }
  if (readNumber(addCost) <= 0) {
    showToast("Enter the unit purchase cost");
    return;
  }
  showToast(`Added ${qty} ${addForm.dataset.unit} to ${addForm.dataset.name}`);
});

adjustForm.addEventListener("submit", (event) => {
  event.preventDefault();
  const qty = readQty(adjustQty);
  const deduct = adjustForm.elements.direction.value === "deduct";
  if (qty < 1) {
    showToast("Enter a quantity above zero");
    return;
  }
  if (deduct && qty > Number(adjustForm.dataset.base)) {
    showToast("You cannot deduct more than the stock on hand");
    return;
  }
  if (adjustNote.value.trim().length < 15) {
    showToast("The audit note needs at least 15 characters");
    return;
  }
  if (adjustPin.value.length !== 4) {
    showToast("Enter the 4-digit PIN to approve");
    return;
  }
  showToast(`Posted ${deduct ? "-" : "+"}${qty} ${adjustForm.dataset.unit} for ${adjustForm.dataset.name}`);
  adjustPin.value = "";
  pinChip.classList.add("hidden");
});

updateAdd();
updateAdjust();
