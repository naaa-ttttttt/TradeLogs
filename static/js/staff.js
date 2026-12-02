// static/js/staff.js
// search box and filters for the staff directory
(function () {
  var rows = document.querySelectorAll('[data-staff-row]');
  var searchInput = document.getElementById('staff-search');
  var departmentSelect = document.getElementById('filter-department');
  var cycleSelect = document.getElementById('filter-cycle');
  var portalSelect = document.getElementById('filter-portal');
  var statusSelect = document.getElementById('filter-status');
  var emptyNote = document.getElementById('staff-empty');

  // true when a row fits one select, an empty select fits every row
  function fitsSelect(select, row, attribute) {
    return select.value === '' || row.getAttribute(attribute) === select.value;
  }

  // shows the rows that fit the search text and all four selects
  function applyFilters() {
    var query = searchInput.value.toLowerCase().trim();
    var shown = 0;
    rows.forEach(function (row) {
      var fitsText = query === '' || row.textContent.toLowerCase().indexOf(query) !== -1;
      var visible = fitsText
        && fitsSelect(departmentSelect, row, 'data-department')
        && fitsSelect(cycleSelect, row, 'data-cycle')
        && fitsSelect(portalSelect, row, 'data-portal')
        && fitsSelect(statusSelect, row, 'data-status');
      row.classList.toggle('hidden', !visible);
      if (visible) { shown += 1; }
    });
    emptyNote.classList.toggle('hidden', shown > 0);
  }

  searchInput.addEventListener('input', applyFilters);
  [departmentSelect, cycleSelect, portalSelect, statusSelect].forEach(function (select) {
    select.addEventListener('change', applyFilters);
  });
})();
