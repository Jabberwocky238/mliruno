//! [`RegionRef`]：region：里面的块；`ssa.region(r)` / `ssa.region_mut(r)`

use mlircontext::{BlockId, OpId, RegionId};

use super::SsaCfg;

/// region 的句柄：`S` 是对 [`SsaCfg`] 的借用，`&SsaCfg` 只能查询，`&mut SsaCfg` 还能修改；读写冲突由借用检查保证
#[derive(Debug, Clone, Copy)]
pub struct RegionRef<S> {
    ssa: S,
    id: RegionId,
}

impl<S> RegionRef<S> {
    #[inline]
    pub(super) fn new(ssa: S, id: RegionId) -> Self {
        Self { ssa, id }
    }

    #[inline]
    pub fn id(&self) -> RegionId {
        self.id
    }
}

impl<'s, 'a> RegionRef<&'s SsaCfg<'a>> {
    #[inline]
    pub fn parent(self) -> Option<OpId> {
        let r = self.id;
        self.ssa.region_data(r).parent
    }

    /// The blocks of `r`, in order
    #[inline]
    pub fn blocks(self) -> &'s [BlockId] {
        let r = self.id;
        &self.ssa.region_data(r).blocks
    }

}

impl<'s, 'a> RegionRef<&'s mut SsaCfg<'a>> {
    /// 只读句柄（借用这个可变句柄）
    #[inline]
    pub fn read(&self) -> RegionRef<&SsaCfg<'a>> {
        RegionRef::new(&*self.ssa, self.id)
    }

    /// Takes away region `r`, on no op and with no block
    ///
    /// # Panics
    ///
    /// If `r` is on an op or has blocks
    #[inline]
    pub fn erase(&mut self) {
        let r = self.id;
        let d = self.ssa.region_data(r);
        assert!(d.parent.is_none() && d.blocks.is_empty(), "dropping a region on an op, or with blocks");
        self.ssa.regions.take(r);
        self.ssa.cfg_changed();
    }

    /// A new block at the end of `r`
    #[inline]
    pub fn add_block(&mut self) -> BlockId {
        let r = self.id;
        let n = self.ssa.region(r).blocks().len();
        self.ssa.region_mut(r).insert_block(n)
    }

    /// A new block, the `index`th of `r`
    #[inline]
    pub fn insert_block(&mut self, index: usize) -> BlockId {
        let r = self.id;
        let b = self.ssa.new_block(Some(r));
        self.ssa.region_data_mut(r).blocks.insert(index, b);
        self.ssa.renumber(r, index);
        b
    }

    /// Moves every block of `from` into `to`, before its `index`th (all at once: linear in the blocks moved
    /// plus the blocks of `to`)
    pub fn splice(&mut self, to: RegionId, index: usize) {
        let from = self.id;
        let blocks = core::mem::take(&mut self.ssa.region_data_mut(from).blocks);
        for &b in &blocks {
            self.ssa.block_data_mut(b).parent = Some(to);
        }
        let dest = &mut self.ssa.region_data_mut(to).blocks;
        let index = index.min(dest.len());
        dest.insert_many(index, blocks);
        self.ssa.renumber(to, index);
    }

    /// Puts the blocks of `r` in the order `order` (a permutation of them)
    ///
    /// # Panics
    ///
    /// If `order` is not a permutation of the blocks of `r`
    pub fn reorder(&mut self, order: alloc::vec::Vec<BlockId>) {
        let r = self.id;
        let blocks = &mut self.ssa.region_data_mut(r).blocks;
        assert_eq!(order.len(), blocks.len(), "reorder: not a permutation of the region's blocks");
        debug_assert!(order.iter().all(|b| blocks.contains(b)), "reorder: not a permutation of the region's blocks");
        *blocks = order.into_iter().collect();
        self.ssa.renumber(r, 0);
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;

    use crate::dialects::{arith, builtin, func};
    use crate::{Dialect, Dialects, SsaCfg};

    fn dialects() -> Dialects {
        let mut b = builtin::BuiltinDialect::default();
        b.register_op::<builtin::ModuleOp>();
        let mut f = func::FuncDialect::default();
        f.register_op::<func::FuncOp>();
        f.register_op::<func::Return>();
        let mut a = arith::ArithDialect::default();
        a.register_op::<arith::AddI>();
        let mut d = Dialects::new();
        d.add(b);
        d.add(f);
        d.add(a);
        d
    }

    const SRC: &str = "module {
  func.func @f(%arg0: i32) -> i32 {
    %0 = arith.addi %arg0, %arg0 : i32
    return %0 : i32
  }
  func.func @g() {
    return
  }
}
";

    fn parse<'a>(ctx: &'a Context, ds: &Dialects) -> SsaCfg<'a> {
        ds.parse(ctx, SRC, &crate::test_exec()).unwrap()
    }

    #[test]
    fn blocks_and_parent() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = parse(&ctx, &ds);
        let g = ssa.all_ops().filter(|&o| ssa.op(o).is::<func::FuncOp>()).last().unwrap();
        let r = ssa.op(g).region(0);
        assert_eq!(ssa.region(r).parent(), Some(g));
        assert_eq!(ssa.region(r).blocks().len(), 1);
        let b = ssa.region_mut(r).add_block();
        assert_eq!(ssa.region(r).blocks(), &[ssa.region(r).blocks()[0], b]);
        assert_eq!(ssa.block(b).index(), 1);
    }

    /// 块的序号（[`BlockRef::index`](crate::BlockRef::index)）在插块、拆块、删块、搬块、整段挪、重排之后都等于块表下标
    #[test]
    fn block_index_tracks_edits() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = parse(&ctx, &ds);
        let fs: alloc::vec::Vec<_> = ssa.all_ops().filter(|&o| ssa.op(o).is::<func::FuncOp>()).collect();
        let (r, rg) = (ssa.op(fs[0]).region(0), ssa.op(fs[1]).region(0));
        let check = |ssa: &SsaCfg<'_>| {
            for reg in [r, rg] {
                for (i, &b) in ssa.region(reg).blocks().iter().enumerate() {
                    assert_eq!(ssa.block(b).index(), i, "{b:?}");
                }
            }
        };
        let a = ssa.region_mut(r).add_block();
        let b = ssa.region_mut(r).insert_block(0);
        let c = ssa.region_mut(r).insert_block(1);
        check(&ssa);
        // 函数体原来的入口块（现在第 3 个）从加法处拆开
        let entry = ssa.region(r).blocks()[2];
        let first = ssa.block(entry).ops().next().unwrap();
        ssa.op_mut(first).split_block();
        check(&ssa);
        ssa.block_mut(a).move_to(r, 0);
        check(&ssa);
        ssa.block_mut(c).move_to(rg, 1);
        check(&ssa);
        let mut order = ssa.region(r).blocks().to_vec();
        order.reverse();
        ssa.region_mut(r).reorder(order);
        check(&ssa);
        ssa.block_mut(b).erase();
        check(&ssa);
        let tmp = ssa.create_region();
        ssa.region_mut(tmp).add_block();
        ssa.region_mut(tmp).add_block();
        ssa.region_mut(tmp).splice(r, 1);
        check(&ssa);
    }

    /// 一批块一起删：可以跨 region、互为后继，剩下的块次序不变、序号等于下标
    #[test]
    fn erase_blocks_renumbers_each_region_once() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = parse(&ctx, &ds);
        let fs: alloc::vec::Vec<_> = ssa.all_ops().filter(|&o| ssa.op(o).is::<func::FuncOp>()).collect();
        let (r, rg) = (ssa.op(fs[0]).region(0), ssa.op(fs[1]).region(0));
        let bs: alloc::vec::Vec<_> = (0..6).map(|_| ssa.region_mut(r).add_block()).collect();
        let gs: alloc::vec::Vec<_> = (0..3).map(|_| ssa.region_mut(rg).add_block()).collect();
        let (entry, g_entry) = (ssa.region(r).blocks()[0], ssa.region(rg).blocks()[0]);
        ssa.erase_blocks(&[bs[4], gs[0], bs[0], bs[3]]);
        assert_eq!(ssa.region(r).blocks(), &[entry, bs[1], bs[2], bs[5]]);
        assert_eq!(ssa.region(rg).blocks(), &[g_entry, gs[1], gs[2]]);
        for reg in [r, rg] {
            for (i, &b) in ssa.region(reg).blocks().iter().enumerate() {
                assert_eq!(ssa.block(b).index(), i, "{b:?}");
            }
        }
        ssa.erase_blocks(&[]);
        assert_eq!(ssa.region(r).blocks().len(), 4);
    }
}
