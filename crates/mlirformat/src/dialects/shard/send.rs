use super::*;

use mlircontext::Attr;

/// Send over a device grid.
#[mlir::op(
    "shard.send",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `destination` `=` index_list($destination_dynamic, $destination) attr-dict `:` functional-type(operands, results)",
    traits(FlatSymbolRefAttr(grid), AnyTypeOf<AnyNon0RankedTensor>(input), AnyRankedTensor(result), DenseI64ArrayAttr(destination), Index(destination_dynamic), AllShapesMatch(input, result), AllElementTypesMatch(input, result))
)]
pub struct SendOp {
    pub grid: Attr,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attr>,
    pub input: ValueId,
    #[attr(dense = "i64")]
    pub destination: Attr,
    pub destination_dynamic: Vec<ValueId>,
    pub result: Ty,
}

impl SendOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `SendOp::getAsmResultNames`
fn names(_: &SendOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("send"))]
}
