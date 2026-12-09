//! 输出器的 trait

use std::io::{Seek, Write};

/// 输出器：产物写到哪（[`OsFile`](crate::OsFile)、[`Memory`](crate::Memory)）。
///
/// 顺序写入，也可回头改写（seek，SPEC 8.1：先写占位的文件头，最后回头修正）；可 `dyn`，任一 [`Target`](crate::Target) 配任一输出器。
pub trait TargetEmitter: Write + Seek {}
