//! sparse_tensor 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `SparseTensorDialect.cpp`。报错同上游。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, Context, Ty, TypeData};

use crate::{AffineBin as Bin, AffineExpr, AffineMap, Body, Constraint, VerifyMsg};
use crate::dialects::sparse_tensor::{CrdTransDirection, LevelFormat, LevelType, SparseEncoding, StorageSpecifierKind};
use crate::shaped::Shaped;

/// 类型的查询，`traits` 与 `verifys` 里的约束共用
pub(crate) struct SparseTy;

impl SparseTy {
    pub(crate) fn memref_elem(ctx: &Context, t: Ty) -> Option<Ty> {
        Shaped::memref(t, ctx).map(|s| s.elem)
    }

    /// 属性里的 `#sparse_tensor.encoding<..>`
    pub(crate) fn encoding_attr(ctx: &Context, a: Attr) -> Option<SparseEncoding> {
        SparseEncoding::parse(ctx, Body::of(ctx, a, "sparse_tensor.encoding")?)
    }
}

/// 有秩张量的稀疏视图（上游 `SparseTensorType`）：没有编码时是全 dense、恒等映射
pub(crate) struct Stt {
    pub(crate) shape: Vec<i64>,
    pub(crate) elem: Ty,
    pub(crate) enc: Option<SparseEncoding>,
}

pub(crate) const DENSE: LevelType = LevelType { format: LevelFormat::Dense, nonunique: false, nonordered: false, soa: false };

impl Stt {
    pub(crate) fn of(ctx: &Context, t: Ty) -> Option<Self> {
        let s = Shaped::tensor(t, ctx)?;
        let shape = s.dims()?;
        let enc = s.extras.iter().find_map(|&a| SparseTy::encoding_attr(ctx, a));
        Some(Stt { shape, elem: s.elem, enc })
    }

    pub(crate) fn dim_rank(&self) -> usize {
        self.shape.len()
    }

    pub(crate) fn lvl_types(&self) -> Vec<LevelType> {
        self.enc.as_ref().map_or_else(|| alloc::vec![DENSE; self.dim_rank()], |e| e.lvl_types.clone())
    }

    pub(crate) fn lvl_rank(&self) -> usize {
        self.enc.as_ref().map_or(self.dim_rank(), SparseEncoding::lvl_rank)
    }

    pub(crate) fn pos_width(&self) -> u32 {
        self.enc.as_ref().map_or(0, |e| e.pos_width)
    }

    pub(crate) fn crd_width(&self) -> u32 {
        self.enc.as_ref().map_or(0, |e| e.crd_width)
    }

    pub(crate) fn pos_type(&self, ctx: &Context) -> Ty {
        self.enc.as_ref().map_or(Ty::INDEX, |e| e.pos_type(ctx))
    }

    pub(crate) fn crd_type(&self, ctx: &Context) -> Ty {
        self.enc.as_ref().map_or(Ty::INDEX, |e| e.crd_type(ctx))
    }

    pub(crate) fn dim_to_lvl(&self) -> AffineMap {
        self.enc.as_ref().map_or_else(
            || AffineMap { dims: self.dim_rank() as u32, syms: 0, results: (0..self.dim_rank() as u32).map(AffineExpr::Dim).collect() },
            |e| e.dim_to_lvl.clone(),
        )
    }

    pub(crate) fn static_shape(&self) -> bool {
        self.shape.iter().all(|d| *d != Shaped::DYNAMIC)
    }

    /// 各层大小（上游 `translateShape(dim2lvl)`）
    pub(crate) fn lvl_shape(&self) -> Vec<i64> {
        let size = |d: &u32| self.shape.get(*d as usize).copied().unwrap_or(Shaped::DYNAMIC);
        self.dim_to_lvl()
            .results
            .iter()
            .map(|e| match e {
                AffineExpr::Dim(d) => size(d),
                AffineExpr::Bin(k, l, r) => match (&**l, r.as_const()) {
                    (AffineExpr::Dim(d), Some(c)) if c != 0 => match k {
                        Bin::Mod => c,
                        Bin::FloorDiv if size(d) != Shaped::DYNAMIC => size(d) / c,
                        _ => Shaped::DYNAMIC,
                    },
                    _ => Shaped::DYNAMIC,
                },
                _ => Shaped::DYNAMIC,
            })
            .collect()
    }

    /// AoS COO 段的起始层，没有时为层数（`getAoSCOOStart`）
    pub(crate) fn aos_coo_start(&self) -> usize {
        match self.enc.as_ref().map(SparseEncoding::coo_segments).as_deref() {
            Some([(start, _, false), ..]) => *start,
            _ => self.lvl_rank(),
        }
    }

    /// `isCOOType()`：首层 compressed / loose_compressed，其余全是 singleton，末层唯一
    pub(crate) fn is_coo(&self) -> bool {
        let Some(e) = &self.enc else { return false };
        let lts = &e.lvl_types;
        let Some(first) = lts.first() else { return false };
        matches!(first.format, LevelFormat::Compressed | LevelFormat::LooseCompressed)
            && lts[1..].iter().all(|t| t.format == LevelFormat::Singleton)
            && !lts.last().is_some_and(|t| t.nonunique)
    }
}

fn tensor_elem(ctx: &Context, t: Ty) -> Option<Ty> {
    Shaped::tensor(t, ctx).map(|s| s.elem)
}

/// `isMatchingWidth`：宽 0 为 index，否则是该宽的整数
fn matching_width(ctx: &Context, t: Ty, width: u32) -> bool {
    SparseTy::memref_elem(ctx, t).is_some_and(|e| if width == 0 { e == Ty::INDEX } else { *ctx.ty_data(e) == TypeData::Integer { signedness: mlircontext::Signedness::Signless, width } })
}

/// `verifyPackUnPack`
fn pack_unpack(ctx: &Context, require_static: bool, stt: &Stt, values: Ty, levels: &[Ty]) -> Result<(), crate::VerifyMsg> {
    if require_static && !stt.static_shape() {
        return Err(VerifyMsg::plain(String::from("the sparse-tensor must have static shape")));
    }
    let Some(enc) = &stt.enc else { return Err(VerifyMsg::plain(String::from("the sparse-tensor must have an encoding attribute"))) };
    let coo = stt.aos_coo_start();
    if coo < stt.lvl_rank() {
        let dims = levels.last().and_then(|&t| Shaped::dims_of(t, ctx)).unwrap_or_default();
        if dims.len() != 2 || dims[1] != (stt.lvl_rank() - coo) as i64 {
            return Err(VerifyMsg::plain(String::from("input/output trailing COO level-ranks don't match")));
        }
    }
    let fields = enc.fields();
    if fields.len() - 1 != levels.len() + 1 {
        return Err(VerifyMsg::plain(String::from("inconsistent number of fields between input/output")));
    }
    let mut lv = levels.iter();
    for (kind, _) in fields {
        let (got, want) = match kind {
            crate::dialects::sparse_tensor::FieldKind::Specifier => continue,
            crate::dialects::sparse_tensor::FieldKind::Values => (tensor_elem(ctx, values), stt.elem),
            crate::dialects::sparse_tensor::FieldKind::Positions => (lv.next().and_then(|&t| tensor_elem(ctx, t)), stt.pos_type(ctx)),
            crate::dialects::sparse_tensor::FieldKind::Coordinates => (lv.next().and_then(|&t| tensor_elem(ctx, t)), stt.crd_type(ctx)),
        };
        if got != Some(want) {
            return Err(VerifyMsg::plain(String::from("input/output element-types don't match")));
        }
    }
    Ok(())
}

/// `sparse_tensor.assemble`（`AssembleOp::verify`）
pub struct Assemble;

impl Constraint<(&[Ty], Ty, Ty)> for Assemble {
    fn check(ctx: &Context, (levels, values, result): (&[Ty], Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let Some(stt) = Stt::of(ctx, result) else { return Ok(()) };
        let lv: Vec<Ty> = levels.iter().map(|v| *v).collect();
        pack_unpack(ctx, true, &stt, values, &lv)
    }
}

/// `sparse_tensor.disassemble`（`DisassembleOp::verify`）
pub struct Disassemble;

type DisassembleArgs<'f> = (Ty, &'f [Ty], Ty, &'f [Ty], Ty);

impl Constraint<DisassembleArgs<'_>> for Disassemble {
    fn check(ctx: &Context, (tensor, out_levels, out_values, ret_levels, ret_values): DisassembleArgs<'_>) -> Result<(), crate::VerifyMsg> {
        if out_values != ret_values {
            return Err(VerifyMsg::plain(String::from("output values and return value type mismatch")));
        }
        if out_levels.iter().zip(ret_levels).any(|(o, r)| o != r) {
            return Err(VerifyMsg::plain(String::from("output levels and return levels type mismatch")));
        }
        let Some(stt) = Stt::of(ctx, tensor) else { return Ok(()) };
        pack_unpack(ctx, false, &stt, ret_values, ret_levels)
    }
}

/// `sparse_tensor.convert`（`ConvertOp::verify`）
pub struct Convert;

impl Constraint<(Ty, Ty)> for Convert {
    fn check(ctx: &Context, (source, dest): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let (Some(a), Some(b)) = (Stt::of(ctx, source), Stt::of(ctx, dest)) else { return Ok(()) };
        if a.dim_rank() != b.dim_rank() {
            return Err(VerifyMsg::plain(String::from("unexpected conversion mismatch in rank")));
        }
        if b.enc.as_ref().is_some_and(|e| !e.dim_slices.is_empty()) {
            return Err(VerifyMsg::plain(String::from("cannot convert to a sparse tensor slice")));
        }
        if let Some(d) = (0..a.dim_rank()).find(|&d| a.shape[d] != b.shape[d] && b.shape[d] != Shaped::DYNAMIC) {
            return Err(VerifyMsg::plain(format!("unexpected conversion mismatch in dimension {d}")));
        }
        Ok(())
    }
}

/// `sparse_tensor.crd_translate`（`CrdTranslateOp::verify`）
pub struct CrdTranslate;

impl Constraint<(&[Ty], &CrdTransDirection, &Attr, &[Ty])> for CrdTranslate {
    fn check(ctx: &Context, (ins, dir, enc, outs): (&[Ty], &CrdTransDirection, &Attr, &[Ty])) -> Result<(), crate::VerifyMsg> {
        let Some(e) = SparseTy::encoding_attr(ctx, *enc) else { return Ok(()) };
        let (mut i, mut o) = (e.lvl_rank(), e.dim_rank());
        if *dir == CrdTransDirection::dim_to_lvl {
            core::mem::swap(&mut i, &mut o);
        }
        if i != ins.len() || o != outs.len() {
            return Err(VerifyMsg::plain(String::from("Coordinate rank mismatch with encoding")));
        }
        Ok(())
    }
}

/// `sparse_tensor.reinterpret_map`（`ReinterpretMapOp::verify`）
pub struct ReinterpretMap;

impl Constraint<(Ty, Ty)> for ReinterpretMap {
    fn check(ctx: &Context, (source, dest): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let (Some(s), Some(d)) = (Stt::of(ctx, source), Stt::of(ctx, dest)) else { return Ok(()) };
        let (sl, dl) = (s.lvl_types(), d.lvl_types());
        if sl.len() != dl.len() {
            return Err(VerifyMsg::plain(String::from("Level rank mismatch between source/dest tensors")));
        }
        if sl != dl {
            return Err(VerifyMsg::plain(String::from("Level type mismatch between source/dest tensors")));
        }
        if s.pos_width() != d.pos_width() || s.crd_width() != d.crd_width() {
            return Err(VerifyMsg::plain(String::from("Crd/Pos width mismatch between source/dest tensors")));
        }
        if s.elem != d.elem {
            return Err(VerifyMsg::plain(String::from("Element type mismatch between source/dest tensors")));
        }
        if s.lvl_shape().iter().zip(d.lvl_shape()).any(|(a, b)| *a != b) {
            return Err(VerifyMsg::plain(String::from("Level size mismatch between source/dest tensors")));
        }
        Ok(())
    }
}

/// `sparse_tensor.positions`（`ToPositionsOp::verify`）
pub struct ToPositions;

impl Constraint<(Ty, &Attr, Ty)> for ToPositions {
    fn check(ctx: &Context, (tensor, level, result): (Ty, &Attr, Ty)) -> Result<(), crate::VerifyMsg> {
        let Some(stt) = Stt::of(ctx, tensor) else { return Ok(()) };
        if ctx.attr_data(*level).as_i64().is_none_or(|l| l as u64 >= stt.lvl_rank() as u64) {
            return Err(VerifyMsg::plain(String::from("requested level is out of bounds")));
        }
        if !matching_width(ctx, result, stt.pos_width()) {
            return Err(VerifyMsg::plain(String::from("unexpected type for positions")));
        }
        Ok(())
    }
}

/// `sparse_tensor.coordinates`（`ToCoordinatesOp::verify`）
pub struct ToCoordinates;

impl Constraint<(Ty, &Attr, Ty)> for ToCoordinates {
    fn check(ctx: &Context, (tensor, level, result): (Ty, &Attr, Ty)) -> Result<(), crate::VerifyMsg> {
        let Some(stt) = Stt::of(ctx, tensor) else { return Ok(()) };
        if ctx.attr_data(*level).as_i64().is_none_or(|l| l as u64 >= stt.lvl_rank() as u64) {
            return Err(VerifyMsg::plain(String::from("requested level is out of bounds")));
        }
        if !matching_width(ctx, result, stt.crd_width()) {
            return Err(VerifyMsg::plain(String::from("unexpected type for coordinates")));
        }
        Ok(())
    }
}

/// `sparse_tensor.coordinates_buffer`（`ToCoordinatesBufferOp::verify`）
pub struct ToCoordinatesBuffer;

impl Constraint<(Ty,)> for ToCoordinatesBuffer {
    fn check(ctx: &Context, (tensor,): (Ty,)) -> Result<(), crate::VerifyMsg> {
        let Some(stt) = Stt::of(ctx, tensor) else { return Ok(()) };
        if stt.aos_coo_start() >= stt.lvl_rank() {
            return Err(VerifyMsg::plain(String::from("expected sparse tensor with a COO region")));
        }
        Ok(())
    }
}

/// `sparse_tensor.values`（`ToValuesOp::verify`）
pub struct ToValues;

impl Constraint<(Ty, Ty)> for ToValues {
    fn check(ctx: &Context, (tensor, result): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let Some(stt) = Stt::of(ctx, tensor) else { return Ok(()) };
        if SparseTy::memref_elem(ctx, result) != Some(stt.elem) {
            return Err(VerifyMsg::plain(String::from("unexpected mismatch in element types")));
        }
        Ok(())
    }
}

/// `sparse_tensor.slice.offset` / `slice.stride`：维号在秩内
pub struct SliceDim;

impl Constraint<(Ty, &Attr)> for SliceDim {
    fn check(ctx: &Context, (slice, dim): (Ty, &Attr)) -> Result<(), crate::VerifyMsg> {
        let rank = Shaped::dims_of(slice, ctx).map_or(0, |d| d.len()) as i64;
        if ctx.attr_data(*dim).as_i64().is_none_or(|d| d < 0 || rank <= d) {
            return Err(VerifyMsg::plain(String::from("requested dimension out of bound")));
        }
        Ok(())
    }
}

/// `!sparse_tensor.storage_specifier<#enc>` 的编码
fn specifier_encoding(ctx: &Context, t: Ty) -> Option<SparseEncoding> {
    let body = Body::of_ty(ctx, t, "sparse_tensor.storage_specifier")?;
    let at = body.find("#sparse_tensor.encoding")? + "#sparse_tensor.encoding".len();
    let rest = &body[at..];
    let end = rest.rfind('>')?;
    SparseEncoding::parse(ctx, &rest[..end])
}

/// `storage_specifier.get` / `set`（`verifySparsifierGetterSetter`）
pub struct SpecifierAccess;

impl Constraint<(Ty, &StorageSpecifierKind, &Option<Attr>)> for SpecifierAccess {
    fn check(ctx: &Context, (spec, kind, level): (Ty, &StorageSpecifierKind, &Option<Attr>)) -> Result<(), crate::VerifyMsg> {
        use StorageSpecifierKind as K;
        if *kind == K::val_mem_sz && level.is_some() {
            return Err(VerifyMsg::plain(String::from("redundant level argument for querying value memory size")));
        }
        let Some(enc) = specifier_encoding(ctx, spec) else { return Ok(()) };
        if matches!(kind, K::dim_offset | K::dim_stride) && enc.dim_slices.is_empty() {
            return Err(VerifyMsg::plain(String::from("requested slice data on non-slice tensor")));
        }
        if *kind != K::val_mem_sz {
            let Some(l) = level.and_then(|a| ctx.attr_data(a).as_i64()) else { return Err(VerifyMsg::plain(String::from("missing level argument"))) };
            if l as u64 >= enc.lvl_rank() as u64 {
                return Err(VerifyMsg::plain(String::from("requested level is out of bounds")));
            }
            if *kind == K::pos_mem_sz && enc.lvl_types[l as usize].format == LevelFormat::Singleton {
                return Err(VerifyMsg::plain(String::from("requested position memory size on a singleton level")));
            }
        }
        Ok(())
    }
}

/// `sparse_tensor.concatenate`（`ConcatenateOp::verify`）
pub struct Concatenate;

impl Constraint<(&[Ty], &Attr, Ty)> for Concatenate {
    fn check(ctx: &Context, (inputs, dimension, result): (&[Ty], &Attr, Ty)) -> Result<(), crate::VerifyMsg> {
        let Some(dst) = Stt::of(ctx, result) else { return Ok(()) };
        let dim = ctx.attr_data(*dimension).as_i64().unwrap_or(0) as usize;
        let rank = dst.dim_rank();
        if inputs.len() <= 1 {
            return Err(VerifyMsg::plain(String::from("Need at least two tensors to concatenate.")));
        }
        if dim >= rank {
            return Err(VerifyMsg::plain(format!("Concat-dimension is out of bounds for dimension-rank ({dim} >= {rank})")));
        }
        let mut srcs = Vec::new();
        for (i, v) in inputs.iter().enumerate() {
            let Some(s) = Stt::of(ctx, *v) else { return Ok(()) };
            if !s.static_shape() {
                return Err(VerifyMsg::plain(format!("Input tensor ${i} has dynamic shape")));
            }
            if s.dim_rank() != rank {
                return Err(VerifyMsg::plain(format!("Input tensor ${i} has a different rank (rank={}) from the output tensor (rank={rank}).", s.dim_rank())));
            }
            srcs.push(s);
        }
        for d in 0..rank {
            let dst_sh = dst.shape[d];
            if d == dim {
                if dst_sh != Shaped::DYNAMIC && srcs.iter().map(|s| s.shape[d]).sum::<i64>() != dst_sh {
                    return Err(VerifyMsg::plain(String::from(
                        "The concatenation dimension of the output tensor should be the sum of all the concatenation dimensions of the input tensors.",
                    )));
                }
            } else {
                let mut prev = dst_sh;
                for s in &srcs {
                    if prev != Shaped::DYNAMIC && s.shape[d] != prev {
                        return Err(VerifyMsg::plain(String::from("All dimensions (expect for the concatenating one) should be equal.")));
                    }
                    prev = s.shape[d];
                }
            }
        }
        Ok(())
    }
}

/// `sparse_tensor.compress`（`CompressOp::verify`）
pub struct Compress;

impl Constraint<(Ty, &[Ty])> for Compress {
    fn check(ctx: &Context, (tensor, coords): (Ty, &[Ty])) -> Result<(), crate::VerifyMsg> {
        let Some(stt) = Stt::of(ctx, tensor) else { return Ok(()) };
        if stt.lvl_rank() != 1 + coords.len() {
            return Err(String::from("incorrect number of coordinates").into());
        }
        Ok(())
    }
}

/// `sparse_tensor.reorder_coo`（`ReorderCOOOp::verify`）
pub struct ReorderCoo;

impl Constraint<(Ty, Ty)> for ReorderCoo {
    fn check(ctx: &Context, (input, result): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let (Some(s), Some(d)) = (Stt::of(ctx, input), Stt::of(ctx, result)) else { return Ok(()) };
        if !s.is_coo() || !d.is_coo() {
            return Err(VerifyMsg::plain(String::from("Expected COO sparse tensors only")));
        }
        if s.dim_to_lvl() != d.dim_to_lvl() {
            return Err(VerifyMsg::plain(String::from("Unmatched dim2lvl map between input and result COO")));
        }
        if s.pos_type(ctx) != d.pos_type(ctx) || s.crd_type(ctx) != d.crd_type(ctx) || s.elem != d.elem {
            return Err(VerifyMsg::plain(String::from("Unmatched storage format between input and result COO")));
        }
        Ok(())
    }
}

/// `AnySparseTensorSlice`：编码带切片的稀疏张量
#[allow(non_camel_case_types)]
pub struct AnySparseTensorSlice;

impl crate::TypeConstraint for AnySparseTensorSlice {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        Stt::of(ctx, ty).and_then(|s| s.enc).is_some_and(|e| !e.dim_slices.is_empty())
    }

    fn summary() -> String {
        String::from("sparse tensor slice of any non-token type values")
    }
}

/// `SparseTensorStorageSpecifier`：`!sparse_tensor.storage_specifier<..>`
#[allow(non_camel_case_types)]
pub struct SparseTensorStorageSpecifier;

impl crate::TypeConstraint for SparseTensorStorageSpecifier {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        Body::name_ty(ctx, ty) == Some("sparse_tensor.storage_specifier")
    }

    fn summary() -> String {
        String::from("metadata")
    }
}

/// 有秩、可写成步长形式的 memref，元素满足 `T`
fn strided_memref<T: crate::TypeConstraint>(ctx: &Context, ty: Ty, rank: Option<usize>) -> bool {
    let Some(m) = Shaped::memref(ty, ctx) else { return false };
    let Some(shape) = m.shape else { return false };
    rank.is_none_or(|r| shape.len() == r) && m.strides_and_offset(ctx).is_some() && SparseTy::memref_elem(ctx, ty).is_some_and(|e| T::holds(ctx, e))
}

/// `Strided1DMemRefOf<[T]>`：一维、步长形式的 memref
#[allow(non_camel_case_types)]
pub struct Strided1DMemRefOf<T>(core::marker::PhantomData<T>);

impl<T: crate::TypeConstraint> crate::TypeConstraint for Strided1DMemRefOf<T> {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        strided_memref::<T>(ctx, ty, Some(1))
    }

    fn summary() -> String {
        format!("1D strided memref of {} values", T::summary())
    }
}

/// `StridedMemRefRankOf<[T], [R]>`：秩为 `R`、步长形式的 memref
#[allow(non_camel_case_types)]
pub struct StridedMemRefRankOf<T, const R: usize>(core::marker::PhantomData<T>);

impl<T: crate::TypeConstraint, const R: usize> crate::TypeConstraint for StridedMemRefRankOf<T, R> {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        strided_memref::<T>(ctx, ty, Some(R))
    }

    fn summary() -> String {
        format!("strided memref of {} values of rank {R}", T::summary())
    }
}
