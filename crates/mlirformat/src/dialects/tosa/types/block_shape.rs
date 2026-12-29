use crate::mlir;

/// 块的形状（上游 `BlockShape`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum BlockShape {
    BLOCK_SHAPE_32 = 1,
}
