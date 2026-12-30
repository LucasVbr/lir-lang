// Runs one LIR session in WebAssembly, off the page's thread.
//
// The interpreter reads its input synchronously, as from a terminal. When it
// wants a line and none is left, the worker blocks on a SharedArrayBuffer
// until the page writes one there:
//
//   control[0]  WAITING while the worker waits, READY once a line is written
//   control[1]  the line's length in bytes
//   then        the line's bytes

const IDLE = 0;
const WAITING = 1;

// Output goes to the page in batches, so a program printing in a loop does
// not flood it with messages.
const BATCH_MS = 50;

let control;
let incoming;
let pending = new Uint8Array(0);
let memory;
let batch = [];
let lastSent = 0;
const decoders = {1: new TextDecoder(), 2: new TextDecoder()};

function send() {
  if (batch.length > 0) {
    postMessage({type: 'output', chunks: batch});
    batch = [];
  }
  lastSent = performance.now();
}

function write(stream, pointer, length) {
  const text = decoders[stream].decode(new Uint8Array(memory.buffer, pointer, length), {stream: true});
  if (!text) return;
  const last = batch[batch.length - 1];
  if (last && last.stream === stream) last.text += text;
  else batch.push({stream, text});
  if (performance.now() - lastSent > BATCH_MS) send();
}

function read(pointer, capacity) {
  if (pending.length === 0) {
    send();
    Atomics.store(control, 0, WAITING);
    postMessage({type: 'waiting'});
    Atomics.wait(control, 0, WAITING);
    pending = incoming.slice(0, Atomics.load(control, 1));
    Atomics.store(control, 0, IDLE);
    postMessage({type: 'running'});
    if (pending.length === 0) return 0;
  }
  const length = Math.min(capacity, pending.length);
  new Uint8Array(memory.buffer, pointer, length).set(pending.subarray(0, length));
  pending = pending.subarray(length);
  return length;
}

onmessage = async ({data}) => {
  if (data.type !== 'start') return;
  control = new Int32Array(data.buffer, 0, 2);
  incoming = new Uint8Array(data.buffer, 8);
  try {
    const {instance} = await WebAssembly.instantiateStreaming(fetch(data.wasm), {lir: {read, write}});
    const {lir_alloc, lir_run} = instance.exports;
    memory = instance.exports.memory;
    // The editor's program, which the session sees as programme.lir
    const program = new TextEncoder().encode(data.program);
    const pointer = lir_alloc(program.length);
    new Uint8Array(memory.buffer, pointer, program.length).set(program);
    postMessage({type: 'running'});
    lir_run(pointer, program.length);
    send();
    postMessage({type: 'exit'});
  } catch (error) {
    send();
    postMessage({type: 'crash', message: String(error)});
  }
};
