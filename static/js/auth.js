// shared by the sign-in and create account pages

// show or hide one password field
function togglePassword(button) {
  var input = document.getElementById(button.dataset.target);
  var is_hidden = input.type === "password";
  input.type = is_hidden ? "text" : "password";
  button.querySelector("span").textContent = is_hidden ? "visibility" : "visibility_off";
}

// stop the form if the two passwords differ
function checkPasswordsMatch(event) {
  var password = document.getElementById("password").value;
  var confirmed = document.getElementById("confirm_password").value;
  var differs = password !== confirmed;
  document.querySelector("[data-match-error]").classList.toggle("hidden", !differs);
  if (differs) event.preventDefault();
}

var match_form = document.querySelector("[data-match]");
if (match_form) match_form.addEventListener("submit", checkPasswordsMatch);
