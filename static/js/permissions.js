// accordions, bundle choice and the PIN dialog on the edit permissions page
(function () {
  var modal = document.getElementById('pin-modal');

  // opens or closes one permission group
  function toggleGroup(button) {
    var panel = document.getElementById(button.getAttribute('aria-controls'));
    var isOpen = button.getAttribute('aria-expanded') === 'true';
    button.setAttribute('aria-expanded', isOpen ? 'false' : 'true');
    panel.classList.toggle('hidden', isOpen);
    button.querySelector('[data-chevron]').textContent = isOpen ? 'expand_more' : 'expand_less';
  }

  // marks one bundle as chosen and the others as not chosen
  function chooseBundle(chosen) {
    document.querySelectorAll('[data-bundle]').forEach(function (button) {
      button.setAttribute('aria-pressed', button === chosen ? 'true' : 'false');
    });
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

  document.querySelectorAll('[data-accordion]').forEach(function (button) {
    button.addEventListener('click', function () { toggleGroup(button); });
  });
  document.querySelectorAll('[data-bundle]').forEach(function (button) {
    button.addEventListener('click', function () { chooseBundle(button); });
  });
  document.querySelectorAll('[data-open-pin]').forEach(function (b) { b.addEventListener('click', openModal); });
  document.querySelectorAll('[data-close-pin]').forEach(function (b) { b.addEventListener('click', closeModal); });
  modal.addEventListener('click', function (event) { if (event.target === modal) { closeModal(); } });
  document.addEventListener('keydown', function (event) { if (event.key === 'Escape') { closeModal(); } });
})();
