use alloc::string::String;

use mlircontext::Attr;

use crate::mlir;

/// Intel GPU 目标的编译选项：`#xevm.target<chip = "bmg">`；与缺省相同的参数不写
#[mlir::attr(
    "xevm.target",
    format = "(`<` struct(params)^ `>`)?"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct XeVMTarget {
    /// 优化档
    #[param(default = XeVMTarget::default().O)]
    pub O: u32,
    #[param(default = XeVMTarget::default().triple)]
    pub triple: String,
    #[param(default = XeVMTarget::default().chip)]
    pub chip: String,
    /// 目标的开关，字典
    pub flags: Option<Attr>,
    /// 要链接进来的文件，数组
    pub linkFiles: Option<Attr>,
}

impl Default for XeVMTarget {
    fn default() -> Self {
        Self { O: 2, triple: String::from("spirv64-unknown-unknown"), chip: String::from("bmg"), flags: None, linkFiles: None }
    }
}
