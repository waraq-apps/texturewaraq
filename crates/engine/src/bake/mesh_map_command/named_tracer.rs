use texturewaraq_bake::tracing::Tracer;

pub(super) struct NamedTracer;

impl Tracer for NamedTracer {
    fn name(&self) -> String {
        "gpu".into()
    }

    fn scene<'a>(
        &'a self,
        _: &[texturewaraq_bake::tracing::TraceMesh<'a>],
    ) -> std::result::Result<Box<dyn texturewaraq_bake::tracing::RayScene + 'a>, texturewaraq_bake::BakeError> {
        Err(texturewaraq_bake::BakeError::Tracer("test tracer".into()))
    }
}
