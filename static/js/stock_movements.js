// static/js/stock_movements.js
// the stock movements page: type chips, search and the audit detail popup

const CHIP_ON = ["bg-primary-container", "text-on-primary"];
const CHIP_OFF = ["bg-surface-container-low", "text-text"];

const rows = document.querySelectorAll("[data-row]");
const chips = document.querySelectorAll("[data-filter]");
const search = document.getElementById("ledger-search");
const modal = document.getElementById("detail-modal");

let filter = "all";

// hides the rows that do not match the chip or the search words
function applyFilter() {
  const query = search.value.trim().toLowerCase();
  rows.forEach((row) => {
    const kindOk = filter === "all" || row.dataset.kind === filter;
    const textOk = row.dataset.search.toLowerCase().includes(query);
    row.classList.toggle("hidden", !(kindOk && textOk));
  });
}

// fills the popup from the row and shows it
function openDetail(row) {
  document.getElementById("m-id").textContent = row.dataset.auditId;
  document.getElementById("m-when").textContent = row.dataset.when;
  document.getElementById("m-actor").textContent = row.dataset.actor;
  document.getElementById("m-origin").textContent = row.dataset.origin;
  document.getElementById("m-ref").textContent = row.dataset.ref;
  document.getElementById("m-source").textContent = row.dataset.source;
  document.getElementById("m-note").textContent = row.dataset.note;
  modal.classList.remove("hidden");
  modal.classList.add("flex");
}

// hides the popup
function closeDetail() {
  modal.classList.add("hidden");
  modal.classList.remove("flex");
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

document.addEventListener("click", (event) => {
  const detailButton = event.target.closest("[data-detail]");
  if (detailButton) {
    openDetail(detailButton.closest("[data-row]"));
    return;
  }

  if (event.target.closest("[data-close-detail]") || event.target === modal) {
    closeDetail();
  }
});

document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") {
    closeDetail();
  }
});
