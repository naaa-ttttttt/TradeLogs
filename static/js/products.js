// products and services page: tabs, filters, search, category box and the small toast
(function () {
  var tabs = document.querySelectorAll('[data-tab]');
  var panels = document.querySelectorAll('[data-panel]');
  var typePills = document.querySelectorAll('[data-type-pill]');
  var rows = document.querySelectorAll('[data-item-row]');
  var searchInput = document.getElementById('item-search');
  var categorySelect = document.getElementById('filter-category');
  var stockSelect = document.getElementById('filter-stock');
  var emptyNote = document.getElementById('item-empty');
  var categoryBox = document.getElementById('category-box');
  var categoryForm = document.getElementById('category-form');
  var categoryTitle = document.getElementById('category-title');
  var categoryName = document.getElementById('category-name');
  var toast = document.getElementById('toast');
  var toastText = document.getElementById('toast-text');
  var currentType = 'all';
  var toastTimer = null;

  // shows one tab and hides the other
  function showTab(name) {
    tabs.forEach(function (tab) {
      tab.setAttribute('aria-selected', tab.getAttribute('data-tab') === name ? 'true' : 'false');
    });
    panels.forEach(function (panel) {
      var chosen = panel.getAttribute('data-panel') === name;
      panel.classList.toggle('hidden', !chosen);
      panel.classList.toggle('flex', chosen);
    });
  }

  // true when a row has the chosen type, products or services
  function matchesType(row) {
    return currentType === 'all' || row.getAttribute('data-kind') === currentType;
  }

  // true when a select is empty or equals the value kept on the row
  function matchesSelect(select, row, attribute) {
    return select.value === '' || row.getAttribute(attribute) === select.value;
  }

  // shows the rows that fit the type, both selects and the search text
  function applyFilters() {
    var query = searchInput.value.toLowerCase().trim();
    var shown = 0;
    rows.forEach(function (row) {
      var matchesText = query === '' || row.textContent.toLowerCase().indexOf(query) !== -1;
      var visible = matchesType(row)
        && matchesSelect(categorySelect, row, 'data-category')
        && matchesSelect(stockSelect, row, 'data-stock')
        && matchesText;
      row.classList.toggle('hidden', !visible);
      if (visible) { shown += 1; }
    });
    emptyNote.classList.toggle('hidden', shown > 0);
  }

  // picks one type pill and refreshes the list
  function chooseType(chosen) {
    currentType = chosen.getAttribute('data-type-pill');
    typePills.forEach(function (pill) {
      pill.setAttribute('aria-pressed', pill === chosen ? 'true' : 'false');
    });
    applyFilters();
  }

  // shows a short message in the corner for three seconds
  function showToast(message) {
    toastText.textContent = message;
    toast.classList.remove('translate-y-20', 'opacity-0');
    window.clearTimeout(toastTimer);
    toastTimer = window.setTimeout(function () {
      toast.classList.add('translate-y-20', 'opacity-0');
    }, 3000);
  }

  // opens or closes the category box, a name means we are editing
  function setCategoryBox(open, name) {
    categoryBox.classList.toggle('hidden', !open);
    categoryBox.classList.toggle('flex', open);
    if (!open) { return; }
    categoryTitle.textContent = name ? 'Edit category' : 'New category';
    categoryName.value = name || '';
    categoryName.focus();
  }

  tabs.forEach(function (tab) {
    tab.addEventListener('click', function () { showTab(tab.getAttribute('data-tab')); });
  });
  typePills.forEach(function (pill) {
    pill.addEventListener('click', function () { chooseType(pill); });
  });
  searchInput.addEventListener('input', applyFilters);
  categorySelect.addEventListener('change', applyFilters);
  stockSelect.addEventListener('change', applyFilters);

  document.querySelectorAll('[data-toast]').forEach(function (button) {
    button.addEventListener('click', function () { showToast(button.getAttribute('data-toast')); });
  });
  document.querySelectorAll('[data-category-open]').forEach(function (button) {
    button.addEventListener('click', function () { setCategoryBox(true, button.getAttribute('data-name')); });
  });
  document.querySelectorAll('[data-category-close]').forEach(function (button) {
    button.addEventListener('click', function () { setCategoryBox(false); });
  });

  // for now the category is not stored, the backend will save it
  categoryForm.addEventListener('submit', function (event) {
    event.preventDefault();
    setCategoryBox(false);
    showToast('Category saved');
  });
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape') { setCategoryBox(false); }
  });

  showTab('items');
})();
