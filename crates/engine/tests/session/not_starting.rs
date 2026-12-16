/// A GPU brush that does not start, with `failure`
pub(super) struct NotStarting(pub(super) texturewaraq_engine::gpu_failure::GpuFailure);

impl texturewaraq_engine::brush_device::BrushDevice for NotStarting {
    fn start(
        &self,
        _: texturewaraq_engine::brush_device::BrushSurface,
    ) -> Result<Box<dyn texturewaraq_engine::brush_device::DeviceStroke>, texturewaraq_engine::gpu_failure::GpuFailure> {
        Err(self.0.clone())
    }
}
