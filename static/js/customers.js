// filter pills and search box for the customers list
(function () {
  var pills = document.querySelectorAll('[data-filter]');
  var rows = document.querySelectorAll('[data-customer-row]');
  var searchInput = document.getElementById('customer-search');
  var emptyNote = document.getElementById('customer-empty');
  var currentFilter = 'all';

  // true when a row belongs to the chosen pill
  function matchesFilter(row) {
    if (currentFilter === 'all') { return true; }
    if (currentFilter === 'owing') { return row.getAttribute('data-owes') === 'yes'; }
    return row.getAttribute('data-status') === currentFilter;
  }

  // shows the rows that match the pill and the search text
  function applyFilters() {
    var query = searchInput.value.toLowerCase().trim();
    var shown = 0;
    rows.forEach(function (row) {
      var matchesText = query === '' || row.textContent.toLowerCase().indexOf(query) !== -1;
      var visible = matchesFilter(row) && matchesText;
      row.classList.toggle('hidden', !visible);
      if (visible) { shown += 1; }
    });
    emptyNote.classList.toggle('hidden', shown > 0);
  }

  // picks one pill and refreshes the list
  function choosePill(chosen) {
    currentFilter = chosen.getAttribute('data-filter');
    pills.forEach(function (pill) {
      pill.setAttribute('aria-pressed', pill === chosen ? 'true' : 'false');
    });
    applyFilters();
  }

  pills.forEach(function (pill) {
    pill.addEventListener('click', function () { choosePill(pill); });
  });
  searchInput.addEventListener('input', applyFilters);
})();
