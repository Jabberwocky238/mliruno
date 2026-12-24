//! [`OpRef`]：op：查询与修改都挂在这里。`ssa.op(id)` 得只读句柄，`ssa.op_mut(id)` 得可变句柄

use alloc::vec::Vec;
use core::ops::Range;

use mlircontext::{Attr, BlockId, Ids, Interners, Sym, Op, OpId, Operation, Part, RegionId, Str, ValueId};

use super::at::At;
use super::def::Def;
use super::links::Links;
use super::mapping::Mapping;
use super::preorder::Preorder;
use super::ssa_error::SsaError;
use super::value_use::Use;
use super::SsaCfg;

/// op 的句柄：`S` 是对 [`SsaCfg`] 的借用，`&SsaCfg` 只能查询，`&mut SsaCfg` 还能修改；读写冲突由借用检查保证
#[derive(Debug, Clone, Copy)]
pub struct OpRef<S> {
    ssa: S,
    id: OpId,
}

impl<S> OpRef<S> {
    #[inline]
    pub(super) fn new(ssa: S, id: OpId) -> Self {
        Self { ssa, id }
    }

    /// `name` is `T`'s full name, `dialect.name`
    #[inline]
    fn is_named<'a, T: Op<'a>>(name: &str) -> bool {
        name.len() == T::DIALECT.len() + 1 + T::NAME.len() && name.starts_with(T::DIALECT) && name.ends_with(T::NAME) && name.as_bytes()[T::DIALECT.len()] == b'.'
    }

    #[inline]
    pub fn id(&self) -> OpId {
        self.id
    }
}

impl<'s, 'a> OpRef<&'s SsaCfg<'a>> {
    /// 所在的 IR
    #[inline]
    pub(super) fn read_ssa(self) -> &'s SsaCfg<'a> {
        self.ssa
    }

    /// Whether `op` is here (not erased, not lent)
    #[inline]
    pub fn exists(self) -> bool {
        self.ssa.ops.get(self.id).is_some()
    }

    /// Whether `op` is lent out
    #[inline]
    pub fn is_lent(self) -> bool {
        self.ssa.lent.iter().any(|(o, _)| *o == self.id)
    }


    /// `op` 的原始状态
    #[inline]
    pub fn data(self) -> &'s Operation<'a> {
        let op = self.id;
        &self.ssa.node(op).op
    }

    /// `op` 转成结构化 op `T`；不是 `T` 则为 `None`
    #[inline]
    pub fn get<T: Op<'a>>(self) -> Option<T> {
        let op = self.id;
        T::from_op(&self.ssa.node(op).op, &self.ssa.interners).ok()
    }

    /// `op` 是否为 `T`（按完整 op 名 `T::DIALECT.T::NAME` 比对）
    #[inline]
    pub fn is<T: Op<'a>>(self) -> bool {
        let op = self.id;
        // 先比总长度：一串 `is` 逐个试时，绝大多数在这一步就排除，不比字符串
        Self::is_named::<T>(self.ssa.op(op).name())
    }

    /// 完整 op 名
    #[inline]
    pub fn name(self) -> &'s str {
        let op = self.id;
        self.ssa.node(op).op.name()
    }

    #[inline]
    pub fn operands(self) -> &'s [ValueId] {
        let op = self.id;
        self.ssa.node(op).op.operands()
    }

    #[inline]
    pub fn operand(self, i: usize) -> ValueId {
        let op = self.id;
        self.ssa.node(op).op.operands()[i]
    }

    #[inline]
    pub fn results(self) -> &'s [ValueId] {
        let op = self.id;
        self.ssa.node(op).op.results()
    }

    #[inline]
    pub fn result(self, i: usize) -> ValueId {
        let op = self.id;
        self.ssa.node(op).op.results()[i]
    }

    #[inline]
    pub fn successors(self) -> &'s [BlockId] {
        let op = self.id;
        self.ssa.node(op).op.successors()
    }

    #[inline]
    pub fn regions(self) -> &'s [RegionId] {
        let op = self.id;
        self.ssa.node(op).op.regions()
    }

    #[inline]
    pub fn region(self, i: usize) -> RegionId {
        let op = self.id;
        self.ssa.node(op).op.regions()[i]
    }

    /// `op` 的 `part` 第 `g` 组在该类平铺列表中的位置
    #[inline]
    pub fn group_range(self, part: Part, g: usize) -> Range<usize> {
        let op = self.id;
        self.ssa.node(op).op.group_range(part, g)
    }

    /// `op` 的 `part` 各分组的大小
    #[inline]
    pub fn group_sizes(self, part: Part) -> &'s [u32] {
        let op = self.id;
        self.ssa.node(op).op.group_sizes(part)
    }

    /// Operand group `g` of `op`
    #[inline]
    pub fn operand_group(self, g: usize) -> &'s [ValueId] {
        let op = self.id;
        &self.ssa.node(op).op.operands()[self.ssa.op(op).group_range(Part::Operands, g)]
    }

    #[inline]
    pub fn result_group(self, g: usize) -> &'s [ValueId] {
        let op = self.id;
        &self.ssa.node(op).op.results()[self.ssa.op(op).group_range(Part::Results, g)]
    }

    #[inline]
    pub fn successor_group(self, g: usize) -> &'s [BlockId] {
        let op = self.id;
        &self.ssa.node(op).op.successors()[self.ssa.op(op).group_range(Part::Successors, g)]
    }

    #[inline]
    pub fn region_group(self, g: usize) -> &'s [RegionId] {
        let op = self.id;
        &self.ssa.node(op).op.regions()[self.ssa.op(op).group_range(Part::Regions, g)]
    }

    /// The discardable attributes of `op`
    #[inline]
    pub fn attrs(self) -> &'s [(Sym, Attr)] {
        let op = self.id;
        self.ssa.node(op).op.attrs()
    }

    #[inline]
    pub fn loc(self) -> Option<&'s Str<'a>> {
        let op = self.id;
        self.ssa.node(op).op.loc()
    }

    /// 读入时 op 在源文本里的起点（字节偏移，同 [`crate::ParseError::offset`]）；不是读入的 op 为 `None`
    #[inline]
    pub fn source_offset(self) -> Option<usize> {
        let pos = self.ssa.node(self.id).pos;
        (pos != super::op_node::NO_POS).then_some(pos as usize)
    }

    /// The block `op` is in
    #[inline]
    pub fn parent_block(self) -> Option<BlockId> {
        let op = self.id;
        self.ssa.links(op).parent
    }

    /// The op whose region `op` is in
    #[inline]
    pub fn parent_op(self) -> Option<OpId> {
        let op = self.id;
        self.ssa.block(self.ssa.op(op).parent_block()?).parent_op()
    }

    #[inline]
    pub fn next(self) -> Option<OpId> {
        let op = self.id;
        self.ssa.links(op).next
    }

    #[inline]
    pub fn prev(self) -> Option<OpId> {
        let op = self.id;
        self.ssa.links(op).prev
    }

    /// The ops `op` is inside, nearest first
    #[inline]
    pub fn ancestors(self) -> impl Iterator<Item = OpId> + 's {
        let op = self.id;
        core::iter::successors(self.ssa.op(op).parent_op(), move |o| self.ssa.op(*o).parent_op())
    }

    /// Whether `a` comes before `b`, both in the same block
    pub fn is_before(self, b: OpId) -> bool {
        let a = self.id;
        let mut at = self.ssa.op(a).next();
        while let Some(o) = at {
            if o == b {
                return true;
            }
            at = self.ssa.op(o).next();
        }
        false
    }

    /// `op` and every op in its regions, each before those inside it
    #[inline]
    pub fn preorder(self) -> Preorder<'s, 'a> {
        let op = self.id;
        Preorder { ssa: self.ssa, stack: alloc::vec![(op, true)], inside: 1 }
    }

    /// `op` and every op in its regions, each after those inside it
    #[inline]
    pub fn postorder(self) -> Vec<OpId> {
        self.postorder_skipping(|_| false)
    }

    /// [`postorder`](Self::postorder), without going into the regions of the ops `skip` picks (they are in the list themselves)
    pub fn postorder_skipping(self, skip: impl Fn(OpId) -> bool) -> Vec<OpId> {
        // 外层在前、里面的倒着走，整个翻过来就是后序
        let (mut out, mut work) = (Vec::new(), alloc::vec![self.id]);
        while let Some(o) = work.pop() {
            out.push(o);
            if !skip(o) {
                for &b in self.ssa.op(o).regions().iter().flat_map(|&r| self.ssa.region(r).blocks()) {
                    work.extend(self.ssa.block(b).ops());
                }
            }
        }
        out.reverse();
        out
    }

    /// 所属方言：完整 op 名里 `.` 之前的部分
    #[inline]
    pub fn dialect(self) -> &'s str {
        let name = self.name();
        name.split_once('.').map_or(name, |(d, _)| d)
    }
}

impl<'s, 'a> OpRef<&'s mut SsaCfg<'a>> {
    /// 只读句柄（借用这个可变句柄）
    #[inline]
    pub fn read(&self) -> OpRef<&SsaCfg<'a>> {
        OpRef::new(&*self.ssa, self.id)
    }

    /// Puts `op`, in no block, at `at`
    ///
    /// # Panics
    ///
    /// If `op` is in a block
    pub fn insert(&mut self, at: At) {
        let op = self.id;
        assert!(self.ssa.node(op).links.parent.is_none(), "the op is in a block already");
        let (block, prev, next) = match at {
            At::Start(b) => (b, None, self.ssa.block_data(b).first),
            At::End(b) => (b, self.ssa.block_data(b).last, None),
            At::Before(o) => {
                let l = self.ssa.links(o);
                (l.parent.expect("the op is in no block"), l.prev, Some(o))
            }
            At::After(o) => {
                let l = self.ssa.links(o);
                (l.parent.expect("the op is in no block"), Some(o), l.next)
            }
        };
        self.ssa.node_mut(op).links = Links { parent: Some(block), prev, next };
        match prev {
            Some(p) => self.ssa.set_links(p, |l| l.next = Some(op)),
            None => self.ssa.block_data_mut(block).first = Some(op),
        }
        match next {
            Some(n) => self.ssa.set_links(n, |l| l.prev = Some(op)),
            None => {
                self.ssa.block_data_mut(block).last = Some(op);
                self.ssa.cfg_changed();
            }
        }
        self.ssa.block_data_mut(block).len += 1;
    }

    /// Takes `op` out of its block; it stays, to be put elsewhere or erased
    pub fn detach(&mut self) {
        let op = self.id;
        let l = self.ssa.links(op);
        let Some(block) = l.parent else { return };
        match l.prev {
            Some(p) => self.ssa.set_links(p, |x| x.next = l.next),
            None => self.ssa.block_data_mut(block).first = l.next,
        }
        match l.next {
            Some(n) => self.ssa.set_links(n, |x| x.prev = l.prev),
            None => {
                self.ssa.block_data_mut(block).last = l.prev;
                self.ssa.cfg_changed();
            }
        }
        self.ssa.block_data_mut(block).len -= 1;
        self.ssa.set_links(op, |x| *x = Links::default());
    }

    /// Moves `op` to `at`
    #[inline]
    pub fn move_to(&mut self, at: At) {
        let op = self.id;
        self.ssa.op_mut(op).detach();
        self.ssa.op_mut(op).insert(at);
    }

    /// Erases `op` and everything in its regions
    ///
    /// # Panics
    ///
    /// If a value it defines (its results, its blocks' arguments, those of the ops inside) is
    /// still used outside it, or a block of it is still a successor of an op outside it
    pub fn erase(&mut self) {
        let op = self.id;
        self.ssa.op_mut(op).detach();
        // 没有 region 的 op（多数）不必走前序、不分配
        if self.ssa.node(op).op.regions().is_empty() {
            self.ssa.drop_uses(&[op]);
            self.ssa.take_ops(&[op]);
            return;
        }
        let ops = self.ssa.op(op).preorder().collect::<Vec<_>>();
        self.ssa.drop_uses(&ops);
        self.ssa.take_ops(&ops);
    }

    /// 改 `op` 的可丢弃属性：把 op 与驻留表一起交给 `f`（用 [`Operation`] 的 `push_attr` / `set_attr` /
    /// `retain_attrs` 等，与存储无关）
    #[inline]
    pub fn edit_attrs<R>(self, f: impl FnOnce(&mut Operation<'a>, &Interners) -> R) -> R {
        let (ssa, op) = (self.ssa, self.id);
        let (n, itn) = ssa.node_mut_itn(op);
        f(&mut n.op, itn)
    }

    #[inline]
    pub fn attrs_mut(self) -> &'s mut Vec<(Sym, Attr)> {
        let (ssa, op) = (self.ssa, self.id);
        ssa.node_mut(op).op.attrs_mut()
    }

    #[inline]
    pub fn set_loc(&mut self, loc: Option<Str<'a>>) {
        let op = self.id;
        self.ssa.node_mut(op).op.set_loc(loc);
    }

    /// 记下 op 的编号（[`crate::Dialects::stamp_kinds`] 用）
    #[inline]
    pub(crate) fn set_kind(&mut self, kind: Option<u32>) {
        let op = self.id;
        self.ssa.node_mut(op).op.set_kind(kind);
    }

    /// 记下读入时 op 在源文本里的起点（字节偏移；放不进 `u32` 的不记）
    #[inline]
    pub(crate) fn set_source_offset(&mut self, offset: usize) {
        let op = self.id;
        self.ssa.node_mut(op).pos = u32::try_from(offset).ok().filter(|&p| p != super::op_node::NO_POS).unwrap_or(super::op_node::NO_POS);
    }

    /// Sets operand `i` of `op` to `v`
    pub fn set_operand(&mut self, i: usize, v: ValueId) {
        let op = self.id;
        let old = self.ssa.node(op).op.operands()[i];
        if old == v {
            return;
        }
        let u = Use { op, index: i as u32 };
        self.ssa.unuse(old, u);
        self.ssa.value_data_mut(v).uses.push(u);
        self.ssa.node_mut(op).op.operands_mut()[i] = v;
    }

    /// Replaces every operand that is `old` with `new`
    pub fn replace_operand(&mut self, old: ValueId, new: ValueId) {
        let op = self.id;
        for i in 0..self.ssa.node(op).op.operands().len() {
            if self.ssa.node(op).op.operands()[i] == old {
                self.set_operand(i, new);
            }
        }
    }

    /// Sets operand group `g` of `op` to `vs` (the group may change size)
    pub fn set_operand_group(&mut self, g: usize, vs: &[ValueId]) {
        let op = self.id;
        let range = self.ssa.op(op).group_range(Part::Operands, g);
        let all: Vec<ValueId> = self.ssa.node(op).op.operands().to_vec();
        let mut next: Vec<ValueId> = Vec::with_capacity(all.len() - range.len() + vs.len());
        next.extend_from_slice(&all[..range.start]);
        next.extend_from_slice(vs);
        next.extend_from_slice(&all[range.end..]);
        self.ssa.drop_uses_of_operands(op);
        for (i, v) in next.iter().enumerate() {
            self.ssa.value_data_mut(*v).uses.push(Use { op, index: i as u32 });
        }
        let (node, itn) = self.ssa.node_mut_itn(op);
        let n = &mut node.op;
        *n.operands_mut() = next.into_iter().collect();
        n.group_sizes_mut(Part::Operands)[g] = vs.len() as u32;
        SsaCfg::sync_operand_segments(n, itn);
    }

    /// Erases the operands of `op` at positions `idxs` (each shrinks its group); the others keep
    /// their order
    pub fn erase_operands(&mut self, idxs: &[usize]) {
        let op = self.id;
        let all: Vec<ValueId> = self.ssa.node(op).op.operands().to_vec();
        let sizes: Vec<u32> = self.ssa.node(op).op.group_sizes(Part::Operands).to_vec();
        let mut shrink = alloc::vec![0u32; sizes.len()];
        for &i in idxs {
            let mut at = 0usize;
            for (g, &n) in sizes.iter().enumerate() {
                if i < at + n as usize {
                    shrink[g] += 1;
                    break;
                }
                at += n as usize;
            }
        }
        let next: Vec<ValueId> = all.iter().enumerate().filter(|(i, _)| !idxs.contains(i)).map(|(_, &v)| v).collect();
        self.ssa.drop_uses_of_operands(op);
        for (i, v) in next.iter().enumerate() {
            self.ssa.value_data_mut(*v).uses.push(Use { op, index: i as u32 });
        }
        let (node, itn) = self.ssa.node_mut_itn(op);
        let n = &mut node.op;
        *n.operands_mut() = next.into_iter().collect();
        for (g, k) in n.group_sizes_mut(Part::Operands).iter_mut().zip(shrink) {
            *g -= k;
        }
        SsaCfg::sync_operand_segments(n, itn);
    }

    /// Erases the results of `op` at positions `idxs` (each shrinks its group); the others keep
    /// their ids and order
    ///
    /// # Panics
    ///
    /// If one of them is used
    pub fn erase_results(&mut self, idxs: &[usize]) {
        let op = self.id;
        let sizes: Vec<u32> = self.ssa.node(op).op.group_sizes(Part::Results).to_vec();
        let mut shrink = alloc::vec![0u32; sizes.len()];
        let mut sorted = idxs.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        for &i in &sorted {
            let mut at = 0usize;
            for (g, &n) in sizes.iter().enumerate() {
                if i < at + n as usize {
                    shrink[g] += 1;
                    break;
                }
                at += n as usize;
            }
        }
        for &i in sorted.iter().rev() {
            let n = &mut self.ssa.node_mut(op).op;
            let v = n.results_mut().remove(i);
            if i < n.result_types().len() {
                n.result_types_mut().remove(i);
            }
            let d = self.ssa.values.take(v).expect("a result");
            assert!(d.uses.is_empty(), "erasing a result still used");
        }
        let n = &mut self.ssa.node_mut(op).op;
        for (g, k) in n.group_sizes_mut(Part::Results).iter_mut().zip(shrink) {
            *g -= k;
        }
        let results: Vec<ValueId> = self.ssa.node(op).op.results().to_vec();
        for (k, v) in results.into_iter().enumerate() {
            self.ssa.value_data_mut(v).def = Def::Result(op, k as u32);
        }
    }

    /// Makes each result of `op` used where the matching value of `with` was, then erases `op`
    pub fn replace(&mut self, with: &[ValueId]) {
        let op = self.id;
        let results = self.ssa.node(op).op.results().to_vec();
        assert_eq!(results.len(), with.len(), "replacing an op of {} results with {} values", results.len(), with.len());
        for (r, w) in results.into_iter().zip(with) {
            self.ssa.value_mut(r).replace_all_uses(*w);
        }
        self.ssa.op_mut(op).erase();
    }

    /// Writes op struct `new` back into `op` in place (SPEC 6.3): its operands (with their uses),
    /// successors (with their predecessors), properties, attributes and result types (through
    /// [`set_value_type`](Self::set_value_type)) become `new`'s; the location stays unless `new`
    /// gives one. The op, its results and its regions keep their ids, and its kind stays.
    ///
    /// For an op of the same name only, with the same result groups and region groups; to turn
    /// it into another op, [`rewrite`](Self::rewrite) it.
    pub fn update<T: Op<'a>>(&mut self, new: &T) -> Result<(), SsaError> {
        let op = self.id;
        let mismatch = |why| Err(SsaError::Mismatch { op, why });
        let st = new.state(self.ssa.interners());
        {
            let o = &self.ssa.node(op).op;
            if !Self::is_named::<T>(o.name()) {
                return mismatch("another op: rewrite it instead");
            }
            if o.group_sizes(Part::Results) != st.result_groups.as_slice() {
                return mismatch("its results are grouped otherwise: rewrite it instead");
            }
            if o.group_sizes(Part::Regions) != st.regions.as_slice() {
                return mismatch("its regions are grouped otherwise");
            }
        }
        // operands and their uses
        self.ssa.drop_uses_of_operands(op);
        let operands: Ids<ValueId> = st.operands;
        for (i, v) in operands.iter().enumerate() {
            self.ssa.value_data_mut(*v).uses.push(Use { op, index: i as u32 });
        }
        // successors and their predecessors
        let old: Vec<BlockId> = self.ssa.node(op).op.successors().to_vec();
        for (i, b) in old.into_iter().enumerate() {
            let u = Use { op, index: i as u32 };
            let p = &mut self.ssa.block_data_mut(b).preds;
            if let Some(at) = p.iter().position(|x| *x == u) {
                p.remove(at);
            }
        }
        let successors: Ids<BlockId> = st.successors;
        for (i, b) in successors.iter().enumerate() {
            self.ssa.block_data_mut(*b).preds.push(Use { op, index: i as u32 });
        }
        let n = &mut self.ssa.node_mut(op).op;
        *n.operands_mut() = operands;
        n.set_group_sizes(Part::Operands, st.operand_groups.iter().copied());
        let cfg = !successors.is_empty() || !n.successors().is_empty();
        if cfg {
            *n.successors_mut() = successors;
        }
        n.set_group_sizes(Part::Successors, st.successor_groups.iter().copied());
        let mut props = st.props;
        props.shrink_to_fit();
        *n.props_mut() = props;
        n.set_attrs(st.attrs);
        if st.loc.is_some() {
            n.set_loc(st.loc);
        }
        // result types, in place
        let results: Vec<ValueId> = self.ssa.node(op).op.results().to_vec();
        for (v, ty) in results.into_iter().zip(st.results) {
            self.ssa.value_mut(v).set_ty(ty);
        }
        if cfg {
            self.ssa.cfg_changed();
        }
        Ok(())
    }

    /// Turns `op` into the op struct `new` describes (SPEC 6.3): a new op takes its place, the
    /// blocks of each of its regions move into the matching region of the new op, each use of its
    /// results becomes a use of the new op's matching result, and `op` is erased. The location
    /// stays unless `new` gives one. `kind` is the new op's registered number (`Dialects::kind_of`
    /// of its name), which trait lookups need; without one, the kind stays if the name does.
    /// Gives the new op.
    ///
    /// The region groups and the number of results must match; whether the result types fit is
    /// the caller's to see to.
    pub fn rewrite<T: Op<'a>>(&mut self, new: &T, kind: Option<u32>) -> Result<OpId, SsaError> {
        let op = self.id;
        let mismatch = |why| Err(SsaError::Mismatch { op, why });
        let mut st = new.state(self.ssa.interners());
        let (old_regions, old_results, kind, loc) = {
            let o = &self.ssa.node(op).op;
            if o.group_sizes(Part::Regions) != st.regions.as_slice() {
                return mismatch("its regions are grouped otherwise");
            }
            if o.results().len() != st.results.len() {
                return mismatch("it has another number of results");
            }
            let kind = kind.or_else(|| if Self::is_named::<T>(o.name()) { o.kind() } else { None });
            (o.regions().to_vec(), o.results().to_vec(), kind, o.loc().cloned())
        };
        if st.loc.is_none() {
            st.loc = loc;
        }
        if st.kind.is_none() {
            st.kind = kind;
        }
        let made = self.ssa.create(alloc::format!("{}.{}", T::DIALECT, T::NAME), st);
        self.ssa.op_mut(made).insert(At::Before(op));
        let new_regions: Vec<RegionId> = self.ssa.node(made).op.regions().to_vec();
        for (from, to) in old_regions.into_iter().zip(new_regions) {
            self.ssa.region_mut(from).splice(to, 0);
        }
        let new_results: Vec<ValueId> = self.ssa.node(made).op.results().to_vec();
        for (r, w) in old_results.into_iter().zip(new_results) {
            self.ssa.value_mut(r).replace_all_uses(w);
        }
        self.ssa.op_mut(op).erase();
        Ok(made)
    }

    /// Sets successor `i` of `op` to `b`
    pub fn set_successor(&mut self, i: usize, b: BlockId) {
        let op = self.id;
        let old = self.ssa.node(op).op.successors()[i];
        if old == b {
            return;
        }
        let u = Use { op, index: i as u32 };
        let p = &mut self.ssa.block_data_mut(old).preds;
        if let Some(at) = p.iter().position(|x| *x == u) {
            p.remove(at);
        }
        self.ssa.block_data_mut(b).preds.push(u);
        self.ssa.node_mut(op).op.successors_mut()[i] = b;
        self.ssa.cfg_changed();
    }

    /// Splits the block of `op` before it: `op` and the ops after it go to a new block, right
    /// after it in its region
    pub fn split_block(&mut self) -> BlockId {
        let op = self.id;
        let b = self.ssa.op(op).parent_block().expect("the op is in no block");
        let r = self.ssa.block(b).parent().expect("the top block cannot be split");
        let index = self.ssa.block(b).index();
        let nb = self.ssa.region_mut(r).insert_block(index + 1);
        let mut at = Some(op);
        while let Some(o) = at {
            at = self.ssa.op(o).next();
            self.ssa.op_mut(o).detach();
            self.ssa.op_mut(o).insert(At::End(nb));
        }
        nb
    }

    /// A copy of `op` and everything in its regions, in no block. Operands are mapped by `map`
    /// (those it does not map stay); what the copy makes is added to it.
    pub fn clone_op(&mut self, map: &mut Mapping) -> OpId {
        let op = self.id;
        let made = self.ssa.clone_tree(op, map);
        // a value defined after its use in the region's block order (a block that dominates
        // another comes later in the list): map it now that it is made
        let ops: Vec<OpId> = self.ssa.op(made).preorder().collect();
        for o in ops {
            let operands = self.ssa.op(o).operands().to_vec();
            for (i, v) in operands.into_iter().enumerate() {
                let m = map.value(v);
                if m != v {
                    self.ssa.op_mut(o).set_operand(i, m);
                }
            }
        }
        made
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
    fn queries_and_erase() {
        let (ctx, ds) = (Context::new(), dialects());
        let mut ssa = parse(&ctx, &ds);
        let add = ssa.all_ops().find(|&o| ssa.op(o).is::<arith::AddI>()).unwrap();
        let op = ssa.op(add);
        assert_eq!((op.name(), op.dialect()), ("arith.addi", "arith"));
        assert_eq!(op.operands().len(), 2);
        assert!(op.get::<arith::AddI>().is_some());
        let ret = op.next().unwrap();
        assert!(ssa.op(ret).is::<func::Return>());
        // 改：返回值换成参数，再删掉 addi
        let arg = ssa.op(add).operand(0);
        ssa.op_mut(ret).set_operand(0, arg);
        assert_eq!(ssa.op_mut(ret).read().operands(), &[arg]);
        ssa.op_mut(add).erase();
        assert!(!ssa.op(add).exists());
    }
}
