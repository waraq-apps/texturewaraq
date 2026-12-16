//! A mask on the mask clipboard (see [`crate::mask_clipboard`]).

use texturewaraq_core::{LayerId, Mask};
use texturewaraq_texel::TileImage;

/// A copied mask: its settings and effects, and the painted pixels of its paint effects by effect id
#[derive(Clone)]
pub struct CopiedMask {
    pub(crate) mask: Mask,
    pub(crate) paint: Vec<(LayerId, TileImage)>,
}
