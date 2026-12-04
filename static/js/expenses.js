// expenses and other income: tabs, dialogs, voucher filters and the pin boxes
(function () {
  const search = document.getElementById("expense-search");
  const categorySelect = document.getElementById("expense-category");
  const empty = document.getElementById("expense-empty");
  let activeStatus = "all";

  // shows one tab panel and marks its button as selected
  function showTab(name) {
    document.querySelectorAll("[data-tab]").forEach(function (button) {
      button.setAttribute("aria-selected", String(button.dataset.tab === name));
    });
    document.querySelectorAll("[data-tab-panel]").forEach(function (panel) {
      panel.classList.toggle("hidden", panel.dataset.tabPanel !== name);
    });
  }

  // opens a drawer or a modal and puts the cursor in its first field
  function openDialog(id) {
    const dialog = document.getElementById(id);
    if (!dialog) return;

    dialog.classList.remove("hidden");
    const field = dialog.querySelector("input, select, textarea");
    if (field) field.focus();
  }

  function closeDialogs() {
    document.querySelectorAll("[data-dialog]").forEach(function (dialog) {
      dialog.classList.add("hidden");
    });
  }

  // fills the reversal dialog with the voucher that was clicked
  function openReversal(button) {
    document.getElementById("reverse-voucher").textContent = "#" + button.dataset.voucher;
    document.getElementById("reverse-amount").textContent = button.dataset.amount;
    openDialog("reversal-modal");
  }

  // shows only the vouchers that match the search, the category and the status pill
  function applyFilters() {
    const text = search.value.trim().toLowerCase();
    const category = categorySelect.value;
    let shown = 0;

    document.querySelectorAll("[data-expense-row]").forEach(function (row) {
      const matchesText = row.textContent.toLowerCase().includes(text);
      const matchesCategory = category === "" || row.dataset.category === category;
      const matchesStatus = activeStatus === "all" || row.dataset.status === activeStatus;
      const visible = matchesText && matchesCategory && matchesStatus;

      row.classList.toggle("hidden", !visible);
      if (visible && row.tagName === "TR") shown += 1;
    });

    empty.classList.toggle("hidden", shown > 0);
  }

  // opens the drawer or the modal when the page is reached from the finance buttons
  function openFromHash() {
    if (location.hash === "#new-expense") openDialog("expense-drawer");
    if (location.hash === "#new-income") openDialog("income-modal");
  }

  document.addEventListener("click", function (event) {
    const tab = event.target.closest("[data-tab]");
    const opener = event.target.closest("[data-open]");
    const reverse = event.target.closest("[data-reverse]");
    const pill = event.target.closest("[data-status-filter]");

    if (tab) showTab(tab.dataset.tab);
    if (opener) openDialog(opener.dataset.open);
    if (reverse) openReversal(reverse);
    if (event.target.closest("[data-close]")) closeDialogs();

    if (pill) {
      activeStatus = pill.dataset.statusFilter;
      document.querySelectorAll("[data-status-filter]").forEach(function (other) {
        other.setAttribute("aria-pressed", String(other === pill));
      });
      applyFilters();
    }
  });

  document.addEventListener("keydown", function (event) {
    if (event.key === "Escape") closeDialogs();

    // backspace on an empty pin box goes back one box
    const input = event.target;
    if (event.key === "Backspace" && input.closest("[data-pin]") && input.value === "") {
      const before = input.previousElementSibling;
      if (before) before.focus();
    }
  });

  document.addEventListener("input", function (event) {
    const input = event.target;

    // a typed pin digit moves the cursor to the next box
    if (input.closest("[data-pin]") && input.value !== "") {
      const next = input.nextElementSibling;
      if (next) next.focus();
    }
  });

  // forms only close the dialog for now, saving comes with the backend
  document.addEventListener("submit", function (event) {
    if (event.target.matches("[data-prototype-form]")) {
      event.preventDefault();
      closeDialogs();
    }
  });

  search.addEventListener("input", applyFilters);
  categorySelect.addEventListener("change", applyFilters);
  openFromHash();
})();
