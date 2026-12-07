//! [`Preorder`]：op 与它 region 里的 op，外层在前
use alloc::vec::Vec;

use mlircontext::OpId;

use super::SsaCfg;

/// An op and the ops in its regions, each before those inside it
pub struct Preorder<'s, 'a> {
    pub(super) ssa: &'s SsaCfg<'a>,
    pub(super) stack: Vec<OpId>,
}

impl Iterator for Preorder<'_, '_> {
    type Item = OpId;

    fn next(&mut self) -> Option<OpId> {
        let o = self.stack.pop()?;
        let at = self.stack.len();
        for &r in self.ssa.regions(o) {
            for &b in self.ssa.blocks(r) {
                self.stack.extend(self.ssa.block_ops(b));
            }
        }
        self.stack[at..].reverse();
        Some(o)
    }
}
