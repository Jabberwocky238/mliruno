//! 缓冲化的查询（上游 `AnalysisState` 与 `BufferizationOptions` 的查询部分）：借着 IR、选项与表。
//!
//! 这里只有不做原地分析时的答案（`copy-before-write`）：凡是写的操作数都不原地。

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Dim, OpId, Shaped, ShapedKind, StridedLayout, TensorType, Type, ValueId};
use mlirformat::{Def, SsaCfg};
use mlirformat::dialects::bufferization;

use super::{Alias, BufferizeOptions, BufferizeTable, Handler, LayoutMap, MemorySpace, Relation};

/// 缓冲化的查询
pub struct BufferAnalysis<'r, 'a> {
    ssa: &'r SsaCfg<'a>,
    options: &'r BufferizeOptions,
    table: &'r BufferizeTable,
}

impl<'r, 'a> BufferAnalysis<'r, 'a> {
    pub fn new(ssa: &'r SsaCfg<'a>, options: &'r BufferizeOptions, table: &'r BufferizeTable) -> Self {
        Self { ssa, options, table }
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
        self.options.dialect_filter.is_empty() || self.options.dialect_filter.iter().any(|d| d == dialect)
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

    /// 与值 `v` 别名的操作数（op、下标、关系）（上游 `getAliasingOpOperands` 的默认实现）
    pub fn aliasing_operands(&self, v: ValueId) -> Vec<(OpId, usize, Relation)> {
        let Some(op) = self.owner(v) else { return Vec::new() };
        if self.handler(op).is_none() {
            // 上游 `unknownGetAliasingOpOperands`：非入口块的块参数没有；其余与全部张量操作数可能别名
            if let Def::Arg(b, _) = self.ssa.value(v).def()
                && self.ssa.block(b).parent().is_some_and(|r| self.ssa.region(r).blocks().first() != Some(&b))
            {
                return Vec::new();
            }
        }
        let mut out = Vec::new();
        for (i, &x) in self.ssa.op(op).operands().iter().enumerate() {
            if !Self::is_tensor(self.ssa.value(x).ty()) {
                continue;
            }
            out.extend(self.aliases(op, i).iter().filter(|a| a.value == v).map(|a| (op, i, a.relation)));
        }
        out
    }

    /// 第 `i` 个操作数原地缓冲化（不分析时：`to_buffer` 的操作数，以及不写的操作数）
    pub fn in_place(&self, op: OpId, i: usize) -> bool {
        self.ssa.op(op).is::<bufferization::ToBufferOp>() || !self.writes(op, i)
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
            if self.reads(op, i) {
                return true;
            }
        }
        false
    }

    /// 不原地时可以不拷贝内容（上游 `canOmitTensorCopy`）
    pub fn can_omit_copy(&self, op: OpId, i: usize) -> bool {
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
        if let Some(&(o, i, Relation::Equivalent)) = self.aliasing_operands(v).first() {
            return self.buffer_type_in(self.ssa.op(o).operand(i), stack);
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
