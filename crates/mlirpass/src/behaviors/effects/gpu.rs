//! gpu 方言的副作用（不带 `NoMemoryEffect` 位、副作用又确定的 op）

use alloc::vec::Vec;

use mlircontext::OpId;
use mlirformat::SsaCfg;
use mlirformat::dialects::gpu;

use super::{Effect, Effects, EffectsTable};

pub(super) fn register(t: &mut EffectsTable) {
    t.add::<gpu::AllocOp>().add::<gpu::DeallocOp>().add::<gpu::MemsetOp>().add::<gpu::MemcpyOp>();
}

impl<'a> Effects<'a> for gpu::AllocOp {
    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::alloc(ssa.result(op, 0)));
    }
}

impl<'a> Effects<'a> for gpu::DeallocOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::free(self.memref));
    }
}

impl<'a> Effects<'a> for gpu::MemsetOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::write(self.dst));
    }
}

impl<'a> Effects<'a> for gpu::MemcpyOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.extend([Effect::read(self.src), Effect::write(self.dst)]);
    }
}
