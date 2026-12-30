use mlircontext::RegionId;
use mlirformat::mlir;

/// 执行一次的单块 region（行为"可提升的 region"由测试登记）
#[mlir::op(
    "test.exec",
    format = "$region attr-dict",
    traits(NoTerminator, SingleBlock)
)]
pub struct Exec {
    pub region: RegionId,
}
