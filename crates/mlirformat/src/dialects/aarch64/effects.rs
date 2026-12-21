//! 手写 op 共用的访存集合（[`MemAccess`](crate::MemAccess) 的手写钩子取这里的）

use alloc::vec;
use alloc::vec::Vec;

use crate::{Access, AccessResource};

/// 调用、陷入内核：可能读写任意内存，也有外部可见的副作用
pub(super) fn call() -> Vec<Access> {
    vec![Access::read_any(AccessResource::Memory), Access::write_any(AccessResource::Memory), Access::write_any(AccessResource::Volatile)]
}

/// 读不特定位置的内存（`ldr` (literal) 读字面量池）
pub(super) fn read_any() -> Vec<Access> {
    vec![Access::read_any(AccessResource::Memory)]
}

/// 预取：读，另有不能删掉的副作用
pub(super) fn prefetch() -> Vec<Access> {
    vec![Access::read_any(AccessResource::Memory), Access::write_any(AccessResource::Volatile)]
}

/// 读易变状态（系统寄存器）
pub(super) fn volatile_read() -> Vec<Access> {
    vec![Access::read_any(AccessResource::Volatile)]
}

/// 写易变状态（系统寄存器、落地块标记）：不能删、不能挪
pub(super) fn volatile_write() -> Vec<Access> {
    vec![Access::write_any(AccessResource::Volatile)]
}
