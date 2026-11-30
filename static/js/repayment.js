// repayment dialog, opened by any button marked data-pay
(function () {
  var modal = document.getElementById('repayment-modal');
  if (!modal) { return; }

  var nameBox = document.getElementById('rep-name');
  var saleBox = document.getElementById('rep-sale');
  var amountBox = document.getElementById('rep-amount');
  var afterBox = document.getElementById('rep-after');
  var form = document.getElementById('repayment-form');
  var balance = 0;

  // writes a whole number as naira with commas
  function formatNaira(amount) {
    return '₦' + amount.toLocaleString('en-NG');
  }

  // tells the user what the balance will be after this payment
  function showBalanceAfter() {
    var paid = Number(amountBox.value) || 0;
    var left = balance - paid;
    if (paid <= 0) {
      afterBox.textContent = 'Enter the amount paid.';
    } else if (left < 0) {
      afterBox.textContent = 'This is more than the balance owed (' + formatNaira(balance) + ').';
    } else if (left === 0) {
      afterBox.textContent = 'Paid in full. The balance will be ₦0.';
    } else {
      afterBox.textContent = 'Balance left after this payment: ' + formatNaira(left);
    }
  }

  // fills the dialog from the button that was clicked and opens it
  function openModal(button) {
    balance = Number(button.getAttribute('data-amount')) || 0;
    nameBox.value = button.getAttribute('data-name');
    saleBox.value = button.getAttribute('data-sale');
    amountBox.value = balance;
    showBalanceAfter();
    modal.classList.remove('hidden');
    modal.classList.add('flex');
  }

  // closes the dialog
  function closeModal() {
    modal.classList.add('hidden');
    modal.classList.remove('flex');
  }

  document.querySelectorAll('[data-pay]').forEach(function (button) {
    button.addEventListener('click', function () { openModal(button); });
  });
  document.querySelectorAll('[data-close-repayment]').forEach(function (button) {
    button.addEventListener('click', closeModal);
  });
  amountBox.addEventListener('input', showBalanceAfter);
  form.addEventListener('submit', function (event) {
    event.preventDefault();
    closeModal();
  });
  modal.addEventListener('click', function (event) {
    if (event.target === modal) { closeModal(); }
  });
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape') { closeModal(); }
  });
})();
