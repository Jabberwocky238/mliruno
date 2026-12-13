use super::*;

/// adds an async token or value to the group
#[mlir::op(
    "async.runtime.add_to_group",
    format = "$operand `,` $group attr-dict `:` type($operand)"
)]
pub struct RuntimeAddToGroupOp {
    pub operand: ValueId,
    #[dtype(is = "!async.group")]
    pub group: ValueId,
    #[dtype(is = index)]
    pub rank: Type<'static>,
}
