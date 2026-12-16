use std::sync::Arc;

use texturewaraq_geom::Bvh;
use texturewaraq_paint::EyeDepth;

use crate::stroke_view::StrokeView;

pub(super) struct ReplayVisibility {
    pub(super) view: Arc<StrokeView>,
    pub(super) bvh: Arc<Bvh>,
    pub(super) depth: Arc<EyeDepth>,
}
