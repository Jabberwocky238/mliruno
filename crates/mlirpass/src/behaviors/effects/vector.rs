//! vector 方言的副作用：`transfer_read` / `transfer_write` 作用在 memref 上时读 / 写，作用在张量上时没有（同上游）；
//! `load` / `maskedload` / `gather` / `expandload` 读基址，`store` / `maskedstore` / `scatter` / `compressstore` 写基址
//! （上游 td 里基址操作数的 `MemRead` / `MemWrite`，张量基址也算）；`print` 写不特定的内存。

use alloc::vec::Vec;

use mlircontext::{OpId, ShapedKind};
use mlirformat::SsaCfg;
use mlirformat::dialects::vector;

use super::{Effect, Effects, EffectsTable};

pub(super) fn register(t: &mut EffectsTable) {
    t.add::<vector::TransferReadOp>().add::<vector::TransferWriteOp>();
    t.add::<vector::LoadOp>().add::<vector::MaskedLoadOp>().add::<vector::GatherOp>().add::<vector::ExpandLoadOp>();
    t.add::<vector::StoreOp>().add::<vector::MaskedStoreOp>().add::<vector::ScatterOp>().add::<vector::CompressStoreOp>();
    t.add::<vector::PrintOp>();
}

fn on_memref(ssa: &SsaCfg<'_>, v: mlircontext::ValueId) -> bool {
    matches!(ssa.value_type(v).shaped(), Some(s) if s.kind == ShapedKind::MemRef)
}

impl<'a> Effects<'a> for vector::TransferReadOp {
    fn effects(&self, ssa: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        if on_memref(ssa, self.base) {
            out.push(Effect::read(self.base));
        }
    }
}

impl<'a> Effects<'a> for vector::TransferWriteOp {
    fn effects(&self, ssa: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        if on_memref(ssa, self.base) {
            out.push(Effect::write(self.base));
        }
    }
}

impl<'a> Effects<'a> for vector::LoadOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::read(self.base));
    }
}

impl<'a> Effects<'a> for vector::MaskedLoadOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::read(self.base));
    }
}

impl<'a> Effects<'a> for vector::GatherOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::read(self.base));
    }
}

impl<'a> Effects<'a> for vector::ExpandLoadOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::read(self.base));
    }
}

impl<'a> Effects<'a> for vector::StoreOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::write(self.base));
    }
}

impl<'a> Effects<'a> for vector::MaskedStoreOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::write(self.base));
    }
}

impl<'a> Effects<'a> for vector::ScatterOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::write(self.base));
    }
}

impl<'a> Effects<'a> for vector::CompressStoreOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::write(self.base));
    }
}

impl<'a> Effects<'a> for vector::PrintOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect { kind: super::EffectKind::Write, on: None });
    }
}
