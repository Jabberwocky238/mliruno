//! mliruno 目标输出（SPEC 第 8 节）：只做容器——节、符号、重定位、文件头；单条指令的编码由各 op 的 `MCPrint` 负责。
//!
//! - [`Object`]：与文件格式无关的目标文件模型；重定位用方言给出的 fixup 名字描述。
//! - [`ElfWriter`]：写成 ELF 目标文件；架构差异由 [`ElfArch`] 给出（[`Aarch64`]、[`X86_64`]、[`I386`]、[`Riscv`]）。
//! - [`ObjectBuilder`]：把一个模块里的函数与全局数据编码成 [`Object`]；全局数据是行为 [`GlobalData`]，按具体 op 实现。

extern crate alloc;

mod data;
mod elf;
mod error;
mod module;
mod object;

pub use data::{DataReloc, DataTable, Global, GlobalData, Init};
pub use elf::{Aarch64, ElfArch, ElfReloc, ElfWriter, I386, Riscv, X86_64};
pub use error::TargetError;
pub use module::ObjectBuilder;
pub use object::{Binding, Layout, Object, Reloc, RelocTarget, SectionId, SectionKind, SymbolId, SymbolKind};
