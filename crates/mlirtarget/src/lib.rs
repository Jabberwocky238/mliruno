//! mliruno 目标输出（SPEC 第 8 节）：只做容器——节、符号、重定位、文件头；单条指令的编码由各 op 的 `MCPrint` 负责。
//!
//! - [`Object`]：与文件格式无关的目标文件模型；重定位用方言给出的 fixup 名字描述。
//! - [`ElfWriter`]：写成 ELF 目标文件；架构差异由 [`ElfArch`] 给出（[`Aarch64`]、[`X86_64`]、[`I386`]、[`Riscv`]）。
//! - [`object_from_module`]：把一个模块里的函数编码成 [`Object`]。

extern crate alloc;

mod elf;
mod error;
mod module;
mod object;

pub use elf::{Aarch64, ElfArch, ElfReloc, ElfWriter, I386, Riscv, X86_64};
pub use error::TargetError;
pub use module::object_from_module;
pub use object::{Binding, Object, Reloc, RelocTarget, SectionId, SectionKind, SymbolId, SymbolKind};
