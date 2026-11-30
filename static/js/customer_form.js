// duplicate warning and save button on the add customer page
(function () {
  var alertBox = document.getElementById('duplicate-alert');
  var saveButton = document.querySelector('[data-save]');
  var saveLabel = document.querySelector('[data-save-label]');

  // hides the duplicate warning
  function dismissAlert() {
    alertBox.classList.add('hidden');
  }

  // shows Saved for a moment, nothing is stored yet
  function flashSaved() {
    saveLabel.textContent = 'Saved';
    setTimeout(function () { saveLabel.textContent = 'Save customer'; }, 1500);
  }

  document.querySelectorAll('[data-dismiss-duplicate]').forEach(function (button) {
    button.addEventListener('click', dismissAlert);
  });
  saveButton.addEventListener('click', flashSaved);
})();
