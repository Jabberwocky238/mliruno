use crate::mlir;

/// 元素类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum TruncfSrcElemTypes {
    f16 = 9,
    bf16 = 8,
}
