//! ELF 目标文件（`.o`）这种输出类型

use functable::MultiThreadExecutor;
use super::{ElfArch, ElfWriter};
use crate::{Arch, Module, ObjectBuilder, Target, TargetEmitter, TargetError};

/// ELF 目标文件（`.o`）：`builder` 把模块的函数与全局数据编码，`writer` 按架构流式写出（函数由 `exec` 并行编码，
/// 编好一个按顺序写进 `.text`，见 [`ElfWriter`]）
pub struct ElfObject<'i, 'a, A: ElfArch = Arch> {
    writer: ElfWriter<A>,
    builder: &'i ObjectBuilder,
    module: Module<'i, 'a>,
}

impl<'i, 'a, A: ElfArch> ElfObject<'i, 'a, A> {
    pub fn new(writer: ElfWriter<A>, builder: &'i ObjectBuilder, module: Module<'i, 'a>) -> Self {
        Self { writer, builder, module }
    }
}

impl<A: ElfArch> Target for ElfObject<'_, '_, A> {
    fn emit(&self, out: &mut dyn TargetEmitter, exec: &MultiThreadExecutor) -> Result<(), TargetError> {
        self.writer.write_module(self.builder, exec, self.module, out)
    }
}
