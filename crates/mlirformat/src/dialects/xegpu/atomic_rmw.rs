use super::*;

use mlircontext::Attr;

/// Atomic read-modify-write operation on the TensorDesc.
#[mlir::op(
    "xegpu.atomic_rmw",
    format = "$kind $tensorDesc `,` $mask `,` $value attr-dict `:` qualified(type($tensorDesc)) `,` type($mask) `,` type($value) `->` type($result)",
    traits(Pure, AtomicRmw(tensor_desc, value, result))
)]
pub struct AtomicRMWOp {
    pub kind: Attr,
    #[name = "tensorDesc"]
    pub tensor_desc: ValueId,
    pub mask: ValueId,
    pub value: ValueId,
    pub layout: Option<Attr>,
    pub result: Ty,
}
