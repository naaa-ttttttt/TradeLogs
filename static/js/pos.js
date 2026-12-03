// opens and closes the cart drawer on small screens
const drawer = document.getElementById('cart-drawer');
const openButton = document.getElementById('cart-open');
const closeButton = document.getElementById('cart-close');

function showDrawer() {
  drawer.classList.remove('hidden');
  drawer.classList.add('flex');
}

function hideDrawer() {
  drawer.classList.add('hidden');
  drawer.classList.remove('flex');
}

if (drawer && openButton && closeButton) {
  openButton.addEventListener('click', showDrawer);
  closeButton.addEventListener('click', hideDrawer);
}

// ---------- checkout modal ----------
const modal = document.getElementById('checkout-modal');
const paidInput = document.getElementById('paid-input');
const paidState = document.getElementById('paid-state');
const creditBox = document.getElementById('credit-box');
const balanceText = document.getElementById('balance-text');
const completeText = document.getElementById('complete-text');

// writes a number as naira with commas
function toNaira(amount) {
  return '₦' + amount.toLocaleString('en-NG');
}

// reads the paid box as a whole number, never below zero
function readPaid() {
  const digits = paidInput.value.replace(/[^0-9]/g, '');
  return digits === '' ? 0 : parseInt(digits, 10);
}

// updates the balance, the state label and the credit box
function refreshCheckout() {
  const total = parseInt(modal.dataset.total, 10);
  const paid = Math.min(readPaid(), total);
  const balance = total - paid;

  balanceText.textContent = toNaira(balance);
  completeText.textContent = 'Complete sale · ' + toNaira(paid) + ' collected';
  creditBox.classList.toggle('hidden', balance === 0);

  if (balance === 0) {
    paidState.textContent = 'Paid in full';
  } else if (paid === 0) {
    paidState.textContent = 'Unpaid';
  } else {
    paidState.textContent = 'Part paid';
  }
}

// shows the modal and closes the cart drawer behind it
function showCheckout() {
  modal.classList.remove('hidden');
  modal.classList.add('flex');
  refreshCheckout();
}

function hideCheckout() {
  modal.classList.add('hidden');
  modal.classList.remove('flex');
}

// highlights the chosen payment method
function pickMethod(chosen) {
  document.querySelectorAll('[data-method]').forEach((button) => {
    button.className = button.className
      .replace('bg-primary-container text-on-primary font-semibold', 'bg-surface-container text-text');
  });
  chosen.className = chosen.className
    .replace('bg-surface-container text-text', 'bg-primary-container text-on-primary font-semibold');
}

if (modal) {
  document.querySelectorAll('[data-checkout]').forEach((button) => button.addEventListener('click', showCheckout));
  document.querySelectorAll('[data-checkout-close]').forEach((button) => button.addEventListener('click', hideCheckout));
  document.querySelectorAll('[data-method]').forEach((button) => button.addEventListener('click', () => pickMethod(button)));
  document.querySelectorAll('[data-paid]').forEach((button) => {
    button.addEventListener('click', () => {
      paidInput.value = button.dataset.paid;
      refreshCheckout();
    });
  });
  paidInput.addEventListener('input', refreshCheckout);
}

// ---------- checkout modal ----------
const modal = document.getElementById('checkout-modal');
const paidInput = document.getElementById('paid-input');
const paidState = document.getElementById('paid-state');
const creditBox = document.getElementById('credit-box');
const balanceText = document.getElementById('balance-text');
const completeText = document.getElementById('complete-text');

// writes a number as naira with commas
function toNaira(amount) {
  return '₦' + amount.toLocaleString('en-NG');
}

// reads the paid box as a whole number, never below zero
function readPaid() {
  const digits = paidInput.value.replace(/[^0-9]/g, '');
  return digits === '' ? 0 : parseInt(digits, 10);
}

// updates the balance, the state label and the credit box
function refreshCheckout() {
  const total = parseInt(modal.dataset.total, 10);
  const paid = Math.min(readPaid(), total);
  const balance = total - paid;

  balanceText.textContent = toNaira(balance);
  completeText.textContent = 'Complete sale · ' + toNaira(paid) + ' collected';
  creditBox.classList.toggle('hidden', balance === 0);

  if (balance === 0) {
    paidState.textContent = 'Paid in full';
  } else if (paid === 0) {
    paidState.textContent = 'Unpaid';
  } else {
    paidState.textContent = 'Part paid';
  }
}

// shows the modal and closes the cart drawer behind it
function showCheckout() {
  modal.classList.remove('hidden');
  modal.classList.add('flex');
  refreshCheckout();
}

function hideCheckout() {
  modal.classList.add('hidden');
  modal.classList.remove('flex');
}

// highlights the chosen payment method
function pickMethod(chosen) {
  document.querySelectorAll('[data-method]').forEach((button) => {
    button.className = button.className
      .replace('bg-primary-container text-on-primary font-semibold', 'bg-surface-container text-text');
  });
  chosen.className = chosen.className
    .replace('bg-surface-container text-text', 'bg-primary-container text-on-primary font-semibold');
}

if (modal) {
  document.querySelectorAll('[data-checkout]').forEach((button) => button.addEventListener('click', showCheckout));
  document.querySelectorAll('[data-checkout-close]').forEach((button) => button.addEventListener('click', hideCheckout));
  document.querySelectorAll('[data-method]').forEach((button) => button.addEventListener('click', () => pickMethod(button)));
  document.querySelectorAll('[data-paid]').forEach((button) => {
    button.addEventListener('click', () => {
      paidInput.value = button.dataset.paid;
      refreshCheckout();
    });
  });
  paidInput.addEventListener('input', refreshCheckout);
}

// ---------- complete sale ----------
const completeButton = document.getElementById('complete-sale');

if (completeButton) {
  completeButton.addEventListener('click', () => {
    window.location.href = '/sales/receipt';
  });
}
