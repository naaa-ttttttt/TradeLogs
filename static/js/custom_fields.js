// side panel and show/hide switches on the customer fields page
(function () {
  var drawer = document.getElementById('field-drawer');
  var title = document.getElementById('drawer-title');
  var labelInput = document.getElementById('field-label');
  var optionsBox = document.getElementById('options-box');
  var kindButtons = document.querySelectorAll('[data-kind-button]');

  // marks one field type as chosen and shows the choices box for dropdowns
  function chooseKind(kind) {
    kindButtons.forEach(function (button) {
      button.setAttribute('aria-pressed', button.getAttribute('data-kind-button') === kind ? 'true' : 'false');
    });
    optionsBox.classList.toggle('hidden', kind !== 'dropdown');
    optionsBox.classList.toggle('flex', kind === 'dropdown');
  }

  // opens the side panel with a heading, a name and a type
  function openDrawer(heading, label, kind) {
    title.textContent = heading;
    labelInput.value = label;
    chooseKind(kind);
    drawer.classList.remove('hidden');
    drawer.classList.add('flex');
  }

  // closes the side panel
  function closeDrawer() {
    drawer.classList.add('hidden');
    drawer.classList.remove('flex');
  }

  // switches a field on or off and shows or hides its badge
  function toggleVisible(button) {
    var isOn = button.getAttribute('aria-pressed') === 'true';
    var row = button.closest('.flex.flex-col');
    button.setAttribute('aria-pressed', isOn ? 'false' : 'true');
    row.querySelector('[data-hidden-badge]').classList.toggle('hidden', !isOn);
  }

  document.getElementById('add-field-button').addEventListener('click', function () {
    openDrawer('Add custom field', '', 'text');
  });
  document.querySelectorAll('[data-edit-field]').forEach(function (button) {
    button.addEventListener('click', function () {
      openDrawer('Edit custom field', button.getAttribute('data-label'), button.getAttribute('data-kind'));
    });
  });
  kindButtons.forEach(function (button) {
    button.addEventListener('click', function () { chooseKind(button.getAttribute('data-kind-button')); });
  });
  document.querySelectorAll('[data-visible-toggle]').forEach(function (button) {
    button.addEventListener('click', function () { toggleVisible(button); });
  });
  document.querySelectorAll('[data-close-drawer-fields]').forEach(function (button) {
    button.addEventListener('click', closeDrawer);
  });
  drawer.addEventListener('click', function (event) {
    if (event.target === drawer) { closeDrawer(); }
  });
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape') { closeDrawer(); }
  });
})();
