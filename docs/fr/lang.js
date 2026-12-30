// Adds a link to the same page in the other language, next to the menu
// bar's buttons. The books live side by side, in en/ and fr/.
(function () {
  var other = { en: "fr", fr: "en" };
  var path = window.location.pathname;
  var match = path.match(/\/(en|fr)\/(?!.*\/(en|fr)\/)/);
  var buttons = document.querySelector(".right-buttons");
  if (!match || !buttons) return;
  var target = other[match[1]];
  var link = document.createElement("a");
  link.href = path.slice(0, match.index) + "/" + target + "/" + path.slice(match.index + 4);
  link.textContent = target.toUpperCase();
  link.title = target === "fr" ? "Version française" : "English version";
  link.setAttribute("lang", target);
  link.style.fontWeight = "bold";
  link.style.padding = "0 0.5em";
  buttons.insertBefore(link, buttons.firstChild);
})();
