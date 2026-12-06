use super::*;

#[mlir::op(
    "vector.store",
    format = "$valueToStore `,` $base `[` $indices `]` attr-dict `:` type($base) `,` type($valueToStore)"
)]
pub struct StoreOp {
    #[name = "valueToStore"]
    pub value_to_store: ValueId,
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[attr(default = "false", optional)]
    pub nontemporal: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
}
