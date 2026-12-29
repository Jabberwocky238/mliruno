use crate::mlir;

/// 上游 `FramePointerKind`：`#llvm.framePointerKind<none>`
#[mlir::attr(
    "llvm.framePointerKind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum FramePointerKind {
    none,
    #[case = "non-leaf"]
    non_leaf,
    all,
    reserved,
    #[case = "non-leaf-no-reserve"]
    non_leaf_no_reserve,
}
