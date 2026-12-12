//! `xegpu-blocking`（MLIR `XeGPUBlocking.cpp`）：按布局的 `inst_data` 把子组级的 xegpu / vector op 拆成指令大小的块。
//!
//! 1. 布局反推（[`recover`]）：锚点 op 自带布局，其余值从使用点推；
//! 2. 每个 op 的块形状与要不要展开（[`tile`]）；
//! 3. 按程序顺序展开（[`unroll`]）：`create_nd_tdesc`、`load_nd`、`store_nd`、`prefetch_nd`、`dpas`、逐元素 op；
//!    `scf.for` 的迭代参数（向量按块、描述符换成块形状）一拆多（MLIR `populateSCFStructuralTypeConversions`）；
//! 4. 没展开的使用者要整个值时拼回去，删掉原 op；剩下 op 的布局属性去掉 `inst_data`，最后折叠一遍。

mod recover;
mod tile;
mod unroll;

use alloc::vec::Vec;

use mlircontext::{BlockId, OpId, Type, ValueId};
use mlirformat::dialects::{scf, xegpu};
use mlirformat::{At, Def, Exec, SsaCfg};

use super::common::fixed_dims;
use super::layout::{Layout, TensorDesc};
use crate::passes::Canonicalize;
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};
use recover::Layouts;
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
        Self { cleanup: Canonicalize::new().top_down(false), behaviors: Behaviors::upstream() }
    }
}

/// 要做的展开
enum Plan {
    /// op 按块形状展开
    Op(Vec<i64>),
    /// 循环各迭代参数怎么拆：`None` 不动；向量给块形状；描述符给新类型
    Loop(Vec<Option<Split>>),
}

#[derive(Clone)]
enum Split {
    Vector(Vec<i64>),
    Desc(Type<'static>),
}

/// 循环迭代参数的拆法
fn split_of(ssa: &SsaCfg<'_>, ls: &mut Layouts, arg: ValueId, res: ValueId) -> Option<Split> {
    let ty = ssa.value(arg).ty().owned();
    let layout = ls.value(ssa, arg).or_else(|| ls.value(ssa, res));
    if let Some(td) = TensorDesc::parse(&ty) {
        let l = td.layout.clone()?;
        let inst = l.inst_data();
        if inst.is_empty() || !l.for_subgroup() {
            return None;
        }
        let mut d = td;
        d.shape = inst;
        d.layout = l.drop_inst_data();
        return Some(Split::Desc(d.ty()));
    }
    let dims = fixed_dims(&ty)?;
    let l = layout.filter(Layout::for_subgroup)?;
    let inst = l.inst_data();
    (!inst.is_empty() && inst != dims && inst.len() == dims.len() && dims.iter().zip(&inst).all(|(d, t)| *t > 0 && d % t == 0)).then_some(Split::Vector(inst))
}

fn plan(cx: PassCx<'_>, ssa: &SsaCfg<'_>, ops: &[OpId]) -> Vec<(OpId, Plan)> {
    let mut ls = Layouts::default();
    let mut out = Vec::new();
    for &o in ops {
        let r = ssa.op(o);
        if r.is::<scf::For>() {
            let Some(&body) = ssa.region(r.region(0)).blocks().first() else { continue };
            let args = ssa.block(body).args().to_vec();
            let results = r.results().to_vec();
            let splits: Vec<Option<Split>> = results.iter().enumerate().map(|(i, &res)| split_of(ssa, &mut ls, args[i + 1], res)).collect();
            if splits.iter().any(Option::is_some) {
                out.push((o, Plan::Loop(splits)));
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

/// 已拆的循环：新 op、各迭代参数的拆法
struct Loop {
    op: OpId,
    splits: Vec<Option<Split>>,
    body: BlockId,
    old_args: usize,
}

/// 拆循环：新建带拆开的初值的 `scf.for`，循环体整个搬过去，块参数补上新的，旧块参数与旧结果的使用按分块记下
fn split_loop(rw: &mut Rewriter<'_, '_>, st: &mut State, loops: &mut Vec<Loop>, op: OpId, splits: Vec<Option<Split>>) -> bool {
    let Some(f) = rw.ssa().op(op).get::<scf::For>() else { return false };
    let mut inits = Vec::new();
    let mut types = Vec::new();
    for (i, s) in splits.iter().enumerate() {
        let v = f.init_args[i];
        match s {
            None => {
                inits.push(v);
                types.push(rw.ssa().value(v).ty().owned());
            }
            Some(Split::Vector(t)) => {
                let Some(p) = unroll::tiles(rw, st, v, t, op) else { return false };
                let ty = Type::vector(t, &[], rw.ssa().value(v).ty().element_type().owned());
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
    let new = scf::For { lower_bound: f.lower_bound, upper_bound: f.upper_bound, step: f.step, init_args: inits, unsigned_cmp: f.unsigned_cmp, results: types.clone(), ..Default::default() };
    let n = rw.create(&new, op);
    let (old_r, new_r) = (rw.ssa().op(op).region(0), rw.ssa().op(n).region(0));
    rw.swap_regions(old_r, new_r);
    let Some(&body) = rw.ssa().region(new_r).blocks().first() else { return false };
    let old_args = rw.ssa().block(body).args().to_vec();
    let new_results = rw.ssa().op(n).results().to_vec();
    let old_results = rw.ssa().op(op).results().to_vec();
    let mut k = 0;
    for (i, s) in splits.iter().enumerate() {
        let count = match s {
            Some(Split::Vector(t)) => {
                let full = fixed_dims(rw.ssa().value(old_results[i]).ty()).unwrap_or_default();
                super::common::tile_offsets(&full, t).len()
            }
            _ => 1,
        };
        let args: Vec<ValueId> = types[k..k + count].iter().map(|t| rw.add_arg(body, t.clone())).collect();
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
    loops.push(Loop { op: n, splits, body, old_args: old_args.len() - 1 });
    true
}

/// 已拆循环的 `scf.yield`：操作数换成各块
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
fn finish(rw: &mut Rewriter<'_, '_>, st: &State, loops: &[Loop]) {
    for (v, t, pieces) in &st.vecs {
        let v = *v;
        if !rw.ssa().value(v).exists() {
            continue;
        }
        let users: Vec<OpId> = rw.ssa().value(v).uses().iter().map(|u| u.op).filter(|o| !st.done.contains(o)).collect();
        if users.is_empty() {
            continue;
        }
        let full = rw.ssa().value(v).ty().owned();
        let at = match rw.ssa().value(v).def() {
            Def::Result(d, _) => At::Before(d),
            Def::Arg(b, _) => At::Start(b),
            Def::Forward => continue,
        };
        let Some(whole) = unroll::assemble(rw, pieces, &full, t, at) else { continue };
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
        let idxs: Vec<usize> = (1..=l.old_args).collect();
        if idxs.iter().all(|&i| !rw.ssa().value(rw.ssa().block(l.body).args()[i]).has_uses()) {
            rw.erase_block_args(l.body, &idxs);
        }
    }
}

/// 剩下的 op 上布局去掉 `inst_data`（MLIR `dropInstDataOnAttrs`）
fn drop_inst_data(rw: &mut Rewriter<'_, '_>, root: OpId) {
    let ops: Vec<OpId> = rw.ssa().op(root).preorder().skip(1).collect();
    let drop = |a: &Option<mlircontext::Attribute<'static>>| a.as_ref().and_then(Layout::of_attr).and_then(|l| l.drop_inst_data()).map(|l| l.attr());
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

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let ops: Vec<OpId> = ssa.op(op).preorder().skip(1).collect();
        let plans = plan(cx, ssa, &ops);
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        let mut st = State::default();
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
                    } else if tile::elementwise(cx, rw.ssa(), o) {
                        unroll::elementwise(&mut rw, &mut st, o, &t);
                    }
                }
            }
        }
        finish(&mut rw, &st, &loops);
        drop_inst_data(&mut rw, op);
        drop(rw);
        self.cleanup.run(cx, ssa, op, exec)
    }
}
