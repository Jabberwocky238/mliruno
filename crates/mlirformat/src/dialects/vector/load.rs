use super::*;

#[mlir::op(
    "vector.load",
    format = "$base `[` $indices `]` attr-dict `:` type($base) `,` type($result)",
    traits(Load(base, indices, result))
)]
pub struct LoadOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[attr(default = "false")]
    pub nontemporal: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
