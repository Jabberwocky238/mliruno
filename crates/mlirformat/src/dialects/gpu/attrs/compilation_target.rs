use crate::mlir;

/// 编译出的对象的种类；不写为 `fatbin`
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum CompilationTarget {
    offload = 1,
    assembly,
    bin,
    fatbin,
}
