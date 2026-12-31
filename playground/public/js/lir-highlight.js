// Syntax highlighting for LIR, shared by the playground's editor and the
// user guide (docs/*/lir-highlight.js are copies of this file).
//
// A plain script, with no import or export, so a page can load it with a
// script element: it defines globalThis.lirHighlight.
(function () {
  var KEYWORDS = [
    'affiche', 'var', 'entre', 'si', 'vaen', 'procedure', 'retour', 'stop',
    'lance', 'liste', 'efface', 'charge', 'sauve', 'defs', 'debut', 'fin',
  ];
  // Words that work as unary operators in expressions.
  var CONVERSIONS = ['typede', 'entier', 'chaine', 'reel', 'taille', 'champs'];
  // Words that combine booleans, and dans, which compares.
  var LOGIC = ['et', 'ou', 'non', 'dans'];
  var BOOLEANS = ['vrai', 'faux'];
  var label = /^(\s*)(\d+)(?=\s)/;
  // The name of a line, after its number: 20 boucle: affiche $i
  var lineName = /^(\s+)(\p{L}[\p{L}\p{N}]*\s*:)/u;
  // Keywords whose words point to lines: vaen boucle, liste debut:fin
  var TARGETS = ['vaen', 'procedure', 'lance', 'liste', 'efface'];
  var word = /^[\p{L}\p{N}_]+/u;
  var variable = /^\$[\p{L}][\p{L}\p{N}]*/u;
  var number = /^[+-]?\d+(?:\.\d+)?(?![\p{L}\p{N}.])/u;
  var operator = /^(<=|>=|<>|==|!=|[=<>+\-*\/%:()@\[\],{}.])/;

  /** The tokens of one line: {type, text}, where type is label, keyword,
   * string, escape, variable, number, boolean, operator, comment or text. A string comes in
   * pieces, with its escapes (\n, \" and \\) apart. */
  function tokenizeLine(line) {
    var tokens = [];
    var push = function (type, text) {
      var last = tokens[tokens.length - 1];
      if (type === 'text' && last && last.type === 'text') last.text += text;
      else tokens.push({type: type, text: text});
    };
    var rest = line;
    var m = rest.match(label);
    if (m) {
      if (m[1]) push('text', m[1]);
      push('label', m[2]);
      rest = rest.slice(m[0].length);
      if ((m = rest.match(lineName))) {
        push('text', m[1]);
        push('label', m[2]);
        rest = rest.slice(m[0].length);
      }
    }
    var first = true;
    // After vaen, procedure, lance, liste or efface, a word is a line name.
    var target = false;
    while (rest) {
      var c = rest[0];
      if (/\s/.test(c)) {
        m = rest.match(/^\s+/);
        push('text', m[0]);
      } else if (c === '"') {
        var i = 1;
        var from = 0;
        while (i < rest.length && rest[i] !== '"') {
          if (rest[i] === '\\' && /["n\\]/.test(rest[i + 1] || '')) {
            if (i > from) push('string', rest.slice(from, i));
            push('escape', rest.slice(i, i + 2));
            from = i += 2;
          } else {
            i += 1;
          }
        }
        var end = Math.min(i + 1, rest.length);
        if (end > from) push('string', rest.slice(from, end));
        m = [rest.slice(0, end)];
      } else if (c === '#') {
        // A comment, up to the end of the line.
        push('comment', rest);
        m = [rest];
      } else if ((m = rest.match(variable))) {
        push('variable', m[0]);
      } else if ((first || /[\s=<>+\-*\/%:(@\[,]$/.test(line.slice(0, line.length - rest.length) || ' ')) && (m = rest.match(number))) {
        push('number', m[0]);
      } else if ((m = rest.match(word))) {
        var last = tokens[tokens.length - 1];
        // After a dot, a word is the name of a field.
        var isField = !!last && last.type === 'operator' && last.text === '.';
        var isKeyword = isField
          ? false
          : first
          ? KEYWORDS.indexOf(m[0]) >= 0
          : m[0] === 'vaen' || CONVERSIONS.indexOf(m[0]) >= 0 || LOGIC.indexOf(m[0]) >= 0;
        var isBoolean = !first && !isField && BOOLEANS.indexOf(m[0]) >= 0;
        var isNumber = /^\d+$/.test(m[0]);
        // A name without $ is not a variable.
        push(isKeyword ? 'keyword' : isBoolean ? 'boolean' : isNumber ? 'number' : target ? 'label' : 'text', m[0]);
        if (isKeyword) target = TARGETS.indexOf(m[0]) >= 0;
      } else if ((m = rest.match(operator))) {
        push('operator', m[0]);
      } else {
        m = [c];
        push('text', c);
      }
      if (!/^\s/.test(m[0])) first = false;
      rest = rest.slice(m[0].length);
    }
    return tokens;
  }

  function escape(text) {
    return text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  }

  /** The source as HTML, each token in a span of class prefix + its type. */
  function toHtml(source, classes) {
    return source.split('\n').map(function (line) {
      return tokenizeLine(line).map(function (token) {
        var name = classes[token.type];
        return name ? '<span class="' + name + '">' + escape(token.text) + '</span>' : escape(token.text);
      }).join('');
    }).join('\n');
  }

  /** Whether a line reads as LIR: an instruction or a command, with or
   * without a label. */
  function isLirLine(line) {
    var tokens = tokenizeLine(line).filter(function (t) { return t.type !== 'text' || t.text.trim(); });
    // A line number, then maybe a line name.
    var i = 0;
    while (tokens[i] && tokens[i].type === 'label') i += 1;
    if (!tokens[i]) return false;
    return tokens[i].type === 'keyword' || (i > 0 && tokens[i].type === 'comment');
  }

  globalThis.lirHighlight = {KEYWORDS: KEYWORDS, CONVERSIONS: CONVERSIONS, LOGIC: LOGIC, BOOLEANS: BOOLEANS, tokenizeLine: tokenizeLine, toHtml: toHtml, isLirLine: isLirLine};
})();
