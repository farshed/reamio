window.addEventListener("contextmenu", function (event) {
  var target = event.target;
  if (target && target.closest && target.closest("input, textarea, [contenteditable='true'], [contenteditable='']")) return;
  if (String(window.getSelection())) return;
  event.preventDefault();
});
