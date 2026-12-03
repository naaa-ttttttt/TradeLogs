// add item page: live preview, profit sums, product or service switch
(function () {
  var form = document.getElementById('add-item-form');
  var nameInput = document.getElementById('item-name');
  var categorySelect = document.getElementById('item-category');
  var skuInput = document.getElementById('item-sku');
  var unitProduct = document.getElementById('unit-product');
  var unitService = document.getElementById('unit-service');
  var sellInput = document.getElementById('sell-price');
  var costInput = document.getElementById('cost-price');
  var openingInput = document.getElementById('opening-stock');
  var limitInput = document.getElementById('low-limit');
  var trackStock = document.getElementById('track-stock');
  var stockFields = document.getElementById('stock-fields');
  var stockSection = document.getElementById('stock-section');
  var serviceNote = document.getElementById('service-note');
  var saveButton = document.getElementById('save-item');
  var saveAnother = document.getElementById('save-another');
  var addAnother = false;

  function byId(id) { return document.getElementById(id); }

  // the kind that is chosen, product or service
  function currentKind() {
    return form.querySelector('input[name="item-kind"]:checked').value;
  }

  // the unit that is chosen for the kind
  function currentUnit() {
    return currentKind() === 'product' ? unitProduct.value : unitService.value;
  }

  // turns text into a whole number, for example 72,000 becomes 72000
  function numberOf(text) {
    return parseInt(text.replace(/\D/g, ''), 10) || 0;
  }

  // puts commas in, for example 72000 becomes 72,000
  function withCommas(text) {
    return text.replace(/\D/g, '').replace(/\B(?=(\d{3})+(?!\d))/g, ',');
  }

  // writes an amount in naira, a minus sign shows a loss
  function naira(amount) {
    return (amount < 0 ? '-' : '') + '₦' + withCommas(String(Math.abs(amount)));
  }

  // one decimal place, for example 14.6
  function oneDecimal(value) {
    return (Math.round(value * 10) / 10).toFixed(1);
  }

  // the next code for the kind, kept on the form
  function nextCode(kind) {
    return form.getAttribute(kind === 'product' ? 'data-product-code' : 'data-service-code');
  }

  // marks a checklist line as done or not done
  function setCheck(id, done) {
    var icon = byId(id);
    icon.textContent = done ? 'check_circle' : 'radio_button_unchecked';
    icon.className = 'material-symbols-outlined text-[18px] ' + (done ? 'text-success' : 'text-text-muted');
  }

  // updates the profit boxes and the profit line of the preview
  function refreshProfit() {
    var sell = numberOf(sellInput.value);
    var cost = numberOf(costInput.value);
    var profit = sell - cost;
    var margin = sell > 0 ? (profit * 100) / sell : 0;
    var markup = cost > 0 ? (profit * 100) / cost : 0;
    var badge = byId('profit-badge');
    var ready = sell > 0 && cost > 0;

    byId('profit-amount').textContent = naira(profit);
    byId('profit-margin').textContent = oneDecimal(margin) + '%';
    byId('profit-markup').textContent = (profit >= 0 ? '+' : '') + oneDecimal(markup) + '%';
    byId('preview-price').textContent = naira(sell);
    byId('preview-profit').textContent = naira(profit) + ' (' + oneDecimal(margin) + '%)';
    badge.textContent = !ready ? 'Enter both prices' : (profit >= 0 ? 'Profitable' : 'Selling at a loss');
    badge.className = 'rounded-full bg-surface px-2.5 py-0.5 text-xs font-bold ' + (!ready ? 'text-text-muted' : (profit >= 0 ? 'text-success' : 'text-error'));
    setCheck('check-price-icon', ready);
  }

  // updates the name, code, category, unit and stock lines of the preview
  function refreshPreview() {
    var name = nameInput.value.trim();
    var quantity = numberOf(openingInput.value);
    var unit = currentUnit();

    byId('preview-name').textContent = name === '' ? 'New item' : name;
    byId('preview-sku').textContent = skuInput.value.trim() === '' ? 'No code' : skuInput.value.trim();
    byId('preview-category').textContent = categorySelect.value;
    byId('preview-unit').textContent = '/ ' + unit;
    byId('check-unit').textContent = 'Unit: ' + unit;
    byId('check-limit').textContent = 'Low stock warning at ' + (numberOf(limitInput.value) || 0);
    byId('preview-stock').textContent = quantity + ' ' + unit.toLowerCase() + (quantity === 1 ? '' : 's');
    setCheck('check-name-icon', name !== '');
  }

  // changes the form when product or service is chosen
  function refreshKind() {
    var isProduct = currentKind() === 'product';
    var oldCode = nextCode(isProduct ? 'service' : 'product');

    unitProduct.classList.toggle('hidden', !isProduct);
    unitService.classList.toggle('hidden', isProduct);
    stockSection.classList.toggle('hidden', !isProduct);
    byId('preview-stock-box').classList.toggle('hidden', !isProduct);
    byId('check-limit-row').classList.toggle('hidden', !isProduct);
    byId('preview-kind').textContent = isProduct ? 'Product' : 'Service';
    byId('preview-icon').textContent = isProduct ? 'inventory_2' : 'handyman';
    if (skuInput.value === oldCode || skuInput.value.trim() === '') { skuInput.value = nextCode(currentKind()); }
    refreshPreview();
  }

  // hides the stock fields when stock tracking is switched off
  function refreshTracking() {
    stockFields.classList.toggle('hidden', !trackStock.checked);
    byId('preview-stock-box').classList.toggle('hidden', !trackStock.checked);
  }

  // pretends to save, then goes back to the list or clears the form
  function saveItem(event) {
    event.preventDefault();
    saveButton.textContent = 'Saved';
    window.setTimeout(function () {
      if (addAnother) { window.location.reload(); } else { window.location.href = '/products'; }
    }, 600);
  }

  sellInput.addEventListener('input', function () { sellInput.value = withCommas(sellInput.value); refreshProfit(); });
  costInput.addEventListener('input', function () { costInput.value = withCommas(costInput.value); refreshProfit(); });
  [nameInput, skuInput, openingInput, limitInput].forEach(function (field) { field.addEventListener('input', refreshPreview); });
  [categorySelect, unitProduct, unitService].forEach(function (field) { field.addEventListener('change', refreshPreview); });
  form.querySelectorAll('input[name="item-kind"]').forEach(function (radio) { radio.addEventListener('change', refreshKind); });
  trackStock.addEventListener('change', refreshTracking);
  byId('next-code').addEventListener('click', function () { skuInput.value = nextCode(currentKind()); refreshPreview(); });

  saveAnother.addEventListener('click', function () { addAnother = true; form.requestSubmit(); });
  saveButton.addEventListener('click', function () { addAnother = false; });
  form.addEventListener('submit', saveItem);

  refreshKind();
  refreshProfit();
})();
