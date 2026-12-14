use super::*;

#[mlir::op(
    "vector.scatter",
    format = "$base `[` $offsets `]` `[` $indices `]` `,` $mask `,` $valueToStore attr-dict `:` type($base) `,` type($indices) `,` type($mask) `,` type($valueToStore) (`->` type($result)^)?",
    traits(Writes(base))
)]
pub struct ScatterOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub offsets: Vec<ValueId>,
    pub indices: ValueId,
    pub mask: ValueId,
    #[name = "valueToStore"]
    pub value_to_store: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    pub result: Vec<Type<'static>>,
}
