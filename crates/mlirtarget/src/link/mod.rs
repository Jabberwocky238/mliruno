//! 静态链接（SPEC 8.3）：[`Linker`] 把目标文件与静态库链接成静态的 ELF 可执行文件；架构差异经 [`LinkArch`] 给出。

mod aarch64;
mod arch;
mod input;
mod linker;
mod riscv;
mod script;
mod x86;

#[cfg(all(test, feature = "dialect-x86", feature = "dialect-aarch64", feature = "dialect-riscv"))]
mod test_link;

pub use arch::{LinkArch, RelocValue, TlsBlock, TlsGot};
pub use linker::Linker;
