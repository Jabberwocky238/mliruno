use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.cluster.workgroup.id.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(Pure, LLVM_Type(res))
)]
pub struct ClusterWorkgroupIdZOp {
    #[attr(dialect = "llvm.constant_range")]
    pub range: Option<Attr>,
    pub res: Ty,
}
