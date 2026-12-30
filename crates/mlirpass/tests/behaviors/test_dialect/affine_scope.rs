use mlircontext::RegionId;
use mlirformat::mlir;

/// trait 位 `AffineScope`：affine 维度 / 符号在这里开始
#[mlir::op(
    "test.affine_scope",
    format = "$region attr-dict",
    traits(AffineScope, NoTerminator, SingleBlock)
)]
pub struct AffineScope {
    pub region: RegionId,
}
