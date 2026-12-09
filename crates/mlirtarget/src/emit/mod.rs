//! 输出器（SPEC 8.4）：产物写到哪。[`OsFile`] 写到操作系统文件，[`Memory`] 留在进程内存（JIT 经它取产物）。

mod memory;
mod os_file;
mod target_emitter;

pub use memory::Memory;
pub use os_file::OsFile;
pub use target_emitter::TargetEmitter;
