use mlircontext::RegionId;
use mlirformat::mlir;

/// 可以有多个块的 region（没有 `SingleBlock`）
#[mlir::op(
    "test.multi",
    format = "$region attr-dict"
)]
pub struct Multi {
    pub region: RegionId,
}
