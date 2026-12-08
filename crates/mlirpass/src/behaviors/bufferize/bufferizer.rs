//! 缓冲化改写：包着 [`Rewriter`]，提供取缓冲区、换结果、分配、拷贝等（上游 `getBuffer`、`replaceOpWithBufferizedValues`
//! 与 `BufferizationOptions` 的 `allocationFn` / `memCpyFn` / `castFn`）。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, MemRefType, Op, OpId, ShapedType, Str, Type, ValueId};
use mlirformat::dialects::{arith, bufferization, memref, tensor};
use mlirformat::{At, Def, SsaCfg};

use super::memref_cast::MemRefCast;
use super::{BufferAnalysis, BufferizeOptions, BufferizeTable, OneShotState};
use crate::Rewriter;

/// 缓冲化改写
pub struct Bufferizer<'r, 's, 'a> {
    rw: Rewriter<'s, 'a>,
    options: &'r BufferizeOptions,
    table: &'r BufferizeTable,
    state: Option<&'r OneShotState>,
}

impl<'r, 's, 'a> Bufferizer<'r, 's, 'a> {
    pub fn new(rw: Rewriter<'s, 'a>, options: &'r BufferizeOptions, table: &'r BufferizeTable) -> Self {
        Self { rw, options, table, state: None }
    }

    /// 按原地分析的结果回答查询
    pub fn with_state(mut self, state: &'r OneShotState) -> Self {
        self.state = Some(state);
        self
    }

    pub fn ssa(&self) -> &SsaCfg<'a> {
        self.rw.ssa()
    }

    pub fn rw(&mut self) -> &mut Rewriter<'s, 'a> {
        &mut self.rw
    }

    pub fn options(&self) -> &'r BufferizeOptions {
        self.options
    }

    pub(crate) fn into_rewriter(self) -> Rewriter<'s, 'a> {
        self.rw
    }

    /// 当前 IR 上的查询
    pub fn analysis(&self) -> BufferAnalysis<'_, 'a> {
        let a = BufferAnalysis::new(self.rw.ssa(), self.options, self.table, self.rw.behaviors());
        match self.state {
            Some(s) => a.with_state(s),
            None => a,
        }
    }

    /// 张量值 `v` 缓冲化后的类型
    pub fn buffer_type(&self, v: ValueId) -> Result<Type<'static>, String> {
        self.analysis().buffer_type(v)
    }

    /// 张量 `v` 的缓冲区（上游 `getBuffer`）：`v` 来自 `to_tensor` 时取它的缓冲区，否则紧接 `v` 的定义建 `to_buffer`
    pub fn buffer(&mut self, v: ValueId) -> Result<ValueId, String> {
        if let Some(t) = self.ssa().value(v).defining::<bufferization::ToTensorOp>() {
            return Ok(t.buffer);
        }
        let buffer = self.buffer_type(v)?;
        let at = match self.ssa().value(v).def() {
            Def::Result(o, _) => At::After(o),
            Def::Arg(b, _) => At::Start(b),
            Def::Forward => return Err(String::from("值还没有定义")),
        };
        let op = self.rw.create_at(&bufferization::ToBufferOp { tensor: v, buffer, ..Default::default() }, at);
        Ok(self.ssa().op(op).result(0))
    }

    /// `op` 的各结果换成 `values`：张量结果先经 `to_tensor` 包回张量（上游 `replaceOpWithBufferizedValues`）
    pub fn replace(&mut self, op: OpId, values: &[ValueId]) {
        let results = self.ssa().op(op).results().to_vec();
        let mut with = Vec::with_capacity(values.len());
        for (&r, &v) in results.iter().zip(values) {
            let ty = self.ssa().value(r).ty();
            if !BufferAnalysis::is_tensor(ty) {
                with.push(v);
                continue;
            }
            // 同上游：每个都插在紧接 `op` 之后，于是后面结果的 `to_tensor` 在前
            let t = bufferization::ToTensorOp { buffer: v, result: ty.owned(), ..Default::default() };
            let n = self.rw.create_at(&t, At::After(op));
            with.push(self.ssa().op(n).result(0));
        }
        self.rw.replace(op, &with);
    }

    /// 在 `op` 前建 `t`，以它的结果替换 `op`（上游 `replaceOpWithNewBufferizedOp`）
    pub fn replace_with<T: Op<'a>>(&mut self, op: OpId, t: &T) {
        let n = self.rw.create(t, op);
        let vs = self.ssa().op(n).results().to_vec();
        self.replace(op, &vs);
    }

    /// 在 `before` 前建 index 常量
    pub fn index(&mut self, i: i64, before: OpId) -> ValueId {
        let value = Attribute::Int { lit: Str::from(alloc::format!("{i}")), ty: Some(Type::Index) };
        self.rw.create_value(&arith::Constant { value, result: Type::Index, ..Default::default() }, before)
    }

    /// `v` 各动态维的大小（memref 用 `memref.dim`，张量用 `tensor.dim`）（上游 `populateDynamicDimSizes`）
    pub fn dynamic_dims(&mut self, v: ValueId, before: OpId) -> Vec<ValueId> {
        let ty = self.ssa().value(v).ty().clone();
        let memref = MemRefType::try_from(&ty).is_ok();
        let Some(shape) = ty.shape() else { return Vec::new() };
        let mut out = Vec::new();
        for (i, d) in shape.iter().enumerate() {
            if !matches!(d, mlircontext::Dim::Dynamic) {
                continue;
            }
            let index = self.index(i as i64, before);
            out.push(if memref {
                self.rw.create_value(&memref::DimOp { source: v, index, result: Type::Index, ..Default::default() }, before)
            } else {
                self.rw.create_value(&tensor::DimOp { source: v, index, result: Type::Index, ..Default::default() }, before)
            });
        }
        out
    }

    /// 在 `before` 前为张量 `v` 新分配一个同形状的张量（`bufferization.alloc_tensor`）；`copy` 时拷贝内容，
    /// 否则动态维取 `v` 的定义能给出的（`tensor.empty`），给不出时用 `tensor.dim`（上游 `allocateTensorForShapedValue`）
    pub fn allocate_tensor(&mut self, v: ValueId, copy: bool, before: OpId) -> Result<ValueId, String> {
        let ty = self.ssa().value(v).ty().owned();
        if !mlircontext::TensorType::try_from(&ty).is_ok_and(|t| t.has_rank()) {
            return Err(String::from("copying of unranked tensors is not implemented"));
        }
        let mut t = bufferization::AllocTensorOp { result: ty, ..Default::default() };
        if copy {
            t.copy = Some(v);
        } else {
            t.dynamic_sizes = match self.ssa().value(v).defining::<tensor::EmptyOp>() {
                Some(e) => e.dynamic_sizes,
                None => self.dynamic_dims(v, before),
            };
            let buffer = self.buffer_type(v)?;
            t.memory_space = buffer.shaped().and_then(|s| s.memory_space()).map(Attribute::owned);
        }
        Ok(self.rw.create_value(&t, before))
    }

    /// 在 `before` 前为 `v`（还没定义好的 op 结果）新分配同形状的张量，动态维用给出的 `dynamic`（上游
    /// `allocateTensorForShapedValue` 里由 op 自己给出形状的情形）；内存空间按 `v` 的缓冲区类型
    pub fn allocate_tensor_sized(&mut self, v: ValueId, dynamic: Vec<ValueId>, before: OpId) -> Result<ValueId, String> {
        let ty = self.ssa().value(v).ty().owned();
        let buffer = self.buffer_type(v)?;
        let memory_space = buffer.shaped().and_then(|s| s.memory_space()).map(Attribute::owned);
        let t = bufferization::AllocTensorOp { result: ty, dynamic_sizes: dynamic, memory_space, ..Default::default() };
        Ok(self.rw.create_value(&t, before))
    }

    /// 新分配 `ty` 类型的缓冲区（上游 `defaultCreateAlloc`）
    pub fn alloc(&mut self, ty: Type<'static>, dynamic: Vec<ValueId>, before: OpId) -> ValueId {
        let alignment = (self.options.alignment != 0).then(|| Attribute::i64(self.options.alignment as i64));
        self.rw.create_value(&memref::AllocOp { dynamic_sizes: dynamic, alignment, memref: ty, ..Default::default() }, before)
    }

    /// 拷贝缓冲区（上游 `defaultCreateMemCpy`）
    pub fn memcpy(&mut self, from: ValueId, to: ValueId, before: OpId) {
        self.rw.create(&memref::CopyOp { source: from, target: to, ..Default::default() }, before);
    }

    /// 转换缓冲区类型（上游 `defaultCreateCast`）
    pub fn cast(&mut self, dest: Type<'static>, v: ValueId, before: OpId) -> ValueId {
        self.rw.create_value(&memref::CastOp { source: v, dest, ..Default::default() }, before)
    }

    /// 能保证转换成功时 `memref.cast`，否则分配新缓冲区再拷贝（上游 `castOrReallocMemRefValue`）
    pub fn cast_or_realloc(&mut self, v: ValueId, dest: Type<'static>, before: OpId) -> Option<ValueId> {
        let src = self.ssa().value(v).ty().owned();
        if src.element_type() != dest.element_type() || src.shape().map(<[_]>::len) != dest.shape().map(<[_]>::len) {
            return None;
        }
        if MemRefCast::compatible(&src, &dest) && MemRefCast::guaranteed(&src, &dest) {
            return Some(self.cast(dest, v, before));
        }
        let mut dynamic = Vec::new();
        for (i, d) in dest.shape().unwrap_or_default().iter().enumerate() {
            if matches!(d, mlircontext::Dim::Dynamic) {
                let index = self.index(i as i64, before);
                dynamic.push(self.rw.create_value(&memref::DimOp { source: v, index, result: Type::Index, ..Default::default() }, before));
            }
        }
        let copy = self.alloc(dest, dynamic, before);
        self.memcpy(v, copy, before);
        Some(copy)
    }

    /// `to_buffer(to_tensor(x))` 化成 `x`，类型不同时加转换（上游 `foldToBufferToTensorPair`）；成功返回 `true`
    pub fn fold_to_buffer(&mut self, op: OpId) -> bool {
        let Some(tb) = self.ssa().op(op).get::<bufferization::ToBufferOp>() else { return false };
        let Some(tt) = self.ssa().value(tb.tensor).defining::<bufferization::ToTensorOp>() else { return false };
        let src = self.ssa().value(tt.buffer).ty().owned();
        let dest = tb.buffer.clone();
        if src == dest {
            self.rw.replace(op, &[tt.buffer]);
            return true;
        }
        let ranked = |t: &Type<'_>| MemRefType::try_from(t).is_ok_and(|m| m.has_rank());
        let unranked = |t: &Type<'_>| MemRefType::try_from(t).is_ok_and(|m| !m.has_rank());
        let replacement = if ranked(&src) && ranked(&dest) {
            match self.cast_or_realloc(tt.buffer, dest, op) {
                Some(v) => v,
                None => return false,
            }
        } else if unranked(&src) && ranked(&dest) {
            return false;
        } else {
            self.cast(dest, tt.buffer, op)
        };
        self.rw.replace(op, &[replacement]);
        true
    }
}
