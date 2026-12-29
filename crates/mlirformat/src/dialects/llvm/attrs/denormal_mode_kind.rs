use crate::mlir;

/// 非规格化数怎么处理
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum DenormalModeKind {
    ieee,
    preservesign,
    positivezero,
    dynamic,
    invalid = -1,
}
