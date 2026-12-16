//! `OneShotBufferize`：把张量语义的 op 改写成缓冲区（memref）上的 op（MLIR 的 `-one-shot-bufferize`，
//! `Bufferize.cpp` / `TensorCopyInsertion.cpp`）。
//!
//! - 每个 op 怎样缓冲化查 [`BufferizeTable`]；选项见 [`BufferizeOptions`]。
//! - `copy-before-write`：不分析，凡是写的张量操作数先拷贝（插 `bufferization.alloc_tensor copy(..)`）。
//! - 再按后序逐个缓冲化：操作数经 `to_buffer` 取缓冲区，张量结果经 `to_tensor` 包回；途中新建的张量 op 也排进工作表。
//! - 最后化掉 `to_buffer(to_tensor(x))`，删掉没人用的 `to_tensor`，检查有没有漏掉的 op。
//! - 不带 `copy-before-write` 时先做原地分析（`analyzer`），只给不原地的操作数插拷贝；`test-analysis-only` 只标注结果。
//! - `bufferize-function-boundaries`：先按调用关系逐个函数分析（`module`），再逐个函数缓冲化、改签名。

mod analyzer;
mod empty_tensors;
mod module;

pub use empty_tensors::EliminateEmptyTensors;

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, FunctionType, MemRefType, NamedAttr, OpId, ShapedType, Str, Type, ValueId};
use mlirformat::dialects::{bufferization, func, memref};
use mlirformat::{Exec, SsaCfg};

use crate::behaviors::Change;
use crate::behaviors::ArgAttrs;
use crate::{BufferAnalysis, Behaviors, LayoutMap, BufferizeError, BufferizeOptions, BufferizeTable, Bufferizer, OneShotState, Pass, PassCx, PassError, Rewriter};
use analyzer::Analyzer;
use module::ModuleAnalysis;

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

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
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

/// 分析或缓冲化失败：报出的各条错误（出错的 op，知道时报错指向它；原因），同 MLIR 可以有几条
struct Failure {
    errors: Vec<(Option<OpId>, String)>,
}

impl Failure {
    fn at(op: OpId, message: String) -> Self {
        Self { errors: alloc::vec![(Some(op), message)] }
    }

    /// op `op` 的行为报的错：原因出在别的 op 上时指向那个 op
    fn caused(op: OpId, cause: BufferizeError) -> Self {
        let (at, message) = cause.into_parts();
        Self::at(at.unwrap_or(op), message)
    }

    /// 上游 `bufferizeOp` 的失败：先是原因（有的话；出在别的 op 上时指向那个 op），再在 op 上报 "failed to bufferize op"
    fn bufferize(op: OpId, name: &str, cause: BufferizeError) -> Self {
        let (at, cause) = cause.into_parts();
        if cause.is_empty() {
            return Self::at(op, format!("'{name}' failed to bufferize op"));
        }
        Self { errors: alloc::vec![(Some(at.unwrap_or(op)), cause), (Some(op), String::from("failed to bufferize op"))] }
    }

    /// pass `pass` 的错误
    fn pass_error(self, pass: &str) -> PassError {
        let mut errors = self.errors.into_iter();
        let (op, first) = errors.next().unwrap_or((None, String::new()));
        let e = PassError::new(pass, first);
        let e = match op {
            Some(o) => e.at(o),
            None => e,
        };
        errors.fold(e, |e, (op, m)| e.also(op, m))
    }
}

/// 缓冲化行为报的错：指向原因所在的 op（知道时）
impl From<BufferizeError> for Failure {
    fn from(e: BufferizeError) -> Self {
        Self { errors: alloc::vec![e.into_parts()] }
    }
}

/// 分析等不指向具体 op 的失败
impl From<String> for Failure {
    fn from(message: String) -> Self {
        Self { errors: alloc::vec![(None, message)] }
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
    fn analysis<'r, 'a>(&self, ssa: &'r SsaCfg<'a>) -> BufferAnalysis<'r, 'a>
    where
        'p: 'r,
    {
        BufferAnalysis::new(ssa, &self.pass.options, &self.pass.table, &self.pass.behaviors)
    }

    /// 在 `ssa` 上做一步改写，记下删掉、新建的 op；返回新建的 op
    fn step<'a, R>(&mut self, ssa: &mut SsaCfg<'a>, f: impl FnOnce(&mut Bufferizer<'_, '_, 'a>) -> R) -> (R, Vec<OpId>) {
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

    fn run(&mut self, ssa: &mut SsaCfg<'_>, root: OpId, exec: &dyn Exec) -> Result<(), Failure> {
        let options = &self.pass.options;
        if !options.copy_before_write {
            let (state, analyzed) = if options.function_boundaries {
                ModuleAnalysis::new(ssa, self.pass, self.cx.ctx()).run(root)?
            } else {
                let mut an = Analyzer::new(ssa, self.pass, self.cx.ctx());
                an.run(root)?;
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
    fn bufferize_module(&mut self, ssa: &mut SsaCfg<'_>, module: OpId) -> Result<(), Failure> {
        let (mut funcs, remaining) = ModuleAnalysis::new(ssa, self.pass, self.cx.ctx()).ordered(module)?;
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
        for f in ModuleAnalysis::new(ssa, self.pass, self.cx.ctx()).funcs(module) {
            let Some(mut fo) = ssa.op(f).get::<func::FuncOp>() else { continue };
            let mut attrs = ArgAttrs::new(&mut fo);
            let removed = attrs.remove("bufferization.buffer_layout") | attrs.remove("bufferization.writable");
            if removed {
                self.step(ssa, |b| b.rw().update(f, &fo));
            }
        }
        Ok(())
    }

    /// 返回值是 `memref.cast` 的取转换前的值，函数结果类型随之改成更精确的（上游 `foldMemRefCasts`）
    fn fold_casts(&mut self, ssa: &mut SsaCfg<'_>, f: OpId) {
        let Some(mut fo) = ssa.op(f).get::<func::FuncOp>() else { return };
        if ssa.region(fo.body).blocks().is_empty() {
            return;
        }
        let returns = ModuleAnalysis::new(ssa, self.pass, self.cx.ctx()).returns(f);
        let Some(&first) = returns.first() else { return };
        // 上游 `unpackCast`：不从无秩转成有秩的转换
        let unpack = |v: ValueId| match ssa.value(v).defining::<memref::CastOp>() {
            Some(c) if !(MemRefType::try_from(ssa.value(c.source).ty()).is_ok_and(|m| !m.has_rank()) && MemRefType::try_from(ssa.value(v).ty()).is_ok_and(|m| m.has_rank())) => c.source,
            _ => v,
        };
        let n = ssa.op(first).operands().len();
        let mut types: Vec<Option<Type<'static>>> = Vec::with_capacity(n);
        for i in 0..n {
            let t = ssa.value(unpack(ssa.op(first).operand(i))).ty().owned();
            let same = returns.iter().all(|&r| ssa.value(unpack(ssa.op(r).operand(i))).ty() == &t);
            types.push(same.then_some(t));
        }
        let mut sets = Vec::new();
        for &r in &returns {
            for (i, t) in types.iter().enumerate() {
                let v = ssa.op(r).operand(i);
                let u = unpack(v);
                if t.is_some() && u != v {
                    sets.push((r, i, u));
                }
            }
        }
        let Some(ft) = fo.function_type.function() else { return };
        let results: Vec<Type<'static>> = types.into_iter().zip(&ft.results).map(|(t, old)| t.unwrap_or_else(|| old.owned())).collect();
        let inputs = ft.inputs.clone();
        fo.function_type = Type::Function(alloc::boxed::Box::new(FunctionType { inputs, results }));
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
    fn annotate_funcs(&mut self, ssa: &mut SsaCfg<'_>, module: OpId, state: &OneShotState) {
        let m = ModuleAnalysis::new(ssa, self.pass, self.cx.ctx());
        let mut equivalents: Vec<(OpId, Vec<i64>)> = Vec::new();
        let mut funcs: Vec<(OpId, func::FuncOp)> = Vec::new();
        for f in m.funcs(module) {
            if !state.funcs().analyzed(f) {
                continue;
            }
            let Some(mut fo) = ssa.op(f).get::<func::FuncOp>() else { continue };
            let inputs = fo.function_type.function().map(|t| t.inputs.clone()).unwrap_or_default();
            for (i, t) in inputs.iter().enumerate() {
                if !BufferAnalysis::is_tensor(t) {
                    continue;
                }
                let access = match (state.funcs().reads(f, i), state.funcs().writes(f, i)) {
                    (true, true) => "read-write",
                    (true, false) => "read",
                    (false, true) => "write",
                    (false, false) => "none",
                };
                ArgAttrs::new(&mut fo).set(i, "bufferization.access", Attribute::str(access));
            }
            funcs.push((f, fo));
            for r in m.returns(f) {
                let n = ssa.op(r).operands().len();
                let found: Vec<i64> = (0..n).map(|i| m.equivalent_arg(state, f, r, i).map_or(-1, |x| x as i64)).collect();
                if found.iter().any(|&x| x >= 0) {
                    equivalents.push((r, found));
                }
            }
        }
        for (f, fo) in funcs {
            self.step(ssa, |b| b.rw().update(f, &fo));
        }
        for (r, found) in equivalents {
            let attrs = ssa.op_mut(r).attrs_mut();
            attrs.retain(|a| a.name != "__equivalent_func_args__");
            // 属性字典按名字有序
            let at = attrs.iter().position(|a| &*a.name > "__equivalent_func_args__").unwrap_or(attrs.len());
            attrs.insert(at, NamedAttr { name: Str::from("__equivalent_func_args__"), value: Some(Attribute::Array(found.into_iter().map(Attribute::i64).collect())) });
        }
    }

    /// 上游 `bufferizeOp`：按后序逐个缓冲化 `root` 之下的 op，化掉 `to_buffer(to_tensor)`，删没用的 `to_tensor`，检查遗漏
    fn bufferize_op(&mut self, ssa: &mut SsaCfg<'_>, root: OpId) -> Result<(), Failure> {
        let mut to_buffer: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<bufferization::ToBufferOp>()).collect();
        let mut work: Vec<OpId> = {
            let a = self.analysis(ssa);
            ssa.op(root).postorder().into_iter().filter(|&o| a.allowed(o) && a.tensor_semantics(o)).collect()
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
                if !a.tensor_semantics(o) || !a.allowed(o) {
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
                } else if !ssa.op(n).is::<bufferization::ToTensorOp>() && a.tensor_semantics(n) && a.allowed(n) {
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
            if ssa.op(o).exists() && !ssa.value(ssa.op(o).result(0)).has_uses() {
                self.step(ssa, |b| b.rw().erase(o));
            }
        }
        if self.pass.options.allow_unknown_ops {
            return Ok(());
        }
        let a = self.analysis(ssa);
        for &o in &work {
            if self.erased.contains(&o) || !ssa.op(o).exists() || !a.tensor_semantics(o) || !a.allowed(o) {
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
    fn annotate(ssa: &mut SsaCfg<'_>, root: OpId, state: &OneShotState) {
        let ops: Vec<OpId> = ssa.op(root).preorder().collect();
        for o in ops {
            let operands = ssa.op(o).operands();
            if !operands.iter().any(|&v| BufferAnalysis::is_tensor(ssa.value(v).ty())) {
                continue;
            }
            let marks: Vec<Attribute<'static>> = operands
                .iter()
                .enumerate()
                .map(|(i, &v)| match (BufferAnalysis::is_tensor(ssa.value(v).ty()), state.in_place(o, i)) {
                    (false, _) => Attribute::str("none"),
                    (true, true) => Attribute::str("true"),
                    (true, false) => Attribute::str("false"),
                })
                .collect();
            Self::set_attr(ssa, o, "__inplace_operands_attr__", Attribute::Array(marks));
        }
    }

    /// 按名字有序地设置 op 的属性（属性字典有序）
    fn set_attr(ssa: &mut SsaCfg<'_>, o: OpId, name: &str, value: Attribute<'static>) {
        let attrs = ssa.op_mut(o).attrs_mut();
        attrs.retain(|a| &*a.name != name);
        let at = attrs.iter().position(|a| &*a.name > name).unwrap_or(attrs.len());
        attrs.insert(at, NamedAttr { name: Str::from(String::from(name)), value: Some(value) });
    }

    /// 把各张量结果、块参数的别名集合（打印出的值名）标在 op 上：`__opresult_alias_set_attr__ = [[..], ..]`、
    /// `__bbarg_alias_set_attr__ = [[[..], ..], ..]`（每个 region 每个块一组）（上游 `annotateOpsWithAliasSets`）
    fn annotate_aliases(&self, ssa: &mut SsaCfg<'_>, root: OpId, state: &OneShotState, exec: &dyn Exec) {
        let ops: Vec<OpId> = ssa.op(root).preorder().collect();
        let mut wanted: Vec<ValueId> = Vec::new();
        for &o in &ops {
            for &v in ssa.op(o).results() {
                if BufferAnalysis::is_tensor(ssa.value(v).ty()) {
                    wanted.extend(state.aliases_of(v));
                }
            }
            for &r in ssa.op(o).regions() {
                for &b in ssa.region(r).blocks() {
                    for &v in ssa.block(b).args() {
                        if BufferAnalysis::is_tensor(ssa.value(v).ty()) {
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
        let set = |v: ValueId| Attribute::Array(state.aliases_of(v).into_iter().map(|a| Attribute::str(&name(a))).collect());
        let mut marks: Vec<(OpId, &str, Attribute<'static>)> = Vec::new();
        for &o in &ops {
            let results: Vec<Attribute<'static>> = ssa.op(o).results().iter().filter(|&&v| BufferAnalysis::is_tensor(ssa.value(v).ty())).map(|&v| set(v)).collect();
            if !results.is_empty() {
                marks.push((o, "__opresult_alias_set_attr__", Attribute::Array(results)));
            }
            let mut any = false;
            let regions: Vec<Attribute<'static>> = ssa
                .op(o)
                .regions()
                .iter()
                .map(|&r| {
                    let blocks = ssa.region(r).blocks().iter().map(|&b| {
                        let args: Vec<Attribute<'static>> = ssa.block(b).args().iter().filter(|&&v| BufferAnalysis::is_tensor(ssa.value(v).ty())).map(|&v| set(v)).collect();
                        any |= !args.is_empty();
                        Attribute::Array(args)
                    });
                    Attribute::Array(blocks.collect())
                })
                .collect();
            if any {
                marks.push((o, "__bbarg_alias_set_attr__", Attribute::Array(regions)));
            }
        }
        for (o, n, a) in marks {
            Self::set_attr(ssa, o, n, a);
        }
    }

    /// 先序遍历（不进入嵌套的模块），给登记过的 op 解决冲突
    fn insert_copies(&mut self, ssa: &mut SsaCfg<'_>, root: OpId) -> Result<(), Failure> {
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
