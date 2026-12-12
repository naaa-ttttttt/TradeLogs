// shared by the organisation sign-in and passcode pages

var passcode_form = document.querySelector("[data-passcode-form]");
var all_pin_boxes = Array.from(document.querySelectorAll("[data-pin-box]"));

// show or clear the error message
function showAlert(message) {
  var alert_box = document.querySelector("[data-alert]");
  document.querySelector("[data-alert-text]").textContent = message;
  alert_box.classList.toggle("hidden", message === "");
}

// put typed or pasted digits into the boxes, then move forward
function fillFrom(box, text) {
  var digits = text.replace(/\D/g, "");
  var index = all_pin_boxes.indexOf(box);
  var group = box.parentElement;
  box.value = "";
  for (var i = 0; i < digits.length; i++) {
    var target = all_pin_boxes[index];
    if (!target || target.parentElement !== group) break;
    target.value = digits[i];
    index++;
  }
  if (digits && all_pin_boxes[index]) all_pin_boxes[index].focus();
}

// backspace on an empty box goes to the one before it
function handleBackspace(box, event) {
  var previous = all_pin_boxes[all_pin_boxes.indexOf(box) - 1];
  if (event.key !== "Backspace" || box.value || !previous) return;
  event.preventDefault();
  previous.value = "";
  previous.focus();
}

function connectPinBox(box) {
  box.addEventListener("input", function () {
    fillFrom(box, box.value);
    showAlert("");
  });
  box.addEventListener("paste", function (event) {
    event.preventDefault();
    fillFrom(box, event.clipboardData.getData("text"));
  });
  box.addEventListener("keydown", function (event) {
    handleBackspace(box, event);
  });
}

// join one group of boxes, or null if the page does not have it
function readGroup(name) {
  var group = document.querySelector('[data-pin-group="' + name + '"]');
  if (!group) return null;
  var boxes = Array.from(group.querySelectorAll("[data-pin-box]"));
  var value = boxes.map(function (box) { return box.value; }).join("");
  group.querySelector("input[type=hidden]").value = value;
  return value;
}

// return the first problem with the form, or an empty string
function findProblem() {
  var field = passcode_form.querySelector("[data-required]");
  if (field && !field.value.trim()) return field.getAttribute("data-required");

  var groups = Array.from(passcode_form.querySelectorAll("[data-pin-group]"));
  var has_short_group = groups.some(function (group) {
    return readGroup(group.getAttribute("data-pin-group")).length < 6;
  });
  if (has_short_group) return "Enter all 6 digits in each passcode field.";

  var new_passcode = readGroup("new");
  var confirmed = readGroup("confirm");
  if (confirmed !== null && confirmed !== new_passcode) return "The passcodes do not match.";
  if (readGroup("current") === new_passcode && new_passcode !== null) {
    return "Choose a passcode different from your current one.";
  }
  return "";
}

function handleSubmit(event) {
  var problem = findProblem();
  showAlert(problem);
  if (problem) {
    event.preventDefault();
    return;
  }
  if (passcode_form.hasAttribute("data-stay")) {
    event.preventDefault();
    document.querySelector("[data-sent]").classList.remove("hidden");
  }
}

function togglePasscode(button) {
  var show = button.getAttribute("aria-pressed") !== "true";
  all_pin_boxes.forEach(function (box) { box.classList.toggle("pin-masked", !show); });
  button.setAttribute("aria-pressed", String(show));
  button.querySelector("[data-toggle-label]").textContent = show ? "Hide passcode" : "Show passcode";
  button.querySelector("[data-toggle-icon]").textContent = show ? "visibility_off" : "visibility";
}

all_pin_boxes.forEach(connectPinBox);
passcode_form.addEventListener("submit", handleSubmit);
document.querySelectorAll("[data-toggle-passcode]").forEach(function (button) {
  button.addEventListener("click", function () { togglePasscode(button); });
});
