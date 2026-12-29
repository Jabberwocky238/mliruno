use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.cluster.workgroup.id.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(Pure, LLVM_Type(res))
)]
pub struct ClusterWorkgroupIdYOp {
    #[attr(dialect = "llvm.constant_range")]
    pub range: Option<Attr>,
    pub res: Ty,
}
