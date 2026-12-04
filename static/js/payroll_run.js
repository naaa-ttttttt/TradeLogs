// works out each line of the payroll run and the totals
const runRows = document.querySelectorAll('[data-run-row]');
const saveDraft = document.getElementById('save-draft');
const draftState = document.getElementById('draft-state');

// writes a number as naira with commas
function toNaira(amount) {
  return '₦' + amount.toLocaleString('en-NG');
}

// reads one box of a row as a whole number, zero when the row has no such box
function readBox(row, name) {
  const box = row.querySelector('[data-input="' + name + '"]');
  if (!box) {
    return 0;
  }
  const digits = box.value.replace(/[^0-9]/g, '');
  return digits === '' ? 0 : parseInt(digits, 10);
}

// the pay of one row before commission and deductions
function linePay(row) {
  const amount = parseInt(row.dataset.amount, 10);
  if (row.dataset.kind === 'daily') {
    return amount * readBox(row, 'days');
  }
  return amount;
}

// the net pay of one row, never below zero
function netPay(row) {
  const gross = linePay(row) + readBox(row, 'commission');
  return Math.max(0, gross - readBox(row, 'deductions'));
}

// writes one total into every place it is shown
function setTotal(name, amount) {
  document.querySelectorAll('[data-total="' + name + '"]').forEach((place) => {
    place.textContent = toNaira(amount);
  });
}

// recalculates every row and the four totals
function refreshRun() {
  let totalLine = 0;
  let totalCommission = 0;
  let totalDeductions = 0;
  let totalNet = 0;

  runRows.forEach((row) => {
    const line = linePay(row);
    const net = netPay(row);

    row.querySelector('[data-line]').textContent = toNaira(line);
    row.querySelector('[data-net]').textContent = toNaira(net);

    totalLine += line;
    totalCommission += readBox(row, 'commission');
    totalDeductions += readBox(row, 'deductions');
    totalNet += net;
  });

  setTotal('base', totalLine);
  setTotal('commission', totalCommission);
  setTotal('deductions', totalDeductions);
  setTotal('net', totalNet);
}

// keeps only digits in a box, and days at 31 or less
function cleanBox(box) {
  box.value = box.value.replace(/[^0-9]/g, '');
  if (box.dataset.input === 'days' && parseInt(box.value, 10) > 31) {
    box.value = '31';
  }
  draftState.textContent = 'Unsaved changes';
  refreshRun();
}

// shows that the draft was saved
function showDraftSaved() {
  draftState.textContent = 'Draft saved just now';
}

runRows.forEach((row) => {
  row.querySelectorAll('[data-input]').forEach((box) => {
    box.addEventListener('input', () => cleanBox(box));
  });
});

if (saveDraft) {
  saveDraft.addEventListener('click', showDraftSaved);
}

refreshRun();
