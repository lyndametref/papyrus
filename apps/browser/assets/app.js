(function () {
    "use strict";

    var toggles = document.querySelectorAll(".group-toggle");

    function setExpanded(toggle, expanded) {
        var group = toggle.getAttribute("data-group");
        var rows = document.querySelectorAll('.member-row[data-group="' + group + '"]');
        for (var index = 0; index < rows.length; index += 1) {
            if (expanded) {
                rows[index].removeAttribute("hidden");
            } else {
                rows[index].setAttribute("hidden", "");
            }
        }
        toggle.setAttribute("aria-expanded", expanded ? "true" : "false");
    }

    for (var index = 0; index < toggles.length; index += 1) {
        toggles[index].addEventListener("click", function (event) {
            event.preventDefault();
            var toggle = event.currentTarget;
            var expanded = toggle.getAttribute("aria-expanded") !== "true";
            setExpanded(toggle, expanded);
        });
    }
})();
