use crate::mlir;
use crate::dialects::rocdl::BufferOOBMode;

/// 模块标志 `amdgpu.buffer.oob.mode`：`#rocdl.buffer_oob_mode_flag<strict>`
#[mlir::attr(
    "rocdl.buffer_oob_mode_flag",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BufferOobModeFlag {
    #[param(word)]
    pub value: BufferOOBMode,
}
