//! Browser GPU drivers manage their own compiled shader cache.

pub fn set_shader_cache_dir(_: Option<std::path::PathBuf>) {}
pub(crate) fn features(_: &wgpu::Adapter) -> wgpu::Features {
    wgpu::Features::empty()
}
pub(crate) fn open(_: &wgpu::Device, _: &wgpu::Adapter) {}
pub(crate) fn pipeline_cache(_: &wgpu::Device) -> Option<wgpu::PipelineCache> {
    None
}
pub(crate) fn save() {}
pub(crate) fn close() {}
pub(crate) fn dx12_stats() -> Option<String> { None }
