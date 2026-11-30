// shell behaviour: phone drawer and dropdown menus

// show the sidebar and the dark overlay
function openDrawer() {
  var sidebar = document.getElementById("sidebar");
  var overlay = document.getElementById("drawer-overlay");
  if (!sidebar || !overlay) {
    return;
  }
  sidebar.classList.remove("-translate-x-full");
  overlay.classList.remove("hidden");
}

// hide the sidebar and the dark overlay
function closeDrawer() {
  var sidebar = document.getElementById("sidebar");
  var overlay = document.getElementById("drawer-overlay");
  if (!sidebar || !overlay) {
    return;
  }
  sidebar.classList.add("-translate-x-full");
  overlay.classList.add("hidden");
}

// close every open dropdown
function closeAllMenus() {
  var menus = document.querySelectorAll("[data-menu]");
  menus.forEach(function (menu) {
    menu.classList.add("hidden");
  });
}

// open one dropdown, or close it if it is already open
function toggleMenu(menu_id) {
  var menu = document.getElementById(menu_id);
  if (!menu) {
    return;
  }
  var was_hidden = menu.classList.contains("hidden");
  closeAllMenus();
  if (was_hidden) {
    menu.classList.remove("hidden");
  }
}

// connect the drawer buttons, the overlay and the escape key
function connectDrawer() {
  document.querySelectorAll("[data-open-drawer]").forEach(function (button) {
    button.addEventListener("click", openDrawer);
  });
  document.querySelectorAll("[data-close-drawer]").forEach(function (button) {
    button.addEventListener("click", closeDrawer);
  });

  var overlay = document.getElementById("drawer-overlay");
  if (overlay) {
    overlay.addEventListener("click", closeDrawer);
  }

  document.addEventListener("keydown", function (event) {
    if (event.key === "Escape") {
      closeDrawer();
      closeAllMenus();
    }
  });
}

// connect the dropdown buttons, a click anywhere else closes them
function connectMenus() {
  document.querySelectorAll("[data-menu-button]").forEach(function (button) {
    button.addEventListener("click", function (event) {
      event.stopPropagation();
      toggleMenu(button.getAttribute("data-menu-button"));
    });
  });
  document.addEventListener("click", closeAllMenus);
}

document.addEventListener("DOMContentLoaded", function () {
  connectDrawer();
  connectMenus();
});
