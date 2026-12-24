//! [`Preorder`]：op 与它 region 里的 op，外层在前
use alloc::vec::Vec;

use mlircontext::OpId;

use super::SsaCfg;

/// An op and the ops in its regions, each before those inside it
pub struct Preorder<'s, 'a> {
    pub(super) ssa: &'s SsaCfg<'a>,
    /// 待访问的 op，带"它有没有 region"（压栈时沿块里的链接走到它，顺手看了节点）：没有 region 的出栈时不必再取一次节点
    pub(super) stack: Vec<(OpId, bool)>,
    /// 刚给出的 op 里面的 op 从栈的这里开始放
    pub(super) inside: usize,
}

impl Preorder<'_, '_> {
    /// Does not go into the regions of the op just returned. Call it before the next `next`
    #[inline]
    pub fn skip_regions(&mut self) {
        self.stack.truncate(self.inside);
    }
}

impl Iterator for Preorder<'_, '_> {
    type Item = OpId;

    fn next(&mut self) -> Option<OpId> {
        let (o, nested) = self.stack.pop()?;
        self.inside = self.stack.len();
        if !nested {
            return Some(o);
        }
        for &r in self.ssa.op(o).regions() {
            for &b in self.ssa.region(r).blocks() {
                // 沿链接走一遍：取到的节点同时给出下一个 op 与它有没有 region（每个 op 只取一次节点）
                let mut x = self.ssa.block_data(b).first;
                while let Some(y) = x {
                    let n = self.ssa.node(y);
                    self.stack.push((y, !n.op.regions().is_empty()));
                    x = n.links.next;
                }
            }
        }
        self.stack[self.inside..].reverse();
        Some(o)
    }
}
