import assert from 'node:assert/strict';
import test from 'node:test';
import {
  createSessionId,
  formatOnlineCount,
  mountOnlineCounter,
  startGamePresence,
} from './online.mjs';

function fakeEvents() {
  const listeners = new Map();
  return {
    listeners,
    addEventListener(type, fn) {
      if (!listeners.has(type)) listeners.set(type, new Set());
      listeners.get(type).add(fn);
    },
    removeEventListener(type, fn) {
      listeners.get(type)?.delete(fn);
    },
    emit(type, event = {}) {
      for (const fn of [...(listeners.get(type) ?? [])]) fn(event);
    },
  };
}

test('createSessionId emits non-zero 32-char lowercase hex tokens', () => {
  const zeroCrypto = { getRandomValues(buf) { buf.fill(0); return buf; } };
  const id = createSessionId(zeroCrypto);
  assert.match(id, /^[0-9a-f]{32}$/);
  assert.notEqual(id, '0'.repeat(32));

  const realId = createSessionId();
  assert.match(realId, /^[0-9a-f]{32}$/);
});

test('formatOnlineCount handles zero, singular and plural counts', () => {
  assert.equal(formatOnlineCount(0), '0 players online');
  assert.equal(formatOnlineCount(1), '1 player online');
  assert.equal(formatOnlineCount(4), '4 players online');
  assert.equal(formatOnlineCount(1250), '1,250 players online');
});

test('mountOnlineCounter displays 0 as well as positive counts and toggles data-active', async () => {
  const textNode = { textContent: '' };
  const badge = {
    hidden: true,
    dataset: {},
    querySelector: sel => (sel === '[data-online-text]' ? textNode : null),
  };
  const doc = { ...fakeEvents(), hidden: false };
  const win = fakeEvents();
  let tick = null;
  let clock = 1000;
  const values = [0, 3, 1];
  const fetchImpl = async () => ({
    ok: true,
    status: 200,
    json: async () => ({ online: values.shift() ?? 1 }),
  });

  const counter = mountOnlineCounter(badge, {
    fetchImpl,
    documentObject: doc,
    windowObject: win,
    setIntervalImpl: fn => { tick = fn; return 7; },
    clearIntervalImpl: () => { tick = null; },
    now: () => clock,
  });

  await Promise.resolve();
  await Promise.resolve();
  assert.equal(badge.hidden, false);
  assert.equal(badge.dataset.active, 'false');
  assert.equal(textNode.textContent, '0 players online');

  tick();
  await Promise.resolve();
  await Promise.resolve();
  assert.equal(badge.dataset.active, 'true');
  assert.equal(textNode.textContent, '3 players online');

  // Returning to a visible tab after the throttle window refreshes immediately.
  clock += 6_000;
  doc.emit('visibilitychange');
  await Promise.resolve();
  await Promise.resolve();
  assert.equal(textNode.textContent, '1 player online');

  counter.stop();
  assert.equal(tick, null);
});

test('mountOnlineCounter stays hidden and stops polling on static 404 servers', async () => {
  const badge = { hidden: true, dataset: {}, textContent: '' };
  let cleared = false;
  let calls = 0;
  mountOnlineCounter(badge, {
    fetchImpl: async () => {
      calls++;
      return { ok: false, status: 404, json: async () => ({}) };
    },
    documentObject: { ...fakeEvents(), hidden: false },
    windowObject: fakeEvents(),
    setIntervalImpl: () => 42,
    clearIntervalImpl: id => { if (id === 42) cleared = true; },
  });

  await Promise.resolve();
  await Promise.resolve();
  assert.equal(calls, 1);
  assert.equal(badge.hidden, true);
  assert.equal(cleared, true);
});

test('startGamePresence heartbeats while visible and sends leave beacon once on stop/pagehide', async () => {
  const requests = [];
  const beacons = [];
  const doc = { ...fakeEvents(), hidden: false };
  const win = fakeEvents();
  let tick = null;
  let clock = 10_000;

  const presence = startGamePresence({
    fetchImpl: async (url, init) => {
      requests.push({ url, body: init.body, method: init.method });
      return { ok: true, status: 200 };
    },
    navigatorObject: {
      sendBeacon(url, body) {
        beacons.push({ url, body });
        return true;
      },
    },
    documentObject: doc,
    windowObject: win,
    setIntervalImpl: fn => { tick = fn; return 99; },
    clearIntervalImpl: () => { tick = null; },
    now: () => clock,
  });

  await Promise.resolve();
  assert.equal(requests.length, 1);
  assert.equal(requests[0].body, `active ${presence.id}`);

  // Hidden tabs skip background interval heartbeats so forgotten minimized tabs expire cleanly.
  doc.hidden = true;
  tick();
  await Promise.resolve();
  assert.equal(requests.length, 1);

  // Becoming visible again sends a fresh heartbeat.
  doc.hidden = false;
  clock += 10_000;
  doc.emit('visibilitychange');
  await Promise.resolve();
  assert.equal(requests.length, 2);

  // Pagehide sends leave once via sendBeacon; later stop() calls are no-ops.
  win.emit('pagehide');
  presence.stop();
  assert.equal(beacons.length, 1);
  assert.equal(beacons[0].body, `leave ${presence.id}`);
  assert.equal(tick, null);
});
