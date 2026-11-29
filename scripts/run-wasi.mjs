// Execute a WASI test binary with its Cargo-provided arguments and exit status.
import { WASI } from 'node:wasi';
import { readFile } from 'node:fs/promises';

const [file, ...args] = process.argv.slice(2);
if (!file) throw new Error('expected a WASI module path');
const wasi = new WASI({
  version: 'preview1',
  args: [file, ...args],
  env: {},
  preopens: {},
  returnOnExit: true,
});
const module = await WebAssembly.compile(await readFile(file));
const instance = await WebAssembly.instantiate(module, {
  wasi_snapshot_preview1: wasi.wasiImport,
});
const exitCode = wasi.start(instance);
if (exitCode !== 0) process.exitCode = exitCode;
