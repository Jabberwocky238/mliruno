use super::*;

/// adds an async token or value to the group
#[mlir::op(
    "async.add_to_group",
    format = "$operand `,` $group `:` type($operand) attr-dict",
    traits(AnyTypeOf<Async_AnyValueOrTokenType>(operand), AnyTypeOf<Async_GroupType>(group), Index(rank))
)]
pub struct AddToGroupOp {
    pub operand: ValueId,
    #[dtype(is = "!async.group")]
    pub group: ValueId,
    #[dtype(is = index)]
    pub rank: Type<'static>,
}
