//! [`BlockOps`]：块里的 op，按次序
use mlircontext::OpId;

use super::SsaCfg;

/// The ops of a block, in order
pub struct BlockOps<'s, 'a> {
    pub(super) ssa: &'s SsaCfg<'a>,
    pub(super) at: Option<OpId>,
}

impl Iterator for BlockOps<'_, '_> {
    type Item = OpId;

    #[inline]
    fn next(&mut self) -> Option<OpId> {
        let o = self.at?;
        self.at = self.ssa.op_ref(o).next();
        Some(o)
    }
}
