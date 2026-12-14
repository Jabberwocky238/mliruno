use super::*;

/// Send over a device grid.
#[mlir::op(
    "shard.recv",
    asm_names = names,
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? (`source` `=` index_list($source_dynamic, $source)^)? attr-dict `:` functional-type(operands, results)",
    traits(FlatSymbolRefAttr(grid), AnyTypeOf<AnyNon0RankedTensor>(input), AnyRankedTensor(result), DenseI64ArrayAttr(source), Index(source_dynamic), AllShapesMatch(input, result), AllElementTypesMatch(input, result))
)]
pub struct RecvOp {
    pub grid: Attribute<'static>,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attribute<'static>>,
    pub input: ValueId,
    #[attr(dense = "i64")]
    pub source: Option<Attribute<'static>>,
    pub source_dynamic: Vec<ValueId>,
    pub result: Type<'static>,
}

/// MLIR 的 `RecvOp::getAsmResultNames`
fn names(_: &RecvOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("recv"))]
}
