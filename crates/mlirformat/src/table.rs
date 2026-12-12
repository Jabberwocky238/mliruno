//! 行为注册表：键（完整 op 名，或方言名）→ 实现。每种行为一个实例，如 `EffectsTable = Table<dyn effects::Handler>`。

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{IdMap, Op, OpId};

use crate::SsaCfg;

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
        self.get(ssa.op(op).name())
    }
}

// [`Table`] 一个键下的项：常见的只有一项时不多一层 `Vec` 间接。

/// 一个键下登记的项
enum Entries<H: ?Sized> {
    One(Box<H>),
    Many(Vec<Box<H>>),
}

impl<H: ?Sized> Entries<H> {
    /// 第一项
    #[inline]
    pub(crate) fn first(&self) -> Option<&H> {
        match self {
            Self::One(h) => Some(h),
            Self::Many(v) => v.first().map(|h| &**h),
        }
    }

    /// 全部项
    #[inline]
    pub(crate) fn all(&self) -> &[Box<H>] {
        match self {
            Self::One(h) => core::slice::from_ref(h),
            Self::Many(v) => v,
        }
    }

    /// 转成可追加的列表
    pub(crate) fn list_mut(&mut self) -> &mut Vec<Box<H>> {
        if let Self::One(_) = self {
            let Self::One(h) = core::mem::replace(self, Self::Many(Vec::new())) else { unreachable!() };
            *self = Self::Many(alloc::vec![h]);
        }
        match self {
            Self::Many(v) => v,
            Self::One(_) => unreachable!(),
        }
    }
}

// 表项适配：只记住具体 op 类型 `T`，各行为的表项 trait 为它实现。

/// 注册表里的一项：只记住具体 op 类型 `T`（不占空间）。各行为的表项 trait（`Handler` 等）分别为它实现：
/// 从 `SsaCfg` 取出 `T`，再调该行为的方法
pub struct Typed<T>(core::marker::PhantomData<fn() -> T>);

impl<T: mlircontext::Op<'static>> Typed<T> {
    /// 表项
    pub fn new() -> Self {
        Self(core::marker::PhantomData)
    }

    /// `T` 的完整 op 名（表的键），如 `arith.addi`
    pub fn name() -> alloc::string::String {
        // `concat` 的容量正好：建 op 时名字转成定长的 `Str`，不必再分配一次
        [T::DIALECT, ".", T::NAME].concat()
    }
}
