//! affine 方言的副作用（同 AffineOps.td 里操作数上的 `MemRead` / `MemWrite`，以及 dma op 的 `getEffects`）

use alloc::vec::Vec;

use mlircontext::{AffineMap, OpId};
use mlirformat::SsaCfg;
use mlirformat::dialects::affine;

use super::{Effect, Effects};

impl<'a> Effects<'a> for affine::LoadOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::read(self.memref));
    }
}

impl<'a> Effects<'a> for affine::VectorLoadOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::read(self.memref));
    }
}

impl<'a> Effects<'a> for affine::StoreOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::write(self.memref));
    }
}

impl<'a> Effects<'a> for affine::VectorStoreOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::write(self.memref));
    }
}

/// 读源、写目的、读标签（操作数：源、源下标、目的、目的下标、标签、标签下标、元素数……）
impl<'a> Effects<'a> for affine::DmaStartOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        let inputs = |m: &mlircontext::Attribute<'_>| AffineMap::try_from(m).map_or(0, |m| (m.dims + m.syms) as usize);
        let src = 0;
        let dst = src + 1 + inputs(&self.src_map);
        let tag = dst + 1 + inputs(&self.dst_map);
        if let (Some(&s), Some(&d), Some(&t)) = (self.operands.get(src), self.operands.get(dst), self.operands.get(tag)) {
            out.extend([Effect::read(s), Effect::write(d), Effect::read(t)]);
        }
    }
}

/// 读标签
impl<'a> Effects<'a> for affine::DmaWaitOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        if let Some(&t) = self.operands.first() {
            out.push(Effect::read(t));
        }
    }
}
