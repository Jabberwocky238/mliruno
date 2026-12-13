//! `AffineToScf`：affine → scf + arith + memref / vector（对应 MLIR 的 `-lower-affine`）。
//!
//! 仿射表达式展开成 `index` 上的 arith 运算（操作数先维度后符号）：
//! - `mod`：`r = a % b; r < 0 ? r + b : r`（结果非负）；
//! - `floordiv`：`a < 0 ? -1 - ((-1 - a) / b) : a / b`；
//! - `ceildiv`：`a <= 0 ? -((-a) / b) : (a - 1) / b + 1`。
//!
//! op：`affine.apply` 换成展开后的值；`affine.min` / `max` 逐项取 `arith.minsi` / `maxsi`；
//! `affine.for` → `scf.for`（下界取各项最大、上界取各项最小）；`affine.if` → `scf.if`（每个约束 `e == 0` 或 `e >= 0`，
//! 全部相与）；`affine.parallel`（无归约）→ `scf.parallel`；`affine.yield` → `scf.yield` / `scf.reduce`；
//! `affine.load` / `store` → `memref.load` / `store`，`affine.vector_load` / `vector_store` → `vector.load` / `store`，
//! `affine.prefetch` → `memref.prefetch`；`affine.linearize_index` / `delinearize_index` 展开成乘加与除余。
//!
//! 不转：有归约的 `affine.parallel`、`affine.dma_*`，留下报错。
//!
//! 任务拆分：隔离的子 op（函数）各自一个任务，经 `exec` 并行（[`Split`]）。

use alloc::vec::Vec;

use mlircontext::{AffineBin, AffineExpr, AffineMap, AffineSet, Attribute, OpId, RegionId, Str, Type, ValueId};
use mlirformat::dialects::{affine, arith, memref, scf, vector};
use mlirformat::{At, Exec, SsaCfg};

use super::{Build, Split};
use crate::{Pass, PassCx, PassError};

/// affine → scf + arith + memref / vector
#[derive(Debug, Default, Clone, Copy)]
pub struct AffineToScf;

impl AffineToScf {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for AffineToScf {
    fn name(&self) -> &str {
        "lower-affine"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let name = self.name();
        let behaviors = crate::behaviors::Behaviors::upstream();
        Split::run(name, cx, ssa, op, exec, &|ssa: &mut SsaCfg<'a>, root: OpId, skip: &[OpId]| {
            // 同 MLIR 的部分转换：合法方言（arith / memref / scf / vector）以外、也不是 affine 的 op 先试折叠（见
            // `fold_first`），例如 `llvm.extractvalue` 沿 `insertvalue` 链取到的值；affine op 照上游只展开不折
            for o in Split::ops_within(ssa, root, skip) {
                let name = ssa.op(o).name();
                if ssa.op(o).exists() && !Self::legal(name) && !name.starts_with("affine.") {
                    super::fold_first(cx, &behaviors, ssa, o, &|n: &str| !n.starts_with("affine."));
                }
            }
            Self::work(name, cx, ssa, root, skip)
        })
    }
}

impl AffineToScf {
    /// 本转换的合法方言（MLIR `LowerAffine` 的 `addLegalDialect`）
    fn legal(name: &str) -> bool {
        ["arith.", "memref.", "scf.", "vector."].iter().any(|p| name.starts_with(p))
    }

    /// 一个任务：转换 `root` 内部（`skip` 的内部除外）的 affine op
    fn work(pass: &str, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, skip: &[OpId]) -> Result<(), PassError> {
        let ops: Vec<OpId> = Split::ops_within(ssa, root, skip).into_iter().filter(|&o| ssa.op(o).name().starts_with("affine.")).collect();
        let mut b = Build::new(ssa, cx.dialects());
        for o in ops {
            if !b.ssa.op(o).exists() {
                continue;
            }
            let at = At::Before(o);
            if let Some(x) = b.ssa.op(o).get::<affine::ApplyOp>() {
                let Some(map) = map_of(&x.map) else { continue };
                let v = Expand::new(&mut b, &x.map_operands, map.dims, at).expr(&map.results[0]);
                b.ssa.op_mut(o).replace(&[v]);
            } else if let Some(x) = b.ssa.op(o).get::<affine::MinOp>() {
                let Some(map) = map_of(&x.map) else { continue };
                let v = Expand::new(&mut b, &x.operands, map.dims, at).fold(&map.results, false);
                b.ssa.op_mut(o).replace(&[v]);
            } else if let Some(x) = b.ssa.op(o).get::<affine::MaxOp>() {
                let Some(map) = map_of(&x.map) else { continue };
                let v = Expand::new(&mut b, &x.operands, map.dims, at).fold(&map.results, true);
                b.ssa.op_mut(o).replace(&[v]);
            } else if let Some(x) = b.ssa.op(o).get::<affine::ForOp>() {
                lower_for(&mut b, o, &x);
            } else if let Some(x) = b.ssa.op(o).get::<affine::IfOp>() {
                lower_if(&mut b, o, &x);
            } else if let Some(x) = b.ssa.op(o).get::<affine::ParallelOp>() {
                lower_parallel(&mut b, o, &x);
            } else if let Some(x) = b.ssa.op(o).get::<affine::LoadOp>() {
                let Some(indices) = indices(&mut b, &x.map, &x.indices, at) else { continue };
                let ty = b.ty(b.ssa.op(o).result(0));
                let v = b.value(&memref::LoadOp { memref: x.memref, indices, result: ty, ..Default::default() }, at);
                b.ssa.op_mut(o).replace(&[v]);
            } else if let Some(x) = b.ssa.op(o).get::<affine::StoreOp>() {
                let Some(indices) = indices(&mut b, &x.map, &x.indices, at) else { continue };
                b.op(&memref::StoreOp { value: x.value, memref: x.memref, indices, ..Default::default() }, at);
                b.ssa.op_mut(o).erase();
            } else if let Some(x) = b.ssa.op(o).get::<affine::VectorLoadOp>() {
                let Some(indices) = indices(&mut b, &x.map, &x.indices, at) else { continue };
                let ty = b.ty(b.ssa.op(o).result(0));
                let v = b.value(&vector::LoadOp { base: x.memref, indices, result: ty, ..Default::default() }, at);
                b.ssa.op_mut(o).replace(&[v]);
            } else if let Some(x) = b.ssa.op(o).get::<affine::VectorStoreOp>() {
                let Some(indices) = indices(&mut b, &x.map, &x.indices, at) else { continue };
                b.op(&vector::StoreOp { value_to_store: x.value, base: x.memref, indices, ..Default::default() }, at);
                b.ssa.op_mut(o).erase();
            } else if let Some(x) = b.ssa.op(o).get::<affine::PrefetchOp>() {
                let Some(indices) = indices(&mut b, &x.map, &x.indices, at) else { continue };
                b.op(
                    &memref::PrefetchOp {
                        memref: x.memref,
                        indices,
                        is_write: x.is_write.clone(),
                        locality_hint: x.locality_hint.clone(),
                        is_data_cache: x.is_data_cache.clone(),
                        ..Default::default()
                    },
                    at,
                );
                b.ssa.op_mut(o).erase();
            } else if let Some(x) = b.ssa.op(o).get::<affine::DmaStartOp>() {
                if !lower_dma_start(&mut b, o, &x) {
                    continue;
                }
            } else if let Some(x) = b.ssa.op(o).get::<affine::DmaWaitOp>() {
                let Some(m) = map_of(&x.tag_map) else { continue };
                let n = (m.dims + m.syms) as usize;
                let Some(tag_indices) = indices(&mut b, &x.tag_map, &x.operands[1..1 + n], at) else { continue };
                b.op(&memref::DmaWaitOp { tag_mem_ref: x.operands[0], tag_indices, num_elements: x.operands[1 + n], ..Default::default() }, at);
                b.ssa.op_mut(o).erase();
            } else if let Some(x) = b.ssa.op(o).get::<affine::LinearizeIndexOp>() {
                let v = linearize(&mut b, &x, at);
                b.ssa.op_mut(o).replace(&[v]);
            } else if let Some(x) = b.ssa.op(o).get::<affine::DelinearizeIndexOp>() {
                let vs = delinearize(&mut b, o, &x, at);
                b.ssa.op_mut(o).replace(&vs);
            }
        }
        // 同 MLIR：部分转换、affine 不是非法方言，转不了的（如不支持的归约）原样留着
        let _ = pass;
        Ok(())
    }
}

fn map_of(a: &Attribute<'_>) -> Option<AffineMap> {
    AffineMap::try_from(a).ok()
}

/// 访存 op 的下标：映射作用在下标操作数上
fn indices(b: &mut Build<'_, '_>, map: &Attribute<'_>, operands: &[ValueId], at: At) -> Option<Vec<ValueId>> {
    let map = map_of(map)?;
    let mut e = Expand::new(b, operands, map.dims, at);
    Some(map.results.iter().map(|r| e.expr(r)).collect())
}

/// 仿射表达式 → arith：维度取 `operands[..dims]`，符号取 `operands[dims..]`，新 op 都插在 `at`
struct Expand<'x, 's, 'a> {
    b: &'x mut Build<'s, 'a>,
    operands: Vec<ValueId>,
    dims: u32,
    at: At,
    /// 常量操作数折进表达式（各操作数是常量时的值）
    consts: Vec<Option<i64>>,
}

impl<'x, 's, 'a> Expand<'x, 's, 'a> {
    fn new(b: &'x mut Build<'s, 'a>, operands: &[ValueId], dims: u32, at: At) -> Self {
        Self { b, operands: operands.to_vec(), dims, at, consts: Vec::new() }
    }

    /// 同 [`Expand::new`]，先把常量操作数折进表达式、常量子式算出来：MLIR 转换驱动在套规则前先折叠，
    /// `affine.parallel` 的 fold（`canonicalizeLoopBounds` → `canonicalizeMapAndOperands`）把常量操作数换成
    /// 常量表达式，展开后常量是新物化的
    fn folding(b: &'x mut Build<'s, 'a>, operands: &[ValueId], dims: u32, at: At) -> Self {
        let consts = operands
            .iter()
            .map(|&v| {
                let c = b.ssa.op(b.ssa.value(v).defining_op()?).get::<arith::Constant>()?;
                let Attribute::Int { lit, .. } = &c.value else { return None };
                lit.trim().parse().ok()
            })
            .collect();
        Self { b, operands: operands.to_vec(), dims, at, consts }
    }

    /// 表达式在常量操作数下的值（有非常量部分或除零时为 `None`）
    fn value_of(&self, e: &AffineExpr) -> Option<i64> {
        match e {
            AffineExpr::Dim(i) => *self.consts.get(*i as usize)?,
            AffineExpr::Sym(j) => *self.consts.get((self.dims + j) as usize)?,
            AffineExpr::Const(v) => Some(*v),
            AffineExpr::Bin(k, l, r) => {
                let (a, b) = (self.value_of(l)?, self.value_of(r)?);
                match k {
                    AffineBin::Add => a.checked_add(b),
                    AffineBin::Mul => a.checked_mul(b),
                    AffineBin::Mod => (b > 0).then(|| a.rem_euclid(b)),
                    AffineBin::FloorDiv => {
                        let q = a.checked_div(b)?;
                        Some(if a % b != 0 && (a < 0) != (b < 0) { q - 1 } else { q })
                    }
                    AffineBin::CeilDiv => {
                        let q = a.checked_div(b)?;
                        Some(if a % b != 0 && (a < 0) == (b < 0) { q + 1 } else { q })
                    }
                }
            }
        }
    }

    fn constant(&mut self, v: i64) -> ValueId {
        self.b.value(
            &arith::Constant {
                value: Attribute::Int { lit: Str::from(alloc::format!("{v}")), ty: Some(Type::Index) },
                result: Type::Index,
                ..Default::default()
            },
            self.at,
        )
    }

    fn cmp(&mut self, predicate: arith::CmpIPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.b.value(&arith::CmpI { predicate, lhs, rhs, result: Type::I1, ..Default::default() }, self.at)
    }

    fn select(&mut self, condition: ValueId, t: ValueId, f: ValueId) -> ValueId {
        self.b.value(&arith::Select { condition, true_value: t, false_value: f, result: Type::Index, ..Default::default() }, self.at)
    }

    fn add(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.b.value(&arith::AddI { lhs, rhs, result: Type::Index, ..Default::default() }, self.at)
    }

    fn sub(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.b.value(&arith::SubI { lhs, rhs, result: Type::Index, ..Default::default() }, self.at)
    }

    fn mul(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.b.value(&arith::MulI { lhs, rhs, result: Type::Index, ..Default::default() }, self.at)
    }

    /// 仿射表达式里的乘法带 `overflow<nsw>`（同 MLIR `AffineApplyExpander::visitMulExpr`）
    fn mul_nsw(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.b.value(&arith::MulI { lhs, rhs, overflow_flags: mlirformat::OverflowFlags::NSW, result: Type::Index, ..Default::default() }, self.at)
    }

    fn div(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.b.value(&arith::DivSI { lhs, rhs, result: Type::Index, ..Default::default() }, self.at)
    }

    fn expr(&mut self, e: &AffineExpr) -> ValueId {
        use arith::CmpIPredicate::{sle, slt};
        if let Some(v) = self.value_of(e) {
            return match e {
                // 本身就是常量操作数的维 / 符号：折成新常量
                AffineExpr::Dim(_) | AffineExpr::Sym(_) | AffineExpr::Bin(..) => self.constant(v),
                AffineExpr::Const(_) => self.constant(v),
            };
        }
        match e {
            AffineExpr::Dim(i) => self.operands[*i as usize],
            AffineExpr::Sym(j) => self.operands[(self.dims + j) as usize],
            AffineExpr::Const(v) => self.constant(*v),
            AffineExpr::Bin(k, l, r) => {
                let a = self.expr(l);
                let c = self.expr(r);
                match k {
                    AffineBin::Add => self.add(a, c),
                    AffineBin::Mul => self.mul_nsw(a, c),
                    AffineBin::Mod => {
                        let rem = self.b.value(&arith::RemSI { lhs: a, rhs: c, result: Type::Index, ..Default::default() }, self.at);
                        let zero = self.constant(0);
                        let neg = self.cmp(slt, rem, zero);
                        let fixed = self.add(rem, c);
                        self.select(neg, fixed, rem)
                    }
                    AffineBin::FloorDiv => {
                        let zero = self.constant(0);
                        let minus_one = self.constant(-1);
                        let neg = self.cmp(slt, a, zero);
                        let flipped = self.sub(minus_one, a);
                        let x = self.select(neg, flipped, a);
                        let q = self.div(x, c);
                        let fixed = self.sub(minus_one, q);
                        self.select(neg, fixed, q)
                    }
                    AffineBin::CeilDiv => {
                        let zero = self.constant(0);
                        let one = self.constant(1);
                        let nonpos = self.cmp(sle, a, zero);
                        let negated = self.sub(zero, a);
                        let dec = self.sub(a, one);
                        let x = self.select(nonpos, negated, dec);
                        let q = self.div(x, c);
                        let neg_q = self.sub(zero, q);
                        let inc_q = self.add(q, one);
                        self.select(nonpos, neg_q, inc_q)
                    }
                }
            }
        }
    }

    /// 各项的最大（`max`）或最小值
    fn fold(&mut self, es: &[AffineExpr], max: bool) -> ValueId {
        let mut acc = self.expr(&es[0]);
        for e in &es[1..] {
            let v = self.expr(e);
            acc = if max {
                self.b.value(&arith::MaxSI { lhs: acc, rhs: v, result: Type::Index, ..Default::default() }, self.at)
            } else {
                self.b.value(&arith::MinSI { lhs: acc, rhs: v, result: Type::Index, ..Default::default() }, self.at)
            };
        }
        acc
    }
}

/// region `r` 的块里结尾是 `affine.yield` 的，换成 `scf.yield`（同样的值）
fn yields_to_scf(b: &mut Build<'_, '_>, r: RegionId) {
    for blk in b.ssa.region(r).blocks().to_vec() {
        let Some(t) = b.ssa.block(blk).last_op() else { continue };
        if b.ssa.op(t).get::<affine::YieldOp>().is_none() {
            continue;
        }
        let results = b.ssa.op(t).operands().to_vec();
        b.op(&scf::YieldOp { results, ..Default::default() }, At::Before(t));
        b.ssa.op_mut(t).erase();
    }
}

/// 把 `from` 的块搬进新 op `to` 的第 `i` 个 region
fn take_region(b: &mut Build<'_, '_>, from: RegionId, to: OpId, i: usize) -> RegionId {
    let r = b.ssa.op(to).region(i);
    b.ssa.region_mut(from).splice(r, 0);
    r
}

fn result_types(b: &Build<'_, '_>, op: OpId) -> Vec<Type<'static>> {
    b.ssa.op(op).results().iter().map(|&v| b.ty(v)).collect()
}

fn lower_for(b: &mut Build<'_, '_>, op: OpId, f: &affine::ForOp) {
    let (Some(lb), Some(ub)) = (map_of(&f.lower_bound_map), map_of(&f.upper_bound_map)) else { return };
    let at = At::Before(op);
    let lower_bound = Expand::new(b, &f.lower_bound_operands, lb.dims, at).fold(&lb.results, true);
    let upper_bound = Expand::new(b, &f.upper_bound_operands, ub.dims, at).fold(&ub.results, false);
    let step = Expand::new(b, &[], 0, at).constant(f.step_value());
    let results = result_types(b, op);
    let n = b.op(&scf::For { lower_bound, upper_bound, step, init_args: f.inits.clone(), results, ..Default::default() }, at);
    let r = take_region(b, f.region, n, 0);
    yields_to_scf(b, r);
    let vs = b.ssa.op(n).results().to_vec();
    b.ssa.op_mut(op).replace(&vs);
}

fn lower_if(b: &mut Build<'_, '_>, op: OpId, i: &affine::IfOp) {
    let Ok(set) = AffineSet::try_from(&i.condition) else { return };
    let at = At::Before(op);
    let condition = {
        let mut e = Expand::new(b, &i.operands, set.dims, at);
        let mut acc: Option<ValueId> = None;
        // 0 先建、各约束共用（同 MLIR `AffineIfLowering`）
        let zero = e.constant(0);
        for (c, eq) in &set.constraints {
            let v = e.expr(c);
            let p = if *eq { arith::CmpIPredicate::eq } else { arith::CmpIPredicate::sge };
            let t = e.cmp(p, v, zero);
            acc = Some(match acc {
                Some(a) => e.b.value(&arith::AndI { lhs: a, rhs: t, result: Type::I1, ..Default::default() }, at),
                None => t,
            });
        }
        match acc {
            Some(a) => a,
            None => e.b.value(&arith::Constant { value: Attribute::Bool(true), result: Type::I1, ..Default::default() }, at),
        }
    };
    let results = result_types(b, op);
    let n = b.op(&scf::If { condition, results, ..Default::default() }, at);
    let t = take_region(b, i.then_region, n, 0);
    let e = take_region(b, i.else_region, n, 1);
    yields_to_scf(b, t);
    yields_to_scf(b, e);
    let vs = b.ssa.op(n).results().to_vec();
    b.ssa.op_mut(op).replace(&vs);
}

/// 一维一组的界：`groups[d]` 个表达式取最大（下界）或最小（上界）
/// 各维的下界（各项最大）与上界（各项最小）；逐维先下界后上界地建（同 MLIR 的建立顺序）
fn bounds(b: &mut Build<'_, '_>, (lm, lg, lo): (&AffineMap, &[i64], &[ValueId]), (um, ug, up): (&AffineMap, &[i64], &[ValueId]), at: At) -> (Vec<ValueId>, Vec<ValueId>) {
    let (mut lower, mut upper) = (Vec::with_capacity(lg.len()), Vec::with_capacity(ug.len()));
    let (mut kl, mut ku) = (0usize, 0usize);
    for (&gl, &gu) in lg.iter().zip(ug) {
        let (gl, gu) = (gl as usize, gu as usize);
        lower.push(Expand::folding(b, lo, lm.dims, at).fold(&lm.results[kl..kl + gl], true));
        upper.push(Expand::folding(b, up, um.dims, at).fold(&um.results[ku..ku + gu], false));
        kl += gl;
        ku += gu;
    }
    (lower, upper)
}

/// 整数数组属性 `[1, 2]`（`steps`、`reductions`）
fn ints(a: &Attribute<'_>) -> Vec<i64> {
    match a {
        Attribute::Array(xs) => xs.iter().filter_map(|x| if let Attribute::Int { lit, .. } = x { lit.trim().parse().ok() } else { None }).collect(),
        _ => Vec::new(),
    }
}

/// 界的分组 `dense<[1, 2]> : tensor<2xi32>` / 等值的 `dense<1> : tensor<Nxi32>`：每组的表达式个数
fn groups(a: &Attribute<'_>) -> Vec<i64> {
    let Attribute::Builtin { name, body, ty: Some(t) } = a else { return Vec::new() };
    let n = t.shape().and_then(|s| s.first()).map_or(0, |d| if let mlircontext::Dim::Static(k) = d { *k as usize } else { 0 });
    let inner = body.trim().trim_start_matches('<').trim_end_matches('>').trim();
    if &**name != "dense" || inner.is_empty() {
        return Vec::new();
    }
    match inner.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
        Some(list) => list.split(',').filter_map(|x| x.trim().parse().ok()).collect(),
        None => alloc::vec![inner.parse().unwrap_or(1); n],
    }
}

/// `affine.parallel` → `scf.parallel`（同 MLIR `AffineParallelLowering`）：下界取各项最大、上界取最小，步长建常量；
/// 有归约时初值是各归约的单位元，`affine.yield` 换成带各归约体（`arith` 运算 + `scf.reduce.return`）的 `scf.reduce`
fn lower_parallel(b: &mut Build<'_, '_>, op: OpId, p: &affine::ParallelOp) {
    let kinds = ints(&p.reductions);
    let results = b.ssa.op(op).results().to_vec();
    // 归约种类都支持（有单位元）才转，先查好再建 op，转不了不留下半截
    if kinds.len() != results.len() || kinds.iter().zip(&results).any(|(&k, &r)| identity(k, &b.ty(r)).is_none()) {
        return;
    }
    let (Some(lm), Some(um)) = (map_of(&p.lower_bounds_map), map_of(&p.upper_bounds_map)) else { return };
    let at = At::Before(op);
    let n_lower = (lm.dims + lm.syms) as usize;
    let (lo_ops, up_ops) = p.map_operands.split_at(n_lower.min(p.map_operands.len()));
    let lg = groups(&p.lower_bounds_groups);
    let ug = groups(&p.upper_bounds_groups);
    let (lower_bound, upper_bound) = bounds(b, (&lm, &lg, lo_ops), (&um, &ug, up_ops), at);
    let step = {
        let mut e = Expand::new(b, &[], 0, at);
        ints(&p.steps).into_iter().map(|s| e.constant(s)).collect()
    };
    let mut init_vals = Vec::with_capacity(kinds.len());
    for (&k, &r) in kinds.iter().zip(&results) {
        let ty = b.ty(r);
        let Some(value) = identity(k, &ty) else { return };
        init_vals.push(b.value(&arith::Constant { value, result: ty, ..Default::default() }, at));
    }
    let tys: Vec<Type<'static>> = results.iter().map(|&r| b.ty(r)).collect();
    let n = b.op(&scf::ParallelOp { lower_bound, upper_bound, step, init_vals, results: tys.clone(), ..Default::default() }, at);
    let r = take_region(b, p.region, n, 0);
    let last = *b.ssa.region(r).blocks().last().expect("循环体有块");
    if let Some(t) = b.ssa.block(last).last_op()
        && b.ssa.op(t).get::<affine::YieldOp>().is_some()
    {
        let operands = b.ssa.op(t).operands().to_vec();
        // 建 op 只看 region 的个数：先借几个空 region 占位，建好后丢掉
        let holders: Vec<RegionId> = kinds.iter().map(|_| b.ssa.create_region()).collect();
        let red = b.op(&scf::ReduceOp { operands, reductions: holders.clone(), ..Default::default() }, At::Before(t));
        for h in holders {
            b.ssa.region_mut(h).erase();
        }
        for (i, (&k, ty)) in kinds.iter().zip(&tys).enumerate() {
            let rr = b.ssa.op(red).region(i);
            let blk = b.ssa.region_mut(rr).add_block();
            let lhs = b.ssa.block_mut(blk).add_arg(ty.clone(), None);
            let rhs = b.ssa.block_mut(blk).add_arg(ty.clone(), None);
            let v = reduction(b, k, lhs, rhs, ty, At::End(blk));
            b.op(&scf::ReduceReturnOp { result: v, ..Default::default() }, At::End(blk));
        }
        b.ssa.op_mut(t).erase();
    }
    let news = b.ssa.op(n).results().to_vec();
    b.ssa.op_mut(op).replace(&news);
}

/// 归约的单位元（同 MLIR `arith::getIdentityValueAttr`，不限有限值）；`kind` 是 `AtomicRMWKind` 的编号
fn identity(kind: i64, ty: &Type<'static>) -> Option<Attribute<'static>> {
    use memref::AtomicRMWKind as K;
    use mlirformat::Cases;
    let int = |lit: alloc::string::String| Some(Attribute::Int { lit: Str::from(lit), ty: Some(ty.clone()) });
    let float = |lit: &str| Some(Attribute::Float { lit: Str::from(alloc::string::String::from(lit)), ty: Some(ty.clone()) });
    let width = match ty {
        Type::Index => 64,
        Type::Integer { width, .. } => *width,
        _ => 0,
    };
    // 浮点的 ±inf、±NaN 按位写（同 MLIR 的打印）
    let bits = |neg_inf: bool, inf: bool, nan_neg: bool| -> Option<&'static str> {
        let Type::Float(k) = ty else { return None };
        use mlircontext::FloatKind as F;
        Some(match (k, neg_inf, inf, nan_neg) {
            (F::F32, true, _, _) => "0xFF800000",
            (F::F32, _, true, _) => "0x7F800000",
            (F::F32, _, _, true) => "0xFFC00000",
            (F::F32, _, _, false) => "0x7FC00000",
            (F::F64, true, _, _) => "0xFFF0000000000000",
            (F::F64, _, true, _) => "0x7FF0000000000000",
            (F::F64, _, _, true) => "0xFFF8000000000000",
            (F::F64, _, _, false) => "0x7FF8000000000000",
            (F::F16, true, _, _) => "0xFC00",
            (F::F16, _, true, _) => "0x7C00",
            (F::F16, _, _, true) => "0xFE00",
            (F::F16, _, _, false) => "0x7E00",
            (F::BF16, true, _, _) => "0xFF80",
            (F::BF16, _, true, _) => "0x7F80",
            (F::BF16, _, _, true) => "0xFFC0",
            (F::BF16, _, _, false) => "0x7FC0",
            _ => return None,
        })
    };
    match K::from_index(kind)? {
        K::addf => float("0.000000e+00"),
        K::addi | K::maxu | K::ori | K::xori => int(alloc::string::String::from("0")),
        K::andi | K::minu => int(alloc::string::String::from("-1")),
        K::maxs if width > 0 => int(alloc::format!("{}", if width >= 64 { i64::MIN as i128 } else { -(1i128 << (width - 1)) })),
        K::mins if width > 0 => int(alloc::format!("{}", if width >= 64 { i64::MAX as i128 } else { (1i128 << (width - 1)) - 1 })),
        K::muli => int(alloc::string::String::from("1")),
        K::mulf => float("1.000000e+00"),
        K::maximumf => float(bits(true, false, false)?),
        K::minimumf => float(bits(false, true, false)?),
        K::maxnumf => float(bits(false, false, true)?),
        K::minnumf => float(bits(false, false, false)?),
        _ => None,
    }
}

/// 归约运算（同 MLIR `arith::getReductionOp`）
fn reduction(b: &mut Build<'_, '_>, kind: i64, lhs: ValueId, rhs: ValueId, ty: &Type<'static>, at: At) -> ValueId {
    use memref::AtomicRMWKind as K;
    use mlirformat::Cases;
    let result = ty.clone();
    match K::from_index(kind).expect("归约种类合法") {
        K::addf => b.value(&arith::AddF { lhs, rhs, result, ..Default::default() }, at),
        K::addi => b.value(&arith::AddI { lhs, rhs, result, ..Default::default() }, at),
        K::andi => b.value(&arith::AndI { lhs, rhs, result, ..Default::default() }, at),
        K::maximumf => b.value(&arith::MaximumF { lhs, rhs, result, ..Default::default() }, at),
        K::maxnumf => b.value(&arith::MaxNumF { lhs, rhs, result, ..Default::default() }, at),
        K::maxs => b.value(&arith::MaxSI { lhs, rhs, result, ..Default::default() }, at),
        K::maxu => b.value(&arith::MaxUI { lhs, rhs, result, ..Default::default() }, at),
        K::minimumf => b.value(&arith::MinimumF { lhs, rhs, result, ..Default::default() }, at),
        K::minnumf => b.value(&arith::MinNumF { lhs, rhs, result, ..Default::default() }, at),
        K::mins => b.value(&arith::MinSI { lhs, rhs, result, ..Default::default() }, at),
        K::minu => b.value(&arith::MinUI { lhs, rhs, result, ..Default::default() }, at),
        K::mulf => b.value(&arith::MulF { lhs, rhs, result, ..Default::default() }, at),
        K::muli => b.value(&arith::MulI { lhs, rhs, result, ..Default::default() }, at),
        K::ori => b.value(&arith::OrI { lhs, rhs, result, ..Default::default() }, at),
        K::xori => b.value(&arith::XOrI { lhs, rhs, result, ..Default::default() }, at),
        K::assign => rhs,
    }
}

/// `affine.dma_start` → `memref.dma_start`：三段下标各按自己的映射展开（同 MLIR `AffineDmaStartLowering`）
fn lower_dma_start(b: &mut Build<'_, '_>, op: OpId, x: &affine::DmaStartOp) -> bool {
    let at = At::Before(op);
    let vs = &x.operands;
    let mut k = 0usize;
    let mut parts = Vec::with_capacity(3);
    for map in [&x.src_map, &x.dst_map, &x.tag_map] {
        let Some(m) = map_of(map) else { return false };
        let n = (m.dims + m.syms) as usize;
        let Some(idx) = vs.get(k + 1..k + 1 + n) else { return false };
        let Some(expanded) = indices(b, map, idx, at) else { return false };
        parts.push((vs[k], expanded));
        k += 1 + n;
    }
    let Some(&num) = vs.get(k) else { return false };
    let mut operands = Vec::new();
    let [(src, si), (dst, di), (tag, ti)]: [(ValueId, Vec<ValueId>); 3] = parts.try_into().expect("三段");
    operands.push(src);
    operands.extend(si);
    operands.push(dst);
    operands.extend(di);
    operands.push(num);
    operands.push(tag);
    operands.extend(ti);
    operands.extend_from_slice(&vs[k + 1..]);
    b.op(&memref::DmaStartOp { operands, ..Default::default() }, at);
    b.ssa.op_mut(op).erase();
    true
}

/// 基（静态部分里 `i64::MIN` 处取动态值）：常量或值
fn basis(b: &mut Build<'_, '_>, statics: &Attribute<'_>, dynamic: &[ValueId], at: At) -> Vec<ValueId> {
    let mut dyn_it = dynamic.iter();
    let mut e = Expand::new(b, &[], 0, at);
    statics
        .dense_values()
        .unwrap_or_default()
        .into_iter()
        .map(|s| if s == i64::MIN { *dyn_it.next().expect("动态基的个数对得上") } else { e.constant(s) })
        .collect()
}

/// `linearize_index`：`Σ idx[i] * stride[i]`，`stride[last] = 1`，`stride[i] = stride[i + 1] * basis[i + 1]`
fn linearize(b: &mut Build<'_, '_>, x: &affine::LinearizeIndexOp, at: At) -> ValueId {
    let bs = basis(b, &x.static_basis, &x.dynamic_basis, at);
    let n = x.multi_index.len();
    // 基可以少写最外一维
    let off = n - bs.len().min(n);
    let mut e = Expand::new(b, &[], 0, at);
    let mut stride: Option<ValueId> = None;
    let mut acc: Option<ValueId> = None;
    for i in (0..n).rev() {
        let term = match stride {
            Some(s) => e.mul(x.multi_index[i], s),
            None => x.multi_index[i],
        };
        acc = Some(match acc {
            Some(a) => e.add(a, term),
            None => term,
        });
        if i > 0 && i >= off {
            let bi = bs[i - off];
            stride = Some(match stride {
                Some(s) => e.mul(s, bi),
                None => bi,
            });
        }
    }
    acc.unwrap_or_else(|| e.constant(0))
}

/// `delinearize_index`：`r[i] = (x floordiv stride[i]) mod basis[i]`；最外一维不取余
fn delinearize(b: &mut Build<'_, '_>, op: OpId, x: &affine::DelinearizeIndexOp, at: At) -> Vec<ValueId> {
    let bs = basis(b, &x.static_basis, &x.dynamic_basis, at);
    let n = b.ssa.op(op).results().len();
    let off = n - bs.len().min(n);
    // 以 d0 = x、s<i> = basis[i] 写成仿射表达式再展开
    let mut operands = alloc::vec![x.linear_index];
    operands.extend_from_slice(&bs);
    let mut e = Expand::new(b, &operands, 1, at);
    let mut out = Vec::with_capacity(n);
    let mut stride = AffineExpr::Const(1);
    for i in (0..n).rev() {
        let q = AffineExpr::binary(AffineBin::FloorDiv, AffineExpr::Dim(0), stride.clone());
        let r = if i == 0 || i < off {
            q
        } else {
            AffineExpr::binary(AffineBin::Mod, q, AffineExpr::Sym((i - off) as u32))
        };
        out.push(e.expr(&r));
        if i >= off {
            stride = AffineExpr::binary(AffineBin::Mul, stride, AffineExpr::Sym((i - off) as u32));
        }
    }
    out.reverse();
    out
}
