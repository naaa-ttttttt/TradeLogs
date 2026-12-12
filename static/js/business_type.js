// mark one business type as chosen and save it in the hidden field
var type_buttons = document.querySelectorAll("[data-business-type]");

function selectBusinessType(chosen) {
  type_buttons.forEach(function (button) {
    button.setAttribute("aria-pressed", String(button === chosen));
  });
  document.getElementById("business_type").value = chosen.dataset.businessType;
}

type_buttons.forEach(function (button) {
  button.addEventListener("click", function () { selectBusinessType(button); });
});
