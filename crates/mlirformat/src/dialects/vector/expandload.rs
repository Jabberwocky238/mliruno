use super::*;

#[mlir::op(
    "vector.expandload",
    format = "$base `[` $indices `]` `,` $mask `,` $pass_thru attr-dict `:` type($base) `,` type($mask) `,` type($pass_thru) `into` type($result)",
    traits(Reads(base))
)]
pub struct ExpandLoadOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub mask: ValueId,
    pub pass_thru: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
