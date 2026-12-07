//! 行为注册表：键（完整 op 名，或方言名）→ 实现。每种行为一个实例，如 `EffectsTable = Table<dyn effects::Handler>`。

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{IdMap, Op, OpId};

use crate::{Entries, SsaCfg, Typed};

/// 一种行为的注册表：每个键可登记多项（按登记顺序）；按 op 查时取第一项
pub struct Table<H: ?Sized> {
    by_name: IdMap<String, Entries<H>>,
}

/// 表项类型 `H` 能为具体 op 类型 `T` 做出一项（`H` 是行为的表项 trait，`T` 实现了该行为）
pub trait Entry<T> {
    fn entry() -> Box<Self>;
}

impl<H: ?Sized> Default for Table<H> {
    fn default() -> Self {
        Self { by_name: IdMap::default() }
    }
}

impl<H: ?Sized> Table<H> {
    /// 空表
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记 op `T`（同名的旧登记被替换）
    pub fn add<T: Op<'static>>(&mut self) -> &mut Self
    where
        H: Entry<T>,
    {
        self.by_name.insert(Typed::<T>::name(), Entries::One(H::entry()));
        self
    }

    /// 在键 `key` 下追加一项
    pub fn push(&mut self, key: String, h: Box<H>) -> &mut Self {
        self.list_mut(key).push(h);
        self
    }

    /// 键 `key` 下的项（要按自己的顺序插入时用）
    pub fn list_mut(&mut self, key: String) -> &mut Vec<Box<H>> {
        self.by_name.entry(key).or_insert(Entries::Many(Vec::new())).list_mut()
    }

    /// 键 `key` 下登记过
    #[inline]
    pub fn contains(&self, key: &str) -> bool {
        self.by_name.contains_key(key)
    }

    /// 键 `key` 的第一项
    #[inline]
    pub fn get(&self, key: &str) -> Option<&H> {
        self.by_name.get(key).and_then(Entries::first)
    }

    /// 键 `key` 的全部项
    #[inline]
    pub fn all(&self, key: &str) -> &[Box<H>] {
        self.by_name.get(key).map_or(&[], Entries::all)
    }

    /// `op` 的第一项（按完整 op 名）
    #[inline]
    pub fn handler(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<&H> {
        self.get(ssa.op_ref(op).name())
    }
}
