// static/js/staff_profile.js
// staff profile: tabs, actions menu and the PIN check for the account number
(function () {
  var tabs = document.querySelectorAll('[data-tab]');
  var panels = document.querySelectorAll('[data-panel]');
  var actionsButton = document.getElementById('actions-button');
  var actionsMenu = document.getElementById('actions-menu');
  var revealButton = document.getElementById('reveal-account');
  var accountNumber = document.getElementById('account-number');
  var pinModal = document.getElementById('pin-modal');
  var pinForm = document.getElementById('pin-form');
  var pinInput = document.getElementById('pin-input');
  var pinError = document.getElementById('pin-error');
  var revealed = false;

  // shows one tab and hides the others
  function showTab(name) {
    tabs.forEach(function (tab) {
      tab.setAttribute('aria-selected', tab.getAttribute('data-tab') === name ? 'true' : 'false');
    });
    panels.forEach(function (panel) {
      panel.classList.toggle('hidden', panel.getAttribute('data-panel') !== name);
    });
  }

  // opens or closes the PIN box
  function setPinBox(open) {
    pinModal.classList.toggle('hidden', !open);
    pinModal.classList.toggle('flex', open);
    if (open) {
      pinInput.value = '';
      pinError.classList.add('hidden');
      pinInput.focus();
    }
  }

  // shows or hides the full account number
  function setAccountVisible(visible) {
    revealed = visible;
    accountNumber.textContent = visible ? accountNumber.getAttribute('data-full') : accountNumber.getAttribute('data-masked');
    revealButton.innerHTML = visible
      ? '<span class="material-symbols-outlined text-[16px]">visibility_off</span> Hide'
      : '<span class="material-symbols-outlined text-[16px]">visibility</span> Reveal';
  }

  tabs.forEach(function (tab) {
    tab.addEventListener('click', function () { showTab(tab.getAttribute('data-tab')); });
  });

  document.querySelectorAll('[data-switch-tab]').forEach(function (link) {
    link.addEventListener('click', function () {
      showTab(link.getAttribute('data-switch-tab'));
      window.scrollTo({ top: 0, behavior: 'smooth' });
    });
  });

  actionsButton.addEventListener('click', function (event) {
    event.stopPropagation();
    actionsMenu.classList.toggle('hidden');
  });
  document.addEventListener('click', function () { actionsMenu.classList.add('hidden'); });

  revealButton.addEventListener('click', function () {
    if (revealed) { setAccountVisible(false); } else { setPinBox(true); }
  });

  document.querySelectorAll('[data-close-pin]').forEach(function (button) {
    button.addEventListener('click', function () { setPinBox(false); });
  });

  // for now any 4 digits work, the backend will check the real PIN
  pinForm.addEventListener('submit', function (event) {
    event.preventDefault();
    if (/^\d{4}$/.test(pinInput.value)) {
      setAccountVisible(true);
      setPinBox(false);
    } else {
      pinError.classList.remove('hidden');
      pinInput.focus();
    }
  });

  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape') { setPinBox(false); }
  });

  showTab('pay');
})();
