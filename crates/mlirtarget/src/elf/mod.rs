//! ELF 输出：可重定位目标文件（`.o`）。各架构经 [`ElfArch`] 给出机器号、位宽、字节序、标志与重定位映射。

mod aarch64;
mod arch;
mod riscv;
mod writer;
mod x86;

#[cfg(test)]
mod test_elf;
#[cfg(test)]
mod test_link;
#[cfg(test)]
mod test_stream;

pub use aarch64::Aarch64;
pub use arch::{ElfArch, ElfReloc};
pub use riscv::Riscv;
pub use writer::ElfWriter;
pub(crate) use writer::write_object;
#[cfg(test)]
pub(crate) use test_link::program;
pub use x86::{I386, X86_64};
