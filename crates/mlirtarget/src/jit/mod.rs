//! JIT（SPEC 8.5）：JIT 的所有事情都在这个文件夹里。入口 [`JitEngine`]（阶段 0：整模块经 ELF 写进内存再装入）；
//! 代码缓存（8.5.2）：可执行内存的分配、装入、失效与回收。

mod code_block;
mod code_cache;
mod code_id;
mod code_reloc;
mod code_state;
mod code_tier;
mod dependency;
mod elf_module;
mod exec_memory;
mod exit;
mod exit_value;
mod freed;
mod host;
mod jit_engine;
mod jit_fn;
mod names;
mod segment;
mod symbols;

// 测试要真的执行装进去的 aarch64 代码
#[cfg(all(test, target_arch = "aarch64", feature = "dialect-aarch64"))]
mod test_jit_engine;

pub use code_block::CodeBlock;
pub use code_cache::CodeCache;
pub use code_id::CodeId;
pub use code_reloc::CodeReloc;
pub use code_state::CodeState;
pub use code_tier::CodeTier;
pub use dependency::{Dependency, DependsOn};
pub use exit::Exit;
pub use exit_value::{ExitType, ExitValue};
pub use freed::Freed;
pub use jit_engine::JitEngine;
pub use jit_fn::JitFn;
