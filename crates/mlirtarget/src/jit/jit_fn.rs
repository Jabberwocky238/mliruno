//! 可调用的函数句柄

use core::marker::PhantomData;

use super::CodeCache;

/// 缓存里一个函数的入口（它的入口桩；函数换了版本，桩不变）。借用缓存：句柄还在时不能 `retire` / `collect`，
/// 借用检查保证不会调到已释放的代码（SPEC 8.5.2 阶段 1）
#[derive(Debug, Clone, Copy)]
pub struct JitFn<'c> {
    addr: u64,
    cache: PhantomData<&'c CodeCache>,
}

impl JitFn<'_> {
    pub(super) fn new(addr: u64) -> Self {
        Self { addr, cache: PhantomData }
    }

    /// 入口地址：按宿主调用约定调它由调用方负责
    pub fn addr(&self) -> u64 {
        self.addr
    }
}
