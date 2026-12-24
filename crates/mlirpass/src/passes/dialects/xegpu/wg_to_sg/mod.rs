//! `xegpu-wg-to-sg-distribute`（MLIR `XeGPUWgToSgDistribute.cpp`）：把带 `sg_layout` 的工作组级 xegpu / vector /
//! arith / math op 分到子组：每个值换成本子组拿到的若干块（`sg_data` 形状），偏移按子组号算（[`coords`]）。
//!
//! 上游是 1:N 方言转换：按程序顺序（先父后子）合法化每个 op，`scf.for` / `scf.while` / `scf.if` 的携带值随类型
//! 转换一拆多。这里照这个顺序逐个改写（[`ops`]），值到各块的对应记在 [`St`] 里；没被改写的使用者还要整个值时
//! 插 `builtin.unrealized_conversion_cast`。

mod coords;
mod ops;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{BlockId, OpId, Ty, Type, ValueId};
use mlirformat::dialects::{builtin, scf};
use mlirformat::{At, Def, SsaCfg};

use super::common::fixed_dims;
use mlirformat::dialects::xegpu::{DistributeLayout as Layout, TensorDesc};
use super::layout::LayoutOps;
use super::recover::Layouts;
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// xegpu 工作组到子组分发
pub struct XeGPUWgToSgDistribute {
    behaviors: Behaviors,
}

impl Default for XeGPUWgToSgDistribute {
    fn default() -> Self {
        Self::new()
    }
}

impl XeGPUWgToSgDistribute {
    pub fn new() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

/// 改写前反推好的布局：各值（结果、块参数）与各操作数
#[derive(Default)]
pub(super) struct Info {
    vals: BTreeMap<ValueId, Layout>,
    opnds: BTreeMap<(OpId, usize), Layout>,
}

impl Info {
    fn collect(ssa: &SsaCfg<'_>, ops: &[OpId]) -> Self {
        let mut ls = Layouts::default();
        let mut info = Self::default();
        for &o in ops {
            let r = ssa.op(o);
            let mut vals: Vec<ValueId> = r.results().to_vec();
            for &reg in r.regions() {
                for &b in ssa.region(reg).blocks() {
                    vals.extend_from_slice(ssa.block(b).args());
                }
            }
            for v in vals {
                if let Some(l) = ls.value(ssa, v) {
                    info.vals.insert(v, l);
                }
            }
            for i in 0..r.operands().len() {
                if let Some(l) = ls.operand(ssa, o, i) {
                    info.opnds.insert((o, i), l);
                }
            }
        }
        info
    }

    pub(super) fn val(&self, v: ValueId) -> Option<&Layout> {
        self.vals.get(&v)
    }

    pub(super) fn opnd(&self, o: OpId, i: usize) -> Option<&Layout> {
        self.opnds.get(&(o, i))
    }

    /// 工作组级的值布局
    pub(super) fn wg(&self, v: ValueId) -> Option<&Layout> {
        self.val(v).filter(|l| l.for_workgroup())
    }
}

/// 改写状态
#[derive(Default)]
pub(super) struct St {
    /// 原值 → 本子组的各块
    conv: BTreeMap<ValueId, Vec<ValueId>>,
    /// 已改写、最后要删的原 op
    done: Vec<OpId>,
    /// 新建、要去掉布局属性的 op（逐元素克隆）
    strip: Vec<OpId>,
    /// 已拆的区域 op：新 op；旧块参数要删的（块、起点、个数）
    split: Vec<OpId>,
    old_args: Vec<(BlockId, usize, usize)>,
    /// 新建的区域 op 要沿用的原 op 属性
    attrs: Vec<(OpId, Vec<(mlircontext::Sym, mlircontext::Attr)>)>,
}

impl St {
    pub(super) fn pieces(&self, v: ValueId) -> Vec<ValueId> {
        self.conv.get(&v).cloned().unwrap_or_else(|| alloc::vec![v])
    }

    pub(super) fn set(&mut self, v: ValueId, ps: Vec<ValueId>) {
        self.conv.insert(v, ps);
    }

    pub(super) fn done(&mut self, op: OpId) {
        self.done.push(op);
    }
}

/// 改写时用到的上下文
pub(super) struct Cx<'c, 'r, 'a> {
    pub(super) pass: PassCx<'c>,
    pub(super) rw: &'c mut Rewriter<'r, 'a>,
    pub(super) st: &'c mut St,
    pub(super) info: &'c Info,
}

/// 携带值按布局转换后的类型与块数（MLIR 上下文相关的类型转换）；不变时为 `None`
pub(super) fn split_type(ty: &Type<'_>, layout: Option<&Layout>) -> Option<(Type<'static>, usize)> {
    let l = layout.filter(|l| l.for_workgroup())?;
    if let Some(dims) = fixed_dims(ty) {
        let (sub, n) = l.sg_shape_and_count(&dims);
        return Some((Type::vector(&sub, &[], ty.element_type().owned()), n));
    }
    let mut d = TensorDesc::of(ty)?;
    let (sub, n) = l.sg_shape_and_count(&d.shape);
    d.shape = sub;
    d.layout = l.drop_sg_layout_and_data();
    Some((d.ty(), n))
}

impl Cx<'_, '_, '_> {
    /// 一组携带值各自的拆法（类型、块数），值布局取 `src`
    fn splits(&self, src: &[ValueId], tys: &[ValueId]) -> Vec<Option<(Type<'static>, usize)>> {
        src.iter().zip(tys).map(|(&s, &t)| split_type(self.rw.ssa().value(t).ty(), self.info.val(s))).collect()
    }

    /// 按拆法展开一组值
    fn flatten(&self, vs: &[ValueId], splits: &[Option<(Type<'static>, usize)>]) -> (Vec<ValueId>, Vec<Type<'static>>) {
        let (mut out, mut tys) = (Vec::new(), Vec::new());
        for (&v, s) in vs.iter().zip(splits) {
            match s {
                Some((t, n)) => {
                    let ps = self.st.pieces(v);
                    let _ = n;
                    tys.extend(core::iter::repeat_n(t.clone(), ps.len()));
                    out.extend(ps);
                }
                None => {
                    out.push(v);
                    tys.push(self.rw.ssa().value(v).ty().owned());
                }
            }
        }
        (out, tys)
    }

    /// 给块补上拆开后的参数，旧参数（从 `skip` 起 `n` 个）映射到新参数
    fn remap_args(&mut self, b: BlockId, skip: usize, splits: &[Option<(Type<'static>, usize)>]) {
        let old: Vec<ValueId> = self.rw.ssa().block(b).args()[skip..].to_vec();
        for (&a, s) in old.iter().zip(splits) {
            let (t, n) = match s {
                Some((t, n)) => (t.clone(), *n),
                None => (self.rw.ssa().value(a).ty().owned(), 1),
            };
            let new: Vec<ValueId> = (0..n).map(|_| { let h_ty = self.rw.ssa().interners().legacy_ty(&t); self.rw.add_arg(b, h_ty) }).collect();
            self.st.set(a, new);
        }
        self.st.old_args.push((b, skip, old.len()));
    }

    /// 旧结果映射到新结果
    fn remap_results(&mut self, old: OpId, new: OpId, splits: &[Option<(Type<'static>, usize)>]) {
        let (olds, news) = (self.rw.ssa().op(old).results().to_vec(), self.rw.ssa().op(new).results().to_vec());
        let mut k = 0;
        for (&r, s) in olds.iter().zip(splits) {
            let n = s.as_ref().map_or(1, |s| s.1);
            self.st.set(r, news[k..k + n].to_vec());
            k += n;
        }
    }

    /// `scf.for`：初值、迭代参数、结果按初值的布局一拆多（MLIR `ConvertForOpTypes`）
    fn split_for(&mut self, op: OpId) -> bool {
        let Some(f) = self.rw.ssa().op(op).get::<scf::For>() else { return false };
        let res = self.rw.ssa().op(op).results().to_vec();
        let splits = self.splits(&f.init_args, &res);
        if splits.iter().all(Option::is_none) {
            return false;
        }
        let (inits, tys) = self.flatten(&f.init_args, &splits);
        let results_ty: Vec<Ty> = (&tys).iter().map(|t| self.rw.ssa().interners().legacy_ty(t)).collect();
        let n = self.rw.create(&scf::For { init_args: inits, results: results_ty, ..f.clone() }, op);
        let (a, b) = (self.rw.ssa().op(op).region(0), self.rw.ssa().op(n).region(0));
        self.rw.swap_regions(a, b);
        let Some(&body) = self.rw.ssa().region(b).blocks().first() else { return false };
        self.remap_args(body, 1, &splits);
        self.remap_results(op, n, &splits);
        self.finish_split(op, n);
        true
    }

    /// `scf.if`：结果按自己的布局一拆多
    fn split_if(&mut self, op: OpId) -> bool {
        let Some(f) = self.rw.ssa().op(op).get::<scf::If>() else { return false };
        let res = self.rw.ssa().op(op).results().to_vec();
        let splits = self.splits(&res, &res);
        if splits.iter().all(Option::is_none) {
            return false;
        }
        let mut tys = Vec::new();
        for (&r, s) in res.iter().zip(&splits) {
            match s {
                Some((t, n)) => tys.extend(core::iter::repeat_n(t.clone(), *n)),
                None => tys.push(self.rw.ssa().value(r).ty().owned()),
            }
        }
        let results_ty: Vec<Ty> = (&tys).iter().map(|t| self.rw.ssa().interners().legacy_ty(t)).collect();
        let n = self.rw.create(&scf::If { results: results_ty, ..f.clone() }, op);
        for k in 0..2 {
            let (a, b) = (self.rw.ssa().op(op).region(k), self.rw.ssa().op(n).region(k));
            self.rw.swap_regions(a, b);
        }
        self.remap_results(op, n, &splits);
        self.finish_split(op, n);
        true
    }

    /// `scf.while`：前块参数随初值，后块参数与结果随 `scf.condition` 的参数（MLIR `ConvertWhileOpTypes`）
    fn split_while(&mut self, op: OpId) -> bool {
        let Some(w) = self.rw.ssa().op(op).get::<scf::While>() else { return false };
        let ssa = self.rw.ssa();
        let Some(&before) = ssa.region(w.before).blocks().first() else { return false };
        let Some(&after) = ssa.region(w.after).blocks().first() else { return false };
        let Some(cond) = ssa.block(before).last_op().and_then(|c| ssa.op(c).get::<scf::ConditionOp>()) else { return false };
        let before_args = ssa.block(before).args().to_vec();
        let res = ssa.op(op).results().to_vec();
        let in_splits = self.splits(&w.inits, &before_args);
        let out_splits = self.splits(&cond.args, &res);
        if in_splits.iter().chain(&out_splits).all(Option::is_none) {
            return false;
        }
        let (inits, _) = self.flatten(&w.inits, &in_splits);
        let mut tys = Vec::new();
        for (&r, s) in res.iter().zip(&out_splits) {
            match s {
                Some((t, n)) => tys.extend(core::iter::repeat_n(t.clone(), *n)),
                None => tys.push(self.rw.ssa().value(r).ty().owned()),
            }
        }
        let results_ty: Vec<Ty> = (&tys).iter().map(|t| self.rw.ssa().interners().legacy_ty(t)).collect();
        let n = self.rw.create(&scf::While { inits, results: results_ty, ..w.clone() }, op);
        let nw = self.rw.ssa().op(n).get::<scf::While>().map(|x| (x.before, x.after));
        let Some((nb, na)) = nw else { return false };
        self.rw.swap_regions(w.before, nb);
        self.rw.swap_regions(w.after, na);
        self.remap_args(before, 0, &in_splits);
        self.remap_args(after, 0, &out_splits);
        self.remap_results(op, n, &out_splits);
        self.finish_split(op, n);
        true
    }

    fn finish_split(&mut self, old: OpId, new: OpId) {
        self.st.done(old);
        self.st.split.push(new);
        let keep = self.rw.ssa().op(old).attrs().to_vec();
        self.st.attrs.push((new, keep));
    }

    /// 已拆区域 op 里的 `scf.yield` / `scf.condition`：操作数换成各块
    fn rebuild_terminator(&mut self, op: OpId) -> bool {
        let r = self.rw.ssa().op(op);
        let Some(p) = r.parent_op() else { return false };
        if !self.st.split.contains(&p) {
            return false;
        }
        if let Some(y) = r.get::<scf::YieldOp>() {
            let vs: Vec<ValueId> = y.results.iter().flat_map(|&v| self.st.pieces(v)).collect();
            if vs == y.results {
                return false;
            }
            self.rw.create(&scf::YieldOp { results: vs, ..Default::default() }, op);
            self.rw.erase(op);
            return true;
        }
        if let Some(c) = r.get::<scf::ConditionOp>() {
            let vs: Vec<ValueId> = c.args.iter().flat_map(|&v| self.st.pieces(v)).collect();
            if vs == c.args {
                return false;
            }
            self.rw.create(&scf::ConditionOp { condition: c.condition, args: vs, ..Default::default() }, op);
            self.rw.erase(op);
            return true;
        }
        false
    }
}

/// 没改写的使用者还要原值的，换成各块（一块且类型相同直接用，否则插转换）；删掉改写过的原 op 与旧块参数
fn finish(rw: &mut Rewriter<'_, '_>, st: &St) {
    for (&v, ps) in &st.conv {
        if !rw.ssa().value(v).exists() {
            continue;
        }
        let uses: Vec<(OpId, usize)> = rw.ssa().value(v).uses().iter().filter(|u| !st.done.contains(&u.op)).map(|u| (u.op, u.index as usize)).collect();
        if uses.is_empty() {
            continue;
        }
        let ty_id = rw.ssa().value(v).ty_id();
        let ty = rw.ssa().value(v).ty();
        let whole = if ps.len() == 1 && *rw.ssa().value(ps[0]).ty() == *ty {
            ps[0]
        } else {
            let at = match rw.ssa().value(ps[ps.len() - 1]).def() {
                Def::Result(d, _) => At::After(d),
                Def::Arg(b, _) => At::Start(b),
                Def::Forward => continue,
            };
            let h_outputs = alloc::vec![ty_id];
            let c = rw.create_at(&builtin::UnrealizedConversionCast { inputs: ps.clone(), outputs: h_outputs, ..Default::default() }, at);
            rw.ssa().op(c).result(0)
        };
        for (o, i) in uses {
            rw.set_operand(o, i, whole);
        }
    }
    for &o in st.done.iter().rev() {
        if rw.ssa().op(o).exists() && rw.ssa().op(o).results().iter().all(|&r| !rw.ssa().value(r).has_uses()) {
            rw.erase(o);
        }
    }
    for &(b, skip, n) in &st.old_args {
        let idxs: Vec<usize> = (skip..skip + n).collect();
        if idxs.iter().all(|&i| !rw.ssa().value(rw.ssa().block(b).args()[i]).has_uses()) {
            rw.erase_block_args(b, &idxs);
        }
    }
}

/// 是布局属性
fn is_layout(v: &mlircontext::Attribute<'_>) -> bool {
    Layout::of(v).is_some()
}

impl Pass for XeGPUWgToSgDistribute {
    fn name(&self) -> &str {
        "xegpu-wg-to-sg-distribute"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _: &MultiThreadExecutor) -> Result<(), PassError> {
        let ops: Vec<OpId> = ssa.op(op).preorder().skip(1).collect();
        let info = Info::collect(ssa, &ops);
        let mut st = St::default();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        {
            let mut c = Cx { pass: cx, rw: &mut rw, st: &mut st, info: &info };
            for &o in &ops {
                if !c.rw.ssa().op(o).exists() {
                    continue;
                }
                let r = c.rw.ssa().op(o);
                if r.is::<scf::YieldOp>() || r.is::<scf::ConditionOp>() {
                    c.rebuild_terminator(o);
                } else if r.is::<scf::For>() {
                    c.split_for(o);
                } else if r.is::<scf::If>() {
                    c.split_if(o);
                } else if r.is::<scf::While>() {
                    c.split_while(o);
                } else {
                    ops::convert(&mut c, o);
                }
            }
        }
        finish(&mut rw, &st);
        drop(rw);
        for (new, keep) in core::mem::take(&mut st.attrs) {
            if ssa.op(new).exists() {
                ssa.op_mut(new).attrs_mut().extend(keep);
            }
        }
        for &o in &st.strip {
            if ssa.op(o).exists() {
                ssa.op_mut(o).edit_attrs(|op, itn| op.retain_attrs(itn, |_, v| !is_layout(v)));
            }
        }
        // 去掉临时布局属性（MLIR `removeTemporaryLayoutAttrs`）
        let all: Vec<OpId> = ssa.op(op).preorder().collect();
        for o in all {
            ssa.op_mut(o).edit_attrs(|op, itn| op.retain_attrs(itn, |n, v| !(is_layout(v) && (n.starts_with("layout_operand_") || n.starts_with("layout_result_")))));
        }
        Ok(())
    }
}
