import test from 'node:test';
import assert from 'node:assert/strict';
import { installGraphics, recoveryUrl, usesRecovery, normalUrl, STORAGE_KEY } from './graphics.mjs';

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


test('safe start exposes a temporary Original value and can remember Original explicitly', () => {
  const values = new Map([[STORAGE_KEY, 'enhanced-profile']]);
  const {api, select, status, pick} = fixture({values, originalOnce:true});
  assert.equal(api.read(), '');
  api.report(true, 'original');
  assert.equal(select.value,'safe-original');
  assert.equal(status.textContent,'graphics.safeHint');
  assert.equal(values.get(STORAGE_KEY),'enhanced-profile');
  pick('original'); assert.equal(api.take(),1);
  // Renderer acknowledges/saves an explicit Original even if effective settings were unchanged.
  api.save('original-profile'); api.report(true, 'original');
  assert.equal(select.value,'original');
  assert.equal(status.textContent,'');
  assert.equal(fixture({values}).api.read(),'original-profile');
});

test('Original recovery navigation retains other query parameters and fragments', () => {
  const base = 'https://game.example/game.html?data=https%3A%2F%2Fcdn.example%2Fpack%2F&lang=ru&x=1&x=2#play';
  const safe = recoveryUrl(base);
  assert.ok(usesRecovery(safe));
  const parsed = new URL(safe);
  assert.equal(parsed.searchParams.get('data'),'https://cdn.example/pack/');
  assert.equal(parsed.searchParams.get('lang'),'ru');
  assert.deepEqual(parsed.searchParams.getAll('x'), ['1','2']);
  assert.equal(parsed.hash,'#play');
  assert.equal(parsed.origin,'https://game.example');
  assert.equal(normalUrl(safe),base);
  assert.equal(normalUrl(base),base);
  const old = 'https://game.example/game.html?graphics=old&graphics=lite';
  assert.equal(normalUrl(old),old);
  assert.equal(new URL(recoveryUrl(old)).searchParams.getAll('graphics').length,1);
});
