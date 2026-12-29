use crate::mlir;

/// 指针可解引用的字节数
#[mlir::attr(
    "llvm.dereferenceable",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct Dereferenceable {
    pub bytes: u64,
    #[param(default)]
    pub mayBeNull: bool,
}
