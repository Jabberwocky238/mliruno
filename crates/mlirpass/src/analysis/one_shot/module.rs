//! 缓冲化函数边界时的模块级分析（上游 `OneShotModuleBufferize.cpp` 的 `analyzeModuleOp` 与函数排序）：
//! 按调用关系排好函数（先被调、后调用），逐个分析函数体，再算出每个函数的参数读写、返回值与参数的等价 / 别名，
//! 供调用处使用。互相递归的函数只分析函数体。

use crate::consts::Signature;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{AttrData, Context, OpId};
use mlirformat::dialects::func;
use mlircontext::StaticSingleAssignment;

use super::OneShotAnalyzer;
use super::{Failure, OneShotConfig};
use crate::behaviors::ArgAttrs;
use crate::{BufferAnalysis, OneShotState, PassRewriter};

/// 模块级分析
pub(crate) struct OneShotModule<'r, 'a> {
    ssa: &'r StaticSingleAssignment<'a>,
    pass: OneShotConfig<'r>,
}

impl<'r, 'a> OneShotModule<'r, 'a> {
    pub(crate) fn new(ssa: &'r StaticSingleAssignment<'a>, pass: OneShotConfig<'r>) -> Self {
        Self { ssa, pass }
    }

    fn a<'s>(&'s self, state: Option<&'s OneShotState>) -> BufferAnalysis<'s, 'a> {
        let a = BufferAnalysis::new(self.ssa, self.pass.options, self.pass.behaviors);
        match state {
            Some(s) => a.with_state(s),
            None => a,
        }
    }

    /// 模块顶层的 `func.func`
    pub(crate) fn funcs(&self, module: OpId) -> Vec<OpId> {
        let mut out = Vec::new();
        for &r in self.ssa.op(module).regions() {
            for &b in self.ssa.region(r).blocks() {
                out.extend(self.ssa.block(b).ops().filter(|&o| self.ssa.op(o).is::<func::FuncOp>()));
            }
        }
        out
    }

    /// 签名里有张量
    fn tensor_signature(&self, ctx: &Context, f: OpId) -> bool {
        self.ssa.op(f).get::<func::FuncOp>().and_then(|f| Signature::of(ctx, f.function_type).map(|t| t.inputs.iter().chain(&t.results).any(|&t| BufferAnalysis::is_tensor(ctx, t)))).unwrap_or(false)
    }

    /// 按调用关系排序（上游 `getFuncOpsOrderedByCalls`）：不调用（签名带张量的）其他函数的在前；
    /// 第二项是互相递归、排不出来的函数
    pub(crate) fn ordered(&self, ctx: &Context, module: OpId) -> Result<(Vec<OpId>, Vec<OpId>), Failure> {
        let a = self.a(None);
        // 函数 → 调用它的函数（按首次出现）；函数 → 它调用的、尚未排好的函数个数（按函数出现顺序）
        let mut called_by: BTreeMap<OpId, Vec<OpId>> = BTreeMap::new();
        let mut count: Vec<(OpId, usize)> = Vec::new();
        for f in self.funcs(module) {
            let mut n = 0;
            for c in self.ssa.op(f).preorder().filter(|&o| self.ssa.op(o).is::<func::Call>()) {
                let callee = a.callee(ctx, c).ok_or_else(|| Failure::at(c, String::from("'func.call' op 找不到被调用的 func.func")))?;
                if !self.tensor_signature(ctx, callee) {
                    continue;
                }
                let callers = called_by.entry(callee).or_default();
                if !callers.contains(&f) {
                    callers.push(f);
                    n += 1;
                }
            }
            count.push((f, n));
        }
        let mut work: Vec<OpId> = count.iter().filter(|&&(_, n)| n == 0).map(|&(f, _)| f).collect();
        let mut ordered = Vec::new();
        while let Some(f) = work.pop() {
            ordered.push(f);
            for &caller in called_by.get(&f).map_or(&[][..], Vec::as_slice) {
                if let Some(e) = count.iter_mut().find(|e| e.0 == caller) {
                    e.1 -= 1;
                    if e.1 == 0 {
                        work.push(caller);
                    }
                }
            }
            count.retain(|e| e.0 != f);
        }
        Ok((ordered, count.into_iter().map(|(f, _)| f).collect()))
    }

    /// 上游 `analyzeModuleOp`：返回分析结果与分析过函数体的函数
    pub(crate) fn run(rw: &mut PassRewriter<'_, '_>, pass: OneShotConfig<'_>, ctx: &Context, module: OpId) -> Result<(OneShotState, Vec<OpId>), Failure> {
        let (ordered, remaining) = OneShotModule::new(rw.ssa(), pass).ordered(ctx, module)?;
        let mut state = OneShotState::new();
        let mut analyzed = Vec::new();
        for f in ordered {
            if !OneShotModule::new(rw.ssa(), pass).a(Some(&state)).allowed(f) {
                continue;
            }
            state.funcs_mut().start(f);
            let mut an = OneShotAnalyzer::new(rw, pass, ctx).with_state(state);
            an.run(ctx, f)?;
            state = an.into_state();
            let m = OneShotModule::new(rw.ssa(), pass);
            m.aliasing_args(ctx, f, &mut state)?;
            m.arg_access(ctx, f, &mut state);
            state.funcs_mut().finish(f);
            analyzed.push(f);
        }
        for f in remaining {
            if !OneShotModule::new(rw.ssa(), pass).a(Some(&state)).allowed(f) {
                continue;
            }
            let mut an = OneShotAnalyzer::new(rw, pass, ctx).with_state(state);
            an.run(ctx, f)?;
            state = an.into_state();
            analyzed.push(f);
        }
        Ok((state, analyzed))
    }

    /// 函数 `f` 各块末尾的 `func.return`
    pub(crate) fn returns(&self, f: OpId) -> Vec<OpId> {
        let Some(&r) = self.ssa.op(f).regions().first() else { return Vec::new() };
        self.ssa.region(r).blocks().iter().filter_map(|&b| self.ssa.block(b).last_op()).filter(|&o| self.ssa.op(o).is::<func::Return>()).collect()
    }

    /// 与返回值 `(ret, i)` 等价的入口块参数（上游 `findEquivalentBlockArgIdx`）
    pub(crate) fn equivalent_arg(&self, ctx: &Context, state: &OneShotState, f: OpId, ret: OpId, i: usize) -> Option<usize> {
        let v = self.ssa.op(ret).operands()[i];
        if !BufferAnalysis::is_tensor(ctx, self.ssa.value(v).ty()) {
            return None;
        }
        let r = *self.ssa.op(f).regions().first()?;
        let e = *self.ssa.region(r).blocks().first()?;
        self.ssa.block(e).args().iter().position(|&x| BufferAnalysis::is_tensor(ctx, self.ssa.value(x).ty()) && state.equivalent(v, x))
    }

    /// 上游 `aliasingFuncOpBBArgsAnalysis`：参数与返回值的别名、等价
    fn aliasing_args(&self, ctx: &Context, f: OpId, state: &mut OneShotState) -> Result<(), Failure> {
        let Some(fo) = self.ssa.op(f).get::<func::FuncOp>() else { return Ok(()) };
        let Some(ft) = Signature::of(ctx, fo.function_type) else { return Ok(()) };
        if self.ssa.region(fo.body).blocks().is_empty() {
            // 没有函数体：每个张量参数都可能与每个张量返回值别名
            for (i, t) in ft.inputs.iter().enumerate() {
                if !BufferAnalysis::is_tensor(ctx, *t) {
                    continue;
                }
                for (j, r) in ft.results.iter().enumerate() {
                    if BufferAnalysis::is_tensor(ctx, *r) {
                        state.funcs_mut().add_aliasing(f, i, j);
                    }
                }
            }
            return Ok(());
        }
        let returns = self.returns(f);
        if returns.is_empty() {
            return Err(Failure::at(f, String::from("'func.func' op cannot bufferize func.func without func.return")));
        }
        let entry = self.ssa.region(fo.body).blocks()[0];
        for (i, &arg) in self.ssa.block(entry).args().iter().enumerate() {
            if !BufferAnalysis::is_tensor(ctx, self.ssa.value(arg).ty()) {
                continue;
            }
            let mut aliases: Vec<usize> = Vec::new();
            for &ret in &returns {
                for (j, &v) in self.ssa.op(ret).operands().iter().enumerate() {
                    if BufferAnalysis::is_tensor(ctx, self.ssa.value(v).ty()) && state.aliasing(v, arg) && !aliases.contains(&j) {
                        aliases.push(j);
                    }
                }
            }
            for j in aliases {
                state.funcs_mut().add_aliasing(f, i, j);
            }
        }
        for i in 0..self.ssa.op(returns[0]).operands().len() {
            let Some(arg) = self.equivalent_arg(ctx, state, f, returns[0], i) else { continue };
            if returns[1..].iter().all(|&r| self.equivalent_arg(ctx, state, f, r, i) == Some(arg)) {
                state.funcs_mut().set_equivalent(f, i, arg);
            }
        }
        Ok(())
    }

    /// 张量参数是否被读 / 写（上游 `funcOpBbArgReadWriteAnalysis`）：`bufferization.access` 优先；没有函数体时算读写
    fn arg_access(&self, ctx: &Context, f: OpId, state: &mut OneShotState) {
        let Some(fo) = self.ssa.op(f).get::<func::FuncOp>() else { return };
        let Some(ft) = Signature::of(ctx, fo.function_type) else { return };
        let entry = self.ssa.region(fo.body).blocks().first().copied();
        let mut access = Vec::new();
        for (i, t) in ft.inputs.iter().enumerate() {
            if !BufferAnalysis::is_tensor(ctx, *t) {
                continue;
            }
            let rw = match (ArgAttrs::get(ctx, &fo, i, "bufferization.access").map(|x| ctx.attr_data(x)), entry) {
                (Some(AttrData::Str { text: lit, .. }), _) => (ctx.sym_str(*lit) == "read" || ctx.sym_str(*lit) == "read-write", ctx.sym_str(*lit) == "write" || ctx.sym_str(*lit) == "read-write"),
                (_, None) => (true, true),
                (_, Some(e)) => {
                    let a = self.a(Some(state));
                    let arg = self.ssa.block(e).args()[i];
                    (a.value_read(ctx, arg), a.value_written(arg))
                }
            };
            access.push((i, rw));
        }
        for (i, (r, w)) in access {
            state.funcs_mut().set_access(f, i, r, w);
        }
    }
}
