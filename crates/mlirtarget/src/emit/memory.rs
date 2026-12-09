//! 写到进程内存的输出器

use std::io::{self, Cursor, Seek, SeekFrom, Write};

use super::TargetEmitter;

/// 写到进程内存：产物留在内存里供调用方取用（JIT 经它拿到产物，不落盘；链接器把 [`Object`](crate::Object) 转成输入时也用）
#[derive(Debug, Default)]
pub struct Memory {
    buf: Cursor<Vec<u8>>,
}

impl Memory {
    pub fn new() -> Self {
        Self::default()
    }

    /// 已写出的产物
    pub fn bytes(&self) -> &[u8] {
        self.buf.get_ref()
    }

    /// 取走产物
    pub fn into_bytes(self) -> Vec<u8> {
        self.buf.into_inner()
    }
}

impl Write for Memory {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.buf.write(buf)
    }

    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        self.buf.write_all(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Seek for Memory {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.buf.seek(pos)
    }
}

impl TargetEmitter for Memory {}
