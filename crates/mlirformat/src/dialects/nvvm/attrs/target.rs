use alloc::string::String;

use mlircontext::Attr;

use crate::mlir;

/// NVIDIA 目标的编译选项：`#nvvm.target<chip = "sm_75">`；与缺省相同的参数不写
#[mlir::attr(
    "nvvm.target",
    format = "(`<` struct(params)^ `>`)?"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct NVVMTarget {
    /// 优化档
    #[param(default = NVVMTarget::default().O)]
    pub O: u32,
    #[param(default = NVVMTarget::default().triple)]
    pub triple: String,
    #[param(default = NVVMTarget::default().chip)]
    pub chip: String,
    #[param(default)]
    pub features: String,
    /// 目标的开关，字典
    pub flags: Option<Attr>,
    /// 要链接进来的文件，数组
    pub link: Option<Attr>,
    /// 核对各 op 要的 SM 版本
    #[param(default = NVVMTarget::default().verifyTarget)]
    pub verifyTarget: bool,
}

impl Default for NVVMTarget {
    fn default() -> Self {
        Self { O: 2, triple: String::from("nvptx64-nvidia-cuda"), chip: String::from("sm_75"), features: String::new(), flags: None, link: None, verifyTarget: true }
    }
}
