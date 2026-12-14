//! cf 方言的副作用：`assert` 写不特定的内存（同上游 `AssertOp::getEffects`）。

use alloc::vec::Vec;

use mlircontext::OpId;
use mlirformat::SsaCfg;
use mlirformat::dialects::cf;

use super::{Effect, EffectKind, Effects, Resource};

impl<'a> Effects<'a> for cf::Assert {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect { kind: EffectKind::Write, on: None, resource: Resource::Memory });
    }
}
