// ---------- due list ----------
const dueRows = document.querySelectorAll('[data-due]');
const kindButtons = document.querySelectorAll('[data-kind-filter]');
const dueSearch = document.getElementById('due-search');
const dueChecks = document.querySelectorAll('[data-pay]');
const selectAll = document.getElementById('due-select-all');
const selectedText = document.getElementById('due-selected');
const selectedTotal = document.getElementById('due-selected-total');

let activeKind = 'all';

const kindActive = ['bg-surface', 'text-text', 'font-semibold', 'shadow-sm'];
const kindIdle = ['text-text-muted'];

// writes a number as naira with commas
function toNaira(amount) {
  return '₦' + amount.toLocaleString('en-NG');
}

// shows only the rows that match the arrangement and the search text
function applyDueFilters() {
  const text = dueSearch.value.toLowerCase();

  dueRows.forEach((row) => {
    const kindMatches = activeKind === 'all' || row.dataset.kind === activeKind;
    const textMatches = row.textContent.toLowerCase().includes(text);
    row.classList.toggle('hidden', !(kindMatches && textMatches));
  });
}

// marks the chosen arrangement button as the active one
function markKind(chosen) {
  kindButtons.forEach((button) => {
    button.classList.remove(...kindActive);
    button.classList.add(...kindIdle);
  });
  chosen.classList.remove(...kindIdle);
  chosen.classList.add(...kindActive);
}

// counts the ticked staff and adds up their pay
function refreshSelection() {
  let count = 0;
  let total = 0;

  dueChecks.forEach((box) => {
    if (box.checked) {
      count += 1;
      total += parseInt(box.dataset.pay, 10);
    }
  });

  selectedText.textContent = count + ' staff selected';
  selectedTotal.textContent = '(Total ' + toNaira(total) + ')';
  selectAll.checked = count === dueChecks.length;
  selectAll.indeterminate = count > 0 && count < dueChecks.length;
}

if (dueSearch) {
  dueSearch.addEventListener('input', applyDueFilters);
  kindButtons.forEach((button) => {
    button.addEventListener('click', () => {
      activeKind = button.dataset.kindFilter;
      markKind(button);
      applyDueFilters();
    });
  });
  dueChecks.forEach((box) => box.addEventListener('change', refreshSelection));
  selectAll.addEventListener('change', () => {
    dueChecks.forEach((box) => { box.checked = selectAll.checked; });
    refreshSelection();
  });
}

// ---------- pay arrangement drawer ----------
const drawer = document.getElementById('arrangement-drawer');
const modelButtons = document.querySelectorAll('[data-model]');
const frequencyButtons = document.querySelectorAll('[data-frequency]');
const baseInput = document.getElementById('arrangement-base');
const newText = document.getElementById('arrangement-new');
const changeLine = document.getElementById('arrangement-change');
const pinInput = document.getElementById('arrangement-pin');
const saveButton = document.getElementById('arrangement-save');
const changeNotice = document.getElementById('change-notice');

const modelOn = ['bg-primary-soft/40', 'ring-2', 'ring-primary-container'];
const modelOff = ['bg-surface-container-low'];
const frequencyOn = ['bg-surface', 'font-semibold', 'text-primary-container', 'shadow-sm'];
const frequencyOff = ['text-text-muted'];

function showDrawer() {
  drawer.classList.remove('hidden');
  drawer.classList.add('flex');
}

function hideDrawer() {
  drawer.classList.add('hidden');
  drawer.classList.remove('flex');
}

// highlights one button in a group and clears the others
function pickOne(buttons, chosen, on, off) {
  buttons.forEach((button) => {
    button.classList.remove(...on);
    button.classList.add(...off);
  });
  chosen.classList.remove(...off);
  chosen.classList.add(...on);
}

// reads the base pay box as a whole number
function readBase() {
  const digits = baseInput.value.replace(/[^0-9]/g, '');
  return digits === '' ? 0 : parseInt(digits, 10);
}

// writes how much the base pay changes, for example +₦10,000 (+10.0%)
function changeText(current, next) {
  const sign = next >= current ? '+' : '-';
  const difference = Math.abs(next - current);
  const percent = current === 0 ? 0 : (difference * 100) / current;
  return sign + toNaira(difference) + ' (' + sign + percent.toFixed(1) + '%)';
}

// updates the change summary from the base pay box
function refreshChange() {
  const current = parseInt(drawer.dataset.current, 10);
  const next = readBase();
  newText.textContent = toNaira(next);
  changeLine.textContent = changeText(current, next) + ' a month';
}

// the button works once the PIN has four digits
function refreshSave() {
  saveButton.disabled = pinInput.value.length !== 4;
}

// keeps only digits in the PIN box
function cleanPin() {
  pinInput.value = pinInput.value.replace(/[^0-9]/g, '');
  refreshSave();
}

// closes the drawer and shows the notice on the page
function sendForApproval() {
  hideDrawer();
  changeNotice.classList.remove('hidden');
  changeNotice.classList.add('flex');
}

if (drawer) {
  document.querySelectorAll('[data-arrangement-open]').forEach((button) => button.addEventListener('click', showDrawer));
  document.querySelectorAll('[data-arrangement-close]').forEach((button) => button.addEventListener('click', hideDrawer));
  modelButtons.forEach((button) => button.addEventListener('click', () => pickOne(modelButtons, button, modelOn, modelOff)));
  frequencyButtons.forEach((button) => button.addEventListener('click', () => pickOne(frequencyButtons, button, frequencyOn, frequencyOff)));
  baseInput.addEventListener('input', refreshChange);
  pinInput.addEventListener('input', cleanPin);
  saveButton.addEventListener('click', sendForApproval);
}
