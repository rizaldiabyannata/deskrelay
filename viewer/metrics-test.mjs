import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';

const measure = vm.runInNewContext(readFileSync(new URL('connection.js', import.meta.url), 'utf8') + '\nmetrics');
const get = (...args) => JSON.parse(JSON.stringify(measure(...args)));
const extra = { ip: '192.0.2.1', hostname: 'lab', token: 'fake', app: 'lab', image: 'dummy', unknown: 12 };
const old = { id: 'x', framesDecoded: 10, timestamp: 500, jitterBufferDelay: 1, jitterBufferEmittedCount: 10 };
const next = { ...extra, id: 'x', framesDecoded: 40, timestamp: 1000, jitterBufferDelay: 1.3, jitterBufferEmittedCount: 40, frameWidth: 1280, frameHeight: 720 };
assert.deepEqual(get(next, old, { ...extra, currentRoundTripTime: .012 }), { version: 1, width: 1280, height: 720, decodeFps: 60, bufferMs: 10, rttMs: 12 });
for (const args of [[], [old, next], [old, old], [extra], [{...old, id:'y'}, next], [{frameWidth: -1, frameHeight: Infinity}, old, {currentRoundTripTime:'fake'}]]) {
  assert.deepEqual(get(...args), { version: 1 });
}
console.log('Metrik normal, kosong, reset dan privasi JSON lulus');
