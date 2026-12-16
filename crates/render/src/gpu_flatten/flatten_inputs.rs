use std::sync::Arc;

use texturewaraq_compose::{BakedMaps, ImageStore, PixelStore};
use texturewaraq_core::Project;
use texturewaraq_geom::{Mesh, UvGBuffer};

/// What a GPU flatten reads: the document, the mesh and texture set `ts`'s UV layout and bakes,
/// and the tiles to flatten (the set's covered tiles)
pub struct FlattenInputs<'a> {
    pub project: &'a Project,
    pub pixels: &'a PixelStore,
    pub images: &'a ImageStore,
    pub mesh: &'a Arc<Mesh>,
    pub gbuf: &'a Arc<UvGBuffer>,
    pub baked: &'a BakedMaps,
    pub ts: usize,
    pub tiles: &'a [(u32, u32)],
}
