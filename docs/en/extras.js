// Additions to the guide's pages:
// - a link to the same page in the other language, next to the menu bar's
//   buttons (the books live side by side, in en/ and fr/);
// - a button on each program, to try it in the playground.
(function () {
  var other = { en: "fr", fr: "en" };
  var path = window.location.pathname;
  var match = path.match(/\/(en|fr)\/(?!.*\/(en|fr)\/)/);
  if (!match) return;
  var lang = match[1];
  var site = path.slice(0, match.index);

  var buttons = document.querySelector(".right-buttons");
  if (buttons) {
    var target = other[lang];
    var link = document.createElement("a");
    link.href = site + "/" + target + "/" + path.slice(match.index + 4);
    link.textContent = target.toUpperCase();
    link.title = target === "fr" ? "Version française" : "English version";
    link.setAttribute("lang", target);
    link.className = "lang-switch";
    buttons.insertBefore(link, buttons.firstChild);
  }

  // LIR code: every line that is not blank is an instruction or a command,
  // with or without a label, and no line holds a placeholder like <label>.
  // It is highlighted with highlight.js's classes, so that it follows the
  // guide's themes.
  var lir = window.lirHighlight;
  var hljsClasses = {
    label: "hljs-symbol",
    keyword: "hljs-keyword",
    string: "hljs-string",
    escape: "hljs-regexp",
    variable: "hljs-variable",
    number: "hljs-number",
    boolean: "hljs-literal",
    operator: "hljs-operator",
    comment: "hljs-comment",
  };
  if (lir) {
    document.querySelectorAll("pre > code").forEach(function (code) {
      var source = code.textContent.replace(/\n$/, "");
      var lines = source.split("\n").filter(function (l) { return l.trim(); });
      var isLir = lines.length > 0 && lines.every(function (l) {
        return lir.isLirLine(l) && !/<[\p{L}_]+>/u.test(l);
      });
      if (!isLir) return;
      code.innerHTML = lir.toHtml(source, hljsClasses);
      code.classList.add("hljs", "language-lir");
    });
  }

  // A program: every line that is not blank starts with a label.
  var label = /^\s*\d+ \S/;
  var title = lang === "fr" ? "Essayer dans le terrain de jeu" : "Try it in the playground";
  document.querySelectorAll("pre > code").forEach(function (code) {
    var lines = code.textContent.split("\n").filter(function (l) { return l.trim(); });
    if (lines.length < 2 || !lines.every(function (l) { return label.test(l); })) return;
    var button = document.createElement("a");
    button.className = "try-it";
    button.textContent = "▶";
    button.title = title;
    button.setAttribute("aria-label", title);
    button.href = site + "/playground/?lang=" + lang + "#" +
      new URLSearchParams({ program: lines.join("\n") + "\n" }).toString();
    code.parentElement.appendChild(button);
  });
})();
