use mlircontext::RegionId;
use mlirformat::mlir;

/// trait 位 `AutomaticAllocationScope`：栈上分配在这里释放
#[mlir::op(
    "test.scope",
    format = "$region attr-dict",
    traits(AutomaticAllocationScope, NoTerminator, SingleBlock)
)]
pub struct Scope {
    pub region: RegionId,
}
