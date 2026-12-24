//! JIT 的入口（SPEC 8.5.1 阶段 0）：整个模块经机器码 `Target` 写进内存，再拆块装进代码缓存

use alloc::format;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;

use super::elf_module::ElfModule;
use super::{CodeCache, CodeId, CodeTier, JitFn};
use crate::{Arch, LinkArch, Memory, Target, TargetError};

/// JIT：持有代码缓存，由调用方持有（不是全局的）。模块经 [`add`](Self::add)（如 `ElfObject`）或 [`add_elf`](Self::add_elf)
/// 装入，再按名字取函数；外部符号（libc 等）由调用方给的 `resolve` 在宿主进程里找
pub struct JitEngine<A: LinkArch = Arch> {
    cache: CodeCache<A>,
    /// 已装入的模块数（给局部符号改名用）
    modules: u32,
}

impl JitEngine {
    /// 本机架构 `arch`（本 crate 的架构）的 JIT
    pub fn new(arch: impl Into<Arch>) -> Result<Self, TargetError> {
        Self::for_arch(arch.into())
    }
}

impl<A: LinkArch> JitEngine<A> {
    /// 本机架构 `arch`（可以是外部 crate 实现 [`LinkArch`] 的类型）的 JIT
    pub fn for_arch(arch: A) -> Result<Self, TargetError> {
        Ok(Self { cache: CodeCache::for_arch(arch)?, modules: 0 })
    }

    /// 把 `target`（产出 ELF 可重定位目标文件的 `Target`）写进内存再装入；返回装入的块
    pub fn add(&mut self, target: &dyn Target, exec: &MultiThreadExecutor, resolve: &dyn Fn(&str) -> Option<u64>) -> Result<Vec<CodeId>, TargetError> {
        let mut mem = Memory::new();
        target.emit(&mut mem, exec)?;
        self.add_elf("<jit>", mem.into_bytes(), resolve, exec)
    }

    /// 装入一个 ELF 可重定位目标文件（`name` 只用于报错）：代码进基线段、数据进数据区，一次装入（查符号按 `exec` 并行）
    pub fn add_elf(&mut self, name: &str, bytes: Vec<u8>, resolve: &dyn Fn(&str) -> Option<u64>, exec: &MultiThreadExecutor) -> Result<Vec<CodeId>, TargetError> {
        // 局部符号的前缀：不会和 C 符号重名
        let prefix = format!("\u{1}m{}.", self.modules);
        let m = ElfModule::parse(&prefix, name, bytes, self.cache.jit_ignored())?;
        self.modules += 1;
        let code: &[_] = if m.code.bytes.is_empty() { &[] } else { core::slice::from_ref(&m.code) };
        let data: &[_] = if m.data.bytes.is_empty() { &[] } else { core::slice::from_ref(&m.data) };
        self.cache.install_module(CodeTier::Baseline, code, data, resolve, exec)
    }

    /// 函数 `name` 的入口（借用 JIT：句柄还在时不能回收代码）
    pub fn function(&self, name: &str) -> Option<JitFn<'_>> {
        self.cache.function(name)
    }

    /// 数据对象 `name` 的地址
    pub fn object(&self, name: &str) -> Option<u64> {
        self.cache.object(name)
    }

    /// 代码缓存（失效、回收等）
    pub fn cache(&mut self) -> &mut CodeCache<A> {
        &mut self.cache
    }
}
