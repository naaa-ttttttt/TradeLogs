// static/js/forms.js
// the forms list page: tabs, filters, copy link and the template preview

const TAB_ON = ["bg-primary-container", "text-on-primary", "font-semibold", "shadow-sm"];
const TAB_OFF = ["text-text-muted", "hover:bg-surface-container", "font-medium"];

const tabs = document.querySelectorAll("button[data-tab]");
const panes = {
  myforms: document.getElementById("pane-myforms"),
  templates: document.getElementById("pane-templates"),
};
const search = document.getElementById("form-search");
const statusFilter = document.getElementById("status-filter");
const categoryFilter = document.getElementById("category-filter");
const rows = document.querySelectorAll("[data-form-row]");
const emptyState = document.getElementById("no-results");
const modal = document.getElementById("preview-modal");

let toastTimer;

// shows a message at the bottom right for three seconds
function showToast(text) {
  const toast = document.getElementById("toast");
  document.getElementById("toast-text").textContent = text;
  toast.classList.remove("translate-y-20", "opacity-0");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => toast.classList.add("translate-y-20", "opacity-0"), 3000);
}

// shows one pane and styles its tab as the active one
function setTab(name) {
  Object.entries(panes).forEach(([key, pane]) => {
    const on = key === name;
    pane.classList.toggle("hidden", !on);
    pane.classList.toggle("flex", on);
  });
  tabs.forEach((tab) => {
    const on = tab.dataset.tab === name;
    tab.classList.remove(...TAB_ON, ...TAB_OFF);
    tab.classList.add(...(on ? TAB_ON : TAB_OFF));
  });
}

// hides the forms that do not match the search words, status or category
function applyFilters() {
  const query = search.value.trim().toLowerCase();
  let visible = 0;

  rows.forEach((row) => {
    const textOk = row.dataset.name.toLowerCase().includes(query);
    const statusOk = statusFilter.value === "all" || row.dataset.status === statusFilter.value;
    const categoryOk = categoryFilter.value === "all" || row.dataset.category === categoryFilter.value;
    const show = textOk && statusOk && categoryOk;
    row.classList.toggle("hidden", !show);
    if (show && row.tagName === "TR") {
      visible += 1;
    }
  });

  emptyState.classList.toggle("hidden", visible > 0);
  emptyState.classList.toggle("flex", visible === 0);
}

// clears the search and both filters
function resetFilters() {
  search.value = "";
  statusFilter.value = "all";
  categoryFilter.value = "all";
  applyFilters();
}

// copies the public link of a form to the clipboard
async function copyLink(button) {
  const link = button.dataset.copy;
  try {
    await navigator.clipboard.writeText("https://" + link);
    showToast("Copied " + link);
  } catch (error) {
    showToast("Could not copy, select the link and copy it by hand");
  }
}

// fills the popup with a template and shows it
function openPreview(button) {
  document.getElementById("preview-title").textContent = button.dataset.title;
  document.getElementById("preview-fields").textContent = button.dataset.fields;
  modal.classList.remove("hidden");
  modal.classList.add("flex");
}

// hides the popup
function closePreview() {
  modal.classList.add("hidden");
  modal.classList.remove("flex");
}

tabs.forEach((tab) => tab.addEventListener("click", () => setTab(tab.dataset.tab)));

search.addEventListener("input", applyFilters);
statusFilter.addEventListener("change", applyFilters);
categoryFilter.addEventListener("change", applyFilters);

document.addEventListener("click", (event) => {
  const copyButton = event.target.closest("[data-copy]");
  if (copyButton) {
    copyLink(copyButton);
    return;
  }

  const previewButton = event.target.closest("[data-preview]");
  if (previewButton) {
    openPreview(previewButton);
    return;
  }

  const openTab = event.target.closest("[data-tab-open]");
  if (openTab) {
    setTab(openTab.dataset.tabOpen);
    return;
  }

  if (event.target.closest("[data-reset-filters]")) {
    resetFilters();
    return;
  }

  if (event.target.closest("[data-soon]")) {
    showToast("This part is not built yet");
    return;
  }

  if (event.target.closest("[data-close-preview]") || event.target === modal) {
    closePreview();
  }
});

document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") {
    closePreview();
  }
});
