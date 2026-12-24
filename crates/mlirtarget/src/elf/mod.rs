//! ELF：写出可重定位目标文件（`.o`），读入任意 ELF 文件（[`ElfFile`]）。各架构经 [`ElfArch`] 给出机器号、位宽、字节序、标志与重定位映射。

mod aarch64;
mod arch;
mod elf_object;
mod reader;
mod readelf;
mod reloc_names;
mod riscv;
mod writer;
mod x86;

#[cfg(all(test, feature = "dialect-x86", feature = "dialect-aarch64", feature = "dialect-riscv"))]
mod test_elf;
#[cfg(all(test, feature = "dialect-x86", feature = "dialect-aarch64", feature = "dialect-riscv"))]
mod test_link;
#[cfg(all(test, feature = "dialect-x86", feature = "dialect-aarch64", feature = "dialect-riscv"))]
mod test_stream;

pub use aarch64::Aarch64;
pub use arch::{Arch, ElfArch, ElfReloc};
pub use elf_object::ElfObject;
pub use reader::{ElfFile, ElfHeader, ElfRel, ElfSection, ElfSegment, ElfSymbol};
pub(crate) use reader::{
    SHF_ALLOC, SHF_TLS, SHN_ABS, SHN_COMMON, SHT_NOBITS, SHT_REL, SHT_RELA, STB_GLOBAL, STB_LOCAL, STB_WEAK, STT_SECTION, STT_TLS,
};
pub use reloc_names::reloc_name;
pub use riscv::Riscv;
pub use writer::ElfWriter;
pub(crate) use writer::write_object;
#[cfg(all(test, feature = "dialect-x86", feature = "dialect-aarch64", feature = "dialect-riscv"))]
pub(crate) use test_link::program;
pub use x86::{I386, X86_64};
