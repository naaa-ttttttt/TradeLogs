// shared by the sign-in and register pages

// show or hide the password text
function togglePasswordVisibility() {
  var input = document.getElementById("password");
  var icon = document.getElementById("password-icon");
  var is_hidden = input.type === "password";
  input.type = is_hidden ? "text" : "password";
  icon.textContent = is_hidden ? "visibility" : "visibility_off";
}

// mark one business type tile as chosen and save it in the hidden field
function selectBusinessType(button) {
  document.querySelectorAll("[data-business-type]").forEach(function (tile) {
    tile.setAttribute("aria-pressed", "false");
  });
  button.setAttribute("aria-pressed", "true");
  document.getElementById("business_type").value = button.getAttribute("data-business-type");
}
