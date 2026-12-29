//! `ExpandStridedMetadata`：把改变元数据的 memref op 展开成 `extract_strided_metadata` + 计算 + `reinterpret_cast`
//! （对应 MLIR 的 `-expand-strided-metadata`，规则与 `populateExpandStridedMetadataPatterns` 一一对应）。
//!
//! - `subview` → 源的 `extract_strided_metadata`，偏移 = 源偏移 + Σ 子偏移 × 源步长，步长 = 子步长 × 源步长，
//!   去掉被降掉的维，再 `reinterpret_cast`；
//! - `expand_shape` / `collapse_shape` → 同样按重组分组算出大小与步长后 `reinterpret_cast`；
//! - `extract_strided_metadata` 按源的定义 op 折叠：`subview` / `expand_shape` / `collapse_shape`（同上算）、
//!   `alloc` / `alloca`（行主序）、`get_global`（静态行主序）、`reinterpret_cast`（取它的操作数）、
//!   `assume_alignment`（看穿）、`memory_space_cast`（看穿，基缓冲再转回内存空间）、`extract_strided_metadata`
//!   （基缓冲：偏移 0）；
//! - `extract_aligned_pointer_as_index` 看穿 `subview` / `reinterpret_cast`。
//!
//! 计算同 MLIR `makeComposedFoldedAffineApply`：操作数是常量的代进去，来自 `affine.apply` 的把它的映射合进来，
//! 化简后是常量就直接用常量，否则建一个只含用到的符号的 `affine.apply`。驱动同贪心改写：工作表反复套规则，
//! 新建的 op 与被替换值的使用者重新入表，`affine.apply` 顺带常量折叠，最后删掉无副作用的死 op。
//!
//! 任务拆分：隔离的子 op（函数）各自一个任务，经 `exec` 并行（[`Split`]）。

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Context, Dim, OpId, Ty, TypeData, ValueId, AttrTrait};
use mlirformat::{AffineExpr, AffineMap, Shaped};
use mlirformat::dialects::{affine, arith, memref};
use mlircontext::{At, StaticSingleAssignment};

use super::{Build, Split};
use crate::passes::affine_apply::{ComposedApply, MapComposer, Ofr};
use crate::passes::memref_view::{Reassociation, StridedMetadata, SubViewParts};
use crate::behaviors::ExtractStridedMetadataConstants;
use crate::behaviors::MemEffects;
use crate::{Behaviors, Canonicalize, Pass, PassCx, PassError, RuleTable};

/// 展开 memref 的跨步元数据
pub struct ExpandStridedMetadata {
    behaviors: Behaviors,
    /// 收尾：同上游贪心驱动，折叠全部 op（`extract_strided_metadata` 的静态结果换成常量），常量去重并提到块首
    tidy: Canonicalize,
}

impl Default for ExpandStridedMetadata {
    fn default() -> Self {
        let mut tidy = Canonicalize::new();
        let mut t = RuleTable::new();
        t.add(ExtractStridedMetadataConstants);
        *tidy.rules_mut() = t;
        Self { behaviors: Behaviors::upstream(), tidy }
    }
}

impl ExpandStridedMetadata {
    pub fn new() -> Self {
        Self::default()
    }

    /// 各行为表（删死 op 时查副作用）：外部扩展在这里登记自己的 op
    pub fn behaviors_mut(&mut self) -> &mut Behaviors {
        &mut self.behaviors
    }
}

impl Pass for ExpandStridedMetadata {
    fn name(&self) -> &str {
        "expand-strided-metadata"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let name = self.name();
        Split::run(name, cx, ssa, op, exec, &|ssa: &mut StaticSingleAssignment<'_>, root: OpId, skip: &[OpId]| {
            self.work(cx, ssa, root, skip);
            Ok(())
        })?;
        self.tidy.run(cx, ssa, op, exec)
    }
}

/// 解出的元数据
struct Strided {
    base: ValueId,
    offset: Ofr,
    sizes: Vec<Ofr>,
    strides: Vec<Ofr>,
}

impl ExpandStridedMetadata {
    /// 一个任务：贪心地对 `root` 内部（`skip` 的内部除外）套规则，再删死 op
    fn work(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, skip: &[OpId]) {
        let ctx = cx.ctx();
        let mut work: Vec<OpId> = Split::ops_within(ssa, root, skip);
        work.reverse();
        let mut b = Build::new(ssa, cx.dialects());
        while let Some(o) = work.pop() {
            if !b.ssa.op(o).exists() || skip.contains(&o) {
                continue;
            }
            let mut e = Ex { b: &mut b, ctx: cx.ctx(), dialects: cx.dialects(), behaviors: &self.behaviors, at: At::Before(o), made: Vec::new() };
            let replaced = e.rewrite(ctx, o);
            let made = core::mem::take(&mut e.made);
            if let Some(vals) = replaced {
                for v in vals {
                    work.extend(b.ssa.value(v).uses().iter().map(|u| u.op));
                }
            }
            work.extend(made);
        }
        // 删死 op（从后往前，删到不再有）
        loop {
            let ops = Split::ops_within(ssa, root, skip);
            let mut changed = false;
            for &o in ops.iter().rev() {
                if ssa.op(o).exists() && !skip.contains(&o) && cx.dialects().trivially_dead(cx.ctx(), ssa, o) {
                    ssa.op_mut(o).erase();
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
    }
}

/// 在 `at` 处建 op 的小工具；`made` 记下新建的 op（重新入工作表）
struct Ex<'x, 's, 'a> {
    b: &'x mut Build<'s, 'a>,
    ctx: &'x Context,
    dialects: &'x mlirformat::Dialects,
    behaviors: &'x Behaviors,
    at: At,
    made: Vec<OpId>,
}

impl<'a> Ex<'_, '_, 'a> {
    /// 套一条规则；替换了 `o` 时返回替换上的值
    fn rewrite(&mut self, ctx: &Context, o: OpId) -> Option<Vec<ValueId>> {
        if let Some(x) = self.b.ssa.op(o).get::<memref::SubViewOp>() {
            let m = self.subview(ctx, &x)?;
            let h3 = x.result.clone();
            let v = self.reinterpret(ctx, &m, h3);
            return Some(self.replace(o, &[v]));
        }
        if let Some(x) = self.b.ssa.op(o).get::<memref::ExpandShapeOp>() {
            let m = self.expand(ctx, &x)?;
            let h2 = x.result.clone();
            let v = self.reinterpret(ctx, &m, h2);
            return Some(self.replace(o, &[v]));
        }
        if let Some(x) = self.b.ssa.op(o).get::<memref::CollapseShapeOp>() {
            let m = self.collapse(ctx, &x)?;
            let h1 = x.result.clone();
            let v = self.reinterpret(ctx, &m, h1);
            return Some(self.replace(o, &[v]));
        }
        if let Some(x) = self.b.ssa.op(o).get::<memref::ExtractStridedMetadataOp>() {
            let vals = self.fold_extract(ctx, o, &x)?;
            return Some(self.replace(o, &vals));
        }
        if let Some(x) = self.b.ssa.op(o).get::<memref::ExtractAlignedPointerAsIndexOp>() {
            let d = self.b.ssa.value(x.source).defining_op()?;
            let src = if let Some(s) = self.b.ssa.op(d).get::<memref::SubViewOp>() {
                s.source
            } else if let Some(r) = self.b.ssa.op(d).get::<memref::ReinterpretCastOp>() {
                r.source
            } else {
                return None;
            };
            self.b.ssa.op_mut(o).set_operand(0, src);
            self.made.push(o);
            return None;
        }
        if let Some(x) = self.b.ssa.op(o).get::<affine::ApplyOp>() {
            // 贪心驱动对 affine.apply 的折叠（上游 `AffineApplyOp::fold`）
            let map = AffineMap::of(x.map, ctx)?;
            let v = match self.composer().fold(&map, &x.map_operands)? {
                Ofr::C(c) => self.cst(ctx, c),
                Ofr::V(v) => v,
            };
            return Some(self.replace(o, &[v]));
        }
        None
    }

    fn replace(&mut self, o: OpId, with: &[ValueId]) -> Vec<ValueId> {
        self.b.ssa.op_mut(o).replace(with);
        with.to_vec()
    }

    /// `arith.constant <c> : index`
    fn cst(&mut self, ctx: &Context, c: i64) -> ValueId {
        let value = ctx.attr(AttrData::int(c as i128, Some(Ty::INDEX)));
        let o = self.b.op(&arith::Constant { value, result: Ty::INDEX, ..Default::default() }, self.at);
        self.b.ssa.op(o).results()[0]
    }

    /// 值是常量时取常量（MLIR `getAsOpFoldResult`）
    fn ofr(&self, v: ValueId) -> Ofr {
        self.composer().ofr(v)
    }

    fn composer(&self) -> MapComposer<'_, '_, 'a> {
        MapComposer::new(self.ctx, self.dialects, self.b.ssa, self.behaviors)
    }

    /// MLIR `getValueOrCreateConstantIndexOp`
    fn val(&mut self, ctx: &Context, x: Ofr) -> ValueId {
        match x {
            Ofr::C(c) => self.cst(ctx, c),
            Ofr::V(v) => v,
        }
    }

    /// MLIR `makeComposedFoldedAffineApply`：`expr` 的符号 i 是 `vals[i]`
    fn apply(&mut self, ctx: &Context, expr: &AffineExpr, vals: &[Ofr]) -> Ofr {
        let (map, syms) = match self.composer().composed(ctx, &ComposedApply::infer(expr.clone()), vals) {
            Ok(r) => return r,
            Err(x) => x,
        };
        let o = self.b.op(&affine::ApplyOp { map: map.attr(ctx), map_operands: syms, result: Ty::INDEX, ..Default::default() }, self.at);
        self.made.push(o);
        Ofr::V(self.b.ssa.op(o).results()[0])
    }

    fn mul(&mut self, ctx: &Context, a: Ofr, b: Ofr) -> Ofr {
        let e = AffineExpr::Sym(0).mul(AffineExpr::Sym(1));
        self.apply(ctx, &e, &[a, b])
    }

    /// 新建源的 `extract_strided_metadata`，返回（op，秩）
    fn extract(&mut self, source: ValueId) -> Option<(OpId, usize)> {
        let ty = self.b.ty(source);
        let (meta, rank) = StridedMetadata::op(self.b.ssa, source, ty)?;
        let o = self.b.op(&meta, self.at);
        self.made.push(o);
        Some((o, rank))
    }

    /// `memref.reinterpret_cast` 成 `ty`
    fn reinterpret(&mut self, ctx: &Context, m: &Strided, ty: Ty) -> ValueId {
        let (offsets, static_offsets) = Ofr::split(ctx, &[m.offset]);
        let (sizes, static_sizes) = Ofr::split(ctx, &m.sizes);
        let (strides, static_strides) = Ofr::split(ctx, &m.strides);
        let o = self.b.op(
            &memref::ReinterpretCastOp {
                source: m.base,
                offsets,
                sizes,
                strides,
                static_offsets,
                static_sizes,
                static_strides,
                result: ty,
                ..Default::default()
            },
            self.at,
        );
        self.made.push(o);
        self.b.ssa.op(o).results()[0]
    }

    /// 源类型静态已知的步长 / 偏移，不知道的从新建的 `extract_strided_metadata` 取
    fn source_meta(&mut self, ctx: &Context, source: ValueId) -> Option<(OpId, Vec<Ofr>, Vec<Ofr>, Ofr)> {
        let ty = self.b.ty(source);
        let (st, off) = strides_offset(ctx, ty)?;
        let (ex, rank) = self.extract(source)?;
        let res = self.b.ssa.op(ex).results().to_vec();
        let offset = match off {
            Some(c) => Ofr::C(c),
            None => Ofr::V(res[1]),
        };
        let sizes: Vec<Ofr> = (0..rank).map(|i| self.ofr(res[2 + i])).collect();
        let strides: Vec<Ofr> = (0..rank).map(|i| st[i].map_or(Ofr::V(res[2 + rank + i]), Ofr::C)).collect();
        Some((ex, sizes, strides, offset))
    }

    /// MLIR `resolveSubviewStridedMetadata`
    fn subview(&mut self, ctx: &Context, x: &memref::SubViewOp) -> Option<Strided> {
        let (ex, _, src_strides, src_offset) = self.source_meta(ctx, x.source)?;
        let rank = src_strides.len();
        let parts = SubViewParts::of(self.b.ssa, x)?;
        let (sub_offsets, sub_sizes, sub_strides) = (&parts.offsets, &parts.sizes, &parts.strides);
        let mut strides = Vec::with_capacity(rank);
        let mut expr = AffineExpr::Sym(0);
        let mut values = alloc::vec![src_offset];
        for i in 0..rank {
            strides.push(self.mul(ctx, *sub_strides.get(i)?, src_strides[i]));
            let k = 1 + 2 * i as u32;
            expr = expr.add(AffineExpr::Sym(k).mul(AffineExpr::Sym(k + 1)));
            values.push(*sub_offsets.get(i)?);
            values.push(src_strides[i]);
        }
        let offset = self.apply(ctx, &expr, &values);
        let res_shape = shape_of(ctx, x.result)?;
        let dropped = parts.dropped_dims();
        let mut sizes = Vec::with_capacity(res_shape.len());
        let mut final_strides = Vec::with_capacity(res_shape.len());
        for i in 0..rank {
            if dropped.contains(&i) {
                continue;
            }
            sizes.push(sub_sizes[i]);
            final_strides.push(strides[i]);
        }
        Some(Strided { base: self.b.ssa.op(ex).results()[0], offset, sizes, strides: final_strides })
    }

    /// MLIR `resolveReshapeStridedMetadata` 的公共部分：源元数据、偏移；源是 0 维时大小、步长全 1
    fn reshape_meta(&mut self, ctx: &Context, src: ValueId) -> Option<(OpId, Vec<Ofr>, Vec<Ofr>, Ofr, bool)> {
        let (ex, sizes, strides, offset) = self.source_meta(ctx, src)?;
        let scalar = sizes.is_empty();
        Some((ex, sizes, strides, offset, scalar))
    }

    fn expand(&mut self, ctx: &Context, x: &memref::ExpandShapeOp) -> Option<Strided> {
        let out_rank = shape_of(ctx, x.result)?.len();
        let (ex, _, orig_strides, offset, scalar) = self.reshape_meta(ctx, x.src)?;
        let base = self.b.ssa.op(ex).results()[0];
        if scalar {
            return Some(Strided { base, offset, sizes: alloc::vec![Ofr::C(1); out_rank], strides: alloc::vec![Ofr::C(1); out_rank] });
        }
        let groups = Reassociation::parse(ctx, x.reassociation)?;
        let groups = groups.groups();
        let out_shape = Ofr::mixed_attr(ctx, x.static_output_shape, &x.output_shape);
        let mut sizes = Vec::with_capacity(out_rank);
        let mut strides = Vec::with_capacity(out_rank);
        for (g, group) in groups.iter().enumerate() {
            // getExpandedSizes / getExpandedStrides
            let mut cur = *orig_strides.get(g)?;
            let mut gs = alloc::vec![Ofr::C(0); group.len()];
            for i in (0..group.len()).rev() {
                gs[i] = cur;
                cur = self.mul(ctx, cur, *out_shape.get(group[i])?);
            }
            for (k, &d) in group.iter().enumerate() {
                sizes.push(*out_shape.get(d)?);
                strides.push(gs[k]);
            }
        }
        Some(Strided { base, offset, sizes, strides })
    }

    fn collapse(&mut self, ctx: &Context, x: &memref::CollapseShapeOp) -> Option<Strided> {
        let out_shape = shape_of(ctx, x.result)?;
        let (ex, orig_sizes, orig_strides, offset, scalar) = self.reshape_meta(ctx, x.src)?;
        let base = self.b.ssa.op(ex).results()[0];
        if scalar {
            let n = out_shape.len();
            return Some(Strided { base, offset, sizes: alloc::vec![Ofr::C(1); n], strides: alloc::vec![Ofr::C(1); n] });
        }
        let src_ty = self.b.ty(x.src);
        let src_shape = shape_of(ctx, src_ty)?;
        let (src_static_strides, _) = strides_offset(ctx, src_ty)?;
        let (out_static_strides, _) = strides_offset(ctx, x.result)?;
        let groups = Reassociation::parse(ctx, x.reassociation)?;
        let groups = groups.groups();
        let mut sizes = Vec::with_capacity(groups.len());
        let mut strides = Vec::with_capacity(groups.len());
        for (g, group) in groups.iter().enumerate() {
            // getCollapsedSize
            let size = match out_shape.get(g)? {
                Some(n) => Ofr::C(*n),
                None => {
                    let mut e = AffineExpr::Const(1);
                    let mut vals = Vec::with_capacity(group.len());
                    for (k, &d) in group.iter().enumerate() {
                        e = e.mul(AffineExpr::Sym(k as u32));
                        vals.push(match src_shape[d] {
                            Some(n) => Ofr::C(n),
                            None => orig_sizes[d],
                        });
                    }
                    self.apply(ctx, &e, &vals)
                }
            };
            sizes.push(size);
            // getCollapsedStride：组里最后一个大小不为 1 的维的步长
            let mut last = None;
            for &d in group {
                if src_shape[d] == Some(1) {
                    continue;
                }
                last = Some(src_static_strides[d].map_or(orig_strides[d], Ofr::C));
            }
            let stride = match last {
                Some(s) => s,
                None => match out_static_strides.get(g)? {
                    Some(n) => Ofr::C(*n),
                    None => group.iter().find(|&&d| src_static_strides[d].is_none()).map(|&d| orig_strides[d])?,
                },
            };
            strides.push(stride);
        }
        Some(Strided { base, offset, sizes, strides })
    }

    /// `extract_strided_metadata` 按源的定义 op 折叠，返回替换它各结果的值
    fn fold_extract(&mut self, ctx: &Context, o: OpId, x: &memref::ExtractStridedMetadataOp) -> Option<Vec<ValueId>> {
        let d = self.b.ssa.value(x.source).defining_op()?;
        let base_used = self.b.ssa.value(self.b.ssa.op(o).results()[0]).has_uses();
        let finish = |e: &mut Self, m: Strided| -> Vec<ValueId> {
            let mut out = alloc::vec![m.base, e.val(ctx, m.offset)];
            for s in m.sizes {
                out.push(e.val(ctx, s));
            }
            for s in m.strides {
                out.push(e.val(ctx, s));
            }
            out
        };
        if let Some(s) = self.b.ssa.op(d).get::<memref::SubViewOp>() {
            let m = self.subview(ctx, &s)?;
            return Some(finish(self, m));
        }
        if let Some(s) = self.b.ssa.op(d).get::<memref::CollapseShapeOp>() {
            let m = self.collapse(ctx, &s)?;
            return Some(finish(self, m));
        }
        if let Some(s) = self.b.ssa.op(d).get::<memref::ExpandShapeOp>() {
            let m = self.expand(ctx, &s)?;
            return Some(finish(self, m));
        }
        // alloc / alloca：恒等布局，行主序
        let alloc_like = if let Some(a) = self.b.ssa.op(d).get::<memref::AllocOp>() {
            Some((a.memref, a.dynamic_sizes))
        } else {
            self.b.ssa.op(d).get::<memref::AllocaOp>().map(|a| (a.memref, a.dynamic_sizes))
        };
        if let Some((ty, dynamic)) = alloc_like {
            if !identity_layout(ctx, ty) {
                return None;
            }
            let shape = shape_of(ctx, ty)?;
            let rank = shape.len();
            let mut dyn_it = dynamic.iter();
            let sizes: Vec<Ofr> = shape.iter().map(|s| s.map_or_else(|| Ofr::V(*dyn_it.next().expect("动态大小个数对得上")), Ofr::C)).collect();
            let mut strides = alloc::vec![Ofr::C(1); rank];
            let mut e = AffineExpr::Const(1);
            let mut k = 0u32;
            for i in (0..rank.saturating_sub(1)).rev() {
                e = e.mul(AffineExpr::Sym(k));
                k += 1;
                strides[i] = self.apply(ctx, &e, &sizes[i + 1..i + 1 + k as usize]);
            }
            let alloc_v = self.b.ssa.op(d).results()[0];
            let base = if !base_used {
                alloc_v
            } else {
                let bt = self.b.ty(self.b.ssa.op(o).results()[0]);
                if self.b.ty(alloc_v) == bt { alloc_v } else { self.reinterpret(ctx, &Strided { base: alloc_v, offset: Ofr::C(0), sizes: Vec::new(), strides: Vec::new() }, bt) }
            };
            let off = self.cst(ctx, 0);
            let mut out = alloc::vec![base, off];
            for s in sizes.into_iter().chain(strides) {
                out.push(self.val(ctx, s));
            }
            return Some(out);
        }
        if let Some(g) = self.b.ssa.op(d).get::<memref::GetGlobalOp>() {
            if !identity_layout(ctx, g.result) {
                return None;
            }
            let shape: Vec<i64> = shape_of(ctx, g.result)?.into_iter().collect::<Option<_>>()?;
            let mut strides = alloc::vec![1i64; shape.len()];
            for i in (0..shape.len().saturating_sub(1)).rev() {
                strides[i] = strides[i + 1] * shape[i + 1];
            }
            let gv = self.b.ssa.op(d).results()[0];
            let bt = self.b.ty(self.b.ssa.op(o).results()[0]);
            let base = if self.b.ty(gv) == bt { gv } else { self.reinterpret(ctx, &Strided { base: gv, offset: Ofr::C(0), sizes: Vec::new(), strides: Vec::new() }, bt) };
            let off = self.cst(ctx, 0);
            let mut out = alloc::vec![base, off];
            for v in shape.into_iter().chain(strides) {
                out.push(self.cst(ctx, v));
            }
            return Some(out);
        }
        if let Some(a) = self.b.ssa.op(d).get::<memref::AssumeAlignmentOp>() {
            let (ex, _) = self.extract(a.memref)?;
            return Some(self.b.ssa.op(ex).results().to_vec());
        }
        if let Some(r) = self.b.ssa.op(d).get::<memref::ReinterpretCastOp>() {
            let rank = shape_of(ctx, r.result)?.len();
            let (ex, _) = self.extract(r.source)?;
            let mut out = alloc::vec![self.b.ssa.op(ex).results()[0]];
            let off = *Ofr::mixed_attr(ctx, r.static_offsets, &r.offsets).first()?;
            out.push(self.val(ctx, off));
            let sizes = Ofr::mixed_attr(ctx, r.static_sizes, &r.sizes);
            let strides = Ofr::mixed_attr(ctx, r.static_strides, &r.strides);
            for i in 0..rank {
                out.push(self.val(ctx, *sizes.get(i)?));
            }
            for i in 0..rank {
                out.push(self.val(ctx, *strides.get(i)?));
            }
            return Some(out);
        }
        if let Some(c) = self.b.ssa.op(d).get::<memref::MemorySpaceCastOp>() {
            let (ex, _) = self.extract(c.source)?;
            let mut out = self.b.ssa.op(ex).results().to_vec();
            if base_used {
                let bt = self.b.ty(self.b.ssa.op(o).results()[0]);
                let dest_ty = bt;
                let mc = self.b.op(&memref::MemorySpaceCastOp { source: out[0], dest: dest_ty, ..Default::default() }, self.at);
                self.made.push(mc);
                out[0] = self.b.ssa.op(mc).results()[0];
            }
            return Some(out);
        }
        // 源是另一个 extract_strided_metadata 的基缓冲（0 维）：基缓冲就是它，偏移 0
        if self.b.ssa.op(d).is::<memref::ExtractStridedMetadataOp>() {
            let base = self.b.ssa.op(d).results()[0];
            let zero = self.cst(ctx, 0);
            return Some(alloc::vec![base, zero]);
        }
        None
    }
}

/// memref 的形状（动态为 `None`）
fn shape_of(ctx: &Context, ty: Ty) -> Option<Vec<Option<i64>>> {
    let Some(s) = Shaped::of(ty, ctx) else { return None };
    Some(s.shape.as_ref()?.iter().map(|d| if let Dim::Static(n) = d { Some(n) } else { None }).collect())
}

fn identity_layout(ctx: &Context, ty: Ty) -> bool {
    let Some(s) = Shaped::of(ty, ctx) else { return false };
    s.layout(ctx).is_none_or(|l| AffineMap::of(l, ctx).is_some_and(|m| m.is_identity()))
}

/// MLIR `getStridesAndOffset`（`MemRefType::strides_and_offset`），动态的为 `None`
fn strides_offset(ctx: &Context, ty: Ty) -> Option<(Vec<Option<i64>>, Option<i64>)> {
    let (st, off) = Shaped::memref(ty, ctx)?.strides_and_offset(ctx)?;
    let known = |n: i64| (n != Shaped::DYNAMIC).then_some(n);
    Some((st.into_iter().map(known).collect(), known(off)))
}
