use super::*;

/// Send over a device grid.
#[mlir::op(
    "shard.send",
    asm_names = names,
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `destination` `=` index_list($destination_dynamic, $destination) attr-dict `:` functional-type(operands, results)"
)]
pub struct SendOp {
    pub grid: Attribute<'static>,
    #[attr(dense = "i16", default = "array<i16>")]
    pub grid_axes: Option<Attribute<'static>>,
    pub input: ValueId,
    #[attr(dense = "i64")]
    pub destination: Attribute<'static>,
    pub destination_dynamic: Vec<ValueId>,
    pub result: Type<'static>,
}

/// MLIR 的 `SendOp::getAsmResultNames`
fn names(_: &SendOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    alloc::vec![Some(String::from("send"))]
}
