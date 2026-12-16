//! [`BlockRef`]：块：参数、前驱、里面的 op；`ssa.block(b)` / `ssa.block_mut(b)`

use alloc::vec::Vec;

use mlircontext::{BlockId, OpId, Operation, RegionId, Str, Ty, ValueId};

use super::at::At;
use super::block_ops::BlockOps;
use super::def::Def;
use super::value_use::Use;
use super::SsaCfg;

/// block 的句柄：`S` 是对 [`SsaCfg`] 的借用，`&SsaCfg` 只能查询，`&mut SsaCfg` 还能修改；读写冲突由借用检查保证
#[derive(Debug, Clone, Copy)]
pub struct BlockRef<S> {
    ssa: S,
    id: BlockId,
}

impl<S> BlockRef<S> {
    #[inline]
    pub(super) fn new(ssa: S, id: BlockId) -> Self {
        Self { ssa, id }
    }

    #[inline]
    pub fn id(&self) -> BlockId {
        self.id
    }
}

impl<'s, 'a> BlockRef<&'s SsaCfg<'a>> {
    #[inline]
    pub fn exists(self) -> bool {
        self.ssa.blocks.get(self.id).is_some()
    }

    /// The op whose region block `b` is in
    #[inline]
    pub fn parent_op(self) -> Option<OpId> {
        let b = self.id;
        self.ssa.region(self.ssa.block(b).parent()?).parent()
    }

    /// The region `b` is in (`None` for the top block)
    #[inline]
    pub fn parent(self) -> Option<RegionId> {
        let b = self.id;
        self.ssa.block_data(b).parent
    }

    #[inline]
    pub fn args(self) -> &'s [ValueId] {
        let b = self.id;
        &self.ssa.block_data(b).args
    }

    /// The uses of `b` as a successor
    #[inline]
    pub fn preds(self) -> &'s [Use] {
        let b = self.id;
        &self.ssa.block_data(b).preds
    }

    #[inline]
    pub fn first_op(self) -> Option<OpId> {
        let b = self.id;
        self.ssa.block_data(b).first
    }

    #[inline]
    pub fn last_op(self) -> Option<OpId> {
        let b = self.id;
        self.ssa.block_data(b).last
    }

    /// How many ops `b` has
    #[inline]
    pub fn len(self) -> usize {
        let b = self.id;
        self.ssa.block_data(b).len as usize
    }

    /// The ops of `b`, in order
    #[inline]
    pub fn ops(self) -> BlockOps<'s, 'a> {
        let b = self.id;
        BlockOps { ssa: self.ssa, at: self.ssa.block_data(b).first }
    }

    /// 同 [`Self::ops`]，每个 op 连同它的 [`Operation`]：每步只取一次节点（`for o in ops() { ssa.op(o).. }` 要取两次）
    #[inline]
    pub fn op_data(self) -> impl Iterator<Item = (OpId, &'s Operation<'a>)> + 's {
        let ssa = self.ssa;
        let mut at = ssa.block_data(self.id).first;
        core::iter::from_fn(move || {
            let o = at?;
            let n = ssa.node(o);
            at = n.links.next;
            Some((o, &n.op))
        })
    }

    /// 在所属 region 里是第几个块（不在 region 里为 0）；O(1)，序号由块表的各种改动就地维护
    #[inline]
    pub fn index(self) -> usize {
        self.ssa.block_data(self.id).pos as usize
    }
}

impl<'s, 'a> BlockRef<&'s mut SsaCfg<'a>> {
    /// 只读句柄（借用这个可变句柄）
    #[inline]
    pub fn read(&self) -> BlockRef<&SsaCfg<'a>> {
        BlockRef::new(&*self.ssa, self.id)
    }

    /// A new argument of `b`, its last
    #[inline]
    pub fn add_arg(&mut self, ty: Ty, loc: Option<Str<'a>>) -> ValueId {
        let b = self.id;
        let i = self.ssa.block(b).args().len();
        self.ssa.block_mut(b).insert_arg(i, ty, loc)
    }

    /// A new argument of `b`, its `i`th
    pub fn insert_arg(&mut self, i: usize, ty: Ty, loc: Option<Str<'a>>) -> ValueId {
        let b = self.id;
        let v = self.ssa.new_value(ty, Def::Arg(b, i as u32), loc);
        self.ssa.block_data_mut(b).args.insert(i, v);
        self.ssa.renumber_args(b, i + 1);
        v
    }

    /// Erases argument `i` of `b`
    ///
    /// # Panics
    ///
    /// If it is used
    pub fn erase_arg(&mut self, i: usize) {
        let b = self.id;
        let v = self.ssa.block_data_mut(b).args.remove(i);
        let d = self.ssa.values.take(v).expect("a block argument");
        assert!(d.uses.is_empty(), "erasing a block argument still used");
        self.ssa.renumber_args(b, i);
    }

    /// Makes every use of `old` as a successor a use of `new`
    pub fn replace_all_uses(&mut self, new: BlockId) {
        let old = self.id;
        let preds = self.ssa.block_data(old).preds.clone();
        for u in preds {
            self.ssa.op_mut(u.op).set_successor(u.index as usize, new);
        }
    }

    /// Moves every op of `from` to `at`, in order
    pub fn splice(&mut self, at: At) {
        let from = self.id;
        let ops: Vec<OpId> = self.ssa.block(from).ops().collect();
        let mut at = at;
        for o in ops {
            self.ssa.op_mut(o).detach();
            self.ssa.op_mut(o).insert(at);
            at = At::After(o);
        }
    }

    /// Moves block `b` (and its ops) to be the `index`th of region `r`
    pub fn move_to(&mut self, r: RegionId, index: usize) {
        let b = self.id;
        self.ssa.unlink_block(b);
        let blocks = &mut self.ssa.region_data_mut(r).blocks;
        let index = index.min(blocks.len());
        blocks.insert(index, b);
        self.ssa.block_data_mut(b).parent = Some(r);
        self.ssa.renumber(r, index);
    }

    /// Erases block `b` and its ops
    ///
    /// # Panics
    ///
    /// As [`erase`](Self::erase), and if `b` is still a successor
    pub fn erase(&mut self) {
        let b = self.id;
        let ops: Vec<OpId> = self.ssa.block(b).ops().collect();
        let mut all = Vec::new();
        for &o in &ops {
            all.extend(self.ssa.op(o).preorder());
        }
        self.ssa.drop_uses(&all);
        for o in ops.into_iter().rev() {
            self.ssa.op_mut(o).erase();
        }
        self.ssa.unlink_block(b);
        let bd = self.ssa.blocks.take(b).expect("a block");
        assert!(bd.preds.is_empty(), "erasing a block still a successor");
        for v in bd.args {
            let d = self.ssa.values.take(v).expect("a block argument");
            assert!(d.uses.is_empty(), "erasing a block argument still used");
        }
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
    fn ops_args_index() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = parse(&ctx, &ds);
        let f = ssa.all_ops().find(|&o| ssa.op(o).is::<func::FuncOp>()).unwrap();
        let entry = ssa.region(ssa.op(f).region(0)).blocks()[0];
        let b = ssa.block(entry);
        assert_eq!((b.len(), b.args().len(), b.index()), (2, 1, 0));
        assert_eq!(b.parent_op(), Some(f));
        assert_eq!(b.ops().count(), 2);
        let ty = ssa.value(ssa.block(entry).args()[0]).ty_id();
        let v = ssa.block_mut(entry).add_arg(ty, None);
        assert_eq!(ssa.block(entry).args().len(), 2);
        ssa.block_mut(entry).erase_arg(1);
        assert!(!ssa.value(v).exists());
    }
}
