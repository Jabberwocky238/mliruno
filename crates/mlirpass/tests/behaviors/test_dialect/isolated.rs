use mlircontext::RegionId;
use mlirformat::mlir;

/// trait 位 `IsIsolatedFromAbove`：region 看不见外面的值
#[mlir::op(
    "test.isolated",
    format = "$region attr-dict",
    traits(IsIsolatedFromAbove, NoTerminator, SingleBlock)
)]
pub struct Isolated {
    pub region: RegionId,
}
