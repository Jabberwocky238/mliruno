//! bufferization 方言的副作用（同 BufferizationOps.td：`clone` 读入、分配并写结果；`to_tensor` 读缓冲区；
//! `materialize_in_destination` 写 memref 目的。`dealloc` / `alloc_tensor` / `dealloc_tensor` 上游没有声明，按未知处理）

use alloc::vec::Vec;

use mlircontext::{MemRefType, OpId};
use mlirformat::SsaCfg;
use mlirformat::dialects::bufferization;

use super::{Effect, Effects};

impl<'a> Effects<'a> for bufferization::CloneOp {
    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        let r = ssa.op(op).result(0);
        out.extend([Effect::read(self.input), Effect::write(r), Effect::alloc(r)]);
    }
}

impl<'a> Effects<'a> for bufferization::ToTensorOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::read(self.buffer));
    }
}

impl<'a> Effects<'a> for bufferization::MaterializeInDestinationOp {
    fn effects(&self, ssa: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        if MemRefType::try_from(ssa.value(self.dest).ty()).is_ok() {
            out.push(Effect::write(self.dest));
        }
    }
}
