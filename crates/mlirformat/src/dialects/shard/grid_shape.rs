use super::*;

use mlircontext::Attr;

/// Get the shape of the grid.
#[mlir::op(
    "shard.grid_shape",
    format = "$grid (`axes` `=` $axes^)? attr-dict `:` type($result)",
    traits(Pure, FlatSymbolRefAttr(grid), Index(result))
)]
pub struct GridShapeOp {
    pub grid: Attr,
    #[attr(dense = "i16", default = "array<i16>")]
    pub axes: Option<Attr>,
    pub result: Vec<Ty>,
}

impl GridShapeOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `GridShapeOp::getAsmResultNames`
fn names(_: &GridShapeOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("grid_shape"))]
}
