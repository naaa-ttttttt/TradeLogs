// filter pills, search box and PIN dialog for the approvals inbox
(function () {
  var pills = document.querySelectorAll('[data-filter]');
  var cards = document.querySelectorAll('[data-approval]');
  var searchInput = document.getElementById('approval-search');
  var modal = document.getElementById('pin-modal');
  var currentFilter = 'all';

  // shows only the cards that match the pill and the search text
  function applyFilters() {
    var query = searchInput.value.toLowerCase().trim();
    cards.forEach(function (card) {
      var matchesKind = currentFilter === 'all' || card.getAttribute('data-kind') === currentFilter;
      var matchesText = query === '' || card.textContent.toLowerCase().indexOf(query) !== -1;
      card.classList.toggle('hidden', !(matchesKind && matchesText));
    });
  }

  // picks one pill and refreshes the list
  function choosePill(chosen) {
    currentFilter = chosen.getAttribute('data-filter');
    pills.forEach(function (pill) {
      pill.setAttribute('aria-pressed', pill === chosen ? 'true' : 'false');
    });
    applyFilters();
  }

  // opens the PIN dialog
  function openModal() {
    modal.classList.remove('hidden');
    modal.classList.add('flex');
  }

  // closes the PIN dialog
  function closeModal() {
    modal.classList.add('hidden');
    modal.classList.remove('flex');
  }

  pills.forEach(function (pill) {
    pill.addEventListener('click', function () { choosePill(pill); });
  });
  searchInput.addEventListener('input', applyFilters);
  document.querySelectorAll('[data-open-pin]').forEach(function (b) { b.addEventListener('click', openModal); });
  document.querySelectorAll('[data-close-pin]').forEach(function (b) { b.addEventListener('click', closeModal); });
  modal.addEventListener('click', function (event) { if (event.target === modal) { closeModal(); } });
  document.addEventListener('keydown', function (event) { if (event.key === 'Escape') { closeModal(); } });
})();
