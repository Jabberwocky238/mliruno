//! `OneShotBufferize`：把张量语义的 op 改写成缓冲区（memref）上的 op（MLIR 的 `-one-shot-bufferize`，
//! `Bufferize.cpp` / `TensorCopyInsertion.cpp`）。
//!
//! - 每个 op 怎样缓冲化查 [`BufferizeTable`]；选项见 [`BufferizeOptions`]。
//! - `copy-before-write`：不分析，凡是写的张量操作数先拷贝（插 `bufferization.alloc_tensor copy(..)`）。
//! - 再按后序逐个缓冲化：操作数经 `to_buffer` 取缓冲区，张量结果经 `to_tensor` 包回；途中新建的张量 op 也排进工作表。
//! - 最后化掉 `to_buffer(to_tensor(x))`，删掉没人用的 `to_tensor`，检查有没有漏掉的 op。
//! - 不带 `copy-before-write` 时先做原地分析（`analyzer`），只给不原地的操作数插拷贝；`test-analysis-only` 只标注结果。
//! - `bufferize-function-boundaries`：先按调用关系逐个函数分析（`module`），再逐个函数缓冲化、改签名。

mod empty_tensors;

use crate::consts::{CtxBuild, Signature};
pub use empty_tensors::EliminateEmptyTensors;

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, TypeData, OpId, Ty, ValueId};
use mlirformat::Shaped;
use mlirformat::dialects::{bufferization, func, memref};
use mlircontext::StaticSingleAssignment;

use crate::behaviors::Change;
use crate::behaviors::ArgAttrs;
use crate::{BufferAnalysis, Behaviors, LayoutMap, BufferizeOptions, BufferizeTable, Bufferizer, OneShotState, Pass, PassCx, PassError, Rewriter};
use crate::analysis::{Failure, OneShotAnalyzer, OneShotConfig, OneShotModule};

/// one-shot-bufferize
pub struct OneShotBufferize {
    options: BufferizeOptions,
    table: BufferizeTable,
    behaviors: Behaviors,
}

impl Default for OneShotBufferize {
    fn default() -> Self {
        Self::new(BufferizeOptions::default())
    }
}

impl OneShotBufferize {
    /// 分析用的那部分
    fn config(&self) -> OneShotConfig<'_> {
        OneShotConfig { options: &self.options, table: &self.table, behaviors: &self.behaviors }
    }

    pub fn new(options: BufferizeOptions) -> Self {
        Self { options, table: BufferizeTable::upstream(), behaviors: Behaviors::upstream() }
    }

    /// 可缓冲化的表（外部扩展往里登记）
    pub fn table_mut(&mut self) -> &mut BufferizeTable {
        &mut self.table
    }
}

impl Pass for OneShotBufferize {
    fn name(&self) -> &str {
        "one-shot-bufferize"
    }

    fn anchor(&self) -> Option<&str> {
        Some("builtin.module")
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let fail = |m: String| PassError::new(self.name(), m);
        if self.options.copy_before_write && self.options.test_analysis_only {
            return Err(fail(String::from("Invalid option: 'copy-before-write' cannot be used with 'test-analysis-only'")));
        }
        if self.options.dump_alias_sets && !self.options.test_analysis_only {
            return Err(fail(String::from("Invalid option: 'dump-alias-sets' requires 'test-analysis-only'")));
        }
        Run { pass: self, cx, erased: BTreeSet::new(), state: None }.run(ssa, op, exec).map_err(|f| f.pass_error(self.name()))
    }
}

/// 一次缓冲化
struct Run<'p, 'c> {
    pass: &'p OneShotBufferize,
    cx: PassCx<'c>,
    /// 删掉的 op（编号可能被新 op 复用：新建时移出）
    erased: BTreeSet<OpId>,
    /// 原地分析的结果（插拷贝时用）
    state: Option<OneShotState>,
}

impl<'p, 'c> Run<'p, 'c> {
    fn analysis<'r, 'a>(&self, ssa: &'r StaticSingleAssignment<'a>) -> BufferAnalysis<'r, 'a>
    where
        'p: 'r,
    {
        BufferAnalysis::new(ssa, &self.pass.options, &self.pass.table, &self.pass.behaviors)
    }

    /// 在 `ssa` 上做一步改写，记下删掉、新建的 op；返回新建的 op
    fn step<'a, R>(&mut self, ssa: &mut StaticSingleAssignment<'a>, f: impl FnOnce(&mut Bufferizer<'_, '_, 'a>) -> R) -> (R, Vec<OpId>) {
        let rw = Rewriter::new(ssa, self.cx.ctx(), self.cx.dialects(), &self.pass.behaviors);
        let mut b = Bufferizer::new(rw, &self.pass.options, &self.pass.table);
        if let Some(s) = &self.state {
            b = b.with_state(s);
        }
        let out = f(&mut b);
        let mut inserted = Vec::new();
        for c in b.into_rewriter().into_log() {
            match c {
                Change::Inserted(o) => {
                    self.erased.remove(&o);
                    inserted.push(o);
                }
                Change::Erased { ops, .. } => self.erased.extend(ops),
                Change::Modified(_) => {}
            }
        }
        (out, inserted)
    }

    fn run(&mut self, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), Failure> {
        let ctx = &ssa.ctx().clone();
        let options = &self.pass.options;
        if !options.copy_before_write {
            let (state, analyzed) = if options.function_boundaries {
                OneShotModule::new(ssa, self.pass.config(), self.cx.ctx()).run(ctx, root)?
            } else {
                let mut an = OneShotAnalyzer::new(ssa, self.pass.config(), self.cx.ctx());
                an.run(ctx, root)?;
                (an.into_state(), alloc::vec![root])
            };
            if options.test_analysis_only {
                for &f in &analyzed {
                    Self::annotate(ssa, f, &state);
                }
                if options.function_boundaries {
                    self.annotate_funcs(ssa, root, &state);
                }
                if options.dump_alias_sets {
                    for &f in &analyzed {
                        self.annotate_aliases(ssa, f, &state, exec);
                    }
                }
                return Ok(());
            }
            self.state = Some(state);
            self.insert_copies(ssa, root)?;
            self.state = None;
        }
        if options.function_boundaries {
            return self.bufferize_module(ssa, root);
        }
        if options.copy_before_write {
            self.insert_copies(ssa, root)?;
        }
        self.bufferize_op(ssa, root)
    }

    /// 上游 `bufferizeModuleOp`：按调用顺序逐个缓冲化函数（不分析的函数每次写都先拷贝），
    /// 推断返回值布局时化掉返回处的 `memref.cast`；再缓冲化顶层其余的 op；最后去掉参数上缓冲化用的属性
    fn bufferize_module(&mut self, ssa: &mut StaticSingleAssignment<'_>, module: OpId) -> Result<(), Failure> {
        let ctx = &ssa.ctx().clone();
        let (mut funcs, remaining) = OneShotModule::new(ssa, self.pass.config(), self.cx.ctx()).ordered(ctx, module)?;
        funcs.extend(remaining);
        let options = &self.pass.options;
        for f in funcs {
            let unanalyzed = ssa.op(f).get::<func::FuncOp>().is_some_and(|fo| options.no_analysis_funcs.contains(&fo.sym_name));
            if options.copy_before_write || unanalyzed {
                self.insert_copies(ssa, f)?;
            }
            self.bufferize_op(ssa, f)?;
            if options.function_layout == LayoutMap::Infer && !self.erased.contains(&f) {
                self.fold_casts(ssa, f);
            }
        }
        let others: Vec<OpId> = ssa.op(module).regions().iter().flat_map(|&r| ssa.region(r).blocks().iter().flat_map(|&b| ssa.block(b).ops()).collect::<Vec<_>>()).collect();
        for o in others {
            if !ssa.op(o).exists() || self.erased.contains(&o) || ssa.op(o).is::<func::FuncOp>() || ssa.op(o).is::<mlirformat::dialects::builtin::ModuleOp>() {
                continue;
            }
            if options.copy_before_write {
                self.insert_copies(ssa, o)?;
            }
            self.bufferize_op(ssa, o)?;
        }
        for f in OneShotModule::new(ssa, self.pass.config(), self.cx.ctx()).funcs(module) {
            let Some(mut fo) = ssa.op(f).get::<func::FuncOp>() else { continue };
            let mut attrs = ArgAttrs::new(&mut fo);
            let removed = attrs.remove(ctx, "bufferization.buffer_layout") | attrs.remove(ctx, "bufferization.writable");
            if removed {
                self.step(ssa, |b| b.rw().update(f, &fo));
            }
        }
        Ok(())
    }

    /// 返回值是 `memref.cast` 的取转换前的值，函数结果类型随之改成更精确的（上游 `foldMemRefCasts`）
    fn fold_casts(&mut self, ssa: &mut StaticSingleAssignment<'_>, f: OpId) {
        let ctx = &ssa.ctx().clone();
        let Some(mut fo) = ssa.op(f).get::<func::FuncOp>() else { return };
        if ssa.region(fo.body).blocks().is_empty() {
            return;
        }
        let returns = OneShotModule::new(ssa, self.pass.config(), self.cx.ctx()).returns(f);
        let Some(&first) = returns.first() else { return };
        // 上游 `unpackCast`：不从无秩转成有秩的转换
        let unpack = |v: ValueId| match ssa.value(v).defining::<memref::CastOp>() {
            Some(c) if !(Shaped::memref(ssa.value(c.source).ty(), ctx).is_some_and(|m| !m.rank().is_some()) && Shaped::memref(ssa.value(v).ty(), ctx).is_some_and(|m| m.rank().is_some())) => c.source,
            _ => v,
        };
        let n = ssa.op(first).operands().len();
        let mut types: Vec<Option<Ty>> = Vec::with_capacity(n);
        for i in 0..n {
            let t = ssa.value(unpack(ssa.op(first).operands()[i])).ty();
            let same = returns.iter().all(|&r| ssa.value(unpack(ssa.op(r).operands()[i])).ty() == t);
            types.push(same.then_some(t));
        }
        let mut sets = Vec::new();
        for &r in &returns {
            for (i, t) in types.iter().enumerate() {
                let v = ssa.op(r).operands()[i];
                let u = unpack(v);
                if t.is_some() && u != v {
                    sets.push((r, i, u));
                }
            }
        }
        let Some(ft) = Signature::of(ctx, fo.function_type) else { return };
        let results: Vec<Ty> = types.into_iter().zip(&ft.results).map(|(t, old)| t.unwrap_or_else(|| *old)).collect();
        let inputs = ft.inputs.clone();
        fo.function_type = ctx.ty(TypeData::Function { inputs: inputs.into(), results: results.into() });
        self.step(ssa, |b| {
            for (r, i, u) in sets {
                b.rw().set_operand(r, i, u);
            }
            b.rw().update(f, &fo);
        });
    }

    /// 函数边界的分析结果标在 IR 上（上游 `annotateFuncArgAccess`、`annotateEquivalentReturnBbArg`）：
    /// 参数上 `bufferization.access = "read" | "write" | "read-write" | "none"`，
    /// 返回处 `__equivalent_func_args__ = [与各返回值等价的参数下标，没有为 -1]`
    fn annotate_funcs(&mut self, ssa: &mut StaticSingleAssignment<'_>, module: OpId, state: &OneShotState) {
        let ctx = &ssa.ctx().clone();
        let m = OneShotModule::new(ssa, self.pass.config(), self.cx.ctx());
        let mut equivalents: Vec<(OpId, Vec<i64>)> = Vec::new();
        let mut funcs: Vec<(OpId, func::FuncOp)> = Vec::new();
        for f in m.funcs(module) {
            if !state.funcs().analyzed(f) {
                continue;
            }
            let Some(mut fo) = ssa.op(f).get::<func::FuncOp>() else { continue };
            let inputs = Signature::of(ctx, fo.function_type).map(|t| t.inputs.clone()).unwrap_or_default();
            for (i, t) in inputs.iter().enumerate() {
                if !BufferAnalysis::is_tensor(ctx, *t) {
                    continue;
                }
                let access = match (state.funcs().reads(f, i), state.funcs().writes(f, i)) {
                    (true, true) => "read-write",
                    (true, false) => "read",
                    (false, true) => "write",
                    (false, false) => "none",
                };
                ArgAttrs::new(&mut fo).set(ctx, i, "bufferization.access", ctx.str_attr(&access));
            }
            funcs.push((f, fo));
            for r in m.returns(f) {
                let n = ssa.op(r).operands().len();
                let found: Vec<i64> = (0..n).map(|i| m.equivalent_arg(ctx, state, f, r, i).map_or(-1, |x| x as i64)).collect();
                if found.iter().any(|&x| x >= 0) {
                    equivalents.push((r, found));
                }
            }
        }
        for (f, fo) in funcs {
            self.step(ssa, |b| b.rw().update(f, &fo));
        }
        for (r, found) in equivalents {
            // 属性字典按名字有序
            let a = (ctx.sym("__equivalent_func_args__"), AttrData::Array(found.into_iter().map(|x| ctx.integer(i128::from(x), Ty::I64)).collect()));
            ssa.op_mut(r).edit(|o, ctx| o.set_attr_sorted(ctx, a.0, ctx.attr(a.1)));
        }
    }

    /// 上游 `bufferizeOp`：按后序逐个缓冲化 `root` 之下的 op，化掉 `to_buffer(to_tensor)`，删没用的 `to_tensor`，检查遗漏
    fn bufferize_op(&mut self, ssa: &mut StaticSingleAssignment<'_>, root: OpId) -> Result<(), Failure> {
        let ctx = &ssa.ctx().clone();
        let mut to_buffer: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<bufferization::ToBufferOp>()).collect();
        let mut work: Vec<OpId> = {
            let a = self.analysis(ssa);
            ssa.op(root).postorder().into_iter().filter(|&o| a.allowed(o) && a.tensor_semantics(ctx, o)).collect()
        };
        let mut i = 0;
        while i < work.len() {
            let o = work[i];
            i += 1;
            if self.erased.contains(&o) || !ssa.op(o).exists() {
                continue;
            }
            let name = String::from(ssa.op(o).name());
            let h = {
                let a = self.analysis(ssa);
                if !a.tensor_semantics(ctx, o) || !a.allowed(o) {
                    continue;
                }
                match self.pass.table.get(&name) {
                    Some(h) => h,
                    None => continue,
                }
            };
            let (r, inserted) = self.step(ssa, |b| h.bufferize(o, b));
            r.map_err(|m| Failure::bufferize(o, &name, m))?;
            let a = self.analysis(ssa);
            for n in inserted {
                if !ssa.op(n).exists() {
                    continue;
                }
                if ssa.op(n).is::<bufferization::ToBufferOp>() {
                    to_buffer.push(n);
                } else if !ssa.op(n).is::<bufferization::ToTensorOp>() && a.tensor_semantics(ctx, n) && a.allowed(n) {
                    work.push(n);
                }
            }
        }
        if self.erased.contains(&root) {
            return Ok(());
        }
        for o in to_buffer {
            if self.erased.contains(&o) || !ssa.op(o).is::<bufferization::ToBufferOp>() {
                continue;
            }
            self.step(ssa, |b| b.fold_to_buffer(o));
        }
        let dead: Vec<OpId> = ssa.op(root).postorder().into_iter().filter(|&o| ssa.op(o).is::<bufferization::ToTensorOp>()).collect();
        for o in dead {
            if ssa.op(o).exists() && !ssa.value(ssa.op(o).results()[0]).has_uses() {
                self.step(ssa, |b| b.rw().erase(o));
            }
        }
        if self.pass.options.allow_unknown_ops {
            return Ok(());
        }
        let a = self.analysis(ssa);
        for &o in &work {
            if self.erased.contains(&o) || !ssa.op(o).exists() || !a.tensor_semantics(ctx, o) || !a.allowed(o) {
                continue;
            }
            if ssa.op(o).is::<bufferization::ToTensorOp>() || ssa.op(o).is::<bufferization::ToBufferOp>() {
                continue;
            }
            let unused = ssa.op(o).results().iter().all(|&v| !ssa.value(v).has_uses());
            if unused && self.pass.behaviors.speculation().pure(self.cx.ctx(), self.cx.dialects(), ssa, o) {
                continue;
            }
            return Err(Failure::at(o, format!("'{}' op was not bufferized", ssa.op(o).name())));
        }
        Ok(())
    }

    /// 把各张量操作数是否原地标在 op 上：`__inplace_operands_attr__ = ["true" | "false" | "none", ..]`
    /// （上游 `annotateOpsWithBufferizationMarkers`）
    fn annotate(ssa: &mut StaticSingleAssignment<'_>, root: OpId, state: &OneShotState) {
        let ctx = &ssa.ctx().clone();
        let ops: Vec<OpId> = ssa.op(root).preorder().collect();
        for o in ops {
            let operands = ssa.op(o).operands();
            if !operands.iter().any(|&v| BufferAnalysis::is_tensor(ctx, ssa.value(v).ty())) {
                continue;
            }
            let marks: Vec<Attr> = operands
                .iter()
                .enumerate()
                .map(|(i, &v)| match (BufferAnalysis::is_tensor(ctx, ssa.value(v).ty()), state.in_place(o, i)) {
                    (false, _) => ctx.str_attr("none"),
                    (true, true) => ctx.str_attr("true"),
                    (true, false) => ctx.str_attr("false"),
                })
                .collect();
            Self::set_attr(ssa, o, "__inplace_operands_attr__", ctx.attr(AttrData::Array(marks.into())));
        }
    }

    /// 按名字有序地设置 op 的属性（属性字典有序）
    fn set_attr(ssa: &mut StaticSingleAssignment<'_>, o: OpId, name: &str, value: Attr) {
        let ctx = &ssa.ctx().clone();
        let a = (ctx.sym(&name), value);
        ssa.op_mut(o).edit(|op, ctx| op.set_attr_sorted(ctx, a.0, a.1));
    }

    /// 把各张量结果、块参数的别名集合（打印出的值名）标在 op 上：`__opresult_alias_set_attr__ = [[..], ..]`、
    /// `__bbarg_alias_set_attr__ = [[[..], ..], ..]`（每个 region 每个块一组）（上游 `annotateOpsWithAliasSets`）
    fn annotate_aliases(&self, ssa: &mut StaticSingleAssignment<'_>, root: OpId, state: &OneShotState, exec: &MultiThreadExecutor) {
        let ctx = &ssa.ctx().clone();
        let ops: Vec<OpId> = ssa.op(root).preorder().collect();
        let mut wanted: Vec<ValueId> = Vec::new();
        for &o in &ops {
            for &v in ssa.op(o).results() {
                if BufferAnalysis::is_tensor(ctx, ssa.value(v).ty()) {
                    wanted.extend(state.aliases_of(v));
                }
            }
            for &r in ssa.op(o).regions() {
                for &b in ssa.region(r).blocks() {
                    for &v in ssa.block(b).args() {
                        if BufferAnalysis::is_tensor(ctx, ssa.value(v).ty()) {
                            wanted.extend(state.aliases_of(v));
                        }
                    }
                }
            }
        }
        wanted.sort();
        wanted.dedup();
        let texts = self.cx.dialects().value_names(ssa, &wanted, exec);
        let name = |v: ValueId| wanted.binary_search(&v).map_or_else(|_| String::new(), |i| texts[i].clone());
        let set = |v: ValueId| AttrData::Array(state.aliases_of(v).into_iter().map(|a| ctx.str_attr(&name(a))).collect());
        let mut marks: Vec<(OpId, &str, Attr)> = Vec::new();
        for &o in &ops {
            let results: Vec<Attr> = ssa.op(o).results().iter().filter(|&&v| BufferAnalysis::is_tensor(ctx, ssa.value(v).ty())).map(|&v| set(v)).map(|a| ctx.attr(a)).collect();
            if !results.is_empty() {
                marks.push((o, "__opresult_alias_set_attr__", ctx.attr(AttrData::Array(results.into()))));
            }
            let mut any = false;
            let regions: Vec<Attr> = ssa
                .op(o)
                .regions()
                .iter()
                .map(|&r| {
                    let blocks = ssa.region(r).blocks().iter().map(|&b| {
                        let args: Vec<Attr> = ssa.block(b).args().iter().filter(|&&v| BufferAnalysis::is_tensor(ctx, ssa.value(v).ty())).map(|&v| set(v)).map(|a| ctx.attr(a)).collect();
                        any |= !args.is_empty();
                        AttrData::Array(args.into())
                    });
                    AttrData::Array(blocks.map(|a| ctx.attr(a)).collect())
                })
                .map(|a| ctx.attr(a)).collect();
            if any {
                marks.push((o, "__bbarg_alias_set_attr__", ctx.attr(AttrData::Array(regions.into()))));
            }
        }
        for (o, n, a) in marks {
            Self::set_attr(ssa, o, n, a);
        }
    }

    /// 先序遍历（不进入嵌套的模块），给登记过的 op 解决冲突
    fn insert_copies(&mut self, ssa: &mut StaticSingleAssignment<'_>, root: OpId) -> Result<(), Failure> {
        let ops: Vec<OpId> = ssa.op(root).preorder().filter(|&o| !ssa.op(o).ancestors().take_while(|&p| p != root).any(|p| p != o && ssa.op(p).is::<mlirformat::dialects::builtin::ModuleOp>())).collect();
        for o in ops {
            if self.analysis(ssa).handler(o).is_none() {
                continue;
            }
            if let Some(h) = self.pass.table.handler(ssa, o) {
                self.step(ssa, |b| h.resolve_conflicts(o, b)).0.map_err(|m| Failure::caused(o, m))?;
            }
        }
        Ok(())
    }
}
