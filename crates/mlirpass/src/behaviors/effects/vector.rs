//! vector 方言的副作用：`transfer_read` / `transfer_write` 作用在 memref 上时读 / 写，作用在张量上时没有（同上游）。

use alloc::vec::Vec;

use mlircontext::{OpId, ShapedKind};
use mlirformat::SsaCfg;
use mlirformat::dialects::vector;

use super::{Effect, Effects, EffectsTable};

pub(super) fn register(t: &mut EffectsTable) {
    t.add::<vector::TransferReadOp>().add::<vector::TransferWriteOp>();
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
