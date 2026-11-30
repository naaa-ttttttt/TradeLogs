// theme handling: light, dark or system
// the choice is saved in the browser and applied before the page shows

var theme_storage_key = "tradelogs-theme";
var theme_modes = ["light", "dark", "system"];

// read the saved choice, default to system
function getSavedMode() {
  var saved = null;
  try {
    saved = localStorage.getItem(theme_storage_key);
  } catch (error) {
    saved = null;
  }
  if (theme_modes.indexOf(saved) === -1) {
    return "system";
  }
  return saved;
}

// turn "system" into light or dark using the device setting
function resolveMode(mode) {
  if (mode === "system") {
    var device_is_dark = window.matchMedia("(prefers-color-scheme: dark)").matches;
    return device_is_dark ? "dark" : "light";
  }
  return mode;
}

// add or remove the dark class on the html tag
function applyTheme(mode) {
  var resolved = resolveMode(mode);
  document.documentElement.classList.toggle("dark", resolved === "dark");
}

// mark the active choice in the menu
function markActiveChoice(mode) {
  var buttons = document.querySelectorAll("[data-theme-choice]");
  buttons.forEach(function (button) {
    var is_active = button.getAttribute("data-theme-choice") === mode;
    button.setAttribute("aria-pressed", is_active ? "true" : "false");
  });

  var icon = document.getElementById("theme-current-icon");
  if (icon) {
    var icon_names = { light: "light_mode", dark: "dark_mode", system: "computer" };
    icon.textContent = icon_names[mode];
  }
}

// save a new choice, apply it and update the menu
function setMode(mode) {
  try {
    localStorage.setItem(theme_storage_key, mode);
  } catch (error) {
    // storage blocked, the choice lasts until the page closes
  }
  applyTheme(mode);
  markActiveChoice(mode);
}

// connect the menu buttons once the page has loaded
function connectThemeMenu() {
  var buttons = document.querySelectorAll("[data-theme-choice]");
  buttons.forEach(function (button) {
    button.addEventListener("click", function () {
      setMode(button.getAttribute("data-theme-choice"));
    });
  });
  markActiveChoice(getSavedMode());
}

// when the device setting changes, follow it only if the choice is system
function followDeviceChanges() {
  var query = window.matchMedia("(prefers-color-scheme: dark)");
  query.addEventListener("change", function () {
    if (getSavedMode() === "system") {
      applyTheme("system");
    }
  });
}

// run now, in the head, so there is no flash of the wrong theme
applyTheme(getSavedMode());
followDeviceChanges();
document.addEventListener("DOMContentLoaded", connectThemeMenu);
