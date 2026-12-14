use super::*;

/// creates an empty async group
#[mlir::op(
    "async.create_group",
    format = "$size `:` type($result) attr-dict",
    traits(Index(size), AnyTypeOf<Async_GroupType>(result), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct CreateGroupOp {
    #[dtype(is = index)]
    pub size: ValueId,
    #[dtype(stripped = "!async.group")]
    pub result: Type<'static>,
}
