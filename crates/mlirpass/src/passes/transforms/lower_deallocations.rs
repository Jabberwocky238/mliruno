//! `LowerDeallocations`：`bufferization.dealloc` 降成 `memref.dealloc`，按条件用 `scf.if` 守住
//! （MLIR 的 `-bufferization-lower-deallocations`，`LowerDeallocations.cpp`）：
//!
//! - 没有要释放的：各保留值的所有权都是 `false`。
//! - 一个要释放、没有保留的：`scf.if %cond { memref.dealloc %m }`。
//! - 一个要释放、若干保留的：比较对齐后的基址判断别名，线性展开。
//! - 一般情形：基址与条件存进临时 memref，调用每个符号表里只建一次的 `@dealloc_helper`（建在模块末尾；
//!   `convert-bufferization-to-memref` 用时建在开头），再按它算出的结果释放；
//!   根是函数时建不了辅助函数，报错。
//!
//! 同上游的部分转换：只改 `dealloc`，不折叠、不去重常量。

use crate::consts::{CtxBuild, Signature};
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Dim, TypeData, OpId, ShapedKind, Sym, Ty, ValueId, Context};
use mlirformat::Shaped;
use mlirformat::dialects::{arith, bufferization, func, memref, scf};
use mlircontext::{At, StaticSingleAssignment};

use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// `bufferization.dealloc` → `memref.dealloc` + `scf.if`
pub struct LowerDeallocations {
    behaviors: Behaviors,
}

impl Default for LowerDeallocations {
    fn default() -> Self {
        Self::new()
    }
}

impl LowerDeallocations {
    pub fn new() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Pass for LowerDeallocations {
    fn name(&self) -> &str {
        "bufferization-lower-deallocations"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let fail = |m: &str| PassError::new(self.name(), String::from(m));
        if !ssa.op(root).is::<mlirformat::dialects::builtin::ModuleOp>() && !ssa.op(root).is::<func::FuncOp>() {
            return Err(fail("root operation must be a builtin.module or a function").at(root));
        }
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        Self::lower(&mut rw, root, false, self.name())
    }
}

impl LowerDeallocations {
    /// 降低 `root` 之下的各 `bufferization.dealloc`；`helper_at_start`：辅助函数建在模块开头（`convert-bufferization-to-memref`）
    /// 还是末尾（`bufferization-lower-deallocations`）
    pub(crate) fn lower<'s, 'a>(rw: &mut Rewriter<'s, 'a>, root: OpId, helper_at_start: bool, pass: &str) -> Result<(), PassError> {
        let ctx = rw.ctx();
        let fail = |m: &str| PassError::new(pass, String::from(m));
        let module = rw.ssa().op(root).is::<mlirformat::dialects::builtin::ModuleOp>();
        let deallocs: Vec<OpId> = rw.ssa().op(root).preorder().filter(|&o| rw.ssa().op(o).is::<bufferization::DeallocOp>()).collect();
        // 每个符号表（模块）一个辅助函数
        let mut helpers: BTreeSet<OpId> = BTreeSet::new();
        if module {
            for &d in &deallocs {
                let Some(table) = Lowering::symbol_table(rw.ssa(), d) else { continue };
                let many = rw.ssa().op(d).get::<bufferization::DeallocOp>().is_some_and(|x| x.memrefs.len() > 1);
                if many && !helpers.contains(&table) {
                    Lowering::build_helper(rw, table, helper_at_start);
                    helpers.insert(table);
                }
            }
        }
        for d in deallocs {
            let Some(x) = rw.ssa().op(d).get::<bufferization::DeallocOp>() else { continue };
            let has_helper = Lowering::symbol_table(rw.ssa(), d).is_some_and(|t| helpers.contains(&t));
            let mut l = Lowering { rw: &mut *rw, at: At::Before(d) };
            let replacements = match (x.memrefs.len(), x.retained.len()) {
                (0, n) => {
                    let f = l.boolean(ctx, false);
                    alloc::vec![f; n]
                }
                (1, 0) => {
                    l.guarded_dealloc(x.conditions[0], x.memrefs[0]);
                    Vec::new()
                }
                (1, _) => l.one_memref(ctx, &x),
                _ if !has_helper => return Err(fail("library function required for generic lowering, but cannot be automatically inserted when operating on functions").at(d)),
                _ => l.general(ctx, &x),
            };
            rw.replace(d, &replacements);
        }
        Ok(())
    }
}

/// 在 `at` 处建 op 的帮手
struct Lowering<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    at: At,
}

impl<'s, 'a> Lowering<'_, 's, 'a> {
    /// 最近的符号表（模块）
    fn symbol_table(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<OpId> {
        ssa.op(op).ancestors().find(|&p| ssa.op(p).is::<mlirformat::dialects::builtin::ModuleOp>())
    }

    /// 一维动态 memref 类型
    fn dyn_memref(ctx: &Context, elem: Ty) -> Ty {
        Self::memref(ctx, Dim::Dynamic, elem)
    }

    fn memref(ctx: &Context, d: Dim, elem: Ty) -> Ty {
        ctx.ty(TypeData::Shaped { kind: ShapedKind::MemRef, shape: Some(alloc::vec![d].into()), elem: elem, extras: Default::default() })
    }

    fn result(&self, o: OpId) -> ValueId {
        self.rw.ssa().op(o).results()[0]
    }

    fn index(&mut self, ctx: &Context, n: i64) -> ValueId {
        let o = self.rw.create_at(&arith::Constant { value: ctx.integer(i128::from(n), Ty::INDEX), result: Ty::INDEX, ..Default::default() }, self.at);
        self.result(o)
    }

    fn boolean(&mut self, ctx: &Context, b: bool) -> ValueId {
        let o = self.rw.create_at(&arith::Constant { value: ctx.attr(AttrData::Bool(b)), result: Ty::I1, ..Default::default() }, self.at);
        self.result(o)
    }

    fn base_pointer(&mut self, m: ValueId) -> ValueId {
        let o = self.rw.create_at(&memref::ExtractAlignedPointerAsIndexOp { source: m, aligned_pointer: Ty::INDEX, ..Default::default() }, self.at);
        self.result(o)
    }

    fn cmp(&mut self, predicate: arith::CmpIPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        let o = self.rw.create_at(&arith::CmpI { predicate, lhs, rhs, result: Ty::I1, ..Default::default() }, self.at);
        self.result(o)
    }

    fn and(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let o = self.rw.create_at(&arith::AndI { lhs, rhs, result: Ty::I1, ..Default::default() }, self.at);
        self.result(o)
    }

    fn alloc(&mut self, ctx: &Context, n: usize, elem: Ty) -> ValueId {
        let memref_ty = Self::memref(ctx, Dim::Static(n as i64), elem);
        let o = self.rw.create_at(&memref::AllocOp { memref: memref_ty, ..Default::default() }, self.at);
        self.result(o)
    }

    fn cast_dynamic(&mut self, ctx: &Context, m: ValueId, elem: Ty) -> ValueId {
        let dest_ty = Self::dyn_memref(ctx, elem);
        let o = self.rw.create_at(&memref::CastOp { source: m, dest: dest_ty, ..Default::default() }, self.at);
        self.result(o)
    }

    fn load(&mut self, m: ValueId, i: ValueId, elem: Ty) -> ValueId {
        let result_ty = elem;
        let o = self.rw.create_at(&memref::LoadOp { memref: m, indices: alloc::vec![i], result: result_ty, ..Default::default() }, self.at);
        self.result(o)
    }

    fn store(&mut self, v: ValueId, m: ValueId, i: ValueId) {
        self.rw.create_at(&memref::StoreOp { value: v, memref: m, indices: alloc::vec![i], ..Default::default() }, self.at);
    }

    /// `scf.if %cond { .. }`（没有 else），返回 then 块
    fn if_then(&mut self, cond: ValueId) -> mlircontext::BlockId {
        let o = self.rw.create_at(&scf::If { condition: cond, ..Default::default() }, self.at);
        let r = self.rw.ssa().op(o).regions()[0];
        self.rw.add_block(r)
    }

    fn yield_(&mut self, results: Vec<ValueId>) {
        self.rw.create_at(&scf::YieldOp { results, ..Default::default() }, self.at);
    }

    /// `scf.if %cond { memref.dealloc %m }`
    fn guarded_dealloc(&mut self, cond: ValueId, m: ValueId) {
        let then_b = self.if_then(cond);
        let outer = core::mem::replace(&mut self.at, At::End(then_b));
        self.rw.create_at(&memref::DeallocOp { memref: m, ..Default::default() }, self.at);
        self.yield_(Vec::new());
        self.at = outer;
    }

    /// 一个要释放、若干保留：线性比较基址
    fn one_memref(&mut self, ctx: &Context, x: &bufferization::DeallocOp) -> Vec<ValueId> {
        let m = self.base_pointer(x.memrefs[0]);
        let mut not_alias = Vec::with_capacity(x.retained.len());
        for &r in &x.retained {
            let p = self.base_pointer(r);
            not_alias.push(self.cmp(arith::CmpIPredicate::ne, m, p));
        }
        let mut prev = not_alias[0];
        for &n in &not_alias[1..] {
            prev = self.and(prev, n);
        }
        let should = self.and(prev, x.conditions[0]);
        self.guarded_dealloc(should, x.memrefs[0]);
        let t = self.boolean(ctx, true);
        let mut out = Vec::with_capacity(not_alias.len());
        for n in not_alias {
            let o = self.rw.create_at(&arith::XOrI { lhs: n, rhs: t, result: Ty::I1, ..Default::default() }, self.at);
            let aliases = self.result(o);
            out.push(self.and(aliases, x.conditions[0]));
        }
        out
    }

    /// 一般情形：经 `@dealloc_helper` 算出每个要释放的是否释放、每个保留值的所有权
    fn general(&mut self, ctx: &Context, x: &bufferization::DeallocOp) -> Vec<ValueId> {
        let (n, k) = (x.memrefs.len(), x.retained.len());
        let to_dealloc = self.alloc(ctx, n, Ty::INDEX);
        let conds = self.alloc(ctx, x.conditions.len(), Ty::I1);
        let to_retain = self.alloc(ctx, k, Ty::INDEX);
        for (i, &m) in x.memrefs.iter().enumerate() {
            let p = self.base_pointer(m);
            let c = self.index(ctx, i as i64);
            self.store(p, to_dealloc, c);
        }
        for (i, &cond) in x.conditions.iter().enumerate() {
            let c = self.index(ctx, i as i64);
            self.store(cond, conds, c);
        }
        for (i, &r) in x.retained.iter().enumerate() {
            let p = self.base_pointer(r);
            let c = self.index(ctx, i as i64);
            self.store(p, to_retain, c);
        }
        let cast_dealloc = self.cast_dynamic(ctx, to_dealloc, Ty::INDEX);
        let cast_conds = self.cast_dynamic(ctx, conds, Ty::I1);
        let cast_retain = self.cast_dynamic(ctx, to_retain, Ty::INDEX);
        let dealloc_out = self.alloc(ctx, n, Ty::I1);
        let retain_out = self.alloc(ctx, k, Ty::I1);
        let cast_dealloc_out = self.cast_dynamic(ctx, dealloc_out, Ty::I1);
        let cast_retain_out = self.cast_dynamic(ctx, retain_out, Ty::I1);
        self.rw.create_at(
            &func::Call {
                callee: ctx.attr(AttrData::SymbolRef((alloc::vec![ctx.sym("dealloc_helper")]).into())),
                operands: alloc::vec![cast_dealloc, cast_retain, cast_conds, cast_dealloc_out, cast_retain_out],
                ..Default::default()
            },
            self.at,
        );
        for (i, &m) in x.memrefs.iter().enumerate() {
            let c = self.index(ctx, i as i64);
            let should = self.load(dealloc_out, c, Ty::I1);
            self.guarded_dealloc(should, m);
        }
        let mut out = Vec::with_capacity(k);
        for i in 0..k {
            let c = self.index(ctx, i as i64);
            out.push(self.load(retain_out, c, Ty::I1));
        }
        for m in [to_dealloc, to_retain, conds, dealloc_out, retain_out] {
            self.rw.create_at(&memref::DeallocOp { memref: m, ..Default::default() }, self.at);
        }
        out
    }

    /// `scf.for %i = %lb to %ub step %s iter_args(..)`：返回（op，体块，归纳变量，迭代参数）；体在 `at` 处继续建
    fn for_loop(&mut self, lb: ValueId, ub: ValueId, step: ValueId, init: Vec<ValueId>) -> (OpId, mlircontext::BlockId, ValueId, Vec<ValueId>) {
        let results = alloc::vec![Ty::I1; init.len()];
        let results_ty: Vec<Ty> = (&results).iter().map(|t| t).copied().collect();
        let o = self.rw.create_at(&scf::For { lower_bound: lb, upper_bound: ub, step, init_args: init.clone(), results: results_ty, ..Default::default() }, self.at);
        let r = self.rw.ssa().op(o).regions()[0];
        let b = self.rw.add_block(r);
        let iv = self.rw.add_arg(b, mlircontext::Ty::INDEX);
        let args = init.iter().map(|_| self.rw.add_arg(b, mlircontext::Ty::I1)).collect();
        (o, b, iv, args)
    }

    /// 在符号表 `table` 末尾建私有的 `@dealloc_helper`（上游 `buildDeallocationLibraryFunction`）
    fn build_helper(rw: &mut Rewriter<'s, 'a>, table: OpId, at_start: bool) {
        let ctx = rw.ctx();
        let Some(&r) = rw.ssa().op(table).regions().first() else { return };
        let Some(&body) = rw.ssa().region(r).blocks().first() else { return };
        let (idx, bit) = (Self::dyn_memref(ctx, Ty::INDEX), Self::dyn_memref(ctx, Ty::I1));
        let inputs = alloc::vec![idx.clone(), idx, bit.clone(), bit.clone(), bit];
        let sig = Signature { inputs: inputs.clone(), results: Vec::new() };
        let f = rw.create_at(
            &func::FuncOp { sym_name: String::from("dealloc_helper"), function_type: sig.ty(ctx), sym_visibility: Some(String::from("private")), ..Default::default() },
            if at_start { At::Start(body) } else { At::End(body) },
        );
        let fr = rw.ssa().op(f).regions()[0];
        let entry = rw.add_block(fr);
        let args: Vec<ValueId> = inputs.into_iter().map(|t| { let h_ty = t; rw.add_arg(entry, h_ty) }).collect();
        let (to_dealloc, to_retain, conds, dealloc_out, retain_out) = (args[0], args[1], args[2], args[3], args[4]);
        let mut l = Lowering { rw, at: At::End(entry) };
        let c0 = l.index(ctx, 0);
        let c1 = l.index(ctx, 1);
        let t = l.boolean(ctx, true);
        let fls = l.boolean(ctx, false);
        let o = l.rw.create_at(&memref::DimOp { source: to_dealloc, index: c0, result: Ty::INDEX, ..Default::default() }, l.at);
        let dealloc_size = l.result(o);
        let o = l.rw.create_at(&memref::DimOp { source: to_retain, index: c0, result: Ty::INDEX, ..Default::default() }, l.at);
        let retain_size = l.result(o);
        let top = l.at;
        // 先把保留值的所有权都置为 false
        let (_, b, i, _) = l.for_loop(c0, retain_size, c1, Vec::new());
        l.at = At::End(b);
        l.store(fls, retain_out, i);
        l.yield_(Vec::new());
        l.at = top;
        // 逐个要释放的
        let (_, outer_b, outer, _) = l.for_loop(c0, dealloc_size, c1, Vec::new());
        l.at = At::End(outer_b);
        let to_dealloc_v = l.load(to_dealloc, outer, Ty::INDEX);
        let cond = l.load(conds, outer, Ty::I1);
        let outer_at = l.at;
        // 与保留值比：别名时所有权并上条件；累计是否都不别名
        let (lp, b, i, acc) = l.for_loop(c0, retain_size, c1, alloc::vec![t]);
        l.at = At::End(b);
        let rv = l.load(to_retain, i, Ty::INDEX);
        let does_alias = l.cmp(arith::CmpIPredicate::eq, rv, to_dealloc_v);
        let then_b = l.if_then(does_alias);
        let loop_at = core::mem::replace(&mut l.at, At::End(then_b));
        let rc = l.load(retain_out, i, Ty::I1);
        let o = l.rw.create_at(&arith::OrI { lhs: rc, rhs: cond, result: Ty::I1, ..Default::default() }, l.at);
        let agg = l.result(o);
        l.store(agg, retain_out, i);
        l.yield_(Vec::new());
        l.at = loop_at;
        let not_alias = l.cmp(arith::CmpIPredicate::ne, rv, to_dealloc_v);
        let y = l.and(acc[0], not_alias);
        l.yield_(alloc::vec![y]);
        l.at = outer_at;
        let no_retain_alias = l.result(lp);
        // 与之前要释放的比
        let (lp, b, i, acc) = l.for_loop(c0, outer, c1, alloc::vec![no_retain_alias]);
        l.at = At::End(b);
        let pv = l.load(to_dealloc, i, Ty::INDEX);
        let not_alias = l.cmp(arith::CmpIPredicate::ne, pv, to_dealloc_v);
        let y = l.and(acc[0], not_alias);
        l.yield_(alloc::vec![y]);
        l.at = outer_at;
        let no_alias = l.result(lp);
        let should = l.and(no_alias, cond);
        l.store(should, dealloc_out, outer);
        l.yield_(Vec::new());
        l.at = top;
        l.rw.create_at(&func::Return::default(), l.at);
    }
}
