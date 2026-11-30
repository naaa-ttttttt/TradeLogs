// more actions menu on the customer profile
(function () {
  var button = document.getElementById('more-button');
  var menu = document.getElementById('more-menu');

  // opens or closes the menu
  function toggleMenu(event) {
    event.stopPropagation();
    menu.classList.toggle('hidden');
  }

  // closes the menu
  function closeMenu() {
    menu.classList.add('hidden');
  }

  button.addEventListener('click', toggleMenu);
  document.addEventListener('click', function (event) {
    if (!menu.contains(event.target)) { closeMenu(); }
  });
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape') { closeMenu(); }
  });
})();
