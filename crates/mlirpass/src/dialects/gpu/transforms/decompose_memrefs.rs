//! `populateGpuDecomposeMemrefsPatterns` (GPU/Transforms/DecomposeMemrefs.cpp): the loads, stores
//! and subviews of ranked memrefs in a `gpu.launch` made of the memref's base, an offset computed
//! from its strides, and a `memref.reinterpret_cast`

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::interfaces::types::Ofr;
use mlirformat::{gpu, memref, AffineExpr, Attribute, Dim, Shaped, ShapedKind, StridedLayout, Type};

use crate::{MemrefLayout, OpId, PatternSet, Rewriter, ValueId};

pub struct GpuDecomposeMemrefs;

impl GpuDecomposeMemrefs {
    pub fn patterns() -> PatternSet {
        let mut set = PatternSet::default();
        set.add(FlattenLoad);
        set.add(FlattenStore);
        set.add(FlattenSubview);
        set
    }

    fn memref<'t, 'a>(t: &'t Type<'a>) -> Option<&'t Shaped<'a>> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef && s.shape.is_some() => Some(s),
            _ => None,
        }
    }

    /// Whether `op` is in a `gpu.launch` (`isInsideLaunch`)
    fn in_launch(rw: &Rewriter<'_, '_>, op: OpId) -> bool {
        let b = &*rw.body;
        core::iter::successors(b.parent_op(op), |p| b.parent_op(*p)).any(|p| b[p].is::<gpu::LaunchOp>())
    }

    /// A memref of rank above 0 (`needFlatten`) of an identity or strided layout (`checkLayout`)
    fn flattenable(rw: &Rewriter<'_, '_>, v: ValueId) -> bool {
        let Some(s) = Self::memref(&rw.body[v].ty) else { return false };
        let rank = s.shape.as_ref().map_or(0, Vec::len);
        rank != 0 && (s.identity_layout() || matches!(s.layout(), Some(Attribute::Builtin { name, .. }) if name == "strided"))
    }

    /// `getFlatOffsetAndStrides`: `src`'s base (extracted just after it is made), the offset of
    /// `offsets` in it, and, of `strides` given, the strides they are
    fn flat<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, src: ValueId, offsets: &[Ofr], strides: Option<&[Ofr]>) -> Option<(ValueId, Ofr, Vec<Ofr>)> {
        let s = Self::memref(&rw.body[src].ty)?.clone();
        let rank = s.shape.as_ref()?.len();
        let (src_strides, src_offset) = s.strides_and_offset()?;
        match rw.body.def_op(src) {
            Some(d) => rw.set_after(d),
            None => {
                let crate::Def::Arg(blk, _) = rw.body[src].def else { return None };
                rw.set_start(blk);
            }
        }
        let ex = rw.extract_metadata(src);
        rw.set_before(op);
        let er = rw.body[ex].results.clone();
        let dim = |rw: &Rewriter<'_, 'a>, d: i64, v: ValueId| if d == Dim::DYNAMIC { rw.constant_ofr(v) } else { Ofr::C(d) };
        let mut values = vec![Ofr::C(0); 2 * rank + 1];
        values[0] = dim(rw, src_offset, er[1]);
        let mut expr = AffineExpr::Sym(0);
        let mut out = Vec::new();
        for i in 0..rank {
            let orig = dim(rw, src_strides[i], er[2 + rank + i]);
            if let Some(sub) = strides {
                out.push(rw.apply_expr(AffineExpr::Sym(0).mul(AffineExpr::Sym(1)), &[sub[i], orig]));
            }
            let (o, st) = (1 + 2 * i, 2 + 2 * i);
            expr = expr.add(AffineExpr::Sym(o as u32).mul(AffineExpr::Sym(st as u32)));
            values[o] = offsets[i];
            values[st] = orig;
        }
        let offset = rw.apply_expr(expr, &values);
        Some((er[0], offset, out))
    }

    /// `getFlatMemref`: `src` at `indices` as a memref of rank 0
    fn flat_memref(rw: &mut Rewriter<'_, '_>, op: OpId, src: ValueId, indices: &[ValueId]) -> Option<ValueId> {
        let offsets: Vec<Ofr> = indices.iter().map(|v| rw.constant_ofr(*v)).collect();
        let (base, offset, _) = Self::flat(rw, op, src, &offsets, None)?;
        let ty = Self::cast_type(&rw.body[base].ty, &offset)?;
        let cast = rw.reinterpret_cast(base, offset, &[], &[], ty);
        let made = rw.emit(cast);
        Some(rw.body[made].results[0])
    }

    /// `inferCastResultType`: of `base`'s element and memory space, rank 0, at `offset`
    fn cast_type<'a>(base: &Type<'a>, offset: &Ofr) -> Option<Type<'a>> {
        let s = Self::memref(base)?;
        let offset = match offset {
            Ofr::C(c) => *c,
            Ofr::V(_) => Dim::DYNAMIC,
        };
        let mut extras: Vec<Attribute<'a>> = vec![StridedLayout { strides: Vec::new(), offset }.into()];
        extras.extend(s.extras.iter().filter(|a| !a.is_layout()).cloned());
        Some(Type::Shaped(Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(Vec::new()), elem: s.elem.clone(), extras })))
    }
}

pub struct Rules;

#[crate::patterns]
impl Rules {
    /// `FlattenLoad`
    #[rewrite(memref::LoadOp)]
    fn flatten_load<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, l: memref::LoadOp<'a>) -> bool {
        if !GpuDecomposeMemrefs::in_launch(rw, op) || !GpuDecomposeMemrefs::flattenable(rw, l.memref) {
            return false;
        }
        let Some(flat) = GpuDecomposeMemrefs::flat_memref(rw, op, l.memref, &l.indices) else { return false };
        let memref_ty = rw.body[flat].ty.clone();
        rw.replace_by(op, memref::LoadOp { memref: flat, memref_ty, indices_ty: Type::Index, result: l.result, ..Default::default() });
        true
    }

    /// `FlattenStore`
    #[rewrite(memref::StoreOp)]
    fn flatten_store<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, s: memref::StoreOp<'a>) -> bool {
        if !GpuDecomposeMemrefs::in_launch(rw, op) || !GpuDecomposeMemrefs::flattenable(rw, s.memref) {
            return false;
        }
        let Some(flat) = GpuDecomposeMemrefs::flat_memref(rw, op, s.memref, &s.indices) else { return false };
        let memref_ty = rw.body[flat].ty.clone();
        rw.replace_by(op, memref::StoreOp { value: s.value, memref: flat, memref_ty, value_ty: s.value_ty, indices_ty: Type::Index, ..Default::default() });
        true
    }

    /// `FlattenSubview`
    #[rewrite(memref::SubViewOp)]
    fn flatten_subview<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, s: memref::SubViewOp<'a>) -> bool {
        if !GpuDecomposeMemrefs::in_launch(rw, op) || !GpuDecomposeMemrefs::flattenable(rw, s.source) {
            return false;
        }
        let [offsets, sizes, strides] = rw.body.mixed_osz(op);
        let dropped = rw.body.subview_dropped_dims(op);
        let Some((base, offset, strides)) = GpuDecomposeMemrefs::flat(rw, op, s.source, &offsets, Some(&strides)) else { return false };
        let (mut fs, mut ft) = (Vec::new(), Vec::new());
        for i in 0..sizes.len() {
            if dropped.get(i).copied().unwrap_or(false) {
                continue;
            }
            fs.push(sizes[i]);
            ft.push(strides[i]);
        }
        let ty = rw.body[rw.body[op].results[0]].ty.clone();
        let cast = rw.reinterpret_cast(base, offset, &fs, &ft, ty);
        rw.replace_by(op, cast);
        true
    }
}

// ---- moved here as it was from crates/mlirpass/src/legacy/passes/gpu/gpu_decompose_memrefs.rs, to port onto SSA<O> ----

use mlirformat::Error;

use crate::{Body, GreedyConfig, OpId, Run};

/// GpuDecomposeMemrefsPass (DecomposeMemrefs.cpp): `populateGpuDecomposeMemrefsPatterns` applied
/// greedily
#[crate::pass("gpu-decompose-memrefs")]
pub struct GpuDecomposeMemrefsPass;

impl Run for GpuDecomposeMemrefsPass {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let patterns = crate::GpuDecomposeMemrefs::patterns();
        for r in body[op].regions() {
            body.apply_greedily(r, &patterns, &GreedyConfig::default());
        }
        Ok(())
    }
}
