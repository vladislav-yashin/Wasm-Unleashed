import test from 'node:test';
import assert from 'node:assert/strict';
import { installGraphics, STORAGE_KEY } from './graphics.mjs';

function fixture(options = {}) {
  const values = options.values ?? new Map(), events = {};
  const select = {addEventListener(key, cb) { events[key] = cb; }};
  const status = {};
  const storage = options.storage ?? (() => ({getItem: k => values.get(k), setItem: (k,v) => values.set(k,v)}));
  const api = installGraphics(select, status, key => key, {storage, focus() {}, originalOnce: options.originalOnce});
  const pick = label => { select.value = label; select.onchange(); };
  return {api, pick, select, status, values, events};
}

test('first run: Original and disabled until renderer reports WebGPU; changes apply exactly once', () => {
  const {api, pick, select} = fixture();
  assert.equal(api.read(), '');
  assert.equal(select.value, 'original');
  assert.equal(select.disabled, true);
  pick('enhanced'); assert.equal(api.take(), 0);
  api.report(true,'original'); assert.equal(select.disabled, false);
  for (const [label, command] of [['enhanced',3], ['lite',2], ['original',1]]) {
    pick(label);
    assert.equal(api.take(),command);
    assert.equal(api.take(),0);
    api.report(true,label); assert.equal(select.value,label);
  }
  api.report(true, 'custom'); assert.equal(select.value, 'custom');
  pick('custom'); assert.equal(api.take(), 0);
});
test('reloading retains preferences; WebGL fallback and safe start never overwrite them', () => {
  const {values, api} = fixture();
  api.report(true,'lite'); api.save('valid-profile');
  assert.equal(values.get(STORAGE_KEY), 'valid-profile');
  const fallback = fixture({values});
  fallback.api.report(false,'enhanced');
  fallback.pick('enhanced'); fallback.api.save('original');
  assert.equal(fallback.select.disabled,true);
  assert.equal(fallback.select.value,'original');
  assert.equal(fallback.status.textContent, 'graphics.fallback');
  assert.equal(fallback.api.take(),0);
  assert.equal(fixture({values,originalOnce:true}).api.read(),'');
  assert.equal(fixture({values}).api.read(),'valid-profile');
});
test('blocked storage keeps the live choice and reports that it is not saved', () => {
  const {api, select, status, events} = fixture({storage: () => { throw new Error('denied'); }});
  assert.equal(api.read(),'');
  api.report(true,'enhanced'); api.save('x');
  assert.equal(select.value,'enhanced');
  assert.equal(status.textContent,'graphics.unsaved');
  for (const event of [events.keydown, events.keyup]) {
    let count = 0; event({stopPropagation() { count++; }}); assert.equal(count,1);
  }
});
