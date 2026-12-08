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
  document.querySelectorAll("[data-menu]").forEach(function (menu) {
    menu.classList.add("hidden");
  });
  document.querySelectorAll("[data-menu-button]").forEach(function (button) {
    button.setAttribute("aria-expanded", "false");
  });
}

// open one dropdown, or close it if it is already open
function toggleMenu(button) {
  var menu = document.getElementById(button.getAttribute("data-menu-button"));
  if (!menu) {
    return;
  }
  var was_hidden = menu.classList.contains("hidden");
  closeAllMenus();
  if (was_hidden) {
    menu.classList.remove("hidden");
    button.setAttribute("aria-expanded", "true");
  }
}

// connect the drawer buttons and the overlay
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
}

// connect the dropdown buttons, a click anywhere else closes them
function connectMenus() {
  document.querySelectorAll("[data-menu-button]").forEach(function (button) {
    button.setAttribute("aria-expanded", "false");
    button.addEventListener("click", function (event) {
      event.stopPropagation();
      toggleMenu(button);
    });
  });
  document.addEventListener("click", closeAllMenus);
}

// the escape key closes the drawer and any open menu
function connectEscapeKey() {
  document.addEventListener("keydown", function (event) {
    if (event.key === "Escape") {
      closeDrawer();
      closeAllMenus();
    }
  });
}

document.addEventListener("DOMContentLoaded", function () {
  connectDrawer();
  connectMenus();
  connectEscapeKey();
});
