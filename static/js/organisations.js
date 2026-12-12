// filter the organisation list as the person types

var search_input = document.getElementById("organisation-search");

function filterOrganisations() {
  var term = search_input.value.trim().toLowerCase();
  var visible = 0;
  document.querySelectorAll("#organisation-list [data-name]").forEach(function (row) {
    var matches = row.getAttribute("data-name").toLowerCase().indexOf(term) !== -1;
    row.classList.toggle("hidden", !matches);
    if (matches) visible++;
  });
  document.getElementById("organisation-list").classList.toggle("hidden", visible === 0);
  document.getElementById("organisation-no-match").classList.toggle("hidden", visible > 0);
}

if (search_input) search_input.addEventListener("input", filterOrganisations);
