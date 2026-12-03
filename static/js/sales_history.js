// filters the sales list by status and by the search box
const saleRows = document.querySelectorAll('[data-sale]');
const filterButtons = document.querySelectorAll('[data-filter]');
const searchBox = document.getElementById('sales-search');

let activeStatus = 'all';

const activeClasses = ['bg-primary-container', 'text-on-primary', 'font-semibold'];
const idleClasses = ['bg-surface-container-low', 'text-on-surface-variant'];

// shows only the rows that match the status and the search text
function applyFilters() {
  const text = searchBox.value.toLowerCase();

  saleRows.forEach((row) => {
    const statusMatches = activeStatus === 'all' || row.dataset.status === activeStatus;
    const textMatches = row.textContent.toLowerCase().includes(text);
    row.classList.toggle('hidden', !(statusMatches && textMatches));
  });
}

// marks the chosen status button as the active one
function markActive(chosen) {
  filterButtons.forEach((button) => {
    button.classList.remove(...activeClasses);
    button.classList.add(...idleClasses);
  });
  chosen.classList.remove(...idleClasses);
  chosen.classList.add(...activeClasses);
}

if (searchBox) {
  searchBox.addEventListener('input', applyFilters);
  filterButtons.forEach((button) => {
    button.addEventListener('click', () => {
      activeStatus = button.dataset.filter;
      markActive(button);
      applyFilters();
    });
  });
}
