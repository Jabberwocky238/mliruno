//! SME（上游 `arm_sme`）：ZA 瓦片（二维可伸缩向量 `vector<[4]x[4]xf32>`）上的外积、行列读写与整块读写。
//! 属性：`#arm.sme.layout<horizontal|vertical>`、`#arm.sme.kind<add|sub>`、`#arm.sme.type_size<byte|half|word|double>`。

#[allow(unused_imports)]
use mlircontext::{Attribute, Ty, Type, ValueId};

#[allow(unused_imports)]
use crate::mlir;
#[allow(unused_imports)]
use constraints::{SveF16BF16x8, SveI16x8, SveI8x16, Tile2xI64, Tile4xF32, Tile4xI32, ExtractSlice, InsertSlice, LoadSliceMask, OuterProductMasks, OuterProductTile, SMETile, SVEPredicate, SVEVector, StoreSliceMask, TileLoad, TileStore, Widening2Way, Widening4Way};

use alloc::boxed::Box;
use alloc::vec;

use mlircontext::{Dim, IntoStatic, Shaped, ShapedKind};

/// 外积的瓦片类型：`vector<[n]xT>` → `vector<[n]x[n]xT>`（上游 `outerproduct` 的结果 / `acc` 类型）
fn square_tile(lhs: &Type<'_>) -> Type<'static> {
    let Some(s) = lhs.shaped() else { return lhs.clone().into_static() };
    let n = match s.shape.as_deref() {
        Some([Dim::Static(n) | Dim::Scalable(n), ..]) => *n,
        _ => 0,
    };
    Type::Shaped(Box::new(Shaped { kind: ShapedKind::Vector, shape: Some(vec![Dim::Scalable(n), Dim::Scalable(n)]), elem: Box::new((*s.elem).clone().into_static()), extras: alloc::vec::Vec::new() }))
}

mod constraints;
mod copy_tile;
mod extract_tile_slice;
mod get_tile;
mod insert_tile_slice;
mod load_tile_slice;
mod store_tile_slice;
mod outerproduct;
mod fmopa_2way;
mod fmops_2way;
mod smopa_2way;
mod smops_2way;
mod umopa_2way;
mod umops_2way;
mod smopa_4way;
mod smops_4way;
mod umopa_4way;
mod umops_4way;
mod sumopa_4way;
mod sumops_4way;
mod usmopa_4way;
mod usmops_4way;
mod streaming_vl;
mod tile_load;
mod tile_store;
mod zero;

pub use copy_tile::SmeCopyTileOp;
pub use extract_tile_slice::SmeExtractTileSliceOp;
pub use get_tile::SmeGetTileOp;
pub use insert_tile_slice::SmeInsertTileSliceOp;
pub use load_tile_slice::SmeLoadTileSliceOp;
pub use store_tile_slice::SmeStoreTileSliceOp;
pub use outerproduct::SmeOuterProductOp;
pub use fmopa_2way::SmeFmopa2wayOp;
pub use fmops_2way::SmeFmops2wayOp;
pub use smopa_2way::SmeSmopa2wayOp;
pub use smops_2way::SmeSmops2wayOp;
pub use umopa_2way::SmeUmopa2wayOp;
pub use umops_2way::SmeUmops2wayOp;
pub use smopa_4way::SmeSmopa4wayOp;
pub use smops_4way::SmeSmops4wayOp;
pub use umopa_4way::SmeUmopa4wayOp;
pub use umops_4way::SmeUmops4wayOp;
pub use sumopa_4way::SmeSumopa4wayOp;
pub use sumops_4way::SmeSumops4wayOp;
pub use usmopa_4way::SmeUsmopa4wayOp;
pub use usmops_4way::SmeUsmops4wayOp;
pub use streaming_vl::SmeStreamingVlOp;
pub use tile_load::SmeTileLoadOp;
pub use tile_store::SmeTileStoreOp;
pub use zero::SmeZeroOp;
