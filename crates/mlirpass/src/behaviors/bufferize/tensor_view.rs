//! tensor 方言视图类 op 的可缓冲化（上游 `Tensor/Transforms/BufferizableOpInterfaceImpl.cpp`）：
//! `cast` → `memref.cast`，`collapse_shape` / `expand_shape` → memref 的同名 op，`extract_slice` → `memref.subview`，
//! `insert_slice` → 目的缓冲区上的 `memref.subview` + 拷贝。`extract_slice` / `insert_slice` 也报告访问的子集，
//! 供原地分析判断"取出—改写—插回同一子集"不冲突。

use crate::consts::CtxBuild;
use crate::BufferizeError;
use alloc::vec::Vec;

use mlircontext::{Attr, Dim, OpId, ShapedKind, Ty, TypeData, ValueId, Context, AttrTrait};
use mlirformat::{Shaped, AffineMap};
use mlirformat::dialects::{bufferization, memref, tensor};

use super::slice_extraction::SliceExtraction;
use super::view_types::ViewTypes;
use super::{Alias, BufferAnalysis, Bufferize, Bufferizer, LayoutMap, Relation, Slice};

/// 只别名、不读不写；结果与源等价
impl<'a> Bufferize<'a> for tensor::CastOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, _: usize) -> Vec<Alias> {
        alloc::vec![Alias::equivalent(a.ssa().op(op).results()[0])]
    }

    /// 涉及无秩时全动态布局；有秩到有秩沿用源的布局
    fn buffer_type(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        let src = a.buffer_type_in(ctx, self.source, stack)?;
        let s = Shaped::of(src, ctx).ok_or_else(|| BufferizeError::from(""))?;
        let space = s.memory_space(ctx);
        let unranked = |t: Ty| Shaped::tensor(t, ctx).is_some_and(|t| !t.rank().is_some());
        if unranked(a.ssa().value(self.source).ty()) || unranked(self.dest) {
            return Ok(BufferAnalysis::memref_of(ctx, self.dest, LayoutMap::FullyDynamic, space));
        }
        let d = Shaped::of(self.dest, ctx).ok_or_else(|| BufferizeError::from(""))?;
        let mut extras: Vec<Attr> = s.layout(ctx).into_iter().collect();
        extras.extend(space);
        Ok(ctx.ty(TypeData::Shaped { kind: ShapedKind::MemRef, shape: d.shape.map(Into::into), elem: d.elem, extras: extras.into() }))
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let buffer = b.buffer(ctx, self.source)?;
        let ty = b.buffer_type(ctx, b.ssa().op(op).results()[0])?;
        if b.ssa().value(buffer).ty() == ty {
            b.replace(ctx, op, &[buffer]);
            return Ok(());
        }
        b.replace_with(ctx, op, &memref::CastOp { source: buffer, dest: ty, ..Default::default() });
        Ok(())
    }
}

/// 可能要重新分配（源不可折叠时），所以算读源；结果与源等价
impl<'a> Bufferize<'a> for tensor::CollapseShapeOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, _: usize) -> Vec<Alias> {
        alloc::vec![Alias::equivalent(a.ssa().op(op).results()[0])]
    }

    /// 能保证折叠时为折叠后的类型，否则新分配（恒等布局）
    fn buffer_type(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        let src = a.buffer_type_in(ctx, self.src, stack)?;
        let groups = ViewTypes::groups(ctx, self.reassociation).ok_or_else(|| BufferizeError::from(""))?;
        Ok(match ViewTypes::collapsed(ctx, src, &groups) {
            Some(t) => t,
            None => ViewTypes::identity_of(ctx, src, &ViewTypes::shape_of(ctx, self.result).ok_or_else(|| BufferizeError::from(""))?),
        })
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let mut buffer = b.buffer(ctx, self.src)?;
        let src_ty = b.ssa().value(buffer).ty();
        let groups = ViewTypes::groups(ctx, self.reassociation).ok_or_else(|| BufferizeError::from(""))?;
        let result_shape = ViewTypes::shape_of(ctx, self.result).ok_or_else(|| BufferizeError::from(""))?;
        if result_shape.is_empty() {
            // 0 维：恒等布局的源结果没有布局，否则保留源的偏移
            let result = if ViewTypes::identity(ctx, src_ty) {
                ViewTypes::identity_of(ctx, src_ty, &[])
            } else {
                let (_, offset) = super::memref_cast::MemRefCast::strides_offset(ctx, src_ty).ok_or_else(|| BufferizeError::from(""))?;
                let out = ViewTypes::identity_of(ctx, src_ty, &[]);
                let layout = mlirformat::StridedLayout { strides: Vec::new(), offset }.attr(ctx);
                Shaped::of(out, ctx).map_or(out, |s| {
                    let extras: Vec<Attr> = core::iter::once(layout).chain(s.extras.iter().copied()).collect();
                    ctx.shaped(Shaped { extras: &extras, ..s })
                })
            };
            b.replace_with(ctx, op, &memref::CollapseShapeOp { src: buffer, reassociation: self.reassociation.clone(), result: result, ..Default::default() });
            return Ok(());
        }
        let result = match ViewTypes::collapsed(ctx, src_ty, &groups) {
            Some(t) => t,
            None => {
                // 不可折叠：拷贝到恒等布局的新缓冲区再折叠
                let t = b.allocate_tensor(ctx, self.src, true, op)?;
                let shape = ViewTypes::shape_of(ctx, b.ssa().value(self.src).ty()).ok_or_else(|| BufferizeError::from(""))?;
                let ty = ViewTypes::identity_of(ctx, src_ty, &shape);
                let buffer_ty = ty;
                buffer = b.rw().create_value(&bufferization::ToBufferOp { tensor: t, buffer: buffer_ty, ..Default::default() }, op);
                ViewTypes::collapsed(ctx, ty, &groups).ok_or_else(|| BufferizeError::from(""))?
            }
        };
        b.replace_with(ctx, op, &memref::CollapseShapeOp { src: buffer, reassociation: self.reassociation.clone(), result: result, ..Default::default() });
        Ok(())
    }
}

/// 总能不拷贝地展开：不读不写，结果与源等价
impl<'a> Bufferize<'a> for tensor::ExpandShapeOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        if i != 0 {
            return Vec::new();
        }
        alloc::vec![Alias::equivalent(a.ssa().op(op).results()[0])]
    }

    fn buffer_type(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        let src = a.buffer_type_in(ctx, self.src, stack)?;
        let groups = ViewTypes::groups(ctx, self.reassociation).ok_or_else(|| BufferizeError::from(""))?;
        let shape = ViewTypes::shape_of(ctx, self.result).ok_or_else(|| BufferizeError::from(""))?;
        ViewTypes::expanded(ctx, src, &shape, &groups).ok_or_else(|| BufferizeError::from(""))
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let buffer = b.buffer(ctx, self.src)?;
        let src_ty = b.ssa().value(buffer).ty();
        let groups = ViewTypes::groups(ctx, self.reassociation).ok_or_else(|| BufferizeError::from(""))?;
        let shape = ViewTypes::shape_of(ctx, self.result).ok_or_else(|| BufferizeError::from(""))?;
        let result = ViewTypes::expanded(ctx, src_ty, &shape, &groups).ok_or_else(|| BufferizeError::from(""))?;
        let e = memref::ExpandShapeOp {
            src: buffer,
            output_shape: self.output_shape.clone(),
            reassociation: self.reassociation.clone(),
            static_output_shape: self.static_output_shape.clone(),
            result: result,
            ..Default::default()
        };
        b.replace_with(ctx, op, &e);
        Ok(())
    }
}

/// 取子集 → `memref.subview`；不读不写，结果与源别名（关系不明）
impl<'a> Bufferize<'a> for tensor::ExtractSliceOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        if i != 0 {
            return Vec::new();
        }
        alloc::vec![Alias { value: a.ssa().op(op).results()[0], relation: Relation::Unknown, definite: true }]
    }

    fn buffer_type(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        let src = a.buffer_type_in(ctx, self.source, stack)?;
        let [o, s, st] = self.subset(ctx).map(|x| x.statics()).ok_or_else(|| BufferizeError::from(""))?;
        let shape = ViewTypes::shape_of(ctx, self.result).ok_or_else(|| BufferizeError::from(""))?;
        ViewTypes::subview(ctx, src, &o, &s, &st, &shape).ok_or_else(|| BufferizeError::from(""))
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let source = b.buffer(ctx, self.source)?;
        let result = b.buffer_type(ctx, b.ssa().op(op).results()[0])?;
        let v = memref::SubViewOp {
            source,
            offsets: self.offsets.clone(),
            sizes: self.sizes.clone(),
            strides: self.strides.clone(),
            static_offsets: self.static_offsets.clone(),
            static_sizes: self.static_sizes.clone(),
            static_strides: self.static_strides.clone(),
            result: result,
            ..Default::default()
        };
        b.replace_with(ctx, op, &v);
        Ok(())
    }

    fn subset_extraction(&self) -> Option<usize> {
        Some(0)
    }

    fn subset(&self, ctx: &Context) -> Option<Slice> {
        Some(Slice::new(ctx, [self.static_offsets, self.static_sizes, self.static_strides], [&self.offsets, &self.sizes, &self.strides]))
    }
}

/// 插回子集 → 目的缓冲区上的 `memref.subview` + `memref.copy`；写目的（第 1 个操作数），结果与它等价；
/// 目的整个被覆盖时不读它
impl<'a> Bufferize<'a> for tensor::InsertSliceOp {
    fn reads(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        let ctx = a.ssa().ctx();
        if i == 0 {
            return true;
        }
        let shape: Vec<Dim> = Shaped::of(a.ssa().value(self.dest).ty(), ctx).and_then(|s| s.shape).map(<[Dim]>::to_vec).unwrap_or_default();
        !self.subset(ctx).is_some_and(|s| s.whole(a.ssa(), &shape))
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        i == 1
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        if i != 1 {
            return Vec::new();
        }
        alloc::vec![Alias::equivalent(a.ssa().op(op).results()[0])]
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let dest = b.buffer(ctx, self.dest)?;
        let dest_ty = b.ssa().value(dest).ty();
        let [o, s, st] = self.subset(ctx).map(|x| x.statics()).ok_or_else(|| BufferizeError::from(""))?;
        let shape = ViewTypes::shape_of(ctx, b.ssa().value(self.source).ty()).ok_or_else(|| BufferizeError::from(""))?;
        let result = ViewTypes::subview(ctx, dest_ty, &o, &s, &st, &shape).ok_or_else(|| BufferizeError::from(""))?;
        let v = memref::SubViewOp {
            source: dest,
            offsets: self.offsets.clone(),
            sizes: self.sizes.clone(),
            strides: self.strides.clone(),
            static_offsets: self.static_offsets.clone(),
            static_sizes: self.static_sizes.clone(),
            static_strides: self.static_strides.clone(),
            result: result,
            ..Default::default()
        };
        let view = b.rw().create_value(&v, op);
        let src = b.buffer(ctx, self.source)?;
        b.memcpy(src, view, op);
        b.replace(ctx, op, &[dest]);
        Ok(())
    }

    fn subset_insertion(&self) -> Option<(usize, usize)> {
        Some((0, 1))
    }

    fn subset(&self, ctx: &Context) -> Option<Slice> {
        Some(Slice::new(ctx, [self.static_offsets, self.static_sizes, self.static_strides], [&self.offsets, &self.sizes, &self.strides]))
    }

    fn build_subset_extraction(&self, _: OpId, b: &mut Bufferizer<'_, '_, 'a>, before: OpId) -> Option<ValueId> {
        let ty = b.ssa().value(self.source).ty();
        Some(SliceExtraction { dest: self.dest, offsets: &self.offsets, sizes: &self.sizes, strides: &self.strides, statics: [self.static_offsets, self.static_sizes, self.static_strides] }.build(b, ty, before))
    }

    fn subset_extraction_values(&self) -> Vec<ValueId> {
        SliceExtraction { dest: self.dest, offsets: &self.offsets, sizes: &self.sizes, strides: &self.strides, statics: [self.static_offsets, self.static_sizes, self.static_strides] }.values()
    }
}

impl<'a> Bufferize<'a> for tensor::ParallelInsertSliceOp {
    /// 只读源
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        i == 0
    }

    /// 只写目的
    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        i == 1
    }

    /// 没有结果；写回由外层 `scf.forall` 的共享输出体现
    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    /// 本身就原地写，不插拷贝
    fn resolve_conflicts(&self, _: &Context, _: OpId, _: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        Ok(())
    }

    /// 在 `scf.forall.in_parallel` 之前取目的缓冲区的子视图，把源拷进去，删掉本 op
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let at = b.ssa().op(op).parent_op().ok_or_else(|| BufferizeError::from("'tensor.parallel_insert_slice' 不在 scf.forall.in_parallel 里"))?;
        let dest = b.buffer(ctx, self.dest)?;
        let src = b.buffer(ctx, self.source)?;
        let dest_ty = b.ssa().value(dest).ty();
        let [o, s, st] = self.subset(ctx).map(|x| x.statics()).ok_or_else(|| BufferizeError::from(""))?;
        let shape = ViewTypes::shape_of(ctx, b.ssa().value(self.source).ty()).ok_or_else(|| BufferizeError::from(""))?;
        let result = ViewTypes::subview(ctx, dest_ty, &o, &s, &st, &shape).ok_or_else(|| BufferizeError::from(""))?;
        let v = memref::SubViewOp {
            source: dest,
            offsets: self.offsets.clone(),
            sizes: self.sizes.clone(),
            strides: self.strides.clone(),
            static_offsets: self.static_offsets.clone(),
            static_sizes: self.static_sizes.clone(),
            static_strides: self.static_strides.clone(),
            result: result,
            ..Default::default()
        };
        let view = b.rw().create_value(&v, at);
        b.memcpy(src, view, at);
        b.rw().erase(op);
        Ok(())
    }

    fn subset_insertion(&self) -> Option<(usize, usize)> {
        Some((0, 1))
    }

    fn subset(&self, ctx: &Context) -> Option<Slice> {
        Some(Slice::new(ctx, [self.static_offsets, self.static_sizes, self.static_strides], [&self.offsets, &self.sizes, &self.strides]))
    }

    fn build_subset_extraction(&self, _: OpId, b: &mut Bufferizer<'_, '_, 'a>, before: OpId) -> Option<ValueId> {
        let ty = b.ssa().value(self.source).ty();
        Some(SliceExtraction { dest: self.dest, offsets: &self.offsets, sizes: &self.sizes, strides: &self.strides, statics: [self.static_offsets, self.static_sizes, self.static_strides] }.build(b, ty, before))
    }

    fn subset_extraction_values(&self) -> Vec<ValueId> {
        SliceExtraction { dest: self.dest, offsets: &self.offsets, sizes: &self.sizes, strides: &self.strides, statics: [self.static_offsets, self.static_sizes, self.static_strides] }.values()
    }
}

impl<'a> Bufferize<'a> for tensor::ReshapeOp {
    /// 只读形状
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        i == 1
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    /// 源与结果等价
    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        if i != 0 {
            return Vec::new();
        }
        alloc::vec![Alias::equivalent(a.ssa().op(op).results()[0])]
    }

    /// 静态恒等布局，内存空间取源的
    fn buffer_type(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        let src = a.buffer_type_in(ctx, self.source, stack)?;
        let space = Shaped::of(src, ctx).and_then(|s| s.memory_space(ctx));
        Ok(BufferAnalysis::memref_of(ctx, self.result, LayoutMap::Identity, space))
    }

    /// `memref.reshape`；源不是恒等布局时先拷进新分配
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let mut src = b.buffer(ctx, self.source)?;
        let shape = b.buffer(ctx, self.shape)?;
        let r = b.ssa().op(op).results()[0];
        let result = b.buffer_type(ctx, r)?;
        let src_ty = b.ssa().value(src).ty();
        if Shaped::of(src_ty, ctx).is_some_and(|s| s.layout(ctx).is_some_and(|l| !AffineMap::of(l, ctx).is_some_and(|m| m.is_identity()) && !ViewTypes::identity(ctx, src_ty))) {
            let copy = b.allocate_tensor(ctx, self.source, true, op)?;
            let space = Shaped::of(src_ty, ctx).and_then(|s| s.memory_space(ctx));
            let buffer = BufferAnalysis::memref_of(ctx, src_ty, LayoutMap::Identity, space);
            let buffer = buffer;
            src = b.rw().create_value(&bufferization::ToBufferOp { tensor: copy, buffer, ..Default::default() }, op);
        }
        b.replace_with(ctx, op, &memref::ReshapeOp { source: src, shape, result: result, ..Default::default() });
        Ok(())
    }
}
