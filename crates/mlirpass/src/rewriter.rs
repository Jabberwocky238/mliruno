//! [`Rewriter`]：改 IR 的唯一途径。包着 SSA，建 op 时按 [`Dialects`] 填好编号，并把每处改动告诉监听者 [`Listen`]。
//!
//! 这是最底层，不知道有行为表、分析：它们由监听者带着（规则用的见 `behaviors`，pass 用的见 `analysis`）。

use alloc::string::String;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{At, Attr, BlockId, Context, ControlFlowGraph, DominatorTree, Lend, Loan, Mapping, Op, OpId, Operation, RegionId, Slot, StaticSingleAssignment, Sym, Ty, Use, ValueId};
use mlirformat::Dialects;

/// 一处改动：规则驱动据此决定哪些 op 要再看一遍
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// 新建（已插入）的 op
    Inserted(OpId),
    /// 原地改过的 op（操作数、属性等）
    Modified(OpId),
    /// 删掉的 op（连同 region 里的 op）；`revisit`：删之前，操作数剩余使用不超过两个的定义 op
    Erased { ops: Vec<OpId>, revisit: Vec<OpId> },
}

/// 听 [`Rewriter`] 的每一处改动
pub trait Listen {
    /// 要不要听：为假时 [`Rewriter`] 连改动涉及哪些 op 都不收集
    const ACTIVE: bool;

    /// 有一处改动
    fn change(&mut self, c: Change);

    /// `old` 的使用全部改成 `new`
    fn replaced(&mut self, _old: ValueId, _new: ValueId) {}
}

/// 改 IR 的唯一途径，`L` 是改动的监听者
pub struct Rewriter<'s, 'a, L> {
    ssa: &'s mut StaticSingleAssignment<'a>,
    /// `ssa` 的 `Context`：单独借着，取了它再改 IR 不冲突
    ctx: &'s Context,
    dialects: &'s Dialects,
    listen: L,
}

impl<'s, 'a, L> Rewriter<'s, 'a, L> {
    /// `ctx` 是 `ssa` 的 `Context`
    pub(crate) fn new(ssa: &'s mut StaticSingleAssignment<'a>, ctx: &'s Context, dialects: &'s Dialects, listen: L) -> Self {
        assert!(ctx.same(ssa.ctx()), "IR 不是由这个 Context 建的");
        Self { ssa, ctx, dialects, listen }
    }

    /// 同一份 IR，换一个监听者
    pub(crate) fn relisten<M>(&mut self, listen: M) -> Rewriter<'_, 'a, M> {
        Rewriter { ssa: self.ssa, ctx: self.ctx, dialects: self.dialects, listen }
    }

    /// 监听者
    pub(crate) fn listener(&self) -> &L {
        &self.listen
    }

    /// 监听者
    pub(crate) fn listener_mut(&mut self) -> &mut L {
        &mut self.listen
    }

    /// 改完了，取回监听者
    pub(crate) fn into_listener(self) -> L {
        self.listen
    }

    /// 读 IR
    pub fn ssa(&self) -> &StaticSingleAssignment<'a> {
        self.ssa
    }

    pub fn ctx(&self) -> &'s Context {
        self.ctx
    }

    /// 方言注册表（副作用等按 op 查的事实经它取）
    pub fn dialects(&self) -> &'s Dialects {
        self.dialects
    }

    /// 值的类型的结构：经 `Context` 的驻留表借出，不占着 IR，改过 IR 之后照样能用。比较类型用句柄（`ty_id`）
    pub fn ty_of(&self, v: ValueId) -> Ty {
        self.ssa.value(v).ty()
    }

    /// region `r` 的支配树：存在图里，控制流变了才重建。树在时不能改 IR，经它的 `ir()` 照常读；要用的先查好，再改
    pub fn dominators(&mut self, r: RegionId) -> DominatorTree<&mut StaticSingleAssignment<'a>> {
        self.ssa.dominators(r)
    }

    /// 取可写的 IR：所有改动都从这里过
    fn edit(&mut self) -> &mut StaticSingleAssignment<'a> {
        self.ssa
    }
}

/// 建 op、改 op
impl<L: Listen> Rewriter<'_, '_, L> {
    /// 告诉监听者
    pub(crate) fn note(&mut self, c: Change) {
        if L::ACTIVE {
            self.listen.change(c);
        }
    }

    /// 在 `before` 之前新建单结果 op `t`，返回它的结果
    pub fn create_value<T: Op>(&mut self, t: &T, before: OpId) -> ValueId {
        self.new_value(t, At::Before(before))
    }

    /// 在 `at` 处新建单结果 op `t`，返回它的结果
    pub fn new_value<T: Op>(&mut self, t: &T, at: At) -> ValueId {
        let n = self.create_at(t, at);
        self.ssa.op(n).results()[0]
    }

    /// 在 `root` 之前新建单结果 op `t`，用它的结果替换 `root`；总是返回 `true`（规则里可以直接 `return`）
    pub fn replace_with<T: Op>(&mut self, root: OpId, t: &T) -> bool {
        let v = self.create_value(t, root);
        self.replace(root, &[v]);
        true
    }

    /// 在 `before` 之前新建 op `t`，返回它
    pub fn create<T: Op>(&mut self, t: &T, before: OpId) -> OpId {
        self.create_at(t, At::Before(before))
    }

    /// 在 `at` 处新建 op `t`，返回它（op 的 region 是新建的空 region）
    pub fn create_at<T: Op>(&mut self, t: &T, at: At) -> OpId {
        let st = t.to_op(self.ctx);
        self.create_state(st, at)
    }

    /// 同 [`Self::create_at`]，另把 `extra` 写进固有属性（同名的替换；不是这个 op 的固有属性的当可丢弃属性）
    pub fn create_with_props<T: Op>(&mut self, t: &T, extra: Vec<(Sym, Attr)>, at: At) -> OpId {
        let mut st = t.to_op(self.ctx);
        for a in extra {
            match Slot::prop_index(T::SLOTS, T::SEGMENTS, self.ctx.sym_str(a.0)) {
                Some(k) => st.props_mut()[k] = Some(a.1),
                None => st.push_attr(a.0, a.1),
            }
        }
        self.create_state(st, at)
    }

    /// 在 `at` 处新建 op `st`
    pub(crate) fn create_state(&mut self, st: Operation, at: At) -> OpId {
        let dialects = self.dialects;
        let op = dialects.create_state(self.edit(), st, at);
        self.note(Change::Inserted(op));
        op
    }

    /// 在 `at` 处克隆 `op`（连同 region），操作数按 `map` 换，克隆出的东西记进 `map`；克隆出的每个 op 都算新插入
    pub fn clone(&mut self, op: OpId, map: &mut Mapping, at: At) -> OpId {
        let c = self.edit().op_mut(op).clone_op(map);
        self.insert(c, at);
        c
    }

    /// 克隆 `op`（连同 region），先不放进块里（[`Self::insert`] 再放）
    pub fn clone_detached(&mut self, op: OpId, map: &mut Mapping) -> OpId {
        self.edit().op_mut(op).clone_op(map)
    }

    /// 把不在块里的 `op` 放到 `at`：它与 region 里的 op 都算新插入
    pub fn insert(&mut self, op: OpId, at: At) {
        self.edit().op_mut(op).insert(at);
        if L::ACTIVE {
            for o in self.ssa.op(op).preorder() {
                self.listen.change(Change::Inserted(o));
            }
        }
    }

    /// 把 `op` 从块里拿出来，op 还在
    pub fn detach(&mut self, op: OpId) {
        self.edit().op_mut(op).detach();
        self.note(Change::Modified(op));
    }

    /// 把 `op` 挪到 `before` 之前（MLIR 的 `moveOpBefore`）
    pub fn move_before(&mut self, op: OpId, before: OpId) {
        self.move_to(op, At::Before(before));
    }

    /// 把 `op` 挪到 `at`
    pub fn move_to(&mut self, op: OpId, at: At) {
        self.edit().op_mut(op).move_to(at);
        self.note(Change::Modified(op));
    }

    /// 把 op `t`（与 `op` 同名、分组不变）原地写回 `op`；写不回时不动、返回 `false`
    pub fn update<T: Op>(&mut self, op: OpId, t: &T) -> bool {
        let ok = self.edit().op_mut(op).update(t).is_ok();
        if ok {
            self.note(Change::Modified(op));
        }
        ok
    }

    /// 把 `op` 换成另一种 op `t`（结果个数、region 分组相同）：占它的位置，region 搬过去，结果的使用改指新结果；换不了为 `None`
    pub fn convert<T: Op>(&mut self, op: OpId, t: &T) -> Option<OpId> {
        let kind = self.dialects.kind_of(&[T::DIALECT, ".", T::NAME].concat());
        let (users, erased) = if L::ACTIVE { (self.users_of(self.ssa.op(op).results()), Some(self.erased(op))) } else { (Vec::new(), None) };
        let new = self.edit().op_mut(op).rewrite(t, kind).ok()?;
        self.note(Change::Inserted(new));
        for u in users {
            self.note(Change::Modified(u));
        }
        if let Some(c) = erased {
            self.note(c);
        }
        Some(new)
    }

    /// 改 `op` 的 properties、属性、位置（操作数、结果、后继、region 各有自己的方法）
    pub fn edit_op<R>(&mut self, op: OpId, f: impl FnOnce(&mut Operation, &Context) -> R) -> R {
        let r = self.edit().op_mut(op).edit(f);
        self.note(Change::Modified(op));
        r
    }

    /// 给 `op` 加（或换掉同名的）可丢弃属性 `name`
    pub(crate) fn set_attr(&mut self, op: OpId, name: &str, value: Attr) {
        self.edit_op(op, |o, ctx| o.set_attr(ctx.sym(name), value));
    }

    /// 把 `op` 的第 `i` 个操作数原地改成 `v`
    pub fn set_operand(&mut self, op: OpId, i: usize, v: ValueId) {
        self.edit().op_mut(op).set_operand(i, v);
        self.note(Change::Modified(op));
    }

    /// `op` 的操作数里是 `old` 的都改成 `new`
    pub fn replace_operand(&mut self, op: OpId, old: ValueId, new: ValueId) {
        self.edit().op_mut(op).replace_operand(old, new);
        self.note(Change::Modified(op));
    }

    /// 把 `op` 第 `g` 组操作数整组换成 `vs`
    pub fn set_operand_group(&mut self, op: OpId, g: usize, vs: &[ValueId]) {
        self.edit().op_mut(op).set_operand_group(g, vs);
        self.note(Change::Modified(op));
    }

    /// 删掉 `op` 在 `idxs` 处的操作数（原地修改）
    pub fn erase_operands(&mut self, op: OpId, idxs: &[usize]) {
        self.edit().op_mut(op).erase_operands(idxs);
        self.note(Change::Modified(op));
    }

    /// 删掉 `op` 在 `idxs` 处的结果（须已没有使用）。MLIR 的 `eraseOpResults` 是新建一个少了这些结果的 op、
    /// 搬过 region 再替换旧 op；这里原地删，记账照它：旧 op 删除、新 op 插入、留下的结果的使用者修改、
    /// 操作数的定义 op 再看
    pub fn erase_results(&mut self, op: OpId, idxs: &[usize]) {
        self.edit().op_mut(op).erase_results(idxs);
        if !L::ACTIVE {
            return;
        }
        let ssa = &*self.ssa;
        let revisit: Vec<OpId> = ssa.op(op).operands().iter().filter(|&&v| ssa.value(v).uses().iter().all(|u| u.op == op)).filter_map(|&v| ssa.value(v).defining_op()).collect();
        let users = self.users_of(ssa.op(op).results());
        self.note(Change::Erased { ops: alloc::vec![op], revisit: Vec::new() });
        self.note(Change::Inserted(op));
        for u in users {
            self.note(Change::Modified(u));
        }
        self.note(Change::Erased { ops: Vec::new(), revisit });
    }

    /// `op` 的第 `i` 个后继改成 `b`
    pub fn set_successor(&mut self, op: OpId, i: usize, b: BlockId) {
        self.edit().op_mut(op).set_successor(i, b);
        self.note(Change::Modified(op));
    }

    /// `op` 的各结果改用 `with`，再删掉 `op`
    pub fn replace(&mut self, op: OpId, with: &[ValueId]) {
        // 按位置逐个取，不复制结果列表
        for (i, &new) in with.iter().enumerate().take(self.ssa.op(op).results().len()) {
            let old = self.ssa.op(op).results()[i];
            self.replace_all_uses(old, new);
        }
        self.erase(op);
    }

    /// 删掉 `op`（连同 region 里的 op）
    pub fn erase(&mut self, op: OpId) {
        let c = L::ACTIVE.then(|| self.erased(op));
        self.edit().op_mut(op).erase();
        if let Some(c) = c {
            self.note(c);
        }
    }

    /// 一起删掉 `ops`（连同 region 里的 op）；它们可以互用结果，但谁也不能在谁的 region 里
    pub fn erase_ops(&mut self, ops: &[OpId]) {
        let gone: Vec<Change> = if L::ACTIVE { ops.iter().map(|&o| self.erased(o)).collect() } else { Vec::new() };
        self.edit().erase_ops(ops);
        for c in gone {
            self.note(c);
        }
    }

    /// 删 `op` 要告诉监听者的那一条
    fn erased(&self, op: OpId) -> Change {
        // 没有 region 的 op（多数）不必走前序；有 region 时按"在不在 op 之内"判断，不在列表里线性查找
        let leaf = self.ssa.op(op).regions().is_empty();
        let ops: Vec<OpId> = if leaf { alloc::vec![op] } else { self.ssa.op(op).preorder().collect() };
        let mut revisit = Vec::new();
        for &x in &ops {
            revisit_after_erase(self.ssa, op, x, leaf, |d| revisit.push(d));
        }
        Change::Erased { ops, revisit }
    }

    /// 各值的使用者，按值、按使用表的次序
    fn users_of(&self, vs: &[ValueId]) -> Vec<OpId> {
        vs.iter().flat_map(|&v| self.ssa.value(v).uses().iter().map(|u| u.op)).collect()
    }
}

/// 改值
impl<L: Listen> Rewriter<'_, '_, L> {
    /// `old` 的使用全部改成 `new`；每个使用者算作修改
    pub fn replace_all_uses(&mut self, old: ValueId, new: ValueId) {
        if L::ACTIVE {
            // 先记下使用者（直接告诉监听者，不另外分配）
            for u in self.ssa.value(old).uses() {
                self.listen.change(Change::Modified(u.op));
            }
            self.listen.replaced(old, new);
        }
        self.edit().value_mut(old).replace_all_uses(new);
    }

    /// `old` 的使用里 `pick` 选中的改成 `new`
    pub fn replace_uses_if(&mut self, old: ValueId, new: ValueId, mut pick: impl FnMut(&Use) -> bool) {
        let mut users = Vec::new();
        self.edit().value_mut(old).replace_uses_if(new, |u| {
            let hit = pick(u);
            if hit && L::ACTIVE {
                users.push(u.op);
            }
            hit
        });
        for u in users {
            self.note(Change::Modified(u));
        }
    }

    /// 新建一个类型为 `ty` 的占位值：先用着，定义有了再用 [`Self::define`] 换掉
    pub(crate) fn forward(&mut self, ty: Ty) -> ValueId {
        self.edit().forward(ty)
    }

    /// 占位值 `v` 换成真的 `value`，占位值去掉；每个使用者算作修改
    pub(crate) fn define(&mut self, v: ValueId, value: ValueId) {
        self.replace_all_uses(v, value);
        self.edit().value_mut(v).define(value);
    }

    /// 把 `op` 的结果 `v` 的类型原地改成 `ty`
    pub(crate) fn set_result_type(&mut self, op: OpId, v: ValueId, ty: Ty) {
        self.edit().value_mut(v).set_ty(ty);
        self.note(Change::Modified(op));
    }

    /// 把块参数 `v` 的类型原地改成 `ty`
    pub(crate) fn set_arg_type(&mut self, v: ValueId, ty: Ty) {
        self.edit().value_mut(v).set_ty(ty);
        if let Some(op) = self.ssa.value(v).block().and_then(|b| self.ssa.block(b).parent_op()) {
            self.note(Change::Modified(op));
        }
    }

    /// 把值 `v`（结果或块参数）的类型原地改成 `ty`
    pub(crate) fn set_type(&mut self, v: ValueId, ty: Ty) {
        match self.ssa.value(v).defining_op() {
            Some(op) => self.set_result_type(op, v, ty),
            None => self.set_arg_type(v, ty),
        }
    }
}

/// 改块与 region
impl<L: Listen> Rewriter<'_, '_, L> {
    /// 在 region `r` 末尾新建一个没有参数的空块
    pub fn add_block(&mut self, r: RegionId) -> BlockId {
        self.edit().region_mut(r).add_block()
    }

    /// 在 region `r` 的第 `index` 个位置新建一个没有参数的空块
    pub fn insert_block(&mut self, r: RegionId, index: usize) -> BlockId {
        self.edit().region_mut(r).insert_block(index)
    }

    /// 新建一个不在任何 region 里的空块（再用 [`Self::move_block`] 放进 region）
    pub fn create_block(&mut self) -> BlockId {
        self.edit().create_block()
    }

    /// 新建一个不属于任何 op 的空 region
    pub fn create_region(&mut self) -> RegionId {
        self.edit().create_region()
    }

    /// 删掉不属于任何 op 的空 region `r`
    pub fn erase_region(&mut self, r: RegionId) {
        self.edit().region_mut(r).erase();
    }

    /// 给块 `b` 末尾加一个类型为 `ty` 的参数
    pub fn add_arg(&mut self, b: BlockId, ty: Ty) -> ValueId {
        self.add_arg_at_loc(b, ty, None)
    }

    /// 同 [`Self::add_arg`]，参数带源位置
    pub fn add_arg_at_loc(&mut self, b: BlockId, ty: Ty, loc: Option<Sym>) -> ValueId {
        self.edit().block_mut(b).add_arg(ty, loc)
    }

    /// 在块 `b` 的第 `i` 个参数处插一个类型为 `ty` 的参数
    pub fn insert_arg(&mut self, b: BlockId, i: usize, ty: Ty) -> ValueId {
        self.edit().block_mut(b).insert_arg(i, ty, None)
    }

    /// 删掉块 `b` 在 `idxs` 处的参数（须已没有使用；算作修改块所在的 op）
    pub fn erase_block_args(&mut self, b: BlockId, idxs: &[usize]) {
        let mut idxs = idxs.to_vec();
        idxs.sort_unstable();
        for &i in idxs.iter().rev() {
            self.edit().block_mut(b).erase_arg(i);
        }
        if let Some(p) = self.ssa.block(b).parent_op() {
            self.note(Change::Modified(p));
        }
    }

    /// 从 `op` 起（含）把所在块的后半截切成新块，返回新块（MLIR 的 `splitBlock`：挪动的 op 不再看）
    pub fn split_block(&mut self, op: OpId) -> BlockId {
        self.edit().op_mut(op).split_block()
    }

    /// 从 `op` 起拆出后半个块（`op` 在新块开头），`op` 的结果改成新块的参数
    pub fn split_at(&mut self, op: OpId) -> BlockId {
        let cont = self.split_block(op);
        for r in self.ssa.op(op).results().to_vec() {
            let a = self.add_arg(cont, self.ssa.value(r).ty());
            self.replace_all_uses(r, a);
        }
        cont
    }

    /// 把块 `src` 的 op 整段挪到 `at`（挪动的 op 不再看）；`src` 留着、成了空块
    pub fn splice_block(&mut self, src: BlockId, at: At) {
        self.edit().block_mut(src).splice(at);
    }

    /// 把块 `b` 挪到 region `r` 的第 `index` 个位置
    pub fn move_block(&mut self, b: BlockId, r: RegionId, index: usize) {
        self.edit().block_mut(b).move_to(r, index);
    }

    /// region `r` 的块按 `order` 重排
    pub fn reorder_blocks(&mut self, r: RegionId, order: &[BlockId]) {
        self.edit().region_mut(r).reorder(order);
    }

    /// 以 `old` 为后继的都改成 `new`
    pub fn replace_block_uses(&mut self, old: BlockId, new: BlockId) {
        if L::ACTIVE {
            for u in self.ssa.block(old).preds() {
                self.listen.change(Change::Modified(u.op));
            }
        }
        self.edit().block_mut(old).replace_all_uses(new);
    }

    /// 把 region `src` 的块全部挪到 `dst` 开头（MLIR 的 `inlineRegionBefore`：挪块不让里面的 op 再看）
    pub fn inline_region(&mut self, src: RegionId, dst: RegionId) {
        self.splice_region(src, dst, 0);
    }

    /// 把 region `src` 的块全部挪到 `dst` 的第 `index` 个位置
    pub fn splice_region(&mut self, src: RegionId, dst: RegionId, index: usize) {
        self.edit().region_mut(src).splice(dst, index);
    }

    /// 把 region `src` 的块依次挪到块 `before` 之前，返回挪过去的块
    pub fn inline_region_before(&mut self, src: RegionId, before: BlockId) -> Vec<BlockId> {
        let r = self.ssa.block(before).parent().expect("块在 region 里");
        let blocks = self.ssa.region(src).blocks().to_vec();
        for &b in &blocks {
            let index = self.ssa.block(before).index();
            self.move_block(b, r, index);
        }
        blocks
    }

    /// 交换两个 region 的块
    pub fn swap_regions(&mut self, a: RegionId, b: RegionId) {
        let tmp = self.edit().create_region();
        self.splice_region(a, tmp, 0);
        self.splice_region(b, a, 0);
        self.splice_region(tmp, b, 0);
        self.edit().region_mut(tmp).erase();
    }

    /// 把 region `src` 的块克隆到 `dst` 末尾（MLIR 的 `cloneRegionBefore`）：`map` 里已有映射的块参数不再新建
    pub fn clone_region(&mut self, src: RegionId, dst: RegionId, map: &mut Mapping) {
        let blocks = self.ssa.region(src).blocks().to_vec();
        let mut made = Vec::with_capacity(blocks.len());
        for &b in &blocks {
            let nb = self.add_block(dst);
            map.map_block(b, nb);
            for a in self.ssa.block(b).args().to_vec() {
                if map.value(a) == a {
                    let na = self.add_arg(nb, self.ssa.value(a).ty());
                    map.map_value(a, na);
                }
            }
            made.push(nb);
        }
        for (&b, &nb) in blocks.iter().zip(&made) {
            for o in self.ssa.block(b).ops().collect::<Vec<_>>() {
                self.clone(o, map, At::End(nb));
            }
        }
    }

    /// 把块 `src` 并到 `dest` 末尾：`src` 的块参数改用 `args`，op 依次挪过去（各算新插入），再删掉 `src`。
    /// `src` 不得再是谁的后继
    pub fn merge_blocks(&mut self, src: BlockId, dest: BlockId, args: &[ValueId]) {
        self.inline_block(src, At::End(dest), args);
    }

    /// 把块 `src` 的 op 依次挪到 `before` 之前（各算新插入）：`src` 的块参数改用 `args`，再删掉 `src`
    pub fn inline_block_before(&mut self, src: BlockId, before: OpId, args: &[ValueId]) {
        self.inline_block(src, At::Before(before), args);
    }

    fn inline_block(&mut self, src: BlockId, at: At, args: &[ValueId]) {
        for (a, &v) in self.ssa.block(src).args().to_vec().into_iter().zip(args) {
            self.replace_all_uses(a, v);
        }
        for o in self.ssa.block(src).ops().collect::<Vec<_>>() {
            self.edit().op_mut(o).move_to(at);
            self.note(Change::Inserted(o));
        }
        self.edit().block_mut(src).erase();
    }

    /// 删掉没有前驱了的块 `b`（连同其中的 op，从后往前删）
    pub fn erase_block(&mut self, b: BlockId) {
        debug_assert!(self.ssa.block(b).preds().is_empty(), "只删没有前驱的块");
        let ops: Vec<OpId> = self.ssa.block(b).ops().collect();
        for &o in ops.iter().rev() {
            self.erase(o);
        }
        self.edit().block_mut(b).erase();
    }

    /// 一起删掉 `blocks` 和里面的一切；它们可以互用值、互为后继
    pub fn erase_blocks(&mut self, blocks: &[BlockId]) {
        let gone: Vec<Change> = if L::ACTIVE { blocks.iter().flat_map(|&b| self.ssa.block(b).ops()).map(|o| self.erased(o)).collect() } else { Vec::new() };
        self.edit().erase_blocks(blocks);
        for c in gone {
            self.note(c);
        }
    }
}

/// 借出子 op 并行处理
impl<L> Rewriter<'_, '_, L> {
    /// 各自借出 `ops`，见 [`mlircontext::Lend::lend`]；处理完用 [`Self::unlend`] 归还
    pub(crate) fn lend(&mut self, ops: &[OpId]) -> Vec<Loan<'_>> {
        self.edit().lend(ops)
    }

    /// 归还 [`Self::lend`] 借出的
    pub(crate) fn unlend(&mut self, exec: &impl Executor, children: Vec<ControlFlowGraph>) {
        self.edit().unlend(exec, children).expect("归还借出的 op");
    }
}

/// 汇编
impl<L: Listen> Rewriter<'_, '_, L> {
    /// 把方言 `ns` 的一段汇编（可有标签与段内跳转）整段编成机器码：内联汇编对编译器是不透明的一段（同 LLVM 的集成汇编器），
    /// 段内的标签只在段内解析。返回（字节，段内先用后定义的寄存器的类型，段内写到的寄存器的类型），见 [`Dialects::parse_asm`]。
    /// 读不通、引用段外符号时报错；读进来的 op 编码后就删掉
    pub fn assemble_asm(&mut self, ns: &str, src: &str) -> Result<(Vec<u8>, Vec<Ty>, Vec<Ty>), String> {
        let r = self.edit().create_region();
        let res = self.assemble_in(ns, src, r);
        let blocks = self.ssa.region(r).blocks().to_vec();
        self.edit().erase_blocks(&blocks);
        self.edit().region_mut(r).erase();
        res
    }

    fn assemble_in(&mut self, ns: &str, src: &str, r: RegionId) -> Result<(Vec<u8>, Vec<Ty>, Vec<Ty>), String> {
        let (dialects, ctx) = (self.dialects, self.ctx);
        dialects.parse_asm(ns, ctx, self.edit(), r, src).map_err(|e| String::from(e.message()))?;
        let (bytes, fixups) = dialects.print_mc(ctx, self.ssa, r, 0, 0).map_err(|e| String::from(e.message()))?.into_parts();
        if !fixups.is_empty() {
            return Err(String::from("汇编引用了段外的符号"));
        }
        let blocks = self.ssa.region(r).blocks().to_vec();
        let live_in = blocks.first().map_or(Vec::new(), |&b| self.ssa.block(b).args().iter().map(|&a| self.ssa.value(a).ty()).collect());
        let mut written = Vec::new();
        for b in blocks {
            for o in self.ssa.block(b).ops() {
                written.extend(self.ssa.op(o).results().iter().map(|&v| self.ssa.value(v).ty()));
            }
        }
        Ok((bytes, live_in, written))
    }
}

/// 删 `op`（`leaf`：它没有 region）时，其中的 op `x` 的操作数的定义 op 里，删后值最多还剩一个使用者的
/// （它可能可以删掉，或有新的化简机会），按操作数的先后交给 `f`；定义在 `op` 之内的不算
pub(crate) fn revisit_after_erase(ssa: &StaticSingleAssignment<'_>, op: OpId, x: OpId, leaf: bool, mut f: impl FnMut(OpId)) {
    for &v in ssa.op(x).operands() {
        let Some(d) = ssa.value(v).defining_op() else { continue };
        if d == op || (!leaf && ssa.op(d).ancestors().any(|a| a == op)) {
            continue;
        }
        let mut others = ssa.value(v).uses().iter().map(|u| u.op).filter(|&u| u != x);
        let first = others.next();
        if others.any(|u| Some(u) != first) {
            continue;
        }
        f(d);
    }
}
