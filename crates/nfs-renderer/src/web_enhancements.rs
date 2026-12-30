//! Browser policy for the *selected* wgpu device, not for the presence of navigator.gpu.
//! Defaults deny all effects; a new native registry entry cannot opt itself into the web build.

use crate::enhancements::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WebEnhancementCaps {
    webgpu: bool,
    samples: u32,
    hdr: bool,
    anisotropy: bool,
    compute: bool,
    soft_depth: bool,
    shadows: bool,
    eye: bool,
    max_dimension: u32,
}

impl WebEnhancementCaps {
    pub(crate) fn for_adapter(
        adapter: &wgpu::Adapter,
        device: &wgpu::Device,
        samples: u32,
        hdr_samples: u32,
        hdr: bool,
        anisotropy: bool,
        compute: bool,
    ) -> Self {
        if adapter.get_info().backend != wgpu::Backend::BrowserWebGpu {
            return Self::default();
        }
        let limits = device.limits();
        // Query guarantees of the ENABLED device (not optional features merely offered by its adapter).
        let render_and_sample = |format: wgpu::TextureFormat| {
            format
                .guaranteed_format_features(device.features())
                .allowed_usages
                .contains(
                    wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                )
        };
        Self {
            webgpu: true,
            // A count offered in the picker must work both before and after toggling the float target.
            samples: if hdr { samples & hdr_samples } else { samples },
            hdr,
            anisotropy,
            compute: compute
                && limits.max_storage_buffers_per_shader_stage >= 2
                && limits.max_compute_invocations_per_workgroup >= 256
                && limits.max_compute_workgroup_size_x >= 16
                && limits.max_compute_workgroup_size_y >= 16
                && limits.max_compute_workgroup_storage_size >= 4096,
            soft_depth: render_and_sample(crate::gpu::DEPTH_FORMAT)
                && render_and_sample(crate::soft::SOFT_FORMAT),
            shadows: render_and_sample(crate::gpu::DEPTH_FORMAT)
                && limits.max_texture_array_layers >= 8,
            eye: render_and_sample(wgpu::TextureFormat::Rgba32Float),
            max_dimension: limits.max_texture_dimension_2d,
        }
    }

    /// The backend that actually supplied the renderer's device; false on WebGL2, native or headless.
    pub fn is_webgpu(self) -> bool {
        self.webgpu
    }

    /// Whether this exact level can be requested on this browser renderer. Zero is always safe.
    /// This describes device support, not scene applicability or parent-switch dependencies.
    pub fn supports_level(self, s: Switch, level: u8) -> bool {
        if level == 0 {
            return true;
        }
        if !self.webgpu
            || !REGISTRY
                .get(s.0 as usize)
                .is_some_and(|r| usize::from(level) < r.levels.len())
        {
            return false;
        }
        match s {
            E1 => self.samples & msaa_samples_wanted(level) != 0,
            E2 => self.anisotropy,
            E9 => self.shadows && self.max_dimension >= if level == 2 { 2048 } else { 1024 },
            E50 | E51 => self.shadows && self.max_dimension >= 1024,
            E7 | E10 | E11 | E18 | E28 => self.hdr,
            E13 | E27 | E31 | E36 | E40 | E44 => self.hdr && self.soft_depth,
            E21 => self.hdr && self.eye,
            E12 | E14 => self.soft_depth,
            E16 => self.compute,
            E15 | E47 => self.shadows && self.max_dimension >= 1024,
            E4 | E5 | E8 | E17 | E19 | E23 | E24 | E26 | E29 | E35 | E42 | E43 | E48 | E49
            | E52 | E53 => true,
            // E3/E6/E22: browser owns raster size and frame scheduling. E32: native threaded GI bake/cache.
            // E33–E34/E37–E39: native EDR/MetalFX/FSR; E41: no HD texture pack on the web.
            _ => false,
        }
    }

    /// Copy only validated entries, including when a caller bypasses the website's controls.
    /// For an unavailable legal MSAA tier choose the next supported *lower* tier, never a higher cost.
    /// Invalid ordinals and unknown switches fail closed. Dependencies are resolved by the existing renderer.
    pub fn sanitize(self, requested: Enhancements) -> Enhancements {
        let mut safe = Enhancements::ORIGINAL;
        if !self.webgpu {
            return safe;
        }
        for (i, entry) in REGISTRY.iter().enumerate() {
            let switch = Switch(i as u8);
            let level = requested.level(switch);
            if level == 0 || usize::from(level) >= entry.levels.len() {
                continue;
            }
            if self.supports_level(switch, level) {
                safe.set_level(switch, level);
            } else if switch == E1 {
                safe.set_level(
                    switch,
                    (1..level)
                        .rev()
                        .find(|&n| self.supports_level(switch, n))
                        .unwrap_or(0),
                );
            }
        }
        safe
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn capable() -> WebEnhancementCaps {
        WebEnhancementCaps {
            webgpu: true,
            samples: 4,
            hdr: true,
            anisotropy: true,
            compute: true,
            soft_depth: true,
            shadows: true,
            eye: true,
            max_dimension: 8192,
        }
    }
    #[test]
    fn original_stays_original_and_fallback_cannot_enable_features() {
        let fallback = WebEnhancementCaps::default();
        assert!(!fallback.is_webgpu());
        assert_eq!(
            fallback.sanitize(Enhancements::all()),
            Enhancements::ORIGINAL
        );
        assert_eq!(
            capable().sanitize(Enhancements::ORIGINAL),
            Enhancements::ORIGINAL
        );
        for i in 0..REGISTRY.len() {
            let s = Switch(i as u8);
            assert!(fallback.supports_level(s, 0));
            assert!(!fallback.supports_level(s, 1));
        }
    }
    #[test]
    fn forbidden_features_and_malformed_levels_never_reach_the_renderer() {
        let caps = capable();
        for s in [E3, E6, E22, E32, E33, E34, E37, E38, E39, E41] {
            for n in 1..REGISTRY[s.0 as usize].levels.len() {
                let mut e = Enhancements::ORIGINAL;
                e.set_level(s, n as u8);
                assert!(!caps.supports_level(s, n as u8));
                assert_eq!(caps.sanitize(e), Enhancements::ORIGINAL);
            }
        }
        let mut e = Enhancements::ORIGINAL;
        e.set_level(E9, 255);
        e.set_level(Switch((MAX_SWITCHES - 1) as u8), 255);
        assert_eq!(caps.sanitize(e), Enhancements::ORIGINAL);
        assert!(!caps.supports_level(Switch(255), 1));
    }
    #[test]
    fn no_unsupported_tiers_or_dependency_side_effects() {
        let caps = capable();
        let mut e = Enhancements::ORIGINAL;
        e.set_level(E1, 3);
        e.set_level(E10, 1);
        assert_eq!(caps.sanitize(e).level(E1), 2); // 8x -> 4x
        assert_eq!(caps.sanitize(e).level(E10), 1); // retained preference; E7 off
        assert_eq!(caps.sanitize(e).resolved().level(E10), 0);
        e.set_level(E1, 1);
        assert_eq!(caps.sanitize(e).level(E1), 0); // 2x -> off, never up to 4x
        let limited = WebEnhancementCaps {
            hdr: false,
            shadows: true,
            anisotropy: false,
            soft_depth: false,
            compute: false,
            max_dimension: 1024,
            ..caps
        };
        for s in [E2, E7, E10, E12, E13, E14, E16, E21, E40] {
            assert!(!limited.supports_level(s, 1));
        }
        assert!(limited.supports_level(E9, 1));
        assert!(!limited.supports_level(E9, 2));
        let e = caps.sanitize(Enhancements::all());
        assert_eq!(caps.sanitize(e), e);
    }
}
