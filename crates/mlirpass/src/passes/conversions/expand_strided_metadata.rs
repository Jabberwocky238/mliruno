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

use alloc::boxed::Box;
use alloc::vec::Vec;

use mlircontext::{AffineExpr, AffineMap, Attribute, Dim, OpId, ShapedKind, Str, Type, ValueId};
use mlirformat::dialects::{affine, arith, memref};
use mlirformat::{At, Exec, SsaCfg};

use super::{Build, Split};
use crate::{Behaviors, Pass, PassCx, PassError};

/// 展开 memref 的跨步元数据
pub struct ExpandStridedMetadata {
    behaviors: Behaviors,
}

impl Default for ExpandStridedMetadata {
    fn default() -> Self {
        Self { behaviors: Behaviors::upstream() }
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

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let name = self.name();
        Split::run(name, cx, ssa, op, exec, &|ssa: &mut SsaCfg<'a>, root: OpId, skip: &[OpId]| {
            self.work(cx, ssa, root, skip);
            Ok(())
        })
    }
}

/// 常量或值（MLIR 的 `OpFoldResult`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ofr {
    C(i64),
    V(ValueId),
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
    fn work(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, skip: &[OpId]) {
        let mut work: Vec<OpId> = Split::ops_within(ssa, root, skip);
        work.reverse();
        let mut b = Build::new(ssa, cx.dialects());
        while let Some(o) = work.pop() {
            if !b.ssa.op_ref(o).exists() || skip.contains(&o) {
                continue;
            }
            let mut e = Ex { b: &mut b, at: At::Before(o), made: Vec::new() };
            let replaced = e.rewrite(o);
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
                if ssa.op_ref(o).exists() && !skip.contains(&o) && self.behaviors.effects().trivially_dead(cx.ctx(), ssa, o) {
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
    at: At,
    made: Vec<OpId>,
}

impl Ex<'_, '_, '_> {
    /// 套一条规则；替换了 `o` 时返回替换上的值
    fn rewrite(&mut self, o: OpId) -> Option<Vec<ValueId>> {
        if let Some(x) = self.b.ssa.op_ref(o).get::<memref::SubViewOp>() {
            let m = self.subview(&x)?;
            let v = self.reinterpret(&m, &x.result);
            return Some(self.replace(o, &[v]));
        }
        if let Some(x) = self.b.ssa.op_ref(o).get::<memref::ExpandShapeOp>() {
            let m = self.expand(&x)?;
            let v = self.reinterpret(&m, &x.result);
            return Some(self.replace(o, &[v]));
        }
        if let Some(x) = self.b.ssa.op_ref(o).get::<memref::CollapseShapeOp>() {
            let m = self.collapse(&x)?;
            let v = self.reinterpret(&m, &x.result);
            return Some(self.replace(o, &[v]));
        }
        if let Some(x) = self.b.ssa.op_ref(o).get::<memref::ExtractStridedMetadataOp>() {
            let vals = self.fold_extract(o, &x)?;
            return Some(self.replace(o, &vals));
        }
        if let Some(x) = self.b.ssa.op_ref(o).get::<memref::ExtractAlignedPointerAsIndexOp>() {
            let d = self.b.ssa.value(x.source).defining_op()?;
            let src = if let Some(s) = self.b.ssa.op_ref(d).get::<memref::SubViewOp>() {
                s.source
            } else if let Some(r) = self.b.ssa.op_ref(d).get::<memref::ReinterpretCastOp>() {
                r.source
            } else {
                return None;
            };
            self.b.ssa.op_mut(o).set_operand(0, src);
            self.made.push(o);
            return None;
        }
        if let Some(x) = self.b.ssa.op_ref(o).get::<affine::ApplyOp>() {
            // affine.apply 的折叠：合并 / 代入常量后变成常量，或映射变了
            let map = AffineMap::try_from(&x.map).ok()?;
            if map.results.len() != 1 {
                return None;
            }
            let ops: Vec<Ofr> = x.map_operands.iter().map(|&v| self.ofr(v)).collect();
            let syms: Vec<AffineExpr> = (0..ops.len() as u32).map(AffineExpr::Sym).collect();
            let (d, s) = syms.split_at(map.dims as usize);
            let expr = map.results[0].replace(d, s);
            let (e, _) = self.compose(&expr, &ops);
            let c = e.as_const()?;
            let v = self.cst(c);
            return Some(self.replace(o, &[v]));
        }
        None
    }

    fn replace(&mut self, o: OpId, with: &[ValueId]) -> Vec<ValueId> {
        self.b.ssa.op_mut(o).replace(with);
        with.to_vec()
    }

    /// `arith.constant <c> : index`
    fn cst(&mut self, c: i64) -> ValueId {
        let value = Attribute::Int { lit: Str::from(alloc::format!("{c}")), ty: Some(Type::Index) };
        let o = self.b.op(&arith::Constant { value, result: Type::Index, ..Default::default() }, self.at);
        self.b.ssa.op_ref(o).result(0)
    }

    /// 值是常量时取常量（MLIR `getAsOpFoldResult`）
    fn ofr(&self, v: ValueId) -> Ofr {
        match const_of(self.b.ssa, v) {
            Some(c) => Ofr::C(c),
            None => Ofr::V(v),
        }
    }

    /// MLIR `getValueOrCreateConstantIndexOp`
    fn val(&mut self, x: Ofr) -> ValueId {
        match x {
            Ofr::C(c) => self.cst(c),
            Ofr::V(v) => v,
        }
    }

    /// 把各操作数代进 `expr`（符号 i 对应 `vals[i]`）：常量代入，来自 `affine.apply` 的合并进来，其余去重成符号；
    /// 返回化简后的表达式与它的符号对应的值
    fn compose(&self, expr: &AffineExpr, vals: &[Ofr]) -> (AffineExpr, Vec<ValueId>) {
        let mut syms = Vec::new();
        let repl: Vec<AffineExpr> = vals.iter().map(|&x| self.expr_of(x, &mut syms, 0)).collect();
        let e = expr.replace(&[], &repl).simplify(0, syms.len() as u32);
        // 只留下用到的符号
        let used: Vec<u32> = (0..syms.len() as u32).filter(|&s| e.is_function_of_sym(s)).collect();
        let renum: Vec<AffineExpr> = (0..syms.len() as u32)
            .map(|s| match used.iter().position(|&u| u == s) {
                Some(k) => AffineExpr::Sym(k as u32),
                None => AffineExpr::Const(0),
            })
            .collect();
        let e = e.replace(&[], &renum).simplify(0, used.len() as u32);
        (e, used.iter().map(|&s| syms[s as usize]).collect())
    }

    fn expr_of(&self, x: Ofr, syms: &mut Vec<ValueId>, depth: u32) -> AffineExpr {
        let v = match x {
            Ofr::C(c) => return AffineExpr::Const(c),
            Ofr::V(v) => v,
        };
        if let Some(c) = const_of(self.b.ssa, v) {
            return AffineExpr::Const(c);
        }
        if depth < 8
            && let Some(d) = self.b.ssa.value(v).defining_op()
            && let Some(ap) = self.b.ssa.op_ref(d).get::<affine::ApplyOp>()
            && let Ok(map) = AffineMap::try_from(&ap.map)
            && map.results.len() == 1
        {
            let sub: Vec<AffineExpr> = ap.map_operands.iter().map(|&o| self.expr_of(Ofr::V(o), syms, depth + 1)).collect();
            let (dims, ss) = sub.split_at((map.dims as usize).min(sub.len()));
            return map.results[0].replace(dims, ss);
        }
        let k = match syms.iter().position(|&s| s == v) {
            Some(k) => k,
            None => {
                syms.push(v);
                syms.len() - 1
            }
        };
        AffineExpr::Sym(k as u32)
    }

    /// MLIR `makeComposedFoldedAffineApply`：`expr` 的符号 i 是 `vals[i]`
    fn apply(&mut self, expr: &AffineExpr, vals: &[Ofr]) -> Ofr {
        let (e, syms) = self.compose(expr, vals);
        if let Some(c) = e.as_const() {
            return Ofr::C(c);
        }
        let map = AffineMap { dims: 0, syms: syms.len() as u32, results: alloc::vec![e] };
        let o = self.b.op(
            &affine::ApplyOp {
                map: Attribute::Builtin { name: Str::from("affine_map"), body: Str::from(alloc::format!("<{map}>")), ty: None },
                map_operands: syms,
                result: Type::Index,
                ..Default::default()
            },
            self.at,
        );
        self.made.push(o);
        Ofr::V(self.b.ssa.op_ref(o).result(0))
    }

    fn mul(&mut self, a: Ofr, b: Ofr) -> Ofr {
        let e = AffineExpr::Sym(0).mul(AffineExpr::Sym(1));
        self.apply(&e, &[a, b])
    }

    /// 新建源的 `extract_strided_metadata`，返回（op，秩）
    fn extract(&mut self, source: ValueId) -> Option<(OpId, usize)> {
        let ty = self.b.ty(source);
        let Type::Shaped(s) = &ty else { return None };
        if s.kind != ShapedKind::MemRef {
            return None;
        }
        let rank = s.shape.as_ref()?.len();
        let base_buffer = Type::Shaped(Box::new(mlircontext::Shaped {
            kind: ShapedKind::MemRef,
            shape: Some(Vec::new()),
            elem: s.elem.clone(),
            extras: s.memory_space().cloned().into_iter().collect(),
        }));
        let o = self.b.op(
            &memref::ExtractStridedMetadataOp {
                source,
                base_buffer,
                offset: Type::Index,
                sizes: alloc::vec![Type::Index; rank],
                strides: alloc::vec![Type::Index; rank],
                ..Default::default()
            },
            self.at,
        );
        self.made.push(o);
        Some((o, rank))
    }

    /// `memref.reinterpret_cast` 成 `ty`
    fn reinterpret(&mut self, m: &Strided, ty: &Type<'static>) -> ValueId {
        let (offsets, static_offsets) = split_mixed(&[m.offset]);
        let (sizes, static_sizes) = split_mixed(&m.sizes);
        let (strides, static_strides) = split_mixed(&m.strides);
        let o = self.b.op(
            &memref::ReinterpretCastOp {
                source: m.base,
                offsets,
                sizes,
                strides,
                static_offsets,
                static_sizes,
                static_strides,
                result: ty.clone(),
                ..Default::default()
            },
            self.at,
        );
        self.made.push(o);
        self.b.ssa.op_ref(o).result(0)
    }

    /// 源类型静态已知的步长 / 偏移，不知道的从新建的 `extract_strided_metadata` 取
    fn source_meta(&mut self, source: ValueId) -> Option<(OpId, Vec<Ofr>, Vec<Ofr>, Ofr)> {
        let ty = self.b.ty(source);
        let (st, off) = strides_offset(&ty)?;
        let (ex, rank) = self.extract(source)?;
        let res = self.b.ssa.op_ref(ex).results().to_vec();
        let offset = match off {
            Some(c) => Ofr::C(c),
            None => Ofr::V(res[1]),
        };
        let sizes: Vec<Ofr> = (0..rank).map(|i| self.ofr(res[2 + i])).collect();
        let strides: Vec<Ofr> = (0..rank).map(|i| st[i].map_or(Ofr::V(res[2 + rank + i]), Ofr::C)).collect();
        Some((ex, sizes, strides, offset))
    }

    /// MLIR `resolveSubviewStridedMetadata`
    fn subview(&mut self, x: &memref::SubViewOp) -> Option<Strided> {
        let (ex, _, src_strides, src_offset) = self.source_meta(x.source)?;
        let rank = src_strides.len();
        let sub_offsets = mixed(&x.static_offsets, &x.offsets);
        let sub_sizes = mixed(&x.static_sizes, &x.sizes);
        let sub_strides = mixed(&x.static_strides, &x.strides);
        let mut strides = Vec::with_capacity(rank);
        let mut expr = AffineExpr::Sym(0);
        let mut values = alloc::vec![src_offset];
        for i in 0..rank {
            strides.push(self.mul(*sub_strides.get(i)?, src_strides[i]));
            let k = 1 + 2 * i as u32;
            expr = expr.add(AffineExpr::Sym(k).mul(AffineExpr::Sym(k + 1)));
            values.push(*sub_offsets.get(i)?);
            values.push(src_strides[i]);
        }
        let offset = self.apply(&expr, &values);
        let res_shape = shape_of(&x.result)?;
        let dropped = dropped_dims(&sub_sizes, &res_shape);
        let mut sizes = Vec::with_capacity(res_shape.len());
        let mut final_strides = Vec::with_capacity(res_shape.len());
        for i in 0..rank {
            if dropped.contains(&i) {
                continue;
            }
            sizes.push(sub_sizes[i]);
            final_strides.push(strides[i]);
        }
        Some(Strided { base: self.b.ssa.op_ref(ex).result(0), offset, sizes, strides: final_strides })
    }

    /// MLIR `resolveReshapeStridedMetadata` 的公共部分：源元数据、偏移；源是 0 维时大小、步长全 1
    fn reshape_meta(&mut self, src: ValueId) -> Option<(OpId, Vec<Ofr>, Vec<Ofr>, Ofr, bool)> {
        let (ex, sizes, strides, offset) = self.source_meta(src)?;
        let scalar = sizes.is_empty();
        Some((ex, sizes, strides, offset, scalar))
    }

    fn expand(&mut self, x: &memref::ExpandShapeOp) -> Option<Strided> {
        let out_rank = shape_of(&x.result)?.len();
        let (ex, _, orig_strides, offset, scalar) = self.reshape_meta(x.src)?;
        let base = self.b.ssa.op_ref(ex).result(0);
        if scalar {
            return Some(Strided { base, offset, sizes: alloc::vec![Ofr::C(1); out_rank], strides: alloc::vec![Ofr::C(1); out_rank] });
        }
        let groups = reassociation(&x.reassociation)?;
        let out_shape = mixed(&x.static_output_shape, &x.output_shape);
        let mut sizes = Vec::with_capacity(out_rank);
        let mut strides = Vec::with_capacity(out_rank);
        for (g, group) in groups.iter().enumerate() {
            // getExpandedSizes / getExpandedStrides
            let mut cur = *orig_strides.get(g)?;
            let mut gs = alloc::vec![Ofr::C(0); group.len()];
            for i in (0..group.len()).rev() {
                gs[i] = cur;
                cur = self.mul(cur, *out_shape.get(group[i])?);
            }
            for (k, &d) in group.iter().enumerate() {
                sizes.push(*out_shape.get(d)?);
                strides.push(gs[k]);
            }
        }
        Some(Strided { base, offset, sizes, strides })
    }

    fn collapse(&mut self, x: &memref::CollapseShapeOp) -> Option<Strided> {
        let out_shape = shape_of(&x.result)?;
        let (ex, orig_sizes, orig_strides, offset, scalar) = self.reshape_meta(x.src)?;
        let base = self.b.ssa.op_ref(ex).result(0);
        if scalar {
            let n = out_shape.len();
            return Some(Strided { base, offset, sizes: alloc::vec![Ofr::C(1); n], strides: alloc::vec![Ofr::C(1); n] });
        }
        let src_ty = self.b.ty(x.src);
        let src_shape = shape_of(&src_ty)?;
        let (src_static_strides, _) = strides_offset(&src_ty)?;
        let (out_static_strides, _) = strides_offset(&x.result)?;
        let groups = reassociation(&x.reassociation)?;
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
                    self.apply(&e, &vals)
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
    fn fold_extract(&mut self, o: OpId, x: &memref::ExtractStridedMetadataOp) -> Option<Vec<ValueId>> {
        let d = self.b.ssa.value(x.source).defining_op()?;
        let base_used = self.b.ssa.value(self.b.ssa.op_ref(o).result(0)).has_uses();
        let finish = |e: &mut Self, m: Strided| -> Vec<ValueId> {
            let mut out = alloc::vec![m.base, e.val(m.offset)];
            for s in m.sizes {
                out.push(e.val(s));
            }
            for s in m.strides {
                out.push(e.val(s));
            }
            out
        };
        if let Some(s) = self.b.ssa.op_ref(d).get::<memref::SubViewOp>() {
            let m = self.subview(&s)?;
            return Some(finish(self, m));
        }
        if let Some(s) = self.b.ssa.op_ref(d).get::<memref::CollapseShapeOp>() {
            let m = self.collapse(&s)?;
            return Some(finish(self, m));
        }
        if let Some(s) = self.b.ssa.op_ref(d).get::<memref::ExpandShapeOp>() {
            let m = self.expand(&s)?;
            return Some(finish(self, m));
        }
        // alloc / alloca：恒等布局，行主序
        let alloc_like = if let Some(a) = self.b.ssa.op_ref(d).get::<memref::AllocOp>() {
            Some((a.memref, a.dynamic_sizes))
        } else {
            self.b.ssa.op_ref(d).get::<memref::AllocaOp>().map(|a| (a.memref, a.dynamic_sizes))
        };
        if let Some((ty, dynamic)) = alloc_like {
            if !identity_layout(&ty) {
                return None;
            }
            let shape = shape_of(&ty)?;
            let rank = shape.len();
            let mut dyn_it = dynamic.iter();
            let sizes: Vec<Ofr> = shape.iter().map(|s| s.map_or_else(|| Ofr::V(*dyn_it.next().expect("动态大小个数对得上")), Ofr::C)).collect();
            let mut strides = alloc::vec![Ofr::C(1); rank];
            let mut e = AffineExpr::Const(1);
            let mut k = 0u32;
            for i in (0..rank.saturating_sub(1)).rev() {
                e = e.mul(AffineExpr::Sym(k));
                k += 1;
                strides[i] = self.apply(&e, &sizes[i + 1..i + 1 + k as usize]);
            }
            let alloc_v = self.b.ssa.op_ref(d).result(0);
            let base = if !base_used {
                alloc_v
            } else {
                let bt = self.b.ty(self.b.ssa.op_ref(o).result(0));
                if self.b.ty(alloc_v) == bt { alloc_v } else { self.reinterpret(&Strided { base: alloc_v, offset: Ofr::C(0), sizes: Vec::new(), strides: Vec::new() }, &bt) }
            };
            let off = self.cst(0);
            let mut out = alloc::vec![base, off];
            for s in sizes.into_iter().chain(strides) {
                out.push(self.val(s));
            }
            return Some(out);
        }
        if let Some(g) = self.b.ssa.op_ref(d).get::<memref::GetGlobalOp>() {
            if !identity_layout(&g.result) {
                return None;
            }
            let shape: Vec<i64> = shape_of(&g.result)?.into_iter().collect::<Option<_>>()?;
            let mut strides = alloc::vec![1i64; shape.len()];
            for i in (0..shape.len().saturating_sub(1)).rev() {
                strides[i] = strides[i + 1] * shape[i + 1];
            }
            let gv = self.b.ssa.op_ref(d).result(0);
            let bt = self.b.ty(self.b.ssa.op_ref(o).result(0));
            let base = if self.b.ty(gv) == bt { gv } else { self.reinterpret(&Strided { base: gv, offset: Ofr::C(0), sizes: Vec::new(), strides: Vec::new() }, &bt) };
            let off = self.cst(0);
            let mut out = alloc::vec![base, off];
            for v in shape.into_iter().chain(strides) {
                out.push(self.cst(v));
            }
            return Some(out);
        }
        if let Some(a) = self.b.ssa.op_ref(d).get::<memref::AssumeAlignmentOp>() {
            let (ex, _) = self.extract(a.memref)?;
            return Some(self.b.ssa.op_ref(ex).results().to_vec());
        }
        if let Some(r) = self.b.ssa.op_ref(d).get::<memref::ReinterpretCastOp>() {
            let rank = shape_of(&r.result)?.len();
            let (ex, _) = self.extract(r.source)?;
            let mut out = alloc::vec![self.b.ssa.op_ref(ex).result(0)];
            let off = *mixed(&r.static_offsets, &r.offsets).first()?;
            out.push(self.val(off));
            let sizes = mixed(&r.static_sizes, &r.sizes);
            let strides = mixed(&r.static_strides, &r.strides);
            for i in 0..rank {
                out.push(self.val(*sizes.get(i)?));
            }
            for i in 0..rank {
                out.push(self.val(*strides.get(i)?));
            }
            return Some(out);
        }
        if let Some(c) = self.b.ssa.op_ref(d).get::<memref::MemorySpaceCastOp>() {
            let (ex, _) = self.extract(c.source)?;
            let mut out = self.b.ssa.op_ref(ex).results().to_vec();
            if base_used {
                let bt = self.b.ty(self.b.ssa.op_ref(o).result(0));
                let mc = self.b.op(&memref::MemorySpaceCastOp { source: out[0], dest: bt, ..Default::default() }, self.at);
                self.made.push(mc);
                out[0] = self.b.ssa.op_ref(mc).result(0);
            }
            return Some(out);
        }
        // 源是另一个 extract_strided_metadata 的基缓冲（0 维）：基缓冲就是它，偏移 0
        if self.b.ssa.op_ref(d).get::<memref::ExtractStridedMetadataOp>().is_some() {
            let base = self.b.ssa.op_ref(d).result(0);
            let zero = self.cst(0);
            return Some(alloc::vec![base, zero]);
        }
        None
    }
}

/// 常量 `index` / 整数值（`arith.constant` 定义的）
fn const_of(ssa: &SsaCfg<'_>, v: ValueId) -> Option<i64> {
    let d = ssa.value(v).defining_op()?;
    let c = ssa.op_ref(d).get::<arith::Constant>()?;
    match &c.value {
        Attribute::Int { lit, .. } => lit.trim().parse().ok(),
        _ => None,
    }
}

/// 静态 / 动态混合（`Dim::DYNAMIC` 处取下一个动态值）
fn mixed(statics: &Attribute<'_>, dynamic: &[ValueId]) -> Vec<Ofr> {
    let mut dyn_it = dynamic.iter();
    statics
        .dense_values()
        .unwrap_or_default()
        .into_iter()
        .map(|s| if s == Dim::DYNAMIC { Ofr::V(*dyn_it.next().expect("动态值个数对得上")) } else { Ofr::C(s) })
        .collect()
}

/// 混合值拆成动态值与静态数组属性
fn split_mixed(xs: &[Ofr]) -> (Vec<ValueId>, Attribute<'static>) {
    let mut dynamic = Vec::new();
    let mut statics = Vec::with_capacity(xs.len());
    for &x in xs {
        match x {
            Ofr::C(c) => statics.push(Str::from(alloc::format!("{c}"))),
            Ofr::V(v) => {
                dynamic.push(v);
                statics.push(Str::from(alloc::format!("{}", Dim::DYNAMIC)));
            }
        }
    }
    (dynamic, Attribute::DenseArray { ty: Type::int(64), values: statics.into_boxed_slice() })
}

/// memref 的形状（动态为 `None`）
fn shape_of(ty: &Type<'_>) -> Option<Vec<Option<i64>>> {
    let Type::Shaped(s) = ty else { return None };
    Some(s.shape.as_ref()?.iter().map(|d| if let Dim::Static(n) = d { Some(*n) } else { None }).collect())
}

fn identity_layout(ty: &Type<'_>) -> bool {
    let Type::Shaped(s) = ty else { return false };
    s.layout().is_none_or(|l| l.is_identity_map())
}

/// MLIR `getStridesAndOffset`：恒等布局按行主序（某维之后有动态大小则该维步长未知），跨步布局取其中静态的
fn strides_offset(ty: &Type<'_>) -> Option<(Vec<Option<i64>>, Option<i64>)> {
    let Type::Shaped(s) = ty else { return None };
    let sizes = shape_of(ty)?;
    if identity_layout(ty) {
        let mut st = alloc::vec![None; sizes.len()];
        let mut acc = Some(1i64);
        for i in (0..sizes.len()).rev() {
            st[i] = acc;
            acc = match (acc, sizes[i]) {
                (Some(a), Some(n)) => a.checked_mul(n),
                _ => None,
            };
        }
        return Some((st, Some(0)));
    }
    let sl = s.strided()?;
    let known = |n: i64| (n != Dim::DYNAMIC).then_some(n);
    Some((sl.strides.iter().map(|&n| known(n)).collect(), known(sl.offset)))
}

/// 重组分组 `[[0, 1], [2]]`
fn reassociation(a: &Attribute<'_>) -> Option<Vec<Vec<usize>>> {
    let Attribute::Array(groups) = a else { return None };
    groups
        .iter()
        .map(|g| match g {
            Attribute::Array(xs) => xs.iter().map(|x| if let Attribute::Int { lit, .. } = x { lit.trim().parse().ok() } else { None }).collect(),
            _ => None,
        })
        .collect()
}

/// subview 降掉的维（MLIR `getDroppedDims`）：从左往右与结果形状对齐，对得上就对上，对不上的大小为 1 的维降掉
fn dropped_dims(sub_sizes: &[Ofr], result: &[Option<i64>]) -> Vec<usize> {
    if sub_sizes.len() <= result.len() {
        return Vec::new();
    }
    let mut dropped = Vec::new();
    let mut j = 0usize;
    for (i, &s) in sub_sizes.iter().enumerate() {
        let matches = j < result.len()
            && match (s, result[j]) {
                (Ofr::C(a), Some(b)) => a == b,
                (Ofr::V(_), None) => true,
                _ => false,
            };
        // 余下的源维数比结果维数多出的部分只能降
        let must_drop = sub_sizes.len() - i > result.len() - j.min(result.len()) && s == Ofr::C(1) && !matches;
        if matches && !(s == Ofr::C(1) && sub_sizes.len() - i > result.len() - j && result[j..].iter().all(|r| *r != Some(1))) {
            j += 1;
        } else if s == Ofr::C(1) || must_drop {
            dropped.push(i);
        } else {
            j += 1;
        }
    }
    dropped
}
