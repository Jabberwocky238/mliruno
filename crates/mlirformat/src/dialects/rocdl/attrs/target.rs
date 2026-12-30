use alloc::string::String;

use mlircontext::Attr;

use crate::mlir;

/// AMDGPU 目标的编译选项：`#rocdl.target<chip = "gfx900">`；与缺省相同的参数不写
#[mlir::attr(
    "rocdl.target",
    format = "(`<` struct(params)^ `>`)?"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct ROCDLTarget {
    /// 优化档
    #[param(default = ROCDLTarget::default().O)]
    pub O: u32,
    #[param(default = ROCDLTarget::default().triple)]
    pub triple: String,
    #[param(default = ROCDLTarget::default().chip)]
    pub chip: String,
    #[param(default)]
    pub features: String,
    /// ABI 版本
    #[param(default = ROCDLTarget::default().abi)]
    pub abi: String,
    /// 目标的开关，字典
    pub flags: Option<Attr>,
    /// 要链接进来的文件，数组
    pub link: Option<Attr>,
}

impl Default for ROCDLTarget {
    fn default() -> Self {
        Self { O: 2, triple: String::from("amdgcn-amd-amdhsa"), chip: String::from("gfx900"), features: String::new(), abi: String::from("600"), flags: None, link: None }
    }
}
