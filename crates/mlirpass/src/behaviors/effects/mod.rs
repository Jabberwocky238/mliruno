//! 行为"副作用"：op 读写、分配、释放了什么。
//!
//! 查询 [`EffectsTable::of`] 的顺序：
//! 1. 自身：trait 位 `NoMemoryEffect` 没有副作用，否则取表里登记的实现；`HasRecursiveMemoryEffects`（或实现声明了 [`Effects::RECURSIVE`]）再合并内部各 op 的副作用。
//!    登记的实现：取出具体 op 结构体，调 [`Effects::effects`]。
//!    没登记、但 op 定义里声明了访存事实（`MemAccess`，见 `crate::alias`）的：读 / 写各自的地址；volatile / 原子的访问另记一次
//!    不特定位置的读写。
//! 2. 自身既没有 `NoMemoryEffect` 也没登记、又不是递归的：`None`，调用方按最坏情况（什么都可能读写）处理。

mod affine;
mod bufferization;
mod cf;
mod gpu;
mod linalg;
mod llvm;
mod memref;
mod riscv;
mod vector;

use alloc::boxed::Box;
use alloc::vec::Vec;

use super::{Entry, Table, Typed};
use mlircontext::{Context, Op, OpId, Traits, ValueId};
use mlirformat::dialects;
use mlirformat::SsaCfg;

/// 副作用的种类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectKind {
    Read,
    Write,
    Alloc,
    Free}

/// 副作用作用的资源（MLIR `SideEffects::Resource`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Resource {
    /// 缺省的内存（MLIR `DefaultResource`）
    #[default]
    Memory,
    /// 易变的状态：每次读都可能不同（周期 / 时间 / 指令计数器等）。只读它的 op 结果没人用时可以删，
    /// 但两次读不能合并（CSE / GVN），也不能挪动出循环（LICM）
    Volatile,
    /// 自动分配域（MLIR `AutomaticAllocationScopeResource`）：栈上分配，离开所在的域自动释放
    AutomaticAllocationScope,
}

/// 一项副作用：种类、资源，以及作用在哪个值上（`None` 为资源里不特定的位置）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Effect {
    pub kind: EffectKind,
    pub on: Option<ValueId>,
    pub resource: Resource}

impl Effect {
    pub fn read(v: ValueId) -> Self {
        Self { kind: EffectKind::Read, on: Some(v), resource: Resource::Memory }
    }

    pub fn write(v: ValueId) -> Self {
        Self { kind: EffectKind::Write, on: Some(v), resource: Resource::Memory }
    }

    pub fn alloc(v: ValueId) -> Self {
        Self { kind: EffectKind::Alloc, on: Some(v), resource: Resource::Memory }
    }

    pub fn free(v: ValueId) -> Self {
        Self { kind: EffectKind::Free, on: Some(v), resource: Resource::Memory }
    }

    /// 读易变状态（见 [`Resource::Volatile`]）
    pub fn volatile_read() -> Self {
        Self { kind: EffectKind::Read, on: None, resource: Resource::Volatile }
    }

    /// 写易变状态
    pub fn volatile_write() -> Self {
        Self { kind: EffectKind::Write, on: None, resource: Resource::Volatile }
    }

    /// 只读缺省内存（可以和别的同样的读合并）
    pub fn is_memory_read(&self) -> bool {
        self.kind == EffectKind::Read && self.resource == Resource::Memory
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
pub trait Handler: Send + Sync {
    /// `op` 不是登记时的类型时返回 `false`
    fn effects(&self, ssa: &SsaCfg<'_>, op: OpId, out: &mut Vec<Effect>) -> bool;

    /// 见 [`Effects::RECURSIVE`]
    fn recursive(&self) -> bool;
}

impl<T: for<'a> Effects<'a>> Handler for Typed<T> {
    fn effects(&self, ssa: &SsaCfg<'_>, op: OpId, out: &mut Vec<Effect>) -> bool {
        let Some(t) = ssa.op(op).get::<T>() else { return false };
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
    table: Table<dyn Handler>,
    /// 声明了访存事实的 op
    accesses: crate::alias::AccessTable,
}

impl core::ops::Deref for EffectsTable {
    type Target = Table<dyn Handler>;

    fn deref(&self) -> &Table<dyn Handler> {
        &self.table
    }
}

impl core::ops::DerefMut for EffectsTable {
    fn deref_mut(&mut self) -> &mut Table<dyn Handler> {
        &mut self.table
    }
}

impl<T: for<'a> Effects<'a> + 'static> Entry<T> for dyn Handler {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

impl EffectsTable {

    /// 登记了上游方言全部实现的表
    pub fn upstream() -> Self {
        let mut t = Self::default();
        t.accesses = crate::alias::AccessTable::upstream();
        t.add::<dialects::cf::Assert>();
        t.add::<dialects::bufferization::CloneOp>().add::<dialects::bufferization::ToTensorOp>().add::<dialects::bufferization::MaterializeInDestinationOp>();
        t.add::<dialects::gpu::AllocOp>().add::<dialects::gpu::DeallocOp>().add::<dialects::gpu::MemsetOp>().add::<dialects::gpu::MemcpyOp>();
        t.add::<dialects::linalg::Abs>();
        t.add::<dialects::linalg::Add>();
        t.add::<dialects::linalg::BatchMatmul>();
        t.add::<dialects::linalg::BatchMatvec>();
        t.add::<dialects::linalg::BatchMmt4D>();
        t.add::<dialects::linalg::BatchReduceMatmul>();
        t.add::<dialects::linalg::BatchVecmat>();
        t.add::<dialects::linalg::Broadcast>();
        t.add::<dialects::linalg::Ceil>();
        t.add::<dialects::linalg::Contract>();
        t.add::<dialects::linalg::Conv1d>();
        t.add::<dialects::linalg::Conv1dNcwFcw>();
        t.add::<dialects::linalg::Conv1dNwcWcf>();
        t.add::<dialects::linalg::Conv2d>();
        t.add::<dialects::linalg::Conv2dNchwFchw>();
        t.add::<dialects::linalg::Conv2dNchwFchwQ>();
        t.add::<dialects::linalg::Conv2dNgchwFgchw>();
        t.add::<dialects::linalg::Conv2dNgchwGfchw>();
        t.add::<dialects::linalg::Conv2dNgchwGfchwQ>();
        t.add::<dialects::linalg::Conv2dNhwcFhwc>();
        t.add::<dialects::linalg::Conv2dNhwcFhwcQ>();
        t.add::<dialects::linalg::Conv2dNhwcHwcf>();
        t.add::<dialects::linalg::Conv2dNhwcHwcfQ>();
        t.add::<dialects::linalg::Conv2dNhwgcGfhwc>();
        t.add::<dialects::linalg::Conv2dNhwgcGfhwcQ>();
        t.add::<dialects::linalg::Conv3d>();
        t.add::<dialects::linalg::Conv3dNcdhwFcdhw>();
        t.add::<dialects::linalg::Conv3dNdhwcDhwcf>();
        t.add::<dialects::linalg::Conv3dNdhwcDhwcfQ>();
        t.add::<dialects::linalg::Copy>();
        t.add::<dialects::linalg::DepthwiseConv1dNcwCw>();
        t.add::<dialects::linalg::DepthwiseConv1dNwcWc>();
        t.add::<dialects::linalg::DepthwiseConv1dNwcWcm>();
        t.add::<dialects::linalg::DepthwiseConv2dNchwChw>();
        t.add::<dialects::linalg::DepthwiseConv2dNhwcHwc>();
        t.add::<dialects::linalg::DepthwiseConv2dNhwcHwcQ>();
        t.add::<dialects::linalg::DepthwiseConv2dNhwcHwcm>();
        t.add::<dialects::linalg::DepthwiseConv2dNhwcHwcmQ>();
        t.add::<dialects::linalg::DepthwiseConv3dNcdhwCdhw>();
        t.add::<dialects::linalg::DepthwiseConv3dNdhwcDhwc>();
        t.add::<dialects::linalg::DepthwiseConv3dNdhwcDhwcm>();
        t.add::<dialects::linalg::Div>();
        t.add::<dialects::linalg::Elementwise>();
        t.add::<dialects::linalg::DivUnsigned>();
        t.add::<dialects::linalg::Dot>();
        t.add::<dialects::linalg::Erf>();
        t.add::<dialects::linalg::Exp>();
        t.add::<dialects::linalg::Fill>();
        t.add::<dialects::linalg::FillRng2d>();
        t.add::<dialects::linalg::Floor>();
        t.add::<dialects::linalg::Generic>();
        t.add::<dialects::linalg::Log>();
        t.add::<dialects::linalg::Map>();
        t.add::<dialects::linalg::Matmul>();
        t.add::<dialects::linalg::Matvec>();
        t.add::<dialects::linalg::Max>();
        t.add::<dialects::linalg::Min>();
        t.add::<dialects::linalg::Mmt4D>();
        t.add::<dialects::linalg::Mul>();
        t.add::<dialects::linalg::Negf>();
        t.add::<dialects::linalg::PoolingNchwMax>();
        t.add::<dialects::linalg::PoolingNchwSum>();
        t.add::<dialects::linalg::PoolingNcwMax>();
        t.add::<dialects::linalg::PoolingNcwSum>();
        t.add::<dialects::linalg::PoolingNdhwcMax>();
        t.add::<dialects::linalg::PoolingNdhwcMin>();
        t.add::<dialects::linalg::PoolingNdhwcSum>();
        t.add::<dialects::linalg::PoolingNhwcMax>();
        t.add::<dialects::linalg::PoolingNhwcMaxUnsigned>();
        t.add::<dialects::linalg::PoolingNhwcMin>();
        t.add::<dialects::linalg::PoolingNhwcMinUnsigned>();
        t.add::<dialects::linalg::PoolingNhwcSum>();
        t.add::<dialects::linalg::PoolingNwcMax>();
        t.add::<dialects::linalg::PoolingNwcMaxUnsigned>();
        t.add::<dialects::linalg::PoolingNwcMin>();
        t.add::<dialects::linalg::PoolingNwcMinUnsigned>();
        t.add::<dialects::linalg::PoolingNwcSum>();
        t.add::<dialects::linalg::Powf>();
        t.add::<dialects::linalg::QuantizedBatchMatmul>();
        t.add::<dialects::linalg::QuantizedMatmul>();
        t.add::<dialects::linalg::Reciprocal>();
        t.add::<dialects::linalg::Reduce>();
        t.add::<dialects::linalg::Round>();
        t.add::<dialects::linalg::Rsqrt>();
        t.add::<dialects::linalg::Select>();
        t.add::<dialects::linalg::SoftmaxOp>();
        t.add::<dialects::linalg::Sqrt>();
        t.add::<dialects::linalg::Square>();
        t.add::<dialects::linalg::Sub>();
        t.add::<dialects::linalg::Tanh>();
        t.add::<dialects::linalg::Transpose>();
        t.add::<dialects::linalg::Vecmat>();
        t.add::<dialects::linalg::WinogradFilterTransformOp>();
        t.add::<dialects::linalg::WinogradInputTransformOp>();
        t.add::<dialects::linalg::WinogradOutputTransformOp>();
        t.add::<dialects::linalg::Yield>();
        t.add::<dialects::linalg::PackOp>();
        t.add::<dialects::linalg::UnPackOp>();
        t.add::<dialects::memref::AllocOp>()
            .add::<dialects::memref::AllocaOp>()
            .add::<dialects::memref::ReallocOp>()
            .add::<dialects::memref::DeallocOp>()
            .add::<dialects::memref::LoadOp>()
            .add::<dialects::memref::StoreOp>()
            .add::<dialects::memref::CopyOp>()
            .add::<dialects::memref::PrefetchOp>()
            .add::<dialects::memref::AtomicRMWOp>()
            .add::<dialects::memref::GenericAtomicRMWOp>()
            .add::<dialects::memref::ReshapeOp>();
        t.add::<dialects::vector::TransferReadOp>().add::<dialects::vector::TransferWriteOp>();
        t.add::<dialects::vector::LoadOp>().add::<dialects::vector::MaskedLoadOp>().add::<dialects::vector::GatherOp>().add::<dialects::vector::ExpandLoadOp>();
        t.add::<dialects::vector::StoreOp>().add::<dialects::vector::MaskedStoreOp>().add::<dialects::vector::ScatterOp>().add::<dialects::vector::CompressStoreOp>();
        t.add::<dialects::vector::PrintOp>();
        t.add::<dialects::affine::LoadOp>().add::<dialects::affine::VectorLoadOp>().add::<dialects::affine::StoreOp>().add::<dialects::affine::VectorStoreOp>();
        t.add::<dialects::affine::DmaStartOp>().add::<dialects::affine::DmaWaitOp>();
        t.add::<dialects::riscv::Csrrs>().add::<dialects::riscv::CsrrsRv32>();
        t.add::<dialects::llvm::AllocaOp>().add::<dialects::llvm::InlineAsmOp>().add::<dialects::llvm::NoAliasScopeDeclOp>();
        t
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
    /// 副作用已知且只有读（含易变状态的读）、或分配自己的结果
    pub fn trivially_dead(&self, ctx: &Context, ssa: &SsaCfg<'_>, op: OpId) -> bool {
        !ssa.op(op).results().iter().any(|&v| ssa.value(v).has_uses()) && self.would_be_trivially_dead(ctx, ssa, op)
    }

    /// 结果都没人用时 `op` 就可以删（MLIR 的 `wouldOpBeTriviallyDead`）：不是终结符，
    /// 副作用已知且只有读、或分配自己的结果
    pub fn would_be_trivially_dead(&self, ctx: &Context, ssa: &SsaCfg<'_>, op: OpId) -> bool {
        if ctx.has_trait(ssa.op(op).data(), Traits::IS_TERMINATOR) {
            return false;
        }
        let Some(effects) = self.of(ctx, ssa, op) else { return false };
        effects.iter().all(|e| match e.kind {
            EffectKind::Read => true,
            EffectKind::Alloc => e.on.is_some_and(|v| ssa.value(v).defining_op() == Some(op)),
            EffectKind::Write | EffectKind::Free => false})
    }

    /// 由访存事实推出的副作用；`op` 没声明时返回 `false`
    fn declared(&self, ctx: &Context, ssa: &SsaCfg<'_>, op: OpId, out: &mut Vec<Effect>) -> bool {
        let Some(acc) = self.accesses.of(ctx, ssa, op) else { return false };
        for a in &acc {
            let resource = match a.resource {
                mlirformat::AccessResource::Memory => Resource::Memory,
                mlirformat::AccessResource::Volatile => Resource::Volatile,
                mlirformat::AccessResource::AutomaticAllocationScope => Resource::AutomaticAllocationScope,
            };
            let kind = match a.kind {
                mlirformat::AccessKind::Read => EffectKind::Read,
                mlirformat::AccessKind::Write => EffectKind::Write,
                mlirformat::AccessKind::Alloc => EffectKind::Alloc,
                mlirformat::AccessKind::Free => EffectKind::Free,
            };
            out.push(Effect { kind, on: a.addr, resource });
        }
        if acc.iter().any(|a| a.ordered) {
            out.push(Effect { kind: EffectKind::Write, on: None, resource: Resource::Memory });
            out.push(Effect { kind: EffectKind::Read, on: None, resource: Resource::Memory });
        }
        true
    }

    fn collect(&self, ctx: &Context, ssa: &SsaCfg<'_>, op: OpId, out: &mut Vec<Effect>) -> bool {
        let o = ssa.op(op).data();
        // 自身的副作用：NoMemoryEffect 没有；否则取登记的实现（同上游：带递归副作用的 op 也可以有自己的，比如 linalg 读写 memref）
        let handler = self.get(o.name());
        let own = ctx.has_trait(o, Traits::NO_MEMORY_EFFECT) || handler.is_some_and(|h| h.effects(ssa, op, out)) || (handler.is_none() && self.declared(ctx, ssa, op, out));
        if ctx.has_trait(o, Traits::HAS_RECURSIVE_MEMORY_EFFECTS) || handler.is_some_and(|h| h.recursive()) {
            return ssa.op(op).regions().iter().all(|&r| ssa.region(r).blocks().iter().all(|&b| ssa.block(b).ops().all(|x| self.collect(ctx, ssa, x, out))));
        }
        own
    }
}
