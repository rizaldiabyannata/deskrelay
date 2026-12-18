'use strict';

function frame(seed, elapsed) {
  if (!Number.isInteger(seed) || seed < 0 || seed > 0xffffffff ||
      !Number.isFinite(elapsed) || elapsed < 0) throw new RangeError('Seed atau waktu tidak valid');
  const number = Math.floor(elapsed * 60 / 1000);
  const code = ((Math.imul(number, 2654435761) + seed) >>> 0).toString(16).padStart(8, '0');
  return {number, code, flash: Math.floor(number / 60) % 2 === 1};
}

if (typeof module !== 'undefined') module.exports = frame;
