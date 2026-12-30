use mlircontext::RegionId;
use mlirformat::mlir;

/// trait 位 `RecursivelySpeculatableImplTrait`：region 里的 op 都可推测时可推测
#[mlir::op(
    "test.recursive",
    format = "$region attr-dict",
    traits(HasRecursiveMemoryEffects, NoTerminator, RecursivelySpeculatableImplTrait, SingleBlock)
)]
pub struct Recursive {
    pub region: RegionId,
}
