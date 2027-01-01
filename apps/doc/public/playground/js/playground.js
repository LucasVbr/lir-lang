// The playground: a code editor, and a console on a LIR session that runs in
// WebAssembly, in worker.js.

const WAITING = 1;
const READY = 2;
const BUFFER_BYTES = 64 * 1024;
// The console keeps at most this many characters, dropping the oldest.
const MAX_SCREEN = 200_000;
// Where the editor's own program is kept between visits
const MINE = 'lir-playground:mine';

const t = JSON.parse(document.getElementById('strings').textContent);
const demos = JSON.parse(document.getElementById('demos').textContent);

const select = document.getElementById('demo');
const code = document.getElementById('code');
const runButton = document.getElementById('run');
const stopButton = document.getElementById('stop');
const shareButton = document.getElementById('share');
const screen = document.getElementById('screen');
const output = document.getElementById('output');
const line = document.getElementById('line');
const status = document.getElementById('status');
// The links to the other language: in the header, and in the menu on a
// narrow screen
const otherLanguage = document.querySelectorAll('a[hreflang]');

/** Gives the links to the other language the query of this page. */
function setOtherLanguage(search) {
  for (const link of otherLanguage) link.search = search;
}

/** Changes the status, without repeating to screen readers what it says. */
function setStatus(text) {
  if (status.textContent !== text) status.textContent = text;
}

const scriptUrl = new URL(import.meta.url);
const workerUrl = new URL('worker.js', scriptUrl);
const wasmUrl = new URL('../lir.wasm', scriptUrl).href;

let worker;
let control;
let incoming;
let queue = [];
let alive = false;
const history = [];
let historyIndex = 0;

// --- Console ---

function append(text, kind) {
  const last = output.lastChild;
  if (last && last.dataset.kind === kind) last.textContent += text;
  else {
    const span = document.createElement('span');
    span.dataset.kind = kind;
    span.textContent = text;
    output.appendChild(span);
  }
  // Drop the oldest text beyond the limit, cutting into the first span if
  // need be: a program printing in a loop may fill a single one.
  let excess = output.textContent.length - MAX_SCREEN;
  while (excess > 0 && output.firstChild) {
    const first = output.firstChild;
    const length = first.textContent.length;
    if (length <= excess) {
      first.remove();
      excess -= length;
    } else {
      first.textContent = first.textContent.slice(excess);
      excess = 0;
    }
  }
  screen.scrollTop = screen.scrollHeight;
}

/** Gives the interpreter the next typed line, if it is waiting for one. */
function deliver() {
  if (!alive || queue.length === 0 || Atomics.load(control, 0) !== WAITING) return;
  const text = queue.shift();
  // Shown when read, as a terminal shows it: after what came before
  append(text + '\n', 'echo');
  const bytes = new TextEncoder().encode(text + '\n').subarray(0, BUFFER_BYTES);
  incoming.set(bytes);
  Atomics.store(control, 1, bytes.length);
  Atomics.store(control, 0, READY);
  Atomics.notify(control, 0);
}

/** Types a line in the console, as the user would. */
function type(text) {
  queue.push(text);
  deliver();
}

/** Starts a new session, whose programme.lir is the editor's code. */
function start() {
  if (worker) worker.terminate();
  queue = [];
  const buffer = new SharedArrayBuffer(8 + BUFFER_BYTES);
  control = new Int32Array(buffer, 0, 2);
  incoming = new Uint8Array(buffer, 8);
  worker = new Worker(workerUrl);
  alive = true;
  line.disabled = false;
  stopButton.disabled = true;
  setStatus(t.loading);
  worker.onmessage = ({data}) => {
    switch (data.type) {
      case 'output':
        for (const {stream, text} of data.chunks) append(text, stream === 2 ? 'err' : 'out');
        break;
      case 'running':
        stopButton.disabled = false;
        setStatus(t.running);
        break;
      case 'waiting':
        stopButton.disabled = true;
        setStatus(t.waiting);
        deliver();
        break;
      case 'exit':
        end(t.ended);
        break;
      case 'crash':
        end(`${t.crashed} ${data.message}`);
        break;
    }
  };
  worker.postMessage({type: 'start', buffer, program: code.value, wasm: wasmUrl});
}

function end(message) {
  alive = false;
  line.disabled = true;
  stopButton.disabled = true;
  setStatus('');
  append(`\n${message}\n`, 'note');
}

/** Runs the editor's program in a new session. */
function run() {
  output.textContent = '';
  start();
  type('charge programme.lir');
  type('lance');
  line.focus();
}

line.addEventListener('keydown', (event) => {
  if (event.key === 'Enter') {
    event.preventDefault();
    const text = line.value;
    line.value = '';
    if (text.trim() && history[history.length - 1] !== text) history.push(text);
    historyIndex = history.length;
    type(text);
  } else if (event.key === 'ArrowUp' && historyIndex > 0) {
    event.preventDefault();
    line.value = history[--historyIndex];
  } else if (event.key === 'ArrowDown' && historyIndex < history.length) {
    event.preventDefault();
    historyIndex++;
    line.value = history[historyIndex] ?? '';
  }
});

screen.addEventListener('click', () => {
  if (!window.getSelection().toString() && !line.disabled) line.focus();
});

document.getElementById('clear').addEventListener('click', () => {
  output.textContent = '';
  if (!line.disabled) line.focus();
});

// --- Editor ---

const highlight = document.getElementById('highlight');
const CLASSES = {
  label: 'tok-label',
  comment: 'tok-comment',
  keyword: 'tok-keyword',
  string: 'tok-string',
  escape: 'tok-escape',
  variable: 'tok-variable',
  number: 'tok-number',
  boolean: 'tok-boolean',
  operator: 'tok-operator',
};

/** Copies the code, highlighted, under the textarea, at the same scroll. */
function paint() {
  if (!globalThis.lirHighlight) return;
  // A last empty line still takes its height, as in the textarea
  highlight.innerHTML = globalThis.lirHighlight.toHtml(code.value, CLASSES) + '\n ';
  highlight.scrollTop = code.scrollTop;
  highlight.scrollLeft = code.scrollLeft;
}
if (globalThis.lirHighlight) code.parentElement.classList.add('highlighted');
code.addEventListener('scroll', () => {
  highlight.scrollTop = code.scrollTop;
  highlight.scrollLeft = code.scrollLeft;
});
paint();

const isDemoCode = (text) => Object.values(demos).includes(text);

select.addEventListener('change', () => {
  const id = select.value;
  const next = id === 'mine' ? (localStorage.getItem(MINE) ?? '') : demos[id];
  if (code.value !== next && !isDemoCode(code.value) && code.value.trim() && !confirm(t.replace)) {
    select.value = 'mine';
    return;
  }
  code.value = next;
  paint();
  showAddress(id);
});

/** Puts the program chosen in the address, and in the link to the other language. */
function showAddress(id) {
  const url = new URL(location.href);
  url.hash = '';
  if (id === 'mine') url.searchParams.delete('demo');
  else url.searchParams.set('demo', id);
  window.history.replaceState(null, '', url);
  setOtherLanguage(url.search);
}

code.addEventListener('input', () => {
  paint();
  if (select.value !== 'mine') {
    select.value = 'mine';
    showAddress('mine');
  }
  localStorage.setItem(MINE, code.value);
});

code.addEventListener('keydown', (event) => {
  if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
    event.preventDefault();
    run();
  }
});

runButton.addEventListener('click', run);

stopButton.addEventListener('click', () => {
  start();
  append(`\n${t.stopped}\n`, 'note');
  line.focus();
});

shareButton.addEventListener('click', async () => {
  const url = new URL(location.href);
  url.searchParams.delete('demo');
  url.hash = new URLSearchParams({program: code.value}).toString();
  try {
    await navigator.clipboard.writeText(url.href);
    shareButton.textContent = t.copied;
    setStatus(t.copied);
    setTimeout(() => (shareButton.textContent = t.share), 2000);
  } catch {
    prompt(t.share, url.href);
  }
});

// --- Start ---

// The address may name one of the programs of the list,
const asked = new URLSearchParams(location.search).get('demo');
if (asked !== null && Object.hasOwn(demos, asked)) {
  select.value = asked;
  code.value = demos[asked];
  paint();
  setOtherLanguage(`?demo=${asked}`);
}
// or give a whole program, from a shared link or a "try it" link of the
// guide.
const given = new URLSearchParams(location.hash.slice(1)).get('program');
if (given !== null) {
  code.value = given;
  paint();
  select.value = isDemoCode(given) ? Object.keys(demos).find((id) => demos[id] === given) : 'mine';
}

if (!window.crossOriginIsolated || typeof SharedArrayBuffer === 'undefined') {
  append(t.isolation, 'err');
} else {
  for (const button of [runButton, shareButton]) button.disabled = false;
  start();
}
