use super::*;

use mlircontext::Attr;

/// Send over a device grid.
#[mlir::op(
    "shard.recv",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? (`source` `=` index_list($source_dynamic, $source)^)? attr-dict `:` functional-type(operands, results)",
    traits(FlatSymbolRefAttr(grid), AnyTypeOf<AnyNon0RankedTensor>(input), AnyRankedTensor(result), DenseI64ArrayAttr(source), Index(source_dynamic), AllShapesMatch(input, result), AllElementTypesMatch(input, result))
)]
pub struct RecvOp {
    pub grid: Attr,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attr>,
    pub input: ValueId,
    #[attr(dense = "i64")]
    pub source: Option<Attr>,
    pub source_dynamic: Vec<ValueId>,
    pub result: Ty,
}

impl RecvOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `RecvOp::getAsmResultNames`
fn names(_: &RecvOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("recv"))]
}
