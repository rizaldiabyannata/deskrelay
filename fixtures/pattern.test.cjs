const test = require('node:test');
const assert = require('node:assert/strict');
const frame = require('./pattern.js');
test('dua penanda, satu jam, seed dapat diulang', () => {
  const sample = () => [0, 17, 999, 1000, 2000].map(t => frame(42,t));
  assert.deepEqual(sample(), sample());
  assert.deepEqual(sample().map(f=>f.number), [0,1,59,60,120]);
  assert.deepEqual(sample().map(f=>f.flash), [false,false,false,true,false]);
  assert.notEqual(frame(42,0).code, frame(43,0).code);
  assert.notEqual(frame(42,0).code, frame(42,17).code);
});
test('tolak seed dan waktu tidak valid', () => {
  for (const bad of [-1,NaN,Infinity,1.5]) assert.throws(()=>frame(bad,0));
  assert.throws(()=>frame(0,-1));
});
test('renderer membedakan panel dan menggambar transisi yang sama', () => {
  const paint = require('./renderer.js');
  function draw(label,time) {
    const texts = [], colors = [];
    const ctx = {
      fillText(text) { texts.push(text); },
      fillRect() { colors.push(this.fillStyle); }
    };
    paint(ctx,label,42,frame(42,time),true);
    return { texts, colors };
  }
  for (const time of [0,1000]) {
    const a=draw('A',time), b=draw('B',time);
    assert.notEqual(a.colors[0],b.colors[0]);
    assert.equal(a.colors[1],time===0?'black':'white');
    assert.equal(a.colors[1],b.colors[1]);
    assert.deepEqual(a.texts.slice(0,2),['A','FISIK']);
    assert.deepEqual(b.texts.slice(0,2),['B','VIRTUAL']);
    assert.deepEqual(a.texts.slice(2),b.texts.slice(2));
  }
});
