use crate::mlir;
use crate::dialects::rocdl::BufferOOBMode;

/// 模块标志 `amdgpu.tbuffer.oob.mode`：`#rocdl.tbuffer_oob_mode_flag<strict>`
#[mlir::attr(
    "rocdl.tbuffer_oob_mode_flag",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TBufferOobModeFlag {
    #[param(word)]
    pub value: BufferOOBMode,
}
