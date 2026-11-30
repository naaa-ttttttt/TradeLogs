// settings page: tabs, live receipt preview, save feedback

// show one tab panel and mark its button as chosen
function switchTab(name) {
  document.querySelectorAll("[data-tab-button]").forEach(function (button) {
    var is_chosen = button.getAttribute("data-tab-button") === name;
    button.setAttribute("aria-pressed", is_chosen ? "true" : "false");
  });
  document.querySelectorAll("[data-tab-panel]").forEach(function (panel) {
    var is_chosen = panel.getAttribute("data-tab-panel") === name;
    panel.classList.toggle("hidden", !is_chosen);
  });
}

// copy what is typed into the receipt preview
function syncReceipt() {
  var store_name = document.getElementById("input-store-name").value;
  var welcome = document.getElementById("input-welcome").value;
  var footer = document.getElementById("input-footer-note").value;
  var show_logo = document.getElementById("toggle-logo").checked;

  document.getElementById("preview-store-name").textContent = store_name;
  document.getElementById("preview-welcome-text").textContent = welcome;
  document.getElementById("preview-footer-note").textContent = footer;
  document.getElementById("preview-logo-box").style.display = show_logo ? "flex" : "none";
}

// show the restricted fields' note when Unlock is tapped
function requestPinUnlock() {
  document.getElementById("pin-note").classList.remove("hidden");
}

// brief saved message, the real save comes with the backend
function saveAllChanges() {
  var label = document.getElementById("save-label");
  label.textContent = "Saved";
  setTimeout(function () {
    label.textContent = "Save changes";
  }, 2000);
}

document.addEventListener("DOMContentLoaded", function () {
  switchTab("profile");
});
