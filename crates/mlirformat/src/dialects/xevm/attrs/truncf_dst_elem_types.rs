use crate::mlir;

/// 元素类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum TruncfDstElemTypes {
    bf8 = 18,
    f8,
    e2m1 = 17,
}
