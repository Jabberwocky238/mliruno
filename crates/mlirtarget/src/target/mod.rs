//! 输出类型（SPEC 8.4）：每种产物一个实现 [`Target`] 的结构体，输入在构造时给（[`Module`] 等），[`Target::emit`] 只管写。
//! ELF 目标文件是 [`ElfObject`](crate::ElfObject)，可执行文件是 [`Linker`](crate::Linker)，汇编 `.s` 是 [`AsmText`]。

mod asm_text;
mod module;
mod target;

pub use asm_text::AsmText;
pub use module::Module;
pub use target::Target;
