// tabs, aging filter and search for the debts page
(function () {
  var tabs = document.querySelectorAll('[data-tab]');
  var rows = document.querySelectorAll('[data-debt-row]');
  var searchInput = document.getElementById('debt-search');
  var agingSelect = document.getElementById('aging-filter');
  var emptyNote = document.getElementById('debt-empty');
  var currentTab = 'overdue';

  // true when the number of days late fits the chosen range
  function matchesAging(days, aging) {
    if (aging === 'all') { return true; }
    if (aging === '1-14') { return days >= 1 && days <= 14; }
    if (aging === '15-30') { return days >= 15 && days <= 30; }
    return days > 30;
  }

  // shows the rows that fit the tab, the range and the search text
  function applyFilters() {
    var query = searchInput.value.toLowerCase().trim();
    var aging = agingSelect.value;
    var shown = 0;
    rows.forEach(function (row) {
      var days = Number(row.getAttribute('data-days')) || 0;
      var matchesTab = currentTab === 'all' || row.getAttribute('data-timing') === currentTab;
      var matchesText = query === '' || row.textContent.toLowerCase().indexOf(query) !== -1;
      var visible = matchesTab && matchesAging(days, aging) && matchesText;
      row.classList.toggle('hidden', !visible);
      if (visible) { shown += 1; }
    });
    emptyNote.classList.toggle('hidden', shown > 0);
  }

  // picks one tab and refreshes the list
  function chooseTab(chosen) {
    currentTab = chosen.getAttribute('data-tab');
    tabs.forEach(function (tab) {
      tab.setAttribute('aria-pressed', tab === chosen ? 'true' : 'false');
    });
    applyFilters();
  }

  tabs.forEach(function (tab) {
    tab.addEventListener('click', function () { chooseTab(tab); });
  });
  searchInput.addEventListener('input', applyFilters);
  agingSelect.addEventListener('change', applyFilters);
  applyFilters();
})();
