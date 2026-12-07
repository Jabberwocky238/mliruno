//! [`Row`]：[`Slab`](super::slab::Slab) 里一个段的存储
use alloc::vec::Vec;

#[derive(Debug, Clone)]
pub(super) struct Row<T> {
    pub(super) seg: u32,
    pub(super) base: u32,
    pub(super) items: Vec<Option<T>>,
}
