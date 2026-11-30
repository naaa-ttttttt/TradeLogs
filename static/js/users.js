// tabs, search filter and invite dialog for the users page
(function () {
  var tabButtons = document.querySelectorAll('[data-tab-button]');
  var tabPanels = document.querySelectorAll('[data-tab-panel]');
  var filters = document.querySelector('[data-user-filters]');
  var searchInput = document.getElementById('user-search');
  var accessSelect = document.getElementById('access-filter');
  var modal = document.getElementById('invite-modal');
  var form = document.getElementById('invite-form');

  // shows one tab and hides the other
  function showTab(name) {
    tabButtons.forEach(function (button) {
      button.setAttribute('aria-pressed', button.getAttribute('data-tab-button') === name ? 'true' : 'false');
    });
    tabPanels.forEach(function (panel) {
      panel.classList.toggle('hidden', panel.getAttribute('data-tab-panel') !== name);
    });
    filters.classList.toggle('hidden', name !== 'users');
  }

  // hides user rows that do not match the search text or access type
  function filterRows() {
    var query = searchInput.value.toLowerCase().trim();
    var access = accessSelect.value;
    document.querySelectorAll('[data-user-row]').forEach(function (row) {
      var matchesText = query === '' || row.textContent.toLowerCase().indexOf(query) !== -1;
      var matchesAccess = access === 'all' || row.getAttribute('data-access') === access;
      row.classList.toggle('hidden', !(matchesText && matchesAccess));
    });
  }

  // opens the invite dialog
  function openModal() {
    modal.classList.remove('hidden');
    modal.classList.add('flex');
  }

  // closes the invite dialog
  function closeModal() {
    modal.classList.add('hidden');
    modal.classList.remove('flex');
  }

  tabButtons.forEach(function (button) {
    button.addEventListener('click', function () { showTab(button.getAttribute('data-tab-button')); });
  });
  searchInput.addEventListener('input', filterRows);
  accessSelect.addEventListener('change', filterRows);
  document.querySelectorAll('[data-open-invite]').forEach(function (b) { b.addEventListener('click', openModal); });
  document.querySelectorAll('[data-close-invite]').forEach(function (b) { b.addEventListener('click', closeModal); });
  modal.addEventListener('click', function (event) { if (event.target === modal) { closeModal(); } });
  document.addEventListener('keydown', function (event) { if (event.key === 'Escape') { closeModal(); } });

  // mock send: close the dialog and jump to the invitations tab
  form.addEventListener('submit', function (event) {
    event.preventDefault();
    closeModal();
    showTab('invites');
  });
})();
