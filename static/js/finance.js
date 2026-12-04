// finance overview: period menu, ledger tabs and ledger search
(function () {
  const periodButton = document.getElementById("period-button");
  const periodMenu = document.getElementById("period-menu");
  const search = document.getElementById("ledger-search");
  const empty = document.getElementById("ledger-empty");
  const tabs = document.querySelectorAll("[data-ledger-tab]");
  const rows = document.querySelectorAll("[data-ledger-row]");
  let activeFlow = "all";

  // opens or closes the period menu
  function setMenu(open) {
    periodMenu.classList.toggle("hidden", !open);
    periodButton.setAttribute("aria-expanded", String(open));
  }

  // shows only the rows that match the tab and the search text
  function applyFilters() {
    const text = search.value.trim().toLowerCase();
    let shown = 0;

    rows.forEach(function (row) {
      const matchesFlow = activeFlow === "all" || row.dataset.flow === activeFlow;
      const matchesText = row.textContent.toLowerCase().includes(text);
      const visible = matchesFlow && matchesText;

      row.classList.toggle("hidden", !visible);
      if (visible && row.tagName === "TR") shown += 1;
    });

    empty.classList.toggle("hidden", shown > 0);
  }

  periodButton.addEventListener("click", function (event) {
    event.stopPropagation();
    setMenu(periodMenu.classList.contains("hidden"));
  });

  document.addEventListener("click", function () {
    setMenu(false);
  });

  document.addEventListener("keydown", function (event) {
    if (event.key === "Escape") setMenu(false);
  });

  tabs.forEach(function (tab) {
    tab.addEventListener("click", function () {
      activeFlow = tab.dataset.ledgerTab;
      tabs.forEach(function (other) {
        other.setAttribute("aria-pressed", String(other === tab));
      });
      applyFilters();
    });
  });

  search.addEventListener("input", applyFilters);
})();
