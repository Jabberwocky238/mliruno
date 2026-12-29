//! 缓冲化改写：包着 [`Rewriter`]，提供取缓冲区、换结果、分配、拷贝等（上游 `getBuffer`、`replaceOpWithBufferizedValues`
//! 与 `BufferizationOptions` 的 `allocationFn` / `memCpyFn` / `castFn`）。

use crate::consts::CtxBuild;
use crate::BufferizeError;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Op, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::Shaped;
use mlirformat::dialects::{arith, bufferization, memref, tensor};
use mlircontext::{At, Def, StaticSingleAssignment};

use super::buffer_cast::BufferCast;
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

    pub fn ssa(&self) -> &StaticSingleAssignment<'_> {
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
    pub fn buffer_type(&self, ctx: &Context, v: ValueId) -> Result<Ty, BufferizeError> {
        self.analysis().buffer_type(ctx, v)
    }

    /// 张量 `v` 的缓冲区（上游 `getBuffer`）：`v` 来自 `to_tensor` 时取它的缓冲区，否则紧接 `v` 的定义建 `to_buffer`
    pub fn buffer(&mut self, ctx: &Context, v: ValueId) -> Result<ValueId, BufferizeError> {
        if let Some(t) = self.ssa().value(v).defining::<bufferization::ToTensorOp>() {
            return Ok(t.buffer);
        }
        let buffer = self.buffer_type(ctx, v)?;
        let at = match self.ssa().value(v).def() {
            Def::Result(o, _) => At::After(o),
            Def::Arg(b, _) => At::Start(b),
            Def::Forward(_) => return Err(BufferizeError::from("值还没有定义")),
        };
        let buffer_ty = buffer;
        let op = self.rw.create_at(&bufferization::ToBufferOp { tensor: v, buffer: buffer_ty, ..Default::default() }, at);
        Ok(self.ssa().op(op).results()[0])
    }

    /// `op` 的各结果换成 `values`：张量结果先经 `to_tensor` 包回张量（上游 `replaceOpWithBufferizedValues`）
    pub fn replace(&mut self, ctx: &Context, op: OpId, values: &[ValueId]) {
        let results = self.ssa().op(op).results().to_vec();
        let mut with = Vec::with_capacity(values.len());
        for (&r, &v) in results.iter().zip(values) {
            let ty_id = self.ssa().value(r).ty();
            let ty = self.ssa().value(r).ty();
            if !BufferAnalysis::is_tensor(ctx, ty) {
                with.push(v);
                continue;
            }
            // 同上游：每个都插在紧接 `op` 之后，于是后面结果的 `to_tensor` 在前
            let t = bufferization::ToTensorOp { buffer: v, result: ty_id, ..Default::default() };
            let n = self.rw.create_at(&t, At::After(op));
            with.push(self.ssa().op(n).results()[0]);
        }
        self.rw.replace(op, &with);
    }

    /// 在 `op` 前建 `t`，以它的结果替换 `op`（上游 `replaceOpWithNewBufferizedOp`）
    pub fn replace_with<T: Op>(&mut self, ctx: &Context, op: OpId, t: &T) {
        let n = self.rw.create(t, op);
        let vs = self.ssa().op(n).results().to_vec();
        self.replace(ctx, op, &vs);
    }

    /// 在 `before` 前建 index 常量
    pub fn index(&mut self, ctx: &Context, i: i64, before: OpId) -> ValueId {
        let value = ctx.attr(AttrData::int(i as i128, Some(Ty::INDEX)));
        self.rw.create_value(&arith::Constant { value, result: Ty::INDEX, ..Default::default() }, before)
    }

    /// `v` 各动态维的大小（memref 用 `memref.dim`，张量用 `tensor.dim`）（上游 `populateDynamicDimSizes`）
    pub fn dynamic_dims(&mut self, ctx: &Context, v: ValueId, before: OpId) -> Vec<ValueId> {
        let ty = self.ssa().value(v).ty().clone();
        let memref = Shaped::memref(ty, ctx).is_some();
        let Some(shape) = Shaped::of(ty, ctx).and_then(|s| s.shape) else { return Vec::new() };
        let mut out = Vec::new();
        for (i, d) in shape.iter().enumerate() {
            if !matches!(d, mlircontext::Dim::Dynamic) {
                continue;
            }
            let index = self.index(ctx, i as i64, before);
            out.push(if memref {
                self.rw.create_value(&memref::DimOp { source: v, index, result: Ty::INDEX, ..Default::default() }, before)
            } else {
                self.rw.create_value(&tensor::DimOp { source: v, index, result: Ty::INDEX, ..Default::default() }, before)
            });
        }
        out
    }

    /// `v` 的动态维：op 结果先按定义 op 推（上游 `reifyResultShapes`），推不出的取 `tensor.dim`
    fn reified_dims(&mut self, ctx: &Context, v: ValueId, before: OpId) -> Vec<ValueId> {
        let Some(shape) = Shaped::dims_of(self.ssa().value(v).ty(), ctx) else { return Vec::new() };
        let mut out = Vec::new();
        for (i, &d) in shape.iter().enumerate() {
            if d != i64::MIN {
                continue;
            }
            let mut r = crate::passes::Reifier::new(&mut self.rw, before);
            match r.dim(ctx, v, i) {
                Some(x) => out.push(r.value(ctx, x)),
                None => {
                    let index = self.index(ctx, i as i64, before);
                    out.push(self.rw.create_value(&tensor::DimOp { source: v, index, result: Ty::INDEX, ..Default::default() }, before));
                }
            }
        }
        out
    }

    /// 在 `before` 前为张量 `v` 新分配一个同形状的张量（`bufferization.alloc_tensor`）；`copy` 时拷贝内容，
    /// 否则动态维按 `v` 的定义 op 推出（`tensor.empty` 直接取），推不出时用 `tensor.dim`（上游 `allocateTensorForShapedValue`）
    pub fn allocate_tensor(&mut self, ctx: &Context, v: ValueId, copy: bool, before: OpId) -> Result<ValueId, BufferizeError> {
        let ty_id = self.ssa().value(v).ty();
        let ty = self.ssa().value(v).ty();
        if !Shaped::tensor(ty, ctx).is_some_and(|t| t.rank().is_some()) {
            return Err(BufferizeError::from("copying of unranked tensors is not implemented"));
        }
        let mut t = bufferization::AllocTensorOp { result: ty_id, ..Default::default() };
        if copy {
            t.copy = Some(v);
        } else {
            t.dynamic_sizes = match self.ssa().value(v).defining::<tensor::EmptyOp>() {
                Some(e) => e.dynamic_sizes,
                None => self.reified_dims(ctx, v, before),
            };
            let buffer = self.buffer_type(ctx, v)?;
            t.memory_space = Shaped::of(buffer, ctx).and_then(|s| s.memory_space(ctx));
        }
        Ok(self.rw.create_value(&t, before))
    }

    /// 在 `before` 前为 `v`（还没定义好的 op 结果）新分配同形状的张量，动态维用给出的 `dynamic`（上游
    /// `allocateTensorForShapedValue` 里由 op 自己给出形状的情形）；内存空间按 `v` 的缓冲区类型
    pub fn allocate_tensor_sized(&mut self, ctx: &Context, v: ValueId, dynamic: Vec<ValueId>, before: OpId) -> Result<ValueId, BufferizeError> {
        let ty = self.ssa().value(v).ty();
        let buffer = self.buffer_type(ctx, v)?;
        let memory_space = Shaped::of(buffer, ctx).and_then(|s| s.memory_space(ctx));
        let t = bufferization::AllocTensorOp { result: ty, dynamic_sizes: dynamic, memory_space, ..Default::default() };
        Ok(self.rw.create_value(&t, before))
    }

    /// 新分配 `ty` 类型的缓冲区（上游 `defaultCreateAlloc`）
    pub fn alloc(&mut self, ctx: &Context, ty: Ty, dynamic: Vec<ValueId>, before: OpId) -> ValueId {
        let alignment = (self.options.alignment != 0).then(|| ctx.integer(i128::from(self.options.alignment as i64), Ty::I64));
        self.rw.create_value(&memref::AllocOp { dynamic_sizes: dynamic, alignment, memref: ty, ..Default::default() }, before)
    }

    /// 拷贝缓冲区（上游 `defaultCreateMemCpy`）
    pub fn memcpy(&mut self, from: ValueId, to: ValueId, before: OpId) {
        self.rw.create(&memref::CopyOp { source: from, target: to, ..Default::default() }, before);
    }

    /// 转换缓冲区类型（上游 `defaultCreateCast`）
    pub fn cast(&mut self, dest: Ty, v: ValueId, before: OpId) -> ValueId {
        self.rw.create_value(&memref::CastOp { source: v, dest: dest, ..Default::default() }, before)
    }

    /// 能保证转换成功时 `memref.cast`，否则分配新缓冲区再拷贝（上游 `castOrReallocMemRefValue`）
    pub fn cast_or_realloc(&mut self, v: ValueId, dest: Ty, before: OpId) -> Option<ValueId> {
        BufferCast { rw: &mut self.rw, alignment: self.options.alignment }.cast_or_realloc(v, dest, before)
    }

    /// `to_buffer(to_tensor(x))` 化成 `x`，类型不同时加转换（上游 `foldToBufferToTensorPair`）；成功返回 `true`
    pub fn fold_to_buffer(&mut self, op: OpId) -> bool {
        BufferCast { rw: &mut self.rw, alignment: self.options.alignment }.fold_to_buffer(op)
    }
}
