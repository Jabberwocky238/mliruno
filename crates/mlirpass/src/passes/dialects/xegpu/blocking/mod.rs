//! `xegpu-blocking`（MLIR `XeGPUBlocking.cpp`）：按布局的 `inst_data` 把子组级的 xegpu / vector op 拆成指令大小的块。
//!
//! 1. 布局反推（[`super::recover`]）：锚点 op 自带布局，其余值从使用点推；
//! 2. 每个 op 的块形状与要不要展开（[`tile`]）；
//! 3. 按程序顺序展开（[`unroll`]）：`create_nd_tdesc`、`load_nd`、`store_nd`、`prefetch_nd`、`dpas`、逐元素 op；
//!    `scf.for` 的迭代参数（向量按块、描述符换成块形状）一拆多（MLIR `populateSCFStructuralTypeConversions`）；
//! 4. 没展开的使用者要整个值时拼回去，删掉原 op；剩下 op 的布局属性去掉 `inst_data`，最后折叠一遍。

mod tile;
mod unroll;

use crate::analysis::{LayoutOps, XeGpuLayouts, fixed_vector_dims, is_layout_anchor};
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{BlockId, OpId, Traits, Ty, ValueId, Attr, TypeTrait};
use mlirformat::dialects::{scf, vector, xegpu};
use mlircontext::{At, Def, StaticSingleAssignment};

use mlirformat::dialects::xegpu::{DistributeLayout as Layout, TensorDesc};
use crate::passes::Canonicalize;
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter, RuleTable};
use unroll::State;

/// xegpu 按指令块展开
pub struct XeGPUBlocking {
    cleanup: Canonicalize,
    behaviors: Behaviors,
}

impl Default for XeGPUBlocking {
    fn default() -> Self {
        Self::new()
    }
}

impl XeGPUBlocking {
    pub fn new() -> Self {
        // 同上游空规则集的 `applyPatternsGreedily`：只折叠
        let mut cleanup = Canonicalize::new().top_down(false);
        *cleanup.rules_mut() = RuleTable::new();
        Self { cleanup, behaviors: Behaviors::upstream() }
    }
}

/// 要做的展开
enum Plan {
    /// op 按块形状展开
    Op(Vec<i64>),
    /// 循环各迭代参数怎么拆：`None` 不动；向量给块形状；描述符给新类型
    Loop(Vec<Option<Split>>),
    /// `scf.if` 各结果怎么拆
    If(Vec<Option<Split>>),
}

#[derive(Clone)]
enum Split {
    Vector(Vec<i64>),
    Desc(Ty),
}

/// 循环迭代参数的拆法
fn split_of(ssa: &StaticSingleAssignment<'_>, ls: &mut XeGpuLayouts, arg: ValueId, res: ValueId) -> Option<Split> {
    let ctx = ssa.ctx();
    let ty = ssa.value(arg).ty();
    let layout = ls.value(ssa, arg).or_else(|| ls.value(ssa, res));
    if let Some(td) = TensorDesc::of(ty, ctx) {
        let l = td.layout.clone()?;
        let inst = l.inst_data();
        if inst.is_empty() || !l.for_subgroup() {
            return None;
        }
        let mut d = td;
        d.shape = inst;
        d.layout = l.drop_inst_data();
        return Some(Split::Desc(d.ty(ctx)));
    }
    let dims = fixed_vector_dims(ctx, ty)?;
    let l = layout.filter(Layout::for_subgroup)?;
    let inst = l.inst_data();
    (!inst.is_empty() && inst != dims && inst.len() == dims.len() && dims.iter().zip(&inst).all(|(d, t)| *t > 0 && d % t == 0)).then_some(Split::Vector(inst))
}

#[inline(never)]
fn plan(cx: PassCx<'_>, ssa: &StaticSingleAssignment<'_>, ops: &[OpId], results: &mut Vec<(OpId, usize, Layout)>) -> Vec<(OpId, Plan)> {
    let ctx = cx.ctx();
    let mut ls = XeGpuLayouts::default();
    let mut out = Vec::new();
    for &o in ops {
        let r = ssa.op(o);
        // 非锚点 op 的结果布局（MLIR 反推时写成临时属性，最后去掉 `inst_data` 留下）
        if r.regions().is_empty() && !is_layout_anchor(ssa, o) && (r.results().len() == 1 || r.is::<vector::MultiDimReductionOp>()) {
            let v = r.results()[0];
            if (fixed_vector_dims(ctx, ssa.value(v).ty()).is_some() || r.is::<vector::MultiDimReductionOp>())
                && let Some(l) = ls.value(ssa, v)
            {
                results.push((o, 0, l));
            }
        }
        if r.is::<scf::For>() {
            let Some(&body) = ssa.region(r.regions()[0]).blocks().first() else { continue };
            let args = ssa.block(body).args().to_vec();
            let results = r.results().to_vec();
            let splits: Vec<Option<Split>> = results.iter().enumerate().map(|(i, &res)| split_of(ssa, &mut ls, args[i + 1], res)).collect();
            if splits.iter().any(Option::is_some) {
                out.push((o, Plan::Loop(splits)));
            }
            continue;
        }
        if r.is::<scf::If>() {
            let results = r.results().to_vec();
            let splits: Vec<Option<Split>> = results.iter().map(|&res| split_of(ssa, &mut ls, res, res)).collect();
            if splits.iter().any(Option::is_some) {
                out.push((o, Plan::If(splits)));
            }
            continue;
        }
        if tile::needs_unroll(ssa, &mut ls, o)
            && let Some(t) = tile::op_tile(cx, ssa, &mut ls, o)
        {
            out.push((o, Plan::Op(t)));
        }
    }
    out
}

/// 已拆的循环 / `scf.if`：新 op、各迭代参数（结果）的拆法；循环体与旧块参数个数（`scf.if` 没有）
struct Loop {
    op: OpId,
    splits: Vec<Option<Split>>,
    body: Option<BlockId>,
    old_args: usize,
}

/// 一组结果按拆法的类型与个数
fn split_types(rw: &Rewriter<'_, '_>, splits: &[Option<Split>], olds: &[ValueId]) -> Vec<Vec<Ty>> {
    let ctx = rw.ctx();
    splits
        .iter()
        .zip(olds)
        .map(|(s, &v)| {
            let ty = rw.ssa().value(v).ty();
            match s {
                None => alloc::vec![ty],
                Some(Split::Vector(t)) => {
                    let full = fixed_vector_dims(ctx, ty).unwrap_or_default();
                    let piece = ctx.vector(t, ctx.elem(ty));
                    alloc::vec![piece; crate::analysis::tile_offsets(&full, t).len()]
                }
                Some(Split::Desc(d)) => alloc::vec![d.clone()],
            }
        })
        .collect()
}

/// 拆 `scf.if`：新建结果拆开的 `scf.if`，两个区域整个搬过去，旧结果按分块记下（`scf.yield` 之后再改）
#[inline(never)]
fn split_if(rw: &mut Rewriter<'_, '_>, st: &mut State, loops: &mut Vec<Loop>, op: OpId, splits: Vec<Option<Split>>) -> bool {
    let Some(f) = rw.ssa().op(op).get::<scf::If>() else { return false };
    let olds = rw.ssa().op(op).results().to_vec();
    let groups = split_types(rw, &splits, &olds);
    let results_ty: Vec<Ty> = (&groups.concat()).iter().map(|t| t).copied().collect();
    let n = rw.create(&scf::If { condition: f.condition, results: results_ty, ..Default::default() }, op);
    for k in 0..2 {
        let (a, b) = (rw.ssa().op(op).regions()[k], rw.ssa().op(n).regions()[k]);
        rw.swap_regions(a, b);
    }
    let news = rw.ssa().op(n).results().to_vec();
    let mut k = 0;
    for (i, s) in splits.iter().enumerate() {
        let c = groups[i].len();
        let res = news[k..k + c].to_vec();
        match s {
            None => rw.replace_all_uses(olds[i], res[0]),
            Some(Split::Vector(t)) => st.vecs.push((olds[i], t.clone(), res)),
            Some(Split::Desc(_)) => st.descs.push((olds[i], res)),
        }
        k += c;
    }
    st.done.push(op);
    loops.push(Loop { op: n, splits, body: None, old_args: 0 });
    true
}

/// 拆循环：新建带拆开的初值的 `scf.for`，循环体整个搬过去，块参数补上新的，旧块参数与旧结果的使用按分块记下
#[inline(never)]
fn split_loop(rw: &mut Rewriter<'_, '_>, st: &mut State, loops: &mut Vec<Loop>, op: OpId, splits: Vec<Option<Split>>) -> bool {
    let ctx = rw.ctx();
    let Some(f) = rw.ssa().op(op).get::<scf::For>() else { return false };
    let mut inits = Vec::new();
    let mut types = Vec::new();
    for (i, s) in splits.iter().enumerate() {
        let v = f.init_args[i];
        match s {
            None => {
                inits.push(v);
                types.push(rw.ssa().value(v).ty());
            }
            Some(Split::Vector(t)) => {
                let Some(p) = unroll::tiles(rw, st, v, t, op) else { return false };
                let ty = ctx.vector(t, ctx.elem(rw.ssa().value(v).ty()));
                types.extend(p.iter().map(|_| ty.clone()));
                inits.extend(p);
            }
            Some(Split::Desc(ty)) => {
                let Some(p) = st.desc(v).filter(|p| p.len() == 1) else { return false };
                inits.extend(p);
                types.push(ty.clone());
            }
        }
    }
    let types_ty: Vec<Ty> = types.iter().map(|t| t).copied().collect();
    let new = scf::For { lower_bound: f.lower_bound, upper_bound: f.upper_bound, step: f.step, init_args: inits, unsigned_cmp: f.unsigned_cmp, results: types_ty, ..Default::default() };
    let n = rw.create(&new, op);
    let (old_r, new_r) = (rw.ssa().op(op).regions()[0], rw.ssa().op(n).regions()[0]);
    rw.swap_regions(old_r, new_r);
    let Some(&body) = rw.ssa().region(new_r).blocks().first() else { return false };
    let old_args = rw.ssa().block(body).args().to_vec();
    let new_results = rw.ssa().op(n).results().to_vec();
    let old_results = rw.ssa().op(op).results().to_vec();
    let mut k = 0;
    for (i, s) in splits.iter().enumerate() {
        let count = match s {
            Some(Split::Vector(t)) => {
                let full = fixed_vector_dims(ctx, rw.ssa().value(old_results[i]).ty()).unwrap_or_default();
                crate::analysis::tile_offsets(&full, t).len()
            }
            _ => 1,
        };
        let args: Vec<ValueId> = types[k..k + count].iter().map(|t| { let h_ty = t; rw.add_arg(body, *h_ty) }).collect();
        let res = new_results[k..k + count].to_vec();
        match s {
            None => {
                rw.replace_all_uses(old_args[i + 1], args[0]);
                rw.replace_all_uses(old_results[i], res[0]);
            }
            Some(Split::Vector(t)) => {
                st.vecs.push((old_args[i + 1], t.clone(), args));
                st.vecs.push((old_results[i], t.clone(), res));
            }
            Some(Split::Desc(_)) => {
                st.descs.push((old_args[i + 1], args));
                st.descs.push((old_results[i], res));
            }
        }
        k += count;
    }
    st.done.push(op);
    loops.push(Loop { op: n, splits, body: Some(body), old_args: old_args.len() - 1 });
    true
}

/// 已拆循环的 `scf.yield`：操作数换成各块
#[inline(never)]
fn split_yield(rw: &mut Rewriter<'_, '_>, st: &State, l: &Loop, y: OpId) -> bool {
    let Some(old) = rw.ssa().op(y).get::<scf::YieldOp>() else { return false };
    let mut vs = Vec::new();
    for (i, s) in l.splits.iter().enumerate() {
        let v = old.results[i];
        match s {
            None => vs.push(v),
            Some(Split::Vector(t)) => {
                let Some(p) = unroll::tiles(rw, st, v, t, y) else { return false };
                vs.extend(p);
            }
            Some(Split::Desc(_)) => {
                let Some(p) = st.desc(v) else { return false };
                vs.extend(p);
            }
        }
    }
    rw.create(&scf::YieldOp { results: vs, ..Default::default() }, y);
    rw.erase(y);
    true
}

/// 没展开的使用者还要整个值的，拼回去；删掉展开过的原 op 与旧块参数
/// 返回拼回整值时新建的 0 常量
#[inline(never)]
fn finish(rw: &mut Rewriter<'_, '_>, st: &State, loops: &[Loop]) -> Vec<OpId> {
    let mut zeros = Vec::new();
    for (v, t, pieces) in &st.vecs {
        let v = *v;
        if !rw.ssa().value(v).exists() {
            continue;
        }
        let users: Vec<OpId> = rw.ssa().value(v).uses().iter().map(|u| u.op).filter(|o| !st.done.contains(o)).collect();
        if users.is_empty() {
            continue;
        }
        let whole = match st.wholes.iter().find(|(x, _)| *x == v) {
            Some(&(_, w)) => w,
            None => {
                let full = rw.ty_of(v);
                let at = match rw.ssa().value(v).def() {
                    Def::Result(d, _) => At::Before(d),
                    Def::Arg(b, _) => At::Start(b),
                    Def::Forward(_) => continue,
                };
                let Some((w, z)) = unroll::assemble(rw, pieces, full, t, at) else { continue };
                zeros.push(z);
                w
            }
        };
        let done = &st.done;
        let uses: Vec<(OpId, usize)> = rw.ssa().value(v).uses().iter().filter(|u| !done.contains(&u.op)).map(|u| (u.op, u.index as usize)).collect();
        for (o, i) in uses {
            rw.set_operand(o, i, whole);
        }
    }
    for &o in st.done.iter().rev() {
        if rw.ssa().op(o).exists() && rw.ssa().op(o).results().iter().all(|&r| !rw.ssa().value(r).has_uses()) {
            rw.erase(o);
        }
    }
    for l in loops {
        let Some(body) = l.body else { continue };
        let idxs: Vec<usize> = (1..=l.old_args).collect();
        if idxs.iter().all(|&i| !rw.ssa().value(rw.ssa().block(body).args()[i]).has_uses()) {
            rw.erase_block_args(body, &idxs);
        }
    }
    zeros
}

/// 剩下的 op 上布局去掉 `inst_data`（MLIR `dropInstDataOnAttrs`）
#[inline(never)]
fn drop_inst_data(rw: &mut Rewriter<'_, '_>, root: OpId) {
    let ctx = rw.ctx();
    let ops: Vec<OpId> = rw.ssa().op(root).preorder().skip(1).collect();
    let drop = |a: &Option<Attr>| a.as_ref().and_then(|a| Layout::of(*a, ctx)).and_then(|l| l.drop_inst_data()).map(|l| l.attr(ctx));
    for o in ops {
        let r = rw.ssa().op(o);
        if let Some(x) = r.get::<xegpu::LoadNdOp>() {
            let layout = drop(&x.layout);
            if layout != x.layout {
                rw.update(o, &xegpu::LoadNdOp { layout, ..x });
            }
        } else if let Some(x) = r.get::<xegpu::StoreNdOp>() {
            let layout = drop(&x.layout);
            if layout != x.layout {
                rw.update(o, &xegpu::StoreNdOp { layout, ..x });
            }
        } else if let Some(x) = r.get::<xegpu::PrefetchNdOp>() {
            let layout = drop(&x.layout);
            if layout != x.layout {
                rw.update(o, &xegpu::PrefetchNdOp { layout, ..x });
            }
        } else if let Some(x) = r.get::<xegpu::DpasOp>() {
            let (a, b, c) = (drop(&x.layout_a), drop(&x.layout_b), drop(&x.layout_cd));
            if (&a, &b, &c) != (&x.layout_a, &x.layout_b, &x.layout_cd) {
                rw.update(o, &xegpu::DpasOp { layout_a: a, layout_b: b, layout_cd: c, ..x });
            }
        }
    }
}

impl Pass for XeGPUBlocking {
    fn name(&self) -> &str {
        "xegpu-blocking"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let ops: Vec<OpId> = ssa.op(op).preorder().skip(1).collect();
        let mut st = State::default();
        let plans = plan(cx, ssa, &ops, &mut st.result_layouts);
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        let mut loops: Vec<Loop> = Vec::new();
        let mut plans = plans.into_iter().peekable();
        for o in ops {
            if !rw.ssa().op(o).exists() {
                continue;
            }
            // 已拆循环的 `scf.yield`
            if rw.ssa().op(o).is::<scf::YieldOp>()
                && let Some(p) = rw.ssa().op(o).parent_op()
                && let Some(l) = loops.iter().find(|l| l.op == p)
            {
                split_yield(&mut rw, &st, l, o);
                continue;
            }
            let Some((_, p)) = plans.next_if(|(x, _)| *x == o) else { continue };
            match p {
                Plan::Loop(s) => {
                    split_loop(&mut rw, &mut st, &mut loops, o, s);
                }
                Plan::If(s) => {
                    split_if(&mut rw, &mut st, &mut loops, o, s);
                }
                Plan::Op(t) => {
                    let r = rw.ssa().op(o);
                    if r.is::<xegpu::CreateNdDescOp>() {
                        unroll::create_nd(&mut rw, &mut st, o, &t);
                    } else if r.is::<xegpu::LoadNdOp>() {
                        unroll::load_nd(&mut rw, &mut st, o, &t);
                    } else if r.is::<xegpu::StoreNdOp>() {
                        unroll::store_nd(&mut rw, &mut st, o, &t);
                    } else if r.is::<xegpu::PrefetchNdOp>() {
                        unroll::prefetch_nd(&mut rw, &mut st, o, &t);
                    } else if r.is::<xegpu::DpasOp>() {
                        unroll::dpas(&mut rw, &mut st, o, &t);
                    } else if r.is::<xegpu::DpasMxOp>() {
                        unroll::dpas_mx(&mut rw, &mut st, o, &t);
                    } else if r.is::<xegpu::LoadGatherOp>() {
                        unroll::load_gather(&mut rw, &mut st, o, &t);
                    } else if r.is::<xegpu::StoreScatterOp>() {
                        unroll::store_scatter(&mut rw, &mut st, o, &t);
                    } else if r.is::<xegpu::LoadMatrixOp>() {
                        unroll::load_matrix(&mut rw, &mut st, o, &t);
                    } else if r.is::<xegpu::StoreMatrixOp>() {
                        unroll::store_matrix(&mut rw, &mut st, o, &t);
                    } else if r.is::<xegpu::ConvertLayoutOp>() {
                        unroll::convert_layout(&mut rw, &mut st, o, &t);
                    } else if r.is::<vector::CreateMaskOp>() {
                        unroll::create_mask(&mut rw, &mut st, o, &t);
                    } else if r.is::<vector::ConstantMaskOp>() {
                        unroll::constant_mask(&mut rw, &mut st, o, &t);
                    } else if r.is::<vector::StepOp>() {
                        unroll::step(&mut rw, &mut st, o, &t);
                    } else if r.is::<vector::MultiDimReductionOp>() {
                        unroll::multi_reduction(&mut rw, &mut st, o, &t);
                    } else if r.is::<vector::TransposeOp>() {
                        unroll::transpose(&mut rw, &mut st, o, &t);
                    } else if r.is::<vector::BroadcastOp>() {
                        unroll::broadcast(&mut rw, &mut st, o, &t);
                    } else if tile::elementwise(cx, rw.ssa(), o) {
                        unroll::elementwise(&mut rw, &mut st, o, &t);
                    }
                }
            }
        }
        let zeros = finish(&mut rw, &st, &loops);
        drop_inst_data(&mut rw, op);
        drop(rw);
        // 没展开的非锚点 op 与逐元素克隆挂上 `layout_result_*`
        let mut attrs = core::mem::take(&mut st.attrs);
        for (o, i, l) in &st.result_layouts {
            if ssa.op(*o).exists() && !st.done.contains(o)
                && let Some(d) = l.drop_inst_data()
            {
                attrs.push((*o, *i, d.attr(ctx)));
            }
        }
        for (o, i, a) in attrs {
            if !ssa.op(o).exists() {
                continue;
            }
            let name = alloc::format!("layout_result_{i}");
            ssa.op_mut(o).edit(|op, ctx| op.set_attr(ctx.sym(&name), a));
        }
        self.cleanup.run(cx, ssa, op, exec)?;
        // 上游拼回整值是在展开（已折叠、提前常量）之后，最后一轮折叠时这些 0 常量才被提到所在函数开头
        for z in zeros {
            if !ssa.op(z).exists() {
                continue;
            }
            let Some(scope) = ssa.op(z).ancestors().find(|&p| cx.ctx().has_trait(ssa.op(p).data(), Traits::IS_ISOLATED_FROM_ABOVE)) else { continue };
            let Some(&r) = ssa.op(scope).regions().first() else { continue };
            let Some(&b) = ssa.region(r).blocks().first() else { continue };
            if ssa.block(b).first_op() != Some(z) {
                ssa.op_mut(z).move_to(At::Start(b));
            }
        }
        Ok(())
    }
}
