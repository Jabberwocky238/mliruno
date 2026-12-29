use crate::mlir;

/// 读、写
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum ModRefInfo {
    none,
    read,
    write,
    readwrite,
}
