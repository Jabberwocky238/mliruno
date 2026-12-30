use mlircontext::RegionId;
use mlirformat::mlir;

/// trait 位 `HasOnlyGraphRegion`：region 是图，值不必先定义后使用
#[mlir::op(
    "test.graph",
    format = "$region attr-dict",
    traits(HasOnlyGraphRegion, NoTerminator, SingleBlock)
)]
pub struct Graph {
    pub region: RegionId,
}
