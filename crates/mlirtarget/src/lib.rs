//! mliruno 目标输出（SPEC 第 8 节）：只做容器——节、符号、重定位、文件头；单条指令的编码由各 op 的 `MCPrint` 负责。
//!
//! - [`Object`]：与文件格式无关的目标文件模型；重定位用方言给出的 fixup 名字描述。
//! - [`ElfWriter`]：写成 ELF 目标文件；架构差异由 [`ElfArch`] 给出（[`Aarch64`]、[`X86_64`]、[`I386`]、[`Riscv`]）。
//! - [`Linker`]：静态链接成 ELF 可执行文件；架构差异由 [`LinkArch`] 给出。
//! - [`ObjectBuilder`]：把一个模块里的函数与全局数据编码成 [`Object`]；全局数据是行为 [`GlobalData`]，按具体 op 实现。
//! - 输出拆成两个正交的 trait（SPEC 8.4）：[`Target`] 是输出什么（[`ElfObject`]、[`Linker`]、[`AsmText`]），
//!   [`TargetEmitter`] 是输出到哪（[`OsFile`]、[`Memory`]）；模块的输入是 [`Module`]。

// 一个架构方言都没开时，认 invoke / 调用帧信息的几处没有可认的 op
#![cfg_attr(not(any(feature = "dialect-x86", feature = "dialect-aarch64", feature = "dialect-riscv")), allow(dead_code, unused_variables))]

extern crate alloc;

mod data;
mod elf;
mod emit;
mod error;
mod jit;
mod link;
mod object_builder;
mod object;
mod target;
mod unwind;

pub use data::{DataReloc, DataTable, Global, GlobalData, Init};
pub use elf::{Aarch64, Arch, ElfArch, ElfFile, ElfObject, ElfHeader, ElfRel, ElfReloc, ElfSection, ElfSegment, ElfSymbol, ElfWriter, I386, Riscv, X86_64, reloc_name};
pub use emit::{Memory, OsFile, TargetEmitter};
pub use error::TargetError;
pub use jit::{CodeBlock, CodeCache, CodeId, CodeReloc, CodeState, CodeTier, Dependency, DependsOn, Exit, ExitType, ExitValue, Freed, JitEngine, JitFn};
pub use link::{LinkArch, Linker, RelocValue, TlsBlock, TlsGot};
pub use object_builder::ObjectBuilder;
pub use object::{Binding, CallFrame, Layout, Object, Reloc, RelocTarget, SectionId, SectionKind, SymbolId, SymbolKind};
pub use target::{AsmText, Module, Target};

/// 测试统一用多线程执行器，线程数取全局默认（工作区 .cargo/config.toml 的 FUNCTABLE_THREADS）
#[cfg(test)]
fn test_exec() -> functable::MultiThreadExecutor {
    functable::MultiThreadExecutor::default()
}

/// 只用调用线程的执行器
#[cfg(test)]
fn one_thread() -> functable::MultiThreadExecutor {
    functable::MultiThreadExecutor::from(core::num::NonZeroUsize::MIN)
}
