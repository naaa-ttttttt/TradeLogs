// static/js/staff_roles.js
// job roles page: pick a role, edit its duties, drag duties into order, add a role
(function () {
  var cardList = document.getElementById('role-list');
  var panelArea = document.getElementById('role-panels');
  var searchInput = document.getElementById('role-search');
  var dutyTemplate = document.getElementById('duty-row-template');
  var newRoleCount = 0;
  var draggedRow = null;

  // fresh lists, because new roles can be added
  function allCards() { return cardList.querySelectorAll('[data-role-card]'); }
  function allPanels() { return panelArea.querySelectorAll('[data-role-panel]'); }

  // the panel that belongs to a role card
  function panelOf(id) { return panelArea.querySelector('[data-role-panel="' + id + '"]'); }

  // the card that belongs to a role panel
  function cardOf(id) { return cardList.querySelector('[data-role-card="' + id + '"]'); }

  // shows the panel of the chosen role and marks its card
  function chooseRole(id) {
    allCards().forEach(function (card) {
      card.setAttribute('aria-pressed', card.getAttribute('data-role-card') === id ? 'true' : 'false');
    });
    allPanels().forEach(function (panel) {
      panel.classList.toggle('hidden', panel.getAttribute('data-role-panel') !== id);
    });
  }

  // sets each department select to the value kept in data-value
  function setDepartments(scope) {
    scope.querySelectorAll('select[data-value]').forEach(function (select) {
      select.value = select.getAttribute('data-value');
    });
  }

  // numbers the duty rows again and updates the counter and the card
  function renumber(panel) {
    var rows = panel.querySelectorAll('[data-duty-row]');
    rows.forEach(function (row, index) {
      row.querySelector('[data-duty-number]').textContent = index + 1;
    });
    panel.querySelector('[data-duty-count]').textContent = rows.length + (rows.length === 1 ? ' item' : ' items');
    refreshCardMeta(panel);
  }

  // updates the "staff and tasks" line on the role card
  function refreshCardMeta(panel) {
    var card = cardOf(panel.getAttribute('data-role-panel'));
    var staffCount = panel.querySelectorAll('[data-roster] > a').length;
    var dutyCount = panel.querySelectorAll('[data-duty-row]').length;
    card.querySelector('[data-card-meta]').textContent = staffCount + ' staff • ' + dutyCount + ' tasks';
  }

  // adds one empty duty row at the end of a panel
  function addDuty(panel) {
    var row = dutyTemplate.content.firstElementChild.cloneNode(true);
    panel.querySelector('[data-duty-list]').appendChild(row);
    renumber(panel);
    row.querySelector('input').focus();
  }

  // copies the first role into a new empty role
  function createRole() {
    newRoleCount += 1;
    var id = 'NEW-' + newRoleCount;
    var card = allCards()[0].cloneNode(true);
    var panel = allPanels()[0].cloneNode(true);

    card.setAttribute('data-role-card', id);
    card.querySelector('[data-card-title]').textContent = 'New job role';
    panel.setAttribute('data-role-panel', id);
    panel.querySelector('[data-panel-title]').textContent = 'New job role';
    panel.querySelector('[data-role-name]').value = '';
    panel.querySelector('[data-role-summary]').value = '';
    panel.querySelector('[data-duty-list]').innerHTML = '';
    panel.querySelector('[data-roster]').innerHTML = '<p class="rounded-xl bg-surface-container-low p-4 text-sm text-text-muted md:col-span-2">No staff in this role yet.</p>';

    cardList.appendChild(card);
    panelArea.appendChild(panel);
    setDepartments(panel);
    addDuty(panel);
    chooseRole(id);
    panel.querySelector('[data-role-name]').focus();
  }

  // finds the row just under the mouse, so the dragged row can go before it
  function rowBelowMouse(list, mouseY) {
    var rows = Array.prototype.slice.call(list.querySelectorAll('[data-duty-row]'));
    var below = null;
    var closest = Number.NEGATIVE_INFINITY;
    rows.forEach(function (row) {
      if (row === draggedRow) { return; }
      var box = row.getBoundingClientRect();
      var offset = mouseY - box.top - box.height / 2;
      if (offset < 0 && offset > closest) { closest = offset; below = row; }
    });
    return below;
  }

  // a short "saved" message on the save button
  function flashSaved(button) {
    var label = button.querySelector('[data-save-text]');
    label.textContent = 'Saved';
    window.setTimeout(function () { label.textContent = 'Save role'; }, 1500);
  }

  document.addEventListener('click', function (event) {
    var target = event.target;
    var card = target.closest('[data-role-card]');
    var panel = target.closest('[data-role-panel]');

    if (target.closest('[data-create-role]')) { createRole(); return; }
    if (card) { chooseRole(card.getAttribute('data-role-card')); return; }
    if (panel && target.closest('[data-add-duty]')) { addDuty(panel); return; }
    if (panel && target.closest('[data-remove-duty]')) {
      target.closest('[data-duty-row]').remove();
      renumber(panel);
      return;
    }
    if (panel && target.closest('[data-save-role]')) { flashSaved(target.closest('[data-save-role]')); }
  });

  // the role name on the card and the title follow what is typed
  document.addEventListener('input', function (event) {
    var nameBox = event.target.closest('[data-role-name]');
    if (!nameBox) { return; }
    var panel = nameBox.closest('[data-role-panel]');
    var title = nameBox.value.trim() === '' ? 'New job role' : nameBox.value;
    panel.querySelector('[data-panel-title]').textContent = title;
    cardOf(panel.getAttribute('data-role-panel')).querySelector('[data-card-title]').textContent = title;
  });

  // only the grip icon starts a drag, so typing in the text box still works
  document.addEventListener('mousedown', function (event) {
    var handle = event.target.closest('[data-drag-handle]');
    if (handle) { handle.closest('[data-duty-row]').draggable = true; }
  });
  document.addEventListener('dragstart', function (event) {
    var row = event.target.closest && event.target.closest('[data-duty-row]');
    if (!row) { return; }
    draggedRow = row;
    row.classList.add('opacity-40');
  });
  document.addEventListener('dragover', function (event) {
    var list = event.target.closest && event.target.closest('[data-duty-list]');
    if (!list || !draggedRow) { return; }
    event.preventDefault();
    var below = rowBelowMouse(list, event.clientY);
    if (below === null) { list.appendChild(draggedRow); } else { list.insertBefore(draggedRow, below); }
  });
  document.addEventListener('dragend', function () {
    if (!draggedRow) { return; }
    draggedRow.classList.remove('opacity-40');
    draggedRow.draggable = false;
    renumber(draggedRow.closest('[data-role-panel]'));
    draggedRow = null;
  });

  // search box hides the role cards that do not match
  searchInput.addEventListener('input', function () {
    var query = searchInput.value.toLowerCase().trim();
    allCards().forEach(function (card) {
      card.classList.toggle('hidden', query !== '' && card.textContent.toLowerCase().indexOf(query) === -1);
    });
  });

  setDepartments(panelArea);
})();
