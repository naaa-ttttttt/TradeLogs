// static/js/staff_form.js
// add staff page: live summary, bank name check and the login choice
(function () {
  var form = document.getElementById('add-staff-form');
  var fullName = document.getElementById('full-name');
  var phone = document.getElementById('phone');
  var address = document.getElementById('address');
  var branch = document.getElementById('branch');
  var department = document.getElementById('department');
  var payCycle = document.getElementById('pay-cycle');
  var amount = document.getElementById('base-amount');
  var accountNumber = document.getElementById('account-number');
  var loginFields = document.getElementById('login-fields');
  var saveButton = document.getElementById('save-staff');
  var saveAnother = document.getElementById('save-another');
  var addAnother = false;

  var cycleNames = { monthly: 'Monthly', weekly: 'Weekly', daily: 'Daily', commission: 'Commission' };
  var cycleUnits = { monthly: '/ month', weekly: '/ week', daily: '/ day', commission: 'of sales' };

  function byId(id) { return document.getElementById(id); }

  // the first letters of the first two words of a name
  function initialsOf(name) {
    var words = name.trim().split(/\s+/).filter(function (word) { return word !== ''; });
    return words.slice(0, 2).map(function (word) { return word.charAt(0).toUpperCase(); }).join('') || '?';
  }

  // keeps only digits and puts commas in, for example 120000 becomes 120,000
  function withCommas(text) {
    var digits = text.replace(/\D/g, '');
    return digits.replace(/\B(?=(\d{3})+(?!\d))/g, ',');
  }

  // the text of the chosen option of a select
  function chosenText(select) {
    return select.options[select.selectedIndex].text;
  }

  // sets a summary line to done or not done
  function setStatus(id, done, doneText, notDoneText) {
    var element = byId(id);
    element.textContent = done ? doneText : notDoneText;
    element.className = 'text-xs font-semibold ' + (done ? 'text-success' : 'text-text-muted');
  }

  // changes the pay box for the chosen pay cycle
  function refreshPayBox() {
    var commission = payCycle.value === 'commission';
    byId('amount-prefix').textContent = commission ? '%' : '₦';
    byId('amount-unit').textContent = cycleUnits[payCycle.value];
    amount.placeholder = commission ? '10' : '120,000';
  }

  // updates the live summary on the right
  function refreshSummary() {
    var name = fullName.value.trim();
    var shownAmount = amount.value.trim();
    byId('sum-initials').textContent = initialsOf(name);
    byId('sum-name').textContent = name === '' ? 'New staff member' : name;
    byId('sum-place').textContent = chosenText(department) + ' • ' + chosenText(branch);
    byId('sum-cycle').textContent = cycleNames[payCycle.value];
    byId('sum-pay').textContent = shownAmount === '' ? 'Not set' : (payCycle.value === 'commission' ? shownAmount + '%' : '₦' + shownAmount);

    var bioDone = name !== '' && phone.value.trim() !== '' && address.value.trim() !== '';
    setStatus('sum-bio', bioDone, 'Ready', 'Not done');

    var rolesPicked = form.querySelectorAll('input[name="roles"]:checked').length;
    setStatus('sum-roles', rolesPicked > 0, rolesPicked + ' picked', 'None picked');

    var wantsLogin = form.querySelector('input[name="access-mode"]:checked').value === 'login';
    byId('sum-access').textContent = wantsLogin ? 'Dashboard login' : 'Roster only';
  }

  // checks the account name when 10 digits are typed, this is a mock check for now
  function refreshBank() {
    var digits = accountNumber.value.replace(/\D/g, '');
    var icon = byId('account-name-icon');
    var text = byId('account-name-text');
    accountNumber.value = digits;

    if (digits.length === 10) {
      var holder = fullName.value.trim().toUpperCase();
      icon.textContent = 'check_circle';
      icon.className = 'material-symbols-outlined text-[20px] text-success';
      text.textContent = holder === '' ? 'ACCOUNT HOLDER' : holder;
      text.className = 'font-bold text-text';
      setStatus('sum-bank', true, 'Checked', 'Not checked');
    } else {
      icon.textContent = 'pending';
      icon.className = 'material-symbols-outlined text-[20px] text-text-muted';
      text.textContent = 'Type the 10 digits to check the name';
      text.className = 'text-text-muted';
      setStatus('sum-bank', false, 'Checked', 'Not checked');
    }
  }

  // shows the login fields only when a login is wanted
  function refreshAccess() {
    var wantsLogin = form.querySelector('input[name="access-mode"]:checked').value === 'login';
    loginFields.classList.toggle('hidden', !wantsLogin);
    loginFields.classList.toggle('grid', wantsLogin);
    refreshSummary();
  }

  // pretends to save, then goes back to the directory or clears the form
  function saveStaff(event) {
    event.preventDefault();
    saveButton.textContent = 'Saved';
    window.setTimeout(function () {
      if (addAnother) { window.location.reload(); } else { window.location.href = '/staff'; }
    }, 600);
  }

  amount.addEventListener('input', function () { amount.value = withCommas(amount.value); refreshSummary(); });
  payCycle.addEventListener('change', function () { refreshPayBox(); refreshSummary(); });
  accountNumber.addEventListener('input', refreshBank);
  fullName.addEventListener('input', function () { refreshSummary(); refreshBank(); });
  [phone, address, branch, department].forEach(function (field) {
    field.addEventListener('input', refreshSummary);
    field.addEventListener('change', refreshSummary);
  });
  form.querySelectorAll('input[name="roles"]').forEach(function (box) { box.addEventListener('change', refreshSummary); });
  form.querySelectorAll('input[name="access-mode"]').forEach(function (radio) { radio.addEventListener('change', refreshAccess); });

  saveAnother.addEventListener('click', function () {
    addAnother = true;
    form.requestSubmit();
  });
  saveButton.addEventListener('click', function () { addAnother = false; });
  form.addEventListener('submit', saveStaff);

  refreshPayBox();
  refreshSummary();
  refreshBank();
})();
