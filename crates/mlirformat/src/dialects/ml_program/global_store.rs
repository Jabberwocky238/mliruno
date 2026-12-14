use super::*;

/// `ml_program.global_store @g = %v : type`：写可变全局量
#[mlir::op(
    "ml_program.global_store",
    format = "$global `=` $value `:` type($value) attr-dict",
    traits(WritesAny)
)]
pub struct GlobalStoreOp {
    pub global: Attribute<'static>,
    pub value: ValueId,
}
