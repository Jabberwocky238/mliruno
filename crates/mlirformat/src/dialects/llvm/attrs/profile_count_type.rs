use crate::mlir;

/// 执行次数的来历
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum ProfileCountType {
    real,
    synthetic,
}
