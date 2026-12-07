//! 行为"副作用"：op 读写、分配、释放了什么。
//!
//! 查询 [`EffectsTable::of`] 的顺序：
//! 1. 自身：trait 位 `NoMemoryEffect` 没有副作用，否则取表里登记的实现；`HasRecursiveMemoryEffects`（或实现声明了 [`Effects::RECURSIVE`]）再合并内部各 op 的副作用。
//!    登记的实现：取出具体 op 结构体，调 [`Effects::effects`]。
//! 2. 自身既没有 `NoMemoryEffect` 也没登记、又不是递归的：`None`，调用方按最坏情况（什么都可能读写）处理。

mod gpu;
mod linalg;
mod memref;
mod vector;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::{Context, IdMap, Op, OpId, Traits, ValueId};
use mlirformat::SsaCfg;

/// 副作用的种类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectKind {
    Read,
    Write,
    Alloc,
    Free,
}

/// 一项副作用：种类，以及作用在哪个值上（`None` 为不特定的内存）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Effect {
    pub kind: EffectKind,
    pub on: Option<ValueId>,
}

impl Effect {
    pub fn read(v: ValueId) -> Self {
        Self { kind: EffectKind::Read, on: Some(v) }
    }

    pub fn write(v: ValueId) -> Self {
        Self { kind: EffectKind::Write, on: Some(v) }
    }

    pub fn alloc(v: ValueId) -> Self {
        Self { kind: EffectKind::Alloc, on: Some(v) }
    }

    pub fn free(v: ValueId) -> Self {
        Self { kind: EffectKind::Free, on: Some(v) }
    }
}

/// 行为"副作用"：按具体 op 实现
pub trait Effects<'a>: Op<'a> {
    /// 内部 op 的副作用也算自己的（同 trait 位 `HasRecursiveMemoryEffects`；op 宏没给这个 trait 位的 op 在这里声明，
    /// 比如 linalg 的结构化 op）
    const RECURSIVE: bool = false;

    /// 把 `self`（位于 `op`）的副作用追加进 `out`
    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>);
}

/// 表里的一项：知道具体类型 `T`，取出结构体后调 `T::effects`
trait Handler: Send + Sync {
    /// `op` 不是登记时的类型时返回 `false`
    fn effects(&self, ssa: &SsaCfg<'_>, op: OpId, out: &mut Vec<Effect>) -> bool;

    /// 见 [`Effects::RECURSIVE`]
    fn recursive(&self) -> bool;
}

struct Typed<T>(PhantomData<fn() -> T>);

impl<T: for<'a> Effects<'a>> Handler for Typed<T> {
    fn effects(&self, ssa: &SsaCfg<'_>, op: OpId, out: &mut Vec<Effect>) -> bool {
        let Some(t) = ssa.get::<T>(op) else { return false };
        t.effects(ssa, op, out);
        true
    }

    fn recursive(&self) -> bool {
        <T as Effects<'static>>::RECURSIVE
    }
}

/// "副作用"的注册表：完整 op 名 → 实现。由用到它的 pass 保存。
#[derive(Default)]
pub struct EffectsTable {
    by_name: IdMap<String, Box<dyn Handler>>,
}

impl EffectsTable {
    /// 空表
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记了上游方言全部实现的表
    pub fn upstream() -> Self {
        let mut t = Self::new();
        gpu::register(&mut t);
        linalg::register(&mut t);
        memref::register(&mut t);
        vector::register(&mut t);
        t
    }

    /// 登记 `T`（同名的旧登记被替换）
    pub fn add<T: for<'a> Effects<'a> + 'static>(&mut self) -> &mut Self {
        let name = alloc::format!("{}.{}", <T as Op<'static>>::DIALECT, <T as Op<'static>>::NAME);
        self.by_name.insert(name, Box::new(Typed::<T>(PhantomData)));
        self
    }

    /// `op` 的全部副作用（含内部的 op，若有 `HasRecursiveMemoryEffects`）；不知道时返回 `None`
    pub fn of(&self, ctx: &Context, ssa: &SsaCfg<'_>, op: OpId) -> Option<Vec<Effect>> {
        let mut out = Vec::new();
        self.collect(ctx, ssa, op, &mut out).then_some(out)
    }

    /// `op`（连同内部的 op）没有任何副作用
    pub fn is_free(&self, ctx: &Context, ssa: &SsaCfg<'_>, op: OpId) -> bool {
        self.of(ctx, ssa, op).is_some_and(|e| e.is_empty())
    }

    /// `op` 删掉也不影响程序（MLIR 的 `isOpTriviallyDead`）：不是终结符、结果都没人用，
    /// 副作用已知且只有读、或分配自己的结果
    pub fn trivially_dead(&self, ctx: &Context, ssa: &SsaCfg<'_>, op: OpId) -> bool {
        !ssa.results(op).iter().any(|&v| ssa.has_uses(v)) && self.would_be_trivially_dead(ctx, ssa, op)
    }

    /// 结果都没人用时 `op` 就可以删（MLIR 的 `wouldOpBeTriviallyDead`）：不是终结符，
    /// 副作用已知且只有读、或分配自己的结果
    pub fn would_be_trivially_dead(&self, ctx: &Context, ssa: &SsaCfg<'_>, op: OpId) -> bool {
        if ctx.has_trait(ssa.op(op), Traits::IS_TERMINATOR) {
            return false;
        }
        let Some(effects) = self.of(ctx, ssa, op) else { return false };
        effects.iter().all(|e| match e.kind {
            EffectKind::Read => true,
            EffectKind::Alloc => e.on.is_some_and(|v| ssa.defining_op(v) == Some(op)),
            EffectKind::Write | EffectKind::Free => false,
        })
    }

    fn collect(&self, ctx: &Context, ssa: &SsaCfg<'_>, op: OpId, out: &mut Vec<Effect>) -> bool {
        let o = ssa.op(op);
        // 自身的副作用：NoMemoryEffect 没有；否则取登记的实现（同上游：带递归副作用的 op 也可以有自己的，比如 linalg 读写 memref）
        let handler = self.by_name.get(&**o.name());
        let own = ctx.has_trait(o, Traits::NO_MEMORY_EFFECT) || handler.is_some_and(|h| h.effects(ssa, op, out));
        if ctx.has_trait(o, Traits::HAS_RECURSIVE_MEMORY_EFFECTS) || handler.is_some_and(|h| h.recursive()) {
            return ssa.regions(op).iter().all(|&r| ssa.blocks(r).iter().all(|&b| ssa.block_ops(b).all(|x| self.collect(ctx, ssa, x, out))));
        }
        own
    }
}
