//! 缓冲化的查询（上游 `AnalysisState` 与 `BufferizationOptions` 的查询部分）：借着 IR、选项与表。
//!
//! 带着原地分析的结果（[`OneShotState`]）时按分析结果答；不带时（`copy-before-write`）凡是写的操作数都不原地。

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Dim, OpId, Shaped, ShapedKind, StridedLayout, TensorType, Type, ValueId};
use mlirformat::dialects::{bufferization, func, tensor};
use mlirformat::{Def, SsaCfg};

use super::{Alias, AliasingOperand, ArgAttrs, BufferizeOptions, BufferizeTable, Handler, LayoutMap, MemorySpace, OneShotState, Relation, Traversal};
use crate::behaviors::{BranchCx, Point, Successor};
use crate::Behaviors;

/// 缓冲化的查询
pub struct BufferAnalysis<'r, 'a> {
    ssa: &'r SsaCfg<'a>,
    options: &'r BufferizeOptions,
    table: &'r BufferizeTable,
    behaviors: &'r Behaviors,
    state: Option<&'r OneShotState>,
}

impl<'r, 'a> BufferAnalysis<'r, 'a> {
    pub fn new(ssa: &'r SsaCfg<'a>, options: &'r BufferizeOptions, table: &'r BufferizeTable, behaviors: &'r Behaviors) -> Self {
        Self { ssa, options, table, behaviors, state: None }
    }

    /// 按原地分析的结果回答
    pub fn with_state(mut self, state: &'r OneShotState) -> Self {
        self.state = Some(state);
        self
    }

    /// 原地分析的结果（有的话）
    pub fn state(&self) -> Option<&'r OneShotState> {
        self.state
    }

    pub fn ssa(&self) -> &'r SsaCfg<'a> {
        self.ssa
    }

    pub fn options(&self) -> &'r BufferizeOptions {
        self.options
    }

    /// 张量类型（有秩或无秩）
    pub fn is_tensor(ty: &Type<'_>) -> bool {
        TensorType::try_from(ty).is_ok()
    }

    /// 选项允许缓冲化 `op`（上游 `isOpAllowed`：不缓冲化函数边界时跳过 func 方言；方言过滤）
    pub fn allowed(&self, op: OpId) -> bool {
        let dialect = self.ssa.op(op).dialect();
        if !self.options.function_boundaries && dialect == "func" {
            return false;
        }
        if self.state.is_some() && !self.options.no_analysis_funcs.is_empty() && self.in_unanalyzed_func(op) {
            return false;
        }
        self.options.dialect_filter.is_empty() || self.options.dialect_filter.iter().any(|d| d == dialect)
    }

    /// `op` 是或在 `no-analysis-func-filter` 列出的函数里（分析与插拷贝时跳过它们）
    fn in_unanalyzed_func(&self, op: OpId) -> bool {
        core::iter::once(op).chain(self.ssa.op(op).ancestors()).any(|o| self.ssa.op(o).get::<func::FuncOp>().is_some_and(|f| self.options.no_analysis_funcs.contains(&f.sym_name)))
    }

    /// `func.call` 调用的 `func.func`：在最近的外层符号表（`builtin.module`）顶层按名字找
    pub fn callee(&self, call: OpId) -> Option<OpId> {
        let c = self.ssa.op(call).get::<func::Call>()?;
        let Attribute::SymbolRef(path) = &c.callee else { return None };
        let name = path.last()?;
        let table = self.ssa.op(call).ancestors().find(|&o| self.ssa.op(o).name() == "builtin.module")?;
        let r = *self.ssa.op(table).regions().first()?;
        let b = *self.ssa.region(r).blocks().first()?;
        self.ssa.block(b).ops().find(|&o| self.ssa.op(o).get::<func::FuncOp>().is_some_and(|f| f.sym_name == **name))
    }

    /// 调用处的被调函数，已分析完才有（上游 `getFuncOpAnalysisState == Analyzed`）
    pub fn analyzed_callee(&self, call: OpId) -> Option<OpId> {
        let f = self.callee(call)?;
        self.state?.funcs().analyzed(f).then_some(f)
    }

    /// `v` 是函数 `f` 入口块的第几个参数
    pub fn entry_arg(&self, f: &func::FuncOp, v: ValueId) -> Option<usize> {
        let Def::Arg(blk, i) = self.ssa.value(v).def() else { return None };
        (self.ssa.region(f.body).blocks().first() == Some(&blk)).then_some(i as usize)
    }

    /// 函数 `f` 第 `i` 个张量参数的缓冲区类型；`bufferization.buffer_layout` 指定布局（上游 `getBufferizedFunctionArgType`）
    pub fn function_arg_type(&self, f: &func::FuncOp, i: usize) -> Type<'static> {
        let ty = &f.function_type.function().expect("函数类型").inputs[i];
        let buffer = self.function_type_of(ty);
        let Some(layout) = ArgAttrs::get(f, i, "bufferization.buffer_layout") else { return buffer };
        let space = buffer.shaped().and_then(|s| s.memory_space()).map(Attribute::owned);
        let mut out = Self::memref_of(ty, LayoutMap::Identity, space);
        // 恒等 affine_map 同上游 `MemRefType::get` 规范成不写布局
        if let Type::Shaped(s) = &mut out
            && !layout.is_identity_map()
        {
            s.extras.insert(0, layout.clone());
        }
        out
    }

    /// 函数边界上张量类型 `ty` 的缓冲区类型（上游 `functionArgTypeConverterFn`：恒等布局或全动态布局，默认内存空间）
    pub fn function_type_of(&self, ty: &Type<'_>) -> Type<'static> {
        let layout = if self.options.function_layout == LayoutMap::Identity { LayoutMap::Identity } else { LayoutMap::FullyDynamic };
        let space = self.default_memory_space(ty).flatten();
        Self::memref_of(ty, layout, space)
    }

    /// `op` 允许缓冲化且登记过实现（上游 `dynCastBufferizableOp`）
    pub fn handler(&self, op: OpId) -> Option<&'r dyn Handler> {
        if !self.allowed(op) {
            return None;
        }
        self.table.handler(self.ssa, op)
    }

    /// `op` 有张量语义：结果、操作数或 region 里的块参数有张量（上游 `hasTensorSemantics`）
    pub fn tensor_semantics(&self, op: OpId) -> bool {
        match self.handler(op) {
            Some(h) => h.tensor_semantics(self, op),
            None => self.default_tensor_semantics(op),
        }
    }

    /// 上游 `detail::defaultHasTensorSemantics`
    pub fn default_tensor_semantics(&self, op: OpId) -> bool {
        let o = self.ssa.op(op);
        let args = o.regions().iter().any(|&r| self.ssa.region(r).blocks().iter().any(|&b| self.ssa.block(b).args().iter().any(|&v| Self::is_tensor(self.ssa.value(v).ty()))));
        args || o.results().iter().chain(o.operands()).any(|&v| Self::is_tensor(self.ssa.value(v).ty()))
    }

    /// 值所属的 op：结果的定义 op，块参数所在 region 的父 op（上游 `getOwnerOfValue`）
    pub fn owner(&self, v: ValueId) -> Option<OpId> {
        match self.ssa.value(v).def() {
            Def::Result(o, _) => Some(o),
            Def::Arg(b, _) => self.ssa.region(self.ssa.block(b).parent()?).parent(),
            Def::Forward => None,
        }
    }

    pub fn reads(&self, op: OpId, i: usize) -> bool {
        self.handler(op).is_none_or(|h| h.reads(self, op, i))
    }

    pub fn writes(&self, op: OpId, i: usize) -> bool {
        self.handler(op).is_none_or(|h| h.writes(self, op, i))
    }

    pub fn aliases(&self, op: OpId, i: usize) -> Vec<Alias> {
        match self.handler(op) {
            Some(h) => h.aliases(self, op, i),
            None => self.unknown_aliases(op),
        }
    }

    /// 不认识的 op：与全部张量结果、各 region 入口块的张量参数都可能别名（上游 `unknownGetAliasingValues`）
    pub fn unknown_aliases(&self, op: OpId) -> Vec<Alias> {
        let o = self.ssa.op(op);
        let mut out: Vec<Alias> = Vec::new();
        let unknown = |v| Alias { value: v, relation: Relation::Unknown, definite: false };
        out.extend(o.results().iter().filter(|&&v| Self::is_tensor(self.ssa.value(v).ty())).map(|&v| unknown(v)));
        for &r in o.regions() {
            if let Some(&b) = self.ssa.region(r).blocks().first() {
                out.extend(self.ssa.block(b).args().iter().filter(|&&v| Self::is_tensor(self.ssa.value(v).ty())).map(|&v| unknown(v)));
            }
        }
        out
    }

    /// 与值 `v`（结果或块参数）别名的操作数（上游 `AnalysisState::getAliasingOpOperands`）
    pub fn aliasing_operands(&self, v: ValueId) -> Vec<AliasingOperand> {
        let Some(op) = self.owner(v) else { return Vec::new() };
        match self.handler(op) {
            Some(h) => h.aliasing_operands(self, op, v),
            None => {
                // 上游 `unknownGetAliasingOpOperands`：非入口块的块参数没有；其余与全部张量操作数可能别名
                if let Def::Arg(b, _) = self.ssa.value(v).def()
                    && self.ssa.block(b).parent().is_some_and(|r| self.ssa.region(r).blocks().first() != Some(&b))
                {
                    return Vec::new();
                }
                let o = self.ssa.op(op);
                (0..o.operands().len())
                    .filter(|&i| Self::is_tensor(self.ssa.value(o.operand(i)).ty()))
                    .map(|i| AliasingOperand { op, index: i, relation: Relation::Unknown, definite: false })
                    .collect()
            }
        }
    }

    /// 上游 `defaultGetAliasingOpOperands`：别名里有 `v` 的张量操作数
    pub fn default_aliasing_operands(&self, op: OpId, v: ValueId) -> Vec<AliasingOperand> {
        let mut out = Vec::new();
        for (i, &x) in self.ssa.op(op).operands().iter().enumerate() {
            if !Self::is_tensor(self.ssa.value(x).ty()) {
                continue;
            }
            out.extend(self.aliases(op, i).iter().filter(|a| a.value == v).map(|a| AliasingOperand { op, index: i, relation: a.relation, definite: a.definite }));
        }
        out
    }

    /// 第 `i` 个操作数原地缓冲化：有分析结果按结果；否则 `to_buffer` 的操作数与不写的操作数
    pub fn in_place(&self, op: OpId, i: usize) -> bool {
        match self.state {
            Some(s) => s.in_place(op, i),
            None => self.ssa.op(op).is::<bufferization::ToBufferOp>() || !self.writes(op, i),
        }
    }

    /// 两个值缓冲化后是同一块缓冲区（不分析时不知道）
    pub fn equivalent(&self, a: ValueId, b: ValueId) -> bool {
        self.state.is_some_and(|s| s.equivalent(a, b))
    }

    /// 两个值缓冲化后可能别名（不分析时总是可能）
    pub fn aliasing(&self, a: ValueId, b: ValueId) -> bool {
        self.state.is_none_or(|s| s.aliasing(a, b))
    }

    /// 值 `v` 的缓冲区可以写（上游 `isWritable`；不认识的 op 不可写）
    pub fn writable(&self, v: ValueId) -> bool {
        let Some(op) = self.owner(v) else { return false };
        self.handler(op).is_some_and(|h| h.writable(self, op, v))
    }

    /// 子集插入 op 的（源, 目的）操作数下标
    pub fn subset_insertion(&self, op: OpId) -> Option<(usize, usize)> {
        self.handler(op)?.subset_insertion(self, op)
    }

    /// 子集提取 op 的源操作数下标
    pub fn subset_extraction(&self, op: OpId) -> Option<usize> {
        self.handler(op)?.subset_extraction(self, op)
    }

    /// op 访问的子集
    /// 子集插入处就是整个目的
    pub fn whole_destination(&self, op: OpId) -> bool {
        self.handler(op).is_some_and(|h| h.whole_destination(self, op))
    }

    pub fn subset(&self, op: OpId) -> Option<super::Slice> {
        self.handler(op)?.subset(self, op)
    }

    /// 第 `i` 个操作数必须原地
    pub fn must_in_place(&self, op: OpId, i: usize) -> bool {
        self.handler(op).is_some_and(|h| h.must_in_place(self, op, i))
    }

    /// 值 `v` 缓冲化后是写出来的（上游 `bufferizesToMemoryWrite(Value)`：块参数、不认识的 op 都算）
    pub fn value_writes(&self, v: ValueId) -> bool {
        let Def::Result(op, _) = self.ssa.value(v).def() else { return true };
        self.handler(op).is_none_or(|h| h.result_writes(self, op, v))
    }

    /// 上游 `defaultResultBufferizesToMemoryWrite`：没有别名操作数（新分配）；别名操作数被写；
    /// 或沿别名操作数反向能找到 `op` 内部写出的值
    pub fn default_result_writes(&self, op: OpId, v: ValueId) -> bool {
        let operands = self.aliasing_operands(v);
        if operands.is_empty() || operands.iter().any(|a| self.writes(a.op, a.index)) {
            return true;
        }
        let inside = |x: ValueId| {
            let Some(o) = self.owner(x) else { return false };
            (o == op || self.ssa.op(o).ancestors().any(|p| p == op)) && self.value_writes(x)
        };
        let cfg = Traversal { always_include_leaves: false, ..Traversal::default() };
        operands.iter().any(|a| !self.find_reverse((a.op, a.index), &inside, cfg, None).is_empty())
    }

    /// 从操作数 `start` 的值起沿 use-def 链反向找满足 `cond` 的值（上游 `findValueInReverseUseDefChain`）；
    /// `visited` 给出时记下走过的操作数
    pub fn find_reverse(&self, start: (OpId, usize), cond: &dyn Fn(ValueId) -> bool, cfg: Traversal, mut visited: Option<&mut Vec<(OpId, usize)>>) -> Vec<ValueId> {
        let mut seen: Vec<ValueId> = Vec::new();
        let mut result: Vec<ValueId> = Vec::new();
        let mut work: Vec<ValueId> = alloc::vec![self.ssa.op(start.0).operand(start.1)];
        if let Some(v) = visited.as_deref_mut() {
            v.push(start);
        }
        let push = |out: &mut Vec<ValueId>, v: ValueId| {
            if !out.contains(&v) {
                out.push(v);
            }
        };
        while let Some(value) = work.pop() {
            if !cfg.revisit && seen.contains(&value) {
                if cfg.always_include_leaves {
                    push(&mut result, value);
                }
                continue;
            }
            seen.push(value);
            if cond(value) {
                push(&mut result, value);
                continue;
            }
            if !cfg.follow_unknown_ops && self.owner(value).and_then(|o| self.handler(o)).is_none() {
                if cfg.always_include_leaves {
                    push(&mut result, value);
                }
                continue;
            }
            let aliases = self.aliasing_operands(value);
            if aliases.is_empty() {
                if cfg.always_include_leaves {
                    push(&mut result, value);
                }
                continue;
            }
            for a in aliases {
                let x = self.ssa.op(a.op).operand(a.index);
                let stop = (cfg.follow_equivalent_only && a.relation != Relation::Equivalent)
                    || (cfg.follow_in_place_only && !self.in_place(a.op, a.index))
                    || (cfg.follow_same_type_or_casts_only
                        && self.ssa.value(x).ty() != self.ssa.value(value).ty()
                        && self.ssa.value(value).defining::<tensor::CastOp>().is_none());
                if stop {
                    if cfg.always_include_leaves {
                        push(&mut result, value);
                    }
                    continue;
                }
                if !work.contains(&x) {
                    work.push(x);
                }
                if let Some(v) = visited.as_deref_mut() {
                    v.push((a.op, a.index));
                }
            }
        }
        result
    }

    /// 操作数 `(op, i)` 的值最近的写出来源（上游 `findDefinitions`）
    pub fn definitions(&self, op: OpId, i: usize) -> Vec<ValueId> {
        let cfg = Traversal { always_include_leaves: false, ..Traversal::default() };
        self.find_reverse((op, i), &|v| self.value_writes(v), cfg, None)
    }

    /// `op` 的第 `from` 个 region 经 region 分支能走到第 `to` 个（上游 `isRegionReachable`）
    pub fn region_reaches(&self, op: OpId, from: usize, to: usize) -> bool {
        let none = |_: ValueId| None;
        let cx = BranchCx::new(self.ssa, &none, false);
        let table = self.behaviors.region();
        let regions = self.ssa.op(op).regions();
        let next = |r: usize| -> Vec<usize> {
            let mut out = Vec::new();
            let Some(&rid) = regions.get(r) else { return out };
            for &b in self.ssa.region(rid).blocks() {
                let Some(t) = self.ssa.block(b).ops().last() else { continue };
                if !table.is_terminator(self.ssa, t) {
                    continue;
                }
                for s in table.successors(&cx, op, Point::Terminator(t)).unwrap_or_default() {
                    if let Successor::Region(j) = s
                        && !out.contains(&j)
                    {
                        out.push(j);
                    }
                }
            }
            out
        };
        let mut seen = Vec::new();
        let mut work = next(from);
        while let Some(r) = work.pop() {
            if r == to {
                return true;
            }
            if seen.contains(&r) {
                continue;
            }
            seen.push(r);
            work.extend(next(r));
        }
        false
    }

    /// `op` 的第 `i` 个 region 会重复执行（上游 `isRepetitiveRegion`：要求 op 可缓冲化）
    pub fn repetitive(&self, op: OpId, i: usize) -> bool {
        self.handler(op).is_some_and(|h| h.repetitive(self, op, i))
    }

    /// `op` 的第 `i` 个 region 并行执行
    pub fn parallel(&self, op: OpId, i: usize) -> bool {
        self.handler(op).is_some_and(|h| h.parallel(self, op, i))
    }

    /// 结果 `v` 缓冲化成新分配
    pub fn allocation(&self, v: ValueId) -> bool {
        let Def::Result(op, _) = self.ssa.value(v).def() else { return false };
        self.handler(op).is_some_and(|h| h.allocation(self, op, v))
    }

    /// 第 `i` 个操作数的内容未定义
    pub fn undefined(&self, op: OpId, i: usize) -> bool {
        self.state.is_some_and(|s| s.undefined(op, i))
    }

    /// 张量 `v` 缓冲化后会被读（经只别名的使用一路找下去）（上游 `isValueRead`）
    pub fn value_read(&self, v: ValueId) -> bool {
        let mut work: Vec<(OpId, usize)> = self.ssa.value(v).uses().iter().map(|u| (u.op, u.index as usize)).collect();
        let mut seen = Vec::new();
        while let Some((op, i)) = work.pop() {
            if seen.contains(&(op, i)) {
                continue;
            }
            seen.push((op, i));
            // 只别名、不读不写的使用：接着看别名值的使用
            if !self.reads(op, i) && !self.writes(op, i) {
                for a in self.aliases(op, i) {
                    work.extend(self.ssa.value(a.value).uses().iter().map(|u| (u.op, u.index as usize)));
                }
            }
            if self.reads(op, i) {
                return true;
            }
        }
        false
    }

    /// 张量 `v` 缓冲化后会被写：别名集合里有值被原地写（上游 `OneShotAnalysisState::isValueWritten`）；不分析时总是
    pub fn value_written(&self, v: ValueId) -> bool {
        let Some(s) = self.state else { return true };
        s.aliases_of(v).into_iter().any(|x| self.ssa.value(x).uses().iter().any(|u| s.in_place(u.op, u.index as usize) && self.writes(u.op, u.index as usize)))
    }

    /// 不原地时可以不拷贝内容（上游 `canOmitTensorCopy`）
    pub fn can_omit_copy(&self, op: OpId, i: usize) -> bool {
        if self.undefined(op, i) {
            return true;
        }
        let reads = self.reads(op, i);
        if self.writes(op, i) && !reads {
            return true;
        }
        !reads && !self.aliases(op, i).iter().any(|a| self.value_read(a.value))
    }

    /// 张量 `v` 缓冲化后的类型（上游 `getBufferType`）
    pub fn buffer_type(&self, v: ValueId) -> Result<Type<'static>, String> {
        self.buffer_type_in(v, &mut Vec::new())
    }

    /// 同 [`Self::buffer_type`]；`stack` 是正在求的值
    pub fn buffer_type_in(&self, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'static>, String> {
        stack.push(v);
        let op = self.owner(v);
        let out = match op.and_then(|o| Some((o, self.handler(o)?))) {
            Some((op, h)) => h.buffer_type(self, op, v, stack),
            None => {
                let ty = self.ssa.value(v).ty();
                match self.default_memory_space(ty) {
                    Some(space) => Ok(self.unknown_type(ty, space)),
                    None => Err(String::from("could not infer memory space")),
                }
            }
        };
        stack.pop();
        out
    }

    /// 上游 `defaultGetBufferType`：块参数按不知道布局处理；与某操作数等价的结果取该操作数的缓冲区类型
    pub fn default_buffer_type(&self, op: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'static>, String> {
        let ty = self.ssa.value(v).ty();
        if let Def::Arg(..) = self.ssa.value(v).def() {
            return Ok(self.unknown_type(ty, None));
        }
        if let Some(a) = self.aliasing_operands(v).first()
            && a.relation == Relation::Equivalent
        {
            return self.buffer_type_in(self.ssa.op(a.op).operand(a.index), stack);
        }
        let _ = op;
        match self.default_memory_space(ty) {
            Some(space) => Ok(self.unknown_type(ty, space)),
            None => Err(String::from("could not infer memory space")),
        }
    }

    /// 默认内存空间：外层 `None` 为推不出；内层 `None` 为不写
    pub fn default_memory_space(&self, ty: &Type<'_>) -> Option<Option<Attribute<'static>>> {
        match self.options.memory_space {
            MemorySpace::Default => Some(None),
            MemorySpace::MustInfer => None,
            MemorySpace::Encoding => Some(ty.shaped().and_then(|s| s.extras.first()).map(Attribute::owned)),
        }
    }

    /// 不知道布局的张量的缓冲区类型（上游 `unknownTypeConverterFn`）
    pub fn unknown_type(&self, ty: &Type<'_>, space: Option<Attribute<'static>>) -> Type<'static> {
        Self::memref_of(ty, self.options.unknown_layout, space)
    }

    /// 张量类型 `ty` 对应的 memref 类型：布局按 `layout`（`Infer` 按恒等），内存空间 `space`；无秩张量对应无秩 memref
    pub fn memref_of(ty: &Type<'_>, layout: LayoutMap, space: Option<Attribute<'static>>) -> Type<'static> {
        let Some(s) = ty.shaped() else { return ty.owned() };
        let mut extras = Vec::new();
        if let Some(shape) = &s.shape
            && layout == LayoutMap::FullyDynamic
        {
            extras.push(Attribute::from(StridedLayout { strides: alloc::vec![Dim::DYNAMIC; shape.len()], offset: Dim::DYNAMIC }));
        }
        extras.extend(space);
        Type::Shaped(Box::new(Shaped { kind: ShapedKind::MemRef, shape: s.shape.clone(), elem: Box::new(s.elem.owned()), extras }))
    }

    /// memref 类型对应的张量类型（上游 `getTensorTypeFromMemRefType`）
    pub fn tensor_of(ty: &Type<'_>) -> Type<'static> {
        let Some(s) = ty.shaped() else { return ty.owned() };
        Type::Shaped(Box::new(Shaped { kind: ShapedKind::Tensor, shape: s.shape.clone(), elem: Box::new(s.elem.owned()), extras: Vec::new() }))
    }

    /// 两个不同的缓冲区类型取哪个（上游 `defaultReconcileBufferTypeMismatch`）：内存空间不同不行；无秩取前者；否则全动态布局
    pub fn reconcile(x: &Type<'_>, y: &Type<'_>) -> Option<Type<'static>> {
        let (xs, ys) = (x.shaped()?, y.shaped()?);
        if xs.memory_space() != ys.memory_space() {
            return None;
        }
        if xs.shape.is_none() {
            return Some(x.owned());
        }
        Some(BufferAnalysis::memref_of(x, LayoutMap::FullyDynamic, xs.memory_space().map(Attribute::owned)))
    }
}
