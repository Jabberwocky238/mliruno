//! memref 方言的副作用（同 MemRefOps.td 里操作数 / 结果上的 `MemRead` / `MemWrite` / `MemAlloc` / `MemFree`；
//! `Pure` 的 op 走 `NoMemoryEffect` 位，不在这里）

use alloc::vec::Vec;

use mlircontext::OpId;
use mlirformat::SsaCfg;
use mlirformat::dialects::memref;

use super::{Effect, Effects, EffectsTable};

pub(super) fn register(t: &mut EffectsTable) {
    t.add::<memref::AllocOp>()
        .add::<memref::AllocaOp>()
        .add::<memref::ReallocOp>()
        .add::<memref::DeallocOp>()
        .add::<memref::LoadOp>()
        .add::<memref::StoreOp>()
        .add::<memref::CopyOp>()
        .add::<memref::PrefetchOp>()
        .add::<memref::AtomicRMWOp>()
        .add::<memref::GenericAtomicRMWOp>()
        .add::<memref::ReshapeOp>();
}

impl<'a> Effects<'a> for memref::AllocOp {
    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::alloc(ssa.result(op, 0)));
    }
}

impl<'a> Effects<'a> for memref::AllocaOp {
    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::alloc(ssa.result(op, 0)));
    }
}

/// 释放源、分配结果
impl<'a> Effects<'a> for memref::ReallocOp {
    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        out.extend([Effect::free(self.source), Effect::alloc(ssa.result(op, 0))]);
    }
}

impl<'a> Effects<'a> for memref::DeallocOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::free(self.memref));
    }
}

impl<'a> Effects<'a> for memref::LoadOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::read(self.memref));
    }
}

impl<'a> Effects<'a> for memref::StoreOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::write(self.memref));
    }
}

impl<'a> Effects<'a> for memref::CopyOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.extend([Effect::read(self.source), Effect::write(self.target)]);
    }
}

/// 同 MLIR：预取地址记为写（不让它被当成死代码删掉）
impl<'a> Effects<'a> for memref::PrefetchOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::write(self.memref));
    }
}

impl<'a> Effects<'a> for memref::AtomicRMWOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.extend([Effect::read(self.memref), Effect::write(self.memref)]);
    }
}

impl<'a> Effects<'a> for memref::GenericAtomicRMWOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.extend([Effect::read(self.memref), Effect::write(self.memref)]);
    }
}

/// 读形状 memref
impl<'a> Effects<'a> for memref::ReshapeOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::read(self.shape));
    }
}
