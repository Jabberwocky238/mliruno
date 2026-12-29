use crate::mlir;

/// 上游 `BufferOOBMode`：`#rocdl.buffer_oob_mode<any>`
#[mlir::attr(
    "rocdl.buffer_oob_mode",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum BufferOOBMode {
    any,
    relaxed,
    strict,
}
