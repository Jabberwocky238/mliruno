use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.mlir.global_dtors",
    format = "`dtors` `=` $dtors `,` `priorities` `=` $priorities `,` `data` `=` $data attr-dict",
    traits(I32ArrayAttr(priorities), ArrayAttr(data), GlobalDtors(dtors, priorities, data))
)]
pub struct GlobalDtorsOp {
    pub dtors: Attr,
    pub priorities: Attr,
    pub data: Attr,
}
