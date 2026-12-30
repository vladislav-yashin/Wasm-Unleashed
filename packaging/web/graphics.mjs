// Device truth and validation live in Rust. The host only queues deliberate clicks, shows
// the acknowledged effective preset and stores the versioned profile, separate from saves.
export const STORAGE_KEY = 'wasm-unleashed-graphics-v1';
/** Recovery is navigation on the same origin; keep the data URL, locale, mod and other arguments. */
export function recoveryUrl(href) {
  const url = new URL(href);
  url.searchParams.set('graphics', 'original');
  return url.href;
}
export function usesRecovery(href) {
  return new URL(href).searchParams.get('graphics') === 'original';
}
/** Consume the one-launch override only after startup succeeds, never on a failed launch. */
export function normalUrl(href) {
  if (!usesRecovery(href)) return href;
  const url = new URL(href);
  url.searchParams.delete('graphics');
  return url.href;
}

const PRESETS = new Map([['original',1], ['lite',2], ['enhanced',3]]);
export function installGraphics(select, status, t, { storage = () => globalThis.localStorage,
    focus = () => globalThis.document?.querySelector('canvas')?.focus({preventScroll: true}),
    originalOnce = false } = {}) {
  let supported = null, pending = 0, label = 'original', saveFailed = false;
  let temporaryOriginal = originalOnce;
  function refresh() {
    select.disabled = supported !== true;
    const recovering = supported === true && temporaryOriginal && label === 'original';
    const recoveryOption = select.querySelector?.('[value="safe-original"]');
    if (recoveryOption) recoveryOption.hidden = !recovering;
    select.value = recovering ? 'safe-original' : label;
    const hint = t(supported === null ? 'graphics.waiting' : supported ? 'graphics.hint' : 'graphics.fallback');
    select.title = hint;
    status.textContent = supported === false ? t('graphics.fallback') : saveFailed ? t('graphics.unsaved') : recovering ? t('graphics.safeHint') : '';
  }
  select.onchange = () => {
    pending = supported === true ? (PRESETS.get(select.value) ?? 0) : 0;
    refresh(); // Do not announce a request as applied until the renderer acknowledges it.
    focus();
  };
  // winit listens on the window: using the menu should not also move a car or flip the 0 shortcut.
  for (const type of ['keydown', 'keyup']) select.addEventListener(type, event => event.stopPropagation());
  refresh();
  return {
    refresh,
    read() {
      if (originalOnce) return '';
      try { return storage()?.getItem(STORAGE_KEY) ?? ''; } catch { return ''; }
    },
    save(profile) {
      if (supported !== true) return;
      try {
        const store = storage();
        if (!store) throw new Error('Storage unavailable');
        store.setItem(STORAGE_KEY, profile);
        saveFailed = false;
        temporaryOriginal = false;
      } catch { saveFailed = true; }
      refresh();
    },
    report(webgpu, current) {
      supported = webgpu === true;
      label = supported && (PRESETS.has(current) || current === 'custom') ? current : 'original';
      if (!supported) pending = 0;
      refresh();
    },
    take() { const n = pending; pending = 0; return n; },
  };
}
