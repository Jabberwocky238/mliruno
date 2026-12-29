use crate::mlir;

/// 元素类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum ElemType {
    bf16 = 8,
    f16,
    s8,
    u8,
    s4,
    u4,
    tf32,
    f32,
    s32,
    e2m1,
    bf8,
    f8,
}
