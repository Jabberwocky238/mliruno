use super::*;

/// Get the shape of the grid.
#[mlir::op(
    "shard.grid_shape",
    asm_names = names,
    format = "$grid (`axes` `=` $axes^)? attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FlatSymbolRefAttr(grid), Index(result))
)]
pub struct GridShapeOp {
    pub grid: Attribute<'static>,
    #[attr(dense = "i16", default = "array<i16>")]
    pub axes: Option<Attribute<'static>>,
    pub result: Vec<Type<'static>>,
}

/// MLIR 的 `GridShapeOp::getAsmResultNames`
fn names(_: &GridShapeOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("grid_shape"))]
}
