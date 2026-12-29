//! 按元素生成内容的 tensor op 的可缓冲化（上游 Tensor `BufferizableOpInterfaceImpl.cpp` 的 Generate / Splat / Pad）：
//! 新分配一个张量，用张量上的 `linalg.map` 填好（之后照常缓冲化），以它替换原 op。
//!
//! - `tensor.generate`：生成体挪进 `linalg.map`，块参数换成 `linalg.index`。
//! - `tensor.splat`：`linalg.map` 直接 yield 输入的标量。
//! - `tensor.pad`：先按填充体生成整块，再把源 `tensor.insert_slice` 到低端填充处；结果是恒等布局、源的内存空间。

use crate::consts::CtxBuild;
use crate::BufferizeError;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, BlockId, Dim, OpId, RegionId, Ty, TypeData, ValueId, Context, AttrTrait};
use mlirformat::{AffineExpr, AffineMap, Shaped};
use mlirformat::dialects::{affine, linalg, tensor};
use mlircontext::At;

use super::{Alias, BufferAnalysis, Bufferize, Bufferizer, LayoutMap, Slice, SliceDim};

/// 在张量 `dest` 上建 `linalg.map`，把 `body` 的唯一块挪进去当映射体（上游 `lowerGenerateLikeOpBody`）
struct GenerateBody {
    dest: ValueId,
}

impl GenerateBody {
    /// 建在 `before` 前；`body` 为 `None` 时映射体只 yield `scalar`。返回 `linalg.map` 的结果
    fn build(&self, ctx: &Context, b: &mut Bufferizer<'_, '_, '_>, body: Option<RegionId>, scalar: Option<ValueId>, before: OpId) -> Result<ValueId, BufferizeError> {
        let ty = b.ssa().value(self.dest).ty();
        let elem = ctx.elem(ty);
        let rank = Shaped::of(ty, ctx).and_then(|s| s.shape).map_or(0, <[Dim]>::len);
        let result_ty: Vec<Ty> = (&alloc::vec![ty]).iter().map(|t| t).copied().collect();
        let map = b.rw().create(&linalg::Map { inputs: Vec::new(), init: self.dest, result: result_ty, ..Default::default() }, before);
        let r = b.ssa().op(map).regions()[0];
        let blk: BlockId = b.rw().add_block(r);
        let h_ty = elem;
        b.rw().add_arg(blk, h_ty);
        match body {
            Some(src) => {
                let mut indices = Vec::with_capacity(rank);
                for d in 0..rank {
                    let i = b.rw().create_at(&linalg::IndexOp { dim: ctx.integer(i128::from(d as i64), Ty::I64), result: Ty::INDEX, ..Default::default() }, At::End(blk));
                    indices.push(b.ssa().op(i).results()[0]);
                }
                let &from = b.ssa().region(src).blocks().first().ok_or_else(|| BufferizeError::from("生成体没有块"))?;
                b.rw().merge_blocks(from, blk, &indices);
                let y = b.ssa().block(blk).last_op().ok_or_else(|| BufferizeError::from("生成体没有 tensor.yield"))?;
                let value = b.ssa().op(y).get::<tensor::YieldOp>().ok_or_else(|| BufferizeError::from("生成体没有 tensor.yield"))?.value;
                b.rw().create(&linalg::Yield { values: alloc::vec![value], ..Default::default() }, y);
                b.rw().erase(y);
            }
            None => {
                let v = scalar.ok_or_else(|| BufferizeError::from("没有要填的值"))?;
                b.rw().create_at(&linalg::Yield { values: alloc::vec![v], ..Default::default() }, At::End(blk));
            }
        }
        Ok(b.ssa().op(map).results()[0])
    }

    /// 默认内存空间不是空时不支持
    fn check_space(ctx: &Context, b: &Bufferizer<'_, '_, '_>, ty: Ty) -> Result<(), BufferizeError> {
        match b.analysis().default_memory_space(ctx, ty) {
            Some(None) => Ok(()),
            _ => Err(BufferizeError::from("memory space not implemented yet")),
        }
    }
}

impl<'a> Bufferize<'a> for tensor::GenerateOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    fn allocation(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId) -> bool {
        true
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        GenerateBody::check_space(ctx, b, self.result)?;
        let r = b.ssa().op(op).results()[0];
        let dest = b.allocate_tensor_sized(ctx, r, self.dynamic_extents.clone(), op)?;
        let v = GenerateBody { dest }.build(ctx, b, Some(self.body), None, op)?;
        b.rw().replace(op, &[v]);
        Ok(())
    }
}

impl<'a> Bufferize<'a> for tensor::SplatOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    fn allocation(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId) -> bool {
        true
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let r = b.ssa().op(op).results()[0];
        let dest = b.allocate_tensor_sized(ctx, r, self.dynamic_sizes.clone(), op)?;
        GenerateBody::check_space(ctx, b, self.aggregate)?;
        let v = GenerateBody { dest }.build(ctx, b, None, Some(self.input), op)?;
        b.rw().replace(op, &[v]);
        Ok(())
    }
}

impl<'a> Bufferize<'a> for tensor::PadOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    fn allocation(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId) -> bool {
        true
    }

    /// 恒等布局，内存空间取源的
    fn buffer_type(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        let src = a.buffer_type_in(ctx, self.source, stack)?;
        let space = Shaped::of(src, ctx).and_then(|s| s.memory_space(ctx));
        Ok(BufferAnalysis::memref_of(ctx, self.result, LayoutMap::Identity, space))
    }

    /// 按结果形状分配，按填充体生成整块，再把源插到低端填充处
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let shape = Shaped::of(self.result, ctx).and_then(|s| s.shape).map(<[Dim]>::to_vec).ok_or_else(|| BufferizeError::from("期望有秩张量"))?;
        let src_shape = Shaped::of(b.ssa().value(self.source).ty(), ctx).and_then(|s| s.shape).map(<[Dim]>::to_vec).unwrap_or_default();
        let (lows, highs) = (Slice::mixed(ctx, self.static_low, &self.low), Slice::mixed(ctx, self.static_high, &self.high));
        for (d, dim) in shape.iter().enumerate() {
            if !matches!(dim, Dim::Dynamic) {
                continue;
            }
            let i = b.index(ctx, d as i64, op);
            let src_dim = b.rw().create_value(&tensor::DimOp { source: self.source, index: i, result: Ty::INDEX, ..Default::default() }, op);
            let value = |x: Option<&SliceDim>, b: &mut Bufferizer<'_, '_, 'a>| match x {
                Some(&SliceDim::Value(v)) => v,
                Some(&SliceDim::Static(n)) => b.index(ctx, n, op),
                None => b.index(ctx, 0, op),
            };
            let (lo, hi) = (value(lows.get(d), b), value(highs.get(d), b));
            let map = AffineMap { dims: 0, syms: 3, results: alloc::vec![AffineExpr::Sym(0).add(AffineExpr::Sym(1)).add(AffineExpr::Sym(2))] };
            let apply = affine::ApplyOp { map: map.attr(ctx), map_operands: alloc::vec![src_dim, lo, hi], result: Ty::INDEX, ..Default::default() };
            // 上游也先建这些（随后分配按推出的形状，它们没人用）
            b.rw().create_value(&apply, op);
        }
        // 分配的大小同上游 `allocateTensorForShapedValue`：推结果形状（动态维 = 源的维 + 低端 + 高端，常量合进映射）
        let r = b.ssa().op(op).results()[0];
        let dest = b.allocate_tensor(ctx, r, false, op)?;
        let filled = GenerateBody { dest }.build(ctx, b, Some(self.region), None, op)?;
        // 插入的大小：源的静态维照写，动态维取 `tensor.dim`
        let mut sizes = Vec::new();
        let mut static_sizes = Vec::with_capacity(src_shape.len());
        for (d, dim) in src_shape.iter().enumerate() {
            match dim {
                Dim::Static(n) => static_sizes.push(n),
                _ => {
                    let i = b.index(ctx, d as i64, op);
                    sizes.push(b.rw().create_value(&tensor::DimOp { source: self.source, index: i, result: Ty::INDEX, ..Default::default() }, op));
                    static_sizes.push(&Shaped::DYNAMIC);
                }
            }
        }
        let insert = tensor::InsertSliceOp {
            source: self.source,
            dest: filled,
            offsets: self.low.clone(),
            sizes,
            strides: Vec::new(),
            static_offsets: self.static_low.clone(),
            static_sizes: ctx.dense_i64(&static_sizes),
            static_strides: ctx.dense_i64(&alloc::vec![1; src_shape.len()]),
            result: self.result.clone(),
            ..Default::default()
        };
        let v = b.rw().create_value(&insert, op);
        b.rw().replace(op, &[v]);
        Ok(())
    }
}
