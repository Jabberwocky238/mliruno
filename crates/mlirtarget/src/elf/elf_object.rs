//! ELF 目标文件（`.o`）这种输出类型

use mlirformat::Exec;

use super::ElfWriter;
use crate::{Module, ObjectBuilder, Target, TargetEmitter, TargetError};

/// ELF 目标文件（`.o`）：`builder` 把模块的函数与全局数据编码，`writer` 按架构流式写出（函数由 `exec` 并行编码，
/// 编好一个按顺序写进 `.text`，见 [`ElfWriter`]）
pub struct ElfObject<'i, 'a> {
    writer: ElfWriter,
    builder: &'i ObjectBuilder,
    module: Module<'i, 'a>,
}

impl<'i, 'a> ElfObject<'i, 'a> {
    pub fn new(writer: ElfWriter, builder: &'i ObjectBuilder, module: Module<'i, 'a>) -> Self {
        Self { writer, builder, module }
    }
}

impl Target for ElfObject<'_, '_> {
    fn emit(&self, out: &mut dyn TargetEmitter, exec: &dyn Exec) -> Result<(), TargetError> {
        self.writer.write_module(self.builder, exec, self.module, out)
    }
}
