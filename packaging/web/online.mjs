// SPDX-License-Identifier: GPL-3.0-or-later
/**
 * In-game player presence counter.
 *
 * Playing tabs (`game.html` once the engine enters `intro`, `menu` or `race`) hold an ephemeral
 * 128-bit random identifier in memory and heartbeat `POST ./online` while visible; closing or
 * exiting the game sends `leave <id>` via `sendBeacon`. The landing page (`index.html`) polls
 * `GET ./online` and reveals `#online-counter` whenever the endpoint answers.
 *
 * No cookies, persistent identifiers or `localStorage` keys are written. Static-only hosts without
 * the `/online` proxy fail silently and keep the landing indicator hidden.
 */

export const HEARTBEAT_INTERVAL_MS = 30_000;
export const POLL_INTERVAL_MS = 30_000;
export const VISIBILITY_THROTTLE_MS = 5_000;

/** Generate a non-zero 32-character lowercase hex identifier kept only in this tab's memory. */
export function createSessionId(cryptoObject = globalThis.crypto) {
  const bytes = new Uint8Array(16);
  if (typeof cryptoObject?.getRandomValues === 'function') {
    cryptoObject.getRandomValues(bytes);
  } else {
    for (let i = 0; i < bytes.length; i++) bytes[i] = Math.floor(Math.random() * 256);
  }
  if (bytes.every(byte => byte === 0)) bytes[0] = 1;
  return Array.from(bytes, byte => byte.toString(16).padStart(2, '0')).join('');
}

/** Format an integer online player count for the English landing page. */
export function formatOnlineCount(count) {
  const value = Math.max(0, Math.trunc(Number(count) || 0));
  return value === 1 ? '1 player online' : `${value.toLocaleString('en-US')} players online`;
}

function isStaticUnsupportedStatus(status) {
  return status === 404 || status === 405 || status === 501;
}

/**
 * Start reporting an active in-game tab to `./online`.
 * All network failures are swallowed so an offline presence endpoint never interrupts the game.
 */
export function startGamePresence({
  url = './online',
  fetchImpl = globalThis.fetch,
  navigatorObject = globalThis.navigator,
  documentObject = globalThis.document,
  windowObject = globalThis.window,
  cryptoObject = globalThis.crypto,
  setIntervalImpl = globalThis.setInterval,
  clearIntervalImpl = globalThis.clearInterval,
  now = () => Date.now(),
  intervalMs = HEARTBEAT_INTERVAL_MS,
} = {}) {
  if (typeof fetchImpl !== 'function') {
    return { id: null, pulse: async () => false, stop() {} };
  }
  const id = createSessionId(cryptoObject);
  let stopped = false;
  let unsupported = false;
  let timer = null;
  let lastSentAt = -Infinity;

  const stopTimer = () => {
    if (timer !== null && typeof clearIntervalImpl === 'function') {
      clearIntervalImpl(timer);
      timer = null;
    }
  };

  async function pulse() {
    if (stopped || unsupported) return false;
    lastSentAt = now();
    try {
      const response = await fetchImpl(url, {
        method: 'POST',
        headers: { 'Content-Type': 'text/plain;charset=UTF-8' },
        body: `active ${id}`,
        cache: 'no-store',
        keepalive: true,
      });
      if (response && isStaticUnsupportedStatus(response.status)) {
        unsupported = true;
        stopTimer();
        return false;
      }
      return !!response?.ok;
    } catch {
      return false;
    }
  }

  const onVisibilityChange = () => {
    if (!stopped && !unsupported && !documentObject?.hidden && now() - lastSentAt >= VISIBILITY_THROTTLE_MS) {
      void pulse();
    }
  };

  const stop = () => {
    if (stopped) return;
    stopped = true;
    stopTimer();
    documentObject?.removeEventListener?.('visibilitychange', onVisibilityChange);
    windowObject?.removeEventListener?.('pagehide', stop);
    if (unsupported) return;
    const payload = `leave ${id}`;
    let sent = false;
    try {
      if (typeof navigatorObject?.sendBeacon === 'function') {
        sent = navigatorObject.sendBeacon(url, payload);
      }
    } catch {
      sent = false;
    }
    if (!sent) {
      Promise.resolve()
        .then(() =>
          fetchImpl(url, {
            method: 'POST',
            headers: { 'Content-Type': 'text/plain;charset=UTF-8' },
            body: payload,
            cache: 'no-store',
            keepalive: true,
          }),
        )
        .catch(() => {});
    }
  };

  if (typeof setIntervalImpl === 'function') {
    timer = setIntervalImpl(() => {
      if (!stopped && !unsupported && !documentObject?.hidden) void pulse();
    }, intervalMs);
  }
  documentObject?.addEventListener?.('visibilitychange', onVisibilityChange);
  windowObject?.addEventListener?.('pagehide', stop);

  void pulse();
  return { id, pulse, stop };
}

/**
 * Poll `./online` and update the landing page indicator (`0 players online` included).
 * Keeps the badge hidden when the endpoint is absent (for example on a static-only file server).
 */
export function mountOnlineCounter(
  badge,
  {
    textNode = badge?.querySelector?.('[data-online-text]') || badge,
    url = './online',
    fetchImpl = globalThis.fetch,
    documentObject = globalThis.document,
    windowObject = globalThis.window,
    setIntervalImpl = globalThis.setInterval,
    clearIntervalImpl = globalThis.clearInterval,
    now = () => Date.now(),
    intervalMs = POLL_INTERVAL_MS,
  } = {},
) {
  if (!badge || typeof fetchImpl !== 'function') {
    return { refresh: async () => null, stop() {} };
  }
  let stopped = false;
  let timer = null;
  let lastFetchedAt = -Infinity;
  let inFlight = null;

  const stopTimer = () => {
    if (timer !== null && typeof clearIntervalImpl === 'function') {
      clearIntervalImpl(timer);
      timer = null;
    }
  };

  async function refresh() {
    if (stopped) return null;
    if (inFlight) return inFlight;
    lastFetchedAt = now();
    inFlight = (async () => {
      try {
        const response = await fetchImpl(url, {
          method: 'GET',
          headers: { Accept: 'application/json' },
          cache: 'no-store',
        });
        if (!response) return null;
        if (isStaticUnsupportedStatus(response.status)) {
          stop();
          return null;
        }
        if (!response.ok) return null;
        const data = await response.json();
        const count = data?.online;
        if (typeof count !== 'number' || !Number.isInteger(count) || count < 0 || stopped) {
          return null;
        }
        if (textNode) textNode.textContent = formatOnlineCount(count);
        if (badge.dataset) badge.dataset.active = String(count > 0);
        badge.hidden = false;
        return count;
      } catch {
        return null;
      } finally {
        inFlight = null;
      }
    })();
    return inFlight;
  }

  const onVisibilityChange = () => {
    if (!stopped && !documentObject?.hidden && now() - lastFetchedAt >= VISIBILITY_THROTTLE_MS) {
      void refresh();
    }
  };

  const onPageShow = event => {
    if (!stopped && event?.persisted) void refresh();
  };

  function stop() {
    if (stopped) return;
    stopped = true;
    stopTimer();
    documentObject?.removeEventListener?.('visibilitychange', onVisibilityChange);
    windowObject?.removeEventListener?.('pageshow', onPageShow);
  }

  if (typeof setIntervalImpl === 'function') {
    timer = setIntervalImpl(() => {
      if (!stopped && !documentObject?.hidden) void refresh();
    }, intervalMs);
  }
  documentObject?.addEventListener?.('visibilitychange', onVisibilityChange);
  windowObject?.addEventListener?.('pageshow', onPageShow);

  void refresh();
  return { refresh, stop };
}

const landingBadge = globalThis.document?.querySelector?.('#online-counter');
if (landingBadge) mountOnlineCounter(landingBadge);
