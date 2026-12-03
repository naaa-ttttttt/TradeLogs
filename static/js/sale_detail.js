// opens the void modal and checks the reason and PIN before the button works
const voidModal = document.getElementById('void-modal');
const voidOpen = document.getElementById('void-open');
const voidConfirm = document.getElementById('void-confirm');
const voidReason = document.getElementById('void-reason');
const voidPin = document.getElementById('void-pin');
const voidBanner = document.getElementById('void-banner');
const statusChip = document.getElementById('status-chip');
const statusText = document.getElementById('status-text');

function showVoid() {
  voidModal.classList.remove('hidden');
  voidModal.classList.add('flex');
}

function hideVoid() {
  voidModal.classList.add('hidden');
  voidModal.classList.remove('flex');
}

// the button works once a reason is chosen and the PIN has four digits
function refreshVoidButton() {
  const reasonChosen = voidReason.value !== '';
  const pinComplete = voidPin.value.length === 4;
  voidConfirm.disabled = !(reasonChosen && pinComplete);
}

// keeps only digits in the PIN box
function cleanPin() {
  voidPin.value = voidPin.value.replace(/[^0-9]/g, '');
  refreshVoidButton();
}

// marks the sale as void on the page
function markVoided() {
  hideVoid();
  voidBanner.classList.remove('hidden');
  voidBanner.classList.add('flex');
  statusChip.className = 'inline-flex items-center gap-1.5 rounded-full bg-surface-container-highest px-3 py-1 text-xs font-semibold text-text-muted';
  statusText.textContent = 'Void';
  voidOpen.disabled = true;
  voidOpen.classList.add('opacity-50');
}

if (voidModal && voidOpen) {
  voidOpen.addEventListener('click', showVoid);
  document.querySelectorAll('[data-void-close]').forEach((button) => button.addEventListener('click', hideVoid));
  voidReason.addEventListener('change', refreshVoidButton);
  voidPin.addEventListener('input', cleanPin);
  voidConfirm.addEventListener('click', markVoided);
}
