//! Browser preferences are separate from native saves. A missing, new or malformed record
//! must never enable effects by accident. The adapter, not navigator.gpu, is authoritative.
use super::{ENHANCEMENT_REGISTRY, EnhancementSwitch, Enhancements};

/// Stored tokens retain their meaning if the registry's order changes. Unknown/invalid records
/// fail closed. A newly-added switch starts off rather than inheriting a new native default.
pub fn web_read_profile(text: &str) -> Option<(Enhancements, bool)> {
    if text.len() > 8192 { return None; }
    let record = serde_json::from_str::<serde_json::Value>(text).ok()?;
    if record.get("version")?.as_u64()? != 1 { return None; }
    let original = record.get("original")?.as_bool()?;
    let mut set = Enhancements::ORIGINAL;
    for (token, n) in record.get("levels")?.as_object()? {
        let i = ENHANCEMENT_REGISTRY.iter().position(|entry| entry.token == token)?;
        let level = usize::try_from(n.as_u64()?).ok()?;
        if level >= ENHANCEMENT_REGISTRY[i].levels.len() { return None; }
        set.set_level(EnhancementSwitch(i as u8), level as u8);
    }
    Some((set, original))
}

pub fn web_write_profile(set: Enhancements, original: bool) -> String {
    let levels: serde_json::Map<String, serde_json::Value> = set.pairs_in(ENHANCEMENT_REGISTRY)
        .into_iter().filter(|(_, l)| *l != 0).map(|(k, l)| (k.into(), l.into())).collect();
    serde_json::json!({ "version": 1, "original": original, "levels": levels }).to_string()
}

mod device {
    use super::*;
    use nfs_renderer::WebEnhancementCaps;
    #[cfg(target_arch = "wasm32")]
    use std::sync::OnceLock;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum WebPreset { Original, Lite, Enhanced }

    impl WebPreset {
        pub fn levels(self, caps: WebEnhancementCaps) -> Enhancements {
            caps.sanitize(match self {
                Self::Original => Enhancements::ORIGINAL,
                Self::Lite => Enhancements::lite(),
                Self::Enhanced => Enhancements::all(),
            })
        }
        pub fn label(caps: WebEnhancementCaps, shown: Enhancements) -> &'static str {
            if !shown.any_on() { "original" }
            else if shown == Self::Lite.levels(caps) { "lite" }
            else if shown == Self::Enhanced.levels(caps) { "enhanced" }
            else { "custom" }
        }
    }

    /// The stored custom set is filtered on every startup, against the *current* adapter.
    pub fn web_start_profile(caps: WebEnhancementCaps, raw: Option<&str>) -> (Enhancements, Option<Enhancements>) {
        if !caps.is_webgpu() { return (Enhancements::ORIGINAL, None); }
        let (chosen, off) = raw.and_then(web_read_profile).map(|(set, off)| (caps.sanitize(set), off))
            .unwrap_or((WebPreset::Lite.levels(caps), true));
        if off || !chosen.any_on() {
            let back = if chosen.any_on() { chosen } else { WebPreset::Lite.levels(caps) };
            (Enhancements::ORIGINAL, back.any_on().then_some(back))
        } else {
            (chosen, None)
        }
    }

    #[cfg(target_arch = "wasm32")]
    type Choice = (Vec<u8>, Vec<u32>);
    #[cfg(target_arch = "wasm32")]
    static DEVICE: OnceLock<(WebEnhancementCaps, Vec<Choice>)> = OnceLock::new();

    /// A WASM instance owns exactly one renderer. Keep stable slices for the FE combo engine.
    #[cfg(target_arch = "wasm32")]
    pub fn install_web_caps(caps: WebEnhancementCaps) {
        DEVICE.get_or_init(|| (caps, ENHANCEMENT_REGISTRY.iter().enumerate().map(|(i, _)| {
            nfs_renderer::combo_levels(i).iter().copied().zip(super::super::level_ids(i).iter().copied())
                .filter(|(l, _)| caps.supports_level(EnhancementSwitch(i as u8), *l)).unzip()
        }).collect()));
    }

    #[cfg(target_arch = "wasm32")]
    pub fn web_caps() -> Option<WebEnhancementCaps> { DEVICE.get().map(|(c, _)| *c) }
    #[cfg(target_arch = "wasm32")]
    pub fn web_choices(i: usize) -> Option<(&'static [u8], &'static [u32])> {
        let (levels, ids) = DEVICE.get()?.1.get(i)?;
        (levels.len() > 1).then_some((levels.as_slice(), ids.as_slice()))
    }
}
#[cfg(target_arch = "wasm32")]
pub use device::*;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fallback_cannot_restore_an_old_enhanced_or_hd_profile() {
        let caps = nfs_renderer::WebEnhancementCaps::default();
        for preset in [device::WebPreset::Original, device::WebPreset::Lite, device::WebPreset::Enhanced] {
            let set = preset.levels(caps);
            assert_eq!(set, Enhancements::ORIGINAL);
            assert_eq!(device::WebPreset::label(caps, set), "original");
        }
        let stored = web_write_profile(Enhancements::all(), false);
        assert_eq!(device::web_start_profile(caps, Some(&stored)), (Enhancements::ORIGINAL, None));
    }

    #[test]
    fn original_is_fail_closed_and_tokens_round_trip() {
        for raw in ["", "{}", "{\"version\":9,\"levels\":{},\"original\":false}",
            r#"{"version":1,"original":false,"levels":{"E4":256}}"#,
            r#"{"version":1,"original":false,"levels":{"E4":-1}}"#,
            r#"{"version":1,"original":false,"levels":{"E4":true}}"#,
            r#"{"version":1,"original":false,"levels":{"unknown":1}}"#] {
            assert!(web_read_profile(raw).is_none());
        }
        let mut set = Enhancements::ORIGINAL;
        set.set_level(nfs_renderer::E4, 1);
        for original in [true, false] {
            assert_eq!(web_read_profile(&web_write_profile(set, original)), Some((set, original)));
        }
        assert_eq!(web_read_profile(r#"{"version":1,"original":false,"levels":{}}"#),
            Some((Enhancements::ORIGINAL, false)));
    }
}
