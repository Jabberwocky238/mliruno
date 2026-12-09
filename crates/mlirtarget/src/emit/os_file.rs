//! 写到操作系统文件的输出器

use std::fs::File;
use std::io::{self, BufWriter, Seek, SeekFrom, Write};
use std::path::Path;

use super::TargetEmitter;

/// 写到操作系统文件（命令行工具与 rustc 后端写出的产物）；内部带缓冲，[`Target`](crate::Target) 写完时冲刷
#[derive(Debug)]
pub struct OsFile {
    file: BufWriter<File>,
}

impl OsFile {
    /// 新建（已有则截断）文件 `path`
    pub fn create(path: impl AsRef<Path>) -> io::Result<Self> {
        Ok(Self { file: BufWriter::new(File::create(path)?) })
    }
}

impl Write for OsFile {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.file.write(buf)
    }

    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        self.file.write_all(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

impl Seek for OsFile {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.file.seek(pos)
    }
}

impl TargetEmitter for OsFile {}
