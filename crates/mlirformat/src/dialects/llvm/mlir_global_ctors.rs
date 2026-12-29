use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.mlir.global_ctors",
    format = "`ctors` `=` $ctors `,` `priorities` `=` $priorities `,` `data` `=` $data attr-dict",
    traits(I32ArrayAttr(priorities), ArrayAttr(data), GlobalCtors(ctors, priorities, data))
)]
pub struct GlobalCtorsOp {
    pub ctors: Attr,
    pub priorities: Attr,
    pub data: Attr,
}
