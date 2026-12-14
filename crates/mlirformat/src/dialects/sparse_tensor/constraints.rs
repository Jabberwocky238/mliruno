//! sparse_tensor 方言自己的结构约束（`SparseTensorDialect.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4 / 12.17.3）。
//! 报错同上游 `Dialect/SparseTensor/invalid.mlir`。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{AffineBin as Bin, AffineExpr, AffineMap, Attribute, Context, Dim, OpId, RegionId, ShapedKind, ShapedType as _, Traits, Type, ValueId};

use super::{CrdTransDirection, LevelFormat, LevelType, SparseEncoding, StorageSpecifierKind, YieldOp};
use crate::dialects::arith;
use crate::{Constraint, SsaCfg, VerifyMsg};

/// 属性里的 `#sparse_tensor.encoding<..>`
fn encoding_attr(a: &Attribute<'_>) -> Option<SparseEncoding> {
    match a {
        Attribute::Extended { ext, .. } if &*ext.name == "sparse_tensor.encoding" => SparseEncoding::parse(ext.body.as_deref()?),
        _ => None,
    }
}

/// 有秩张量的稀疏视图（上游 `SparseTensorType`）：没有编码时是全 dense、恒等映射
struct Stt {
    shape: Vec<i64>,
    elem: Type<'static>,
    enc: Option<SparseEncoding>,
}

const DENSE: LevelType = LevelType { format: LevelFormat::Dense, nonunique: false, nonordered: false, soa: false };

impl Stt {
    fn of(t: &Type<'_>) -> Option<Self> {
        let s = t.shaped().filter(|s| s.kind == ShapedKind::Tensor)?;
        let shape = s.shape.as_ref()?.iter().map(i64::from).collect();
        let enc = s.extras.iter().find_map(encoding_attr);
        Some(Stt { shape, elem: mlircontext::IntoStatic::into_static(s.elem.as_ref().clone()), enc })
    }

    fn value(ssa: &SsaCfg<'_>, v: ValueId) -> Option<Self> {
        Self::of(ssa.value(v).ty())
    }

    fn dim_rank(&self) -> usize {
        self.shape.len()
    }

    fn lvl_types(&self) -> Vec<LevelType> {
        self.enc.as_ref().map_or_else(|| alloc::vec![DENSE; self.dim_rank()], |e| e.lvl_types.clone())
    }

    fn lvl_rank(&self) -> usize {
        self.enc.as_ref().map_or(self.dim_rank(), SparseEncoding::lvl_rank)
    }

    fn pos_width(&self) -> u32 {
        self.enc.as_ref().map_or(0, |e| e.pos_width)
    }

    fn crd_width(&self) -> u32 {
        self.enc.as_ref().map_or(0, |e| e.crd_width)
    }

    fn pos_type(&self) -> Type<'static> {
        self.enc.as_ref().map_or(Type::Index, SparseEncoding::pos_type)
    }

    fn crd_type(&self) -> Type<'static> {
        self.enc.as_ref().map_or(Type::Index, SparseEncoding::crd_type)
    }

    fn dim_to_lvl(&self) -> AffineMap {
        self.enc.as_ref().map_or_else(
            || AffineMap { dims: self.dim_rank() as u32, syms: 0, results: (0..self.dim_rank() as u32).map(AffineExpr::Dim).collect() },
            |e| e.dim_to_lvl.clone(),
        )
    }

    fn static_shape(&self) -> bool {
        self.shape.iter().all(|d| *d != Dim::DYNAMIC)
    }

    /// 各层大小（上游 `translateShape(dim2lvl)`）
    fn lvl_shape(&self) -> Vec<i64> {
        let size = |d: &u32| self.shape.get(*d as usize).copied().unwrap_or(Dim::DYNAMIC);
        self.dim_to_lvl()
            .results
            .iter()
            .map(|e| match e {
                AffineExpr::Dim(d) => size(d),
                AffineExpr::Bin(k, l, r) => match (&**l, r.as_const()) {
                    (AffineExpr::Dim(d), Some(c)) if c != 0 => match k {
                        Bin::Mod => c,
                        Bin::FloorDiv if size(d) != Dim::DYNAMIC => size(d) / c,
                        _ => Dim::DYNAMIC,
                    },
                    _ => Dim::DYNAMIC,
                },
                _ => Dim::DYNAMIC,
            })
            .collect()
    }

    /// AoS COO 段的起始层，没有时为层数（`getAoSCOOStart`）
    fn aos_coo_start(&self) -> usize {
        match self.enc.as_ref().map(SparseEncoding::coo_segments).as_deref() {
            Some([(start, _, false), ..]) => *start,
            _ => self.lvl_rank(),
        }
    }

    /// `isCOOType()`：首层 compressed / loose_compressed，其余全是 singleton，末层唯一
    fn is_coo(&self) -> bool {
        let Some(e) = &self.enc else { return false };
        let lts = &e.lvl_types;
        let Some(first) = lts.first() else { return false };
        matches!(first.format, LevelFormat::Compressed | LevelFormat::LooseCompressed)
            && lts[1..].iter().all(|t| t.format == LevelFormat::Singleton)
            && !lts.last().is_some_and(|t| t.nonunique)
    }
}

/// 值由 `arith.constant` 定义时的整数（上游 `getConstantIntValue`）
fn const_int(ssa: &SsaCfg<'_>, v: ValueId) -> Option<i64> {
    let c = ssa.value(v).defining::<arith::Constant>()?;
    i64::try_from(c.value.int().ok()?).ok()
}

fn attr_int(a: &Attribute<'_>) -> Option<i64> {
    i64::try_from(a.int().ok()?).ok()
}

fn memref_elem<'t, 'a>(t: &'t Type<'a>) -> Option<&'t Type<'a>> {
    t.shaped().filter(|s| s.kind == ShapedKind::MemRef).map(|s| &*s.elem)
}

fn tensor_elem<'t, 'a>(t: &'t Type<'a>) -> Option<&'t Type<'a>> {
    t.shaped().filter(|s| s.kind == ShapedKind::Tensor).map(|s| &*s.elem)
}

/// `isMatchingWidth`：宽 0 为 index，否则是该宽的整数
fn matching_width(t: &Type<'_>, width: u32) -> bool {
    memref_elem(t).is_some_and(|e| if width == 0 { *e == Type::Index } else { *e == Type::int(width) })
}

/// `verifyPackUnPack`
fn pack_unpack(require_static: bool, stt: &Stt, values: &Type<'_>, levels: &[&Type<'_>]) -> Result<(), crate::VerifyMsg> {
    if require_static && !stt.static_shape() {
        return Err(VerifyMsg::plain(String::from("the sparse-tensor must have static shape")));
    }
    let Some(enc) = &stt.enc else { return Err(VerifyMsg::plain(String::from("the sparse-tensor must have an encoding attribute"))) };
    let coo = stt.aos_coo_start();
    if coo < stt.lvl_rank() {
        let dims = levels.last().and_then(|t| t.dims()).unwrap_or_default();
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
            super::FieldKind::Specifier => continue,
            super::FieldKind::Values => (tensor_elem(values), stt.elem.clone()),
            super::FieldKind::Positions => (lv.next().and_then(|t| tensor_elem(t)), stt.pos_type()),
            super::FieldKind::Coordinates => (lv.next().and_then(|t| tensor_elem(t)), stt.crd_type()),
        };
        if got != Some(&want) {
            return Err(VerifyMsg::plain(String::from("input/output element-types don't match")));
        }
    }
    Ok(())
}

/// `sparse_tensor.assemble`（`AssembleOp::verify`）
pub struct Assemble;

impl Constraint<(&Vec<ValueId>, &ValueId, &Type<'static>)> for Assemble {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (levels, values, result): (&Vec<ValueId>, &ValueId, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let Some(stt) = Stt::of(result) else { return Ok(()) };
        let lv: Vec<&Type<'_>> = levels.iter().map(|v| ssa.value(*v).ty()).collect();
        pack_unpack(true, &stt, ssa.value(*values).ty(), &lv)
    }
}

/// `sparse_tensor.disassemble`（`DisassembleOp::verify`）
pub struct Disassemble;

type DisassembleArgs<'f> = (&'f ValueId, &'f Vec<ValueId>, &'f ValueId, &'f Vec<Type<'static>>, &'f Type<'static>);

impl Constraint<DisassembleArgs<'_>> for Disassemble {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (tensor, out_levels, out_values, ret_levels, ret_values): DisassembleArgs<'_>) -> Result<(), crate::VerifyMsg> {
        if ssa.value(*out_values).ty() != ret_values {
            return Err(VerifyMsg::plain(String::from("output values and return value type mismatch")));
        }
        if out_levels.iter().zip(ret_levels).any(|(o, r)| ssa.value(*o).ty() != r) {
            return Err(VerifyMsg::plain(String::from("output levels and return levels type mismatch")));
        }
        let Some(stt) = Stt::value(ssa, *tensor) else { return Ok(()) };
        let lv: Vec<&Type<'_>> = ret_levels.iter().collect();
        pack_unpack(false, &stt, ret_values, &lv)
    }
}

/// `sparse_tensor.convert`（`ConvertOp::verify`）
pub struct Convert;

impl Constraint<(&ValueId, &Type<'static>)> for Convert {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, dest): (&ValueId, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let (Some(a), Some(b)) = (Stt::value(ssa, *source), Stt::of(dest)) else { return Ok(()) };
        if a.dim_rank() != b.dim_rank() {
            return Err(VerifyMsg::plain(String::from("unexpected conversion mismatch in rank")));
        }
        if b.enc.as_ref().is_some_and(|e| !e.dim_slices.is_empty()) {
            return Err(VerifyMsg::plain(String::from("cannot convert to a sparse tensor slice")));
        }
        if let Some(d) = (0..a.dim_rank()).find(|&d| a.shape[d] != b.shape[d] && b.shape[d] != Dim::DYNAMIC) {
            return Err(VerifyMsg::plain(format!("unexpected conversion mismatch in dimension {d}")));
        }
        Ok(())
    }
}

/// `sparse_tensor.crd_translate`（`CrdTranslateOp::verify`）
pub struct CrdTranslate;

impl Constraint<(&Vec<ValueId>, &CrdTransDirection, &Attribute<'static>, &Vec<Type<'static>>)> for CrdTranslate {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (ins, dir, enc, outs): (&Vec<ValueId>, &CrdTransDirection, &Attribute<'static>, &Vec<Type<'static>>)) -> Result<(), crate::VerifyMsg> {
        let Some(e) = encoding_attr(enc) else { return Ok(()) };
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

/// `sparse_tensor.lvl`（`LvlOp::verify`）
pub struct Lvl;

impl Constraint<(&ValueId, &ValueId)> for Lvl {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, index): (&ValueId, &ValueId)) -> Result<(), crate::VerifyMsg> {
        let (Some(l), Some(stt)) = (const_int(ssa, *index), Stt::value(ssa, *source)) else { return Ok(()) };
        if l as u64 >= stt.lvl_rank() as u64 {
            return Err(VerifyMsg::plain(String::from("Level index exceeds the rank of the input sparse tensor")));
        }
        Ok(())
    }
}

/// `sparse_tensor.reinterpret_map`（`ReinterpretMapOp::verify`）
pub struct ReinterpretMap;

impl Constraint<(&ValueId, &Type<'static>)> for ReinterpretMap {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, dest): (&ValueId, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let (Some(s), Some(d)) = (Stt::value(ssa, *source), Stt::of(dest)) else { return Ok(()) };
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

impl Constraint<(&ValueId, &Attribute<'static>, &Type<'static>)> for ToPositions {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (tensor, level, result): (&ValueId, &Attribute<'static>, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let Some(stt) = Stt::value(ssa, *tensor) else { return Ok(()) };
        if attr_int(level).is_none_or(|l| l as u64 >= stt.lvl_rank() as u64) {
            return Err(VerifyMsg::plain(String::from("requested level is out of bounds")));
        }
        if !matching_width(result, stt.pos_width()) {
            return Err(VerifyMsg::plain(String::from("unexpected type for positions")));
        }
        Ok(())
    }
}

/// `sparse_tensor.coordinates`（`ToCoordinatesOp::verify`）
pub struct ToCoordinates;

impl Constraint<(&ValueId, &Attribute<'static>, &Type<'static>)> for ToCoordinates {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (tensor, level, result): (&ValueId, &Attribute<'static>, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let Some(stt) = Stt::value(ssa, *tensor) else { return Ok(()) };
        if attr_int(level).is_none_or(|l| l as u64 >= stt.lvl_rank() as u64) {
            return Err(VerifyMsg::plain(String::from("requested level is out of bounds")));
        }
        if !matching_width(result, stt.crd_width()) {
            return Err(VerifyMsg::plain(String::from("unexpected type for coordinates")));
        }
        Ok(())
    }
}

/// `sparse_tensor.coordinates_buffer`（`ToCoordinatesBufferOp::verify`）
pub struct ToCoordinatesBuffer;

impl Constraint<(&ValueId,)> for ToCoordinatesBuffer {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (tensor,): (&ValueId,)) -> Result<(), crate::VerifyMsg> {
        let Some(stt) = Stt::value(ssa, *tensor) else { return Ok(()) };
        if stt.aos_coo_start() >= stt.lvl_rank() {
            return Err(VerifyMsg::plain(String::from("expected sparse tensor with a COO region")));
        }
        Ok(())
    }
}

/// `sparse_tensor.values`（`ToValuesOp::verify`）
pub struct ToValues;

impl Constraint<(&ValueId, &Type<'static>)> for ToValues {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (tensor, result): (&ValueId, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let Some(stt) = Stt::value(ssa, *tensor) else { return Ok(()) };
        if memref_elem(result) != Some(&stt.elem) {
            return Err(VerifyMsg::plain(String::from("unexpected mismatch in element types")));
        }
        Ok(())
    }
}

/// `sparse_tensor.slice.offset` / `slice.stride`：维号在秩内
pub struct SliceDim;

impl Constraint<(&ValueId, &Attribute<'static>)> for SliceDim {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (slice, dim): (&ValueId, &Attribute<'static>)) -> Result<(), crate::VerifyMsg> {
        let rank = ssa.value(*slice).ty().dims().map_or(0, |d| d.len()) as i64;
        if attr_int(dim).is_none_or(|d| d < 0 || rank <= d) {
            return Err(VerifyMsg::plain(String::from("requested dimension out of bound")));
        }
        Ok(())
    }
}

/// `!sparse_tensor.storage_specifier<#enc>` 的编码
fn specifier_encoding(t: &Type<'_>) -> Option<SparseEncoding> {
    let e = t.extended().filter(|e| &*e.name == "sparse_tensor.storage_specifier")?;
    if let Some(enc) = e.params.iter().find_map(encoding_attr) {
        return Some(enc);
    }
    let body = e.body.as_deref()?;
    let at = body.find("#sparse_tensor.encoding")? + "#sparse_tensor.encoding".len();
    let rest = &body[at..];
    let end = rest.rfind('>')?;
    SparseEncoding::parse(&rest[..end])
}

/// `storage_specifier.get` / `set`（`verifySparsifierGetterSetter`）
pub struct SpecifierAccess;

impl Constraint<(&ValueId, &StorageSpecifierKind, &Option<Attribute<'static>>)> for SpecifierAccess {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (spec, kind, level): (&ValueId, &StorageSpecifierKind, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        use StorageSpecifierKind as K;
        if *kind == K::val_mem_sz && level.is_some() {
            return Err(VerifyMsg::plain(String::from("redundant level argument for querying value memory size")));
        }
        let Some(enc) = specifier_encoding(ssa.value(*spec).ty()) else { return Ok(()) };
        if matches!(kind, K::dim_offset | K::dim_stride) && enc.dim_slices.is_empty() {
            return Err(VerifyMsg::plain(String::from("requested slice data on non-slice tensor")));
        }
        if *kind != K::val_mem_sz {
            let Some(l) = level.as_ref().and_then(attr_int) else { return Err(VerifyMsg::plain(String::from("missing level argument"))) };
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

/// `verifyNumBlockArgs`：region（非空时）的参数个数与类型、以 `sparse_tensor.yield` 结尾、产出一个 `output` 类型的值
fn block_args(ctx: &Context, ssa: &SsaCfg<'_>, r: RegionId, name: &str, inputs: &[&Type<'_>], output: &Type<'_>) -> Result<(), crate::VerifyMsg> {
    let Some(&b) = ssa.region(r).blocks().first() else { return Ok(()) };
    let args = ssa.block(b).args();
    if args.len() != inputs.len() {
        return Err(VerifyMsg::plain(format!("{name} region must have exactly {} arguments", inputs.len())));
    }
    if let Some(i) = args.iter().zip(inputs).position(|(a, t)| ssa.value(*a).ty() != *t) {
        return Err(VerifyMsg::plain(format!("{name} region argument {} type mismatch", i + 1)));
    }
    let Some(last) = ssa.block(b).last_op().filter(|o| ctx.has_trait(ssa.op(*o).data(), Traits::IS_TERMINATOR)) else {
        return Err(VerifyMsg::plain(format!("{name} region must end with a terminator")));
    };
    let Some(y) = ssa.op(last).get::<YieldOp>() else { return Err(VerifyMsg::plain(format!("{name} region must end with sparse_tensor.yield"))) };
    if !matches!(&y.results[..], [v] if ssa.value(*v).ty() == output) {
        return Err(VerifyMsg::plain(format!("{name} region yield type mismatch")));
    }
    Ok(())
}

fn region_empty(ssa: &SsaCfg<'_>, r: RegionId) -> bool {
    ssa.region(r).blocks().is_empty()
}

/// `sparse_tensor.binary`（`BinaryOp::verify`）
pub struct Binary;

type BinaryArgs<'f> = (&'f ValueId, &'f ValueId, &'f bool, &'f bool, &'f RegionId, &'f RegionId, &'f RegionId, &'f Type<'static>);

impl Constraint<BinaryArgs<'_>> for Binary {
    fn check(ctx: &Context, ssa: &SsaCfg<'_>, _: OpId, (x, y, left_id, right_id, overlap, left, right, out): BinaryArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let (lt, rt) = (ssa.value(*x).ty(), ssa.value(*y).ty());
        block_args(ctx, ssa, *overlap, "overlap", &[lt, rt], out)?;
        if !region_empty(ssa, *left) {
            block_args(ctx, ssa, *left, "left", &[lt], out)?;
        } else if *left_id && lt != out {
            return Err(VerifyMsg::plain(String::from("left=identity requires first argument to have the same type as the output")));
        }
        if !region_empty(ssa, *right) {
            block_args(ctx, ssa, *right, "right", &[rt], out)?;
        } else if *right_id && rt != out {
            return Err(VerifyMsg::plain(String::from("right=identity requires second argument to have the same type as the output")));
        }
        Ok(())
    }
}

/// `sparse_tensor.unary`（`UnaryOp::verify`）
pub struct Unary;

impl Constraint<(&ValueId, &RegionId, &RegionId, &Type<'static>)> for Unary {
    fn check(ctx: &Context, ssa: &SsaCfg<'_>, op: OpId, (x, present, absent, out): (&ValueId, &RegionId, &RegionId, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        block_args(ctx, ssa, *present, "present", &[ssa.value(*x).ty()], out)?;
        let Some(&ab) = ssa.region(*absent).blocks().first() else { return Ok(()) };
        block_args(ctx, ssa, *absent, "absent", &[], out)?;
        let parent = ssa.op(op).parent_block();
        let Some(y) = ssa.block(ab).last_op().and_then(|o| ssa.op(o).get::<YieldOp>()) else { return Ok(()) };
        let v = y.results[0];
        match ssa.value(v).def() {
            crate::Def::Arg(b, _) if Some(b) == parent => Err(VerifyMsg::plain(String::from("absent region cannot yield linalg argument"))),
            crate::Def::Result(d, _) => {
                let blk = ssa.op(d).parent_block();
                if !ssa.op(d).is::<arith::Constant>() && (blk == Some(ab) || blk == parent) {
                    return Err(VerifyMsg::plain(String::from("absent region cannot yield locally computed value")));
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

/// `sparse_tensor.reduce`（`ReduceOp::verify`）
pub struct Reduce;

impl Constraint<(&ValueId, &RegionId)> for Reduce {
    fn check(ctx: &Context, ssa: &SsaCfg<'_>, _: OpId, (x, r): (&ValueId, &RegionId)) -> Result<(), crate::VerifyMsg> {
        let t = ssa.value(*x).ty();
        block_args(ctx, ssa, *r, "reduce", &[t, t], t)
    }
}

/// `sparse_tensor.select`（`SelectOp::verify`）
pub struct Select;

impl Constraint<(&ValueId, &RegionId)> for Select {
    fn check(ctx: &Context, ssa: &SsaCfg<'_>, _: OpId, (x, r): (&ValueId, &RegionId)) -> Result<(), crate::VerifyMsg> {
        block_args(ctx, ssa, *r, "select", &[ssa.value(*x).ty()], &Type::I1)
    }
}

/// `sparse_tensor.concatenate`（`ConcatenateOp::verify`）
pub struct Concatenate;

impl Constraint<(&Vec<ValueId>, &Attribute<'static>, &Type<'static>)> for Concatenate {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (inputs, dimension, result): (&Vec<ValueId>, &Attribute<'static>, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let Some(dst) = Stt::of(result) else { return Ok(()) };
        let dim = attr_int(dimension).unwrap_or(0) as usize;
        let rank = dst.dim_rank();
        if inputs.len() <= 1 {
            return Err(VerifyMsg::plain(String::from("Need at least two tensors to concatenate.")));
        }
        if dim >= rank {
            return Err(VerifyMsg::plain(format!("Concat-dimension is out of bounds for dimension-rank ({dim} >= {rank})")));
        }
        let mut srcs = Vec::new();
        for (i, v) in inputs.iter().enumerate() {
            let Some(s) = Stt::value(ssa, *v) else { return Ok(()) };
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
                if dst_sh != Dim::DYNAMIC && srcs.iter().map(|s| s.shape[d]).sum::<i64>() != dst_sh {
                    return Err(VerifyMsg::plain(String::from(
                        "The concatenation dimension of the output tensor should be the sum of all the concatenation dimensions of the input tensors.",
                    )));
                }
            } else {
                let mut prev = dst_sh;
                for s in &srcs {
                    if prev != Dim::DYNAMIC && s.shape[d] != prev {
                        return Err(VerifyMsg::plain(String::from("All dimensions (expect for the concatenating one) should be equal.")));
                    }
                    prev = s.shape[d];
                }
            }
        }
        Ok(())
    }
}

/// `sparse_tensor.push_back`：`value` 是 `inBuffer` 的元素类型（ODS 谓词），`n` 是常量时不小于 1（`PushBackOp::verify`）
pub struct PushBack;

impl Constraint<(&ValueId, &ValueId, &Option<ValueId>)> for PushBack {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (in_buffer, value, n): (&ValueId, &ValueId, &Option<ValueId>)) -> Result<(), crate::VerifyMsg> {
        if memref_elem(ssa.value(*in_buffer).ty()).is_some_and(|e| e != ssa.value(*value).ty()) {
            return Err(String::from("failed to verify that value type matches element type of inBuffer").into());
        }
        if n.and_then(|n| const_int(ssa, n)).is_some_and(|n| n < 1) {
            return Err(String::from("n must be not less than 1").into());
        }
        Ok(())
    }
}

/// `sparse_tensor.compress`（`CompressOp::verify`）
pub struct Compress;

impl Constraint<(&ValueId, &Vec<ValueId>)> for Compress {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (tensor, coords): (&ValueId, &Vec<ValueId>)) -> Result<(), crate::VerifyMsg> {
        let Some(stt) = Stt::value(ssa, *tensor) else { return Ok(()) };
        if stt.lvl_rank() != 1 + coords.len() {
            return Err(String::from("incorrect number of coordinates").into());
        }
        Ok(())
    }
}

/// `sparse_tensor.foreach`（`ForeachOp::verify`）
pub struct Foreach;

impl Constraint<(&ValueId, &Vec<ValueId>, &Option<Attribute<'static>>, &RegionId, &Vec<Type<'static>>)> for Foreach {
    fn check(
        _: &Context,
        ssa: &SsaCfg<'_>,
        _: OpId,
        (tensor, init, order, region, results): (&ValueId, &Vec<ValueId>, &Option<Attribute<'static>>, &RegionId, &Vec<Type<'static>>),
    ) -> Result<(), crate::VerifyMsg> {
        let Some(t) = Stt::value(ssa, *tensor) else { return Ok(()) };
        let Some(&b) = ssa.region(*region).blocks().first() else { return Ok(()) };
        let args = ssa.block(b).args();
        let rank = t.dim_rank();
        if let Some(m) = order.as_ref().and_then(|a| AffineMap::try_from(a).ok()) {
            if m.dims as usize != t.lvl_rank() {
                return Err(VerifyMsg::plain(String::from("Level traverse order does not match tensor's level rank")));
            }
        }
        if rank + 1 + init.len() != args.len() {
            return Err(VerifyMsg::plain(String::from("Unmatched number of arguments in the block")));
        }
        if results.len() != init.len() {
            return Err(VerifyMsg::plain(String::from("Mismatch in number of init arguments and results")));
        }
        if init.iter().zip(results).any(|(v, t)| ssa.value(*v).ty() != t) {
            return Err(VerifyMsg::plain(String::from("Mismatch in types of init arguments and results")));
        }
        if let Some(y) = ssa.block(b).last_op().and_then(|o| ssa.op(o).get::<YieldOp>()) {
            if y.results.len() != results.len() || y.results.iter().zip(results).any(|(v, t)| ssa.value(*v).ty() != t) {
                return Err(VerifyMsg::plain(String::from("Mismatch in types of yield values and results")));
            }
        }
        if let Some(d) = (0..rank).find(|&d| *ssa.value(args[d]).ty() != Type::Index) {
            return Err(VerifyMsg::plain(format!("Expecting Index type for argument at index {d}")));
        }
        let value_ty = ssa.value(args[rank]).ty();
        if *value_ty != t.elem {
            return Err(VerifyMsg::plain(format!("Unmatched element type between input tensor and block argument, expected:{}, got: {value_ty}", t.elem)));
        }
        Ok(())
    }
}

/// `sparse_tensor.reorder_coo`（`ReorderCOOOp::verify`）
pub struct ReorderCoo;

impl Constraint<(&ValueId, &Type<'static>)> for ReorderCoo {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, result): (&ValueId, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let (Some(s), Some(d)) = (Stt::value(ssa, *input), Stt::of(result)) else { return Ok(()) };
        if !s.is_coo() || !d.is_coo() {
            return Err(VerifyMsg::plain(String::from("Expected COO sparse tensors only")));
        }
        if s.dim_to_lvl() != d.dim_to_lvl() {
            return Err(VerifyMsg::plain(String::from("Unmatched dim2lvl map between input and result COO")));
        }
        if s.pos_type() != d.pos_type() || s.crd_type() != d.crd_type() || s.elem != d.elem {
            return Err(VerifyMsg::plain(String::from("Unmatched storage format between input and result COO")));
        }
        Ok(())
    }
}

/// `sparse_tensor.sort`（`SortOp::verify`）
pub struct Sort;

impl Constraint<(&ValueId, &ValueId, &Vec<ValueId>, &Attribute<'static>, &Option<Attribute<'static>>)> for Sort {
    fn check(
        _: &Context,
        ssa: &SsaCfg<'_>,
        _: OpId,
        (n, xy, ys, perm, ny): (&ValueId, &ValueId, &Vec<ValueId>, &Attribute<'static>, &Option<Attribute<'static>>),
    ) -> Result<(), crate::VerifyMsg> {
        let Ok(m) = AffineMap::try_from(perm) else { return Ok(()) };
        let nx = m.dims as i64;
        if nx < 1 {
            return Err(VerifyMsg::plain(format!("Expected rank(perm_map) > 1, got {nx}")));
        }
        let mut seen = alloc::vec![false; m.dims as usize];
        let perm_ok = m.results.len() == m.dims as usize
            && m.results.iter().all(|e| match e {
                AffineExpr::Dim(d) => !core::mem::replace(&mut seen[*d as usize], true),
                _ => false,
            });
        if !perm_ok {
            return Err(VerifyMsg::plain(format!("Expected a permutation map, got {m}")));
        }
        let Some(n) = const_int(ssa, *n) else { return Ok(()) };
        let check = |v: ValueId, min: i64, msg: &str| -> Result<(), crate::VerifyMsg> {
            let sh = ssa.value(v).ty().dims().and_then(|d| d.first().copied()).unwrap_or(Dim::DYNAMIC);
            if sh != Dim::DYNAMIC && sh < min {
                return Err(VerifyMsg::plain(format!("{msg} got {sh} < {min}")));
            }
            Ok(())
        };
        let ny = ny.as_ref().and_then(attr_int).unwrap_or(0);
        check(*xy, n * (nx + ny), "Expected dimension(xy) >= n * (rank(perm_map) + ny)")?;
        for y in ys {
            check(*y, n, "Expected dimension(y) >= n")?;
        }
        Ok(())
    }
}

// 方言自己的类型约束（`SparseTensorAttrDefs.td` / `SparseTensorOps.td`），在 `traits(..)` 里写 `AnyTypeOf<名字>(字段)`。

/// `AnySparseTensorSlice`：编码带切片的稀疏张量
#[allow(non_camel_case_types)]
pub struct AnySparseTensorSlice;

impl crate::TypeConstraint for AnySparseTensorSlice {
    fn holds(ty: &Type<'_>) -> bool {
        Stt::of(ty).and_then(|s| s.enc).is_some_and(|e| !e.dim_slices.is_empty())
    }

    fn summary() -> String {
        String::from("sparse tensor slice of any non-token type values")
    }
}

/// `SparseTensorStorageSpecifier`：`!sparse_tensor.storage_specifier<..>`
#[allow(non_camel_case_types)]
pub struct SparseTensorStorageSpecifier;

impl crate::TypeConstraint for SparseTensorStorageSpecifier {
    fn holds(ty: &Type<'_>) -> bool {
        ty.extended().is_some_and(|e| &*e.name == "sparse_tensor.storage_specifier")
    }

    fn summary() -> String {
        String::from("metadata")
    }
}

/// 有秩、可写成步长形式的 memref，元素满足 `T`
fn strided_memref<T: crate::TypeConstraint>(ty: &Type<'_>, rank: Option<usize>) -> bool {
    let Ok(m) = mlircontext::MemRefType::try_from(ty) else { return false };
    let Some(shape) = m.shape() else { return false };
    rank.is_none_or(|r| shape.len() == r) && m.strides_and_offset().is_some() && memref_elem(ty).is_some_and(T::holds)
}

/// `AnyNon0RankedMemRef`：秩不为 0 的有秩 memref
#[allow(non_camel_case_types)]
pub struct AnyNon0RankedMemRef;

impl crate::TypeConstraint for AnyNon0RankedMemRef {
    fn holds(ty: &Type<'_>) -> bool {
        mlircontext::MemRefType::try_from(ty).ok().and_then(|m| m.shape().map(|s| !s.is_empty())).unwrap_or(false) && *memref_elem(ty).unwrap_or(&Type::Token) != Type::Token
    }

    fn summary() -> String {
        String::from("non-0-ranked.memref of any non-token type values")
    }
}

/// `Strided1DMemRefOf<[T]>`：一维、步长形式的 memref
#[allow(non_camel_case_types)]
pub struct Strided1DMemRefOf<T>(core::marker::PhantomData<T>);

impl<T: crate::TypeConstraint> crate::TypeConstraint for Strided1DMemRefOf<T> {
    fn holds(ty: &Type<'_>) -> bool {
        strided_memref::<T>(ty, Some(1))
    }

    fn summary() -> String {
        format!("1D strided memref of {} values", T::summary())
    }
}

/// `StridedMemRefRankOf<[T], [R]>`：秩为 `R`、步长形式的 memref
#[allow(non_camel_case_types)]
pub struct StridedMemRefRankOf<T, const R: usize>(core::marker::PhantomData<T>);

impl<T: crate::TypeConstraint, const R: usize> crate::TypeConstraint for StridedMemRefRankOf<T, R> {
    fn holds(ty: &Type<'_>) -> bool {
        strided_memref::<T>(ty, Some(R))
    }

    fn summary() -> String {
        format!("strided memref of {} values of rank {R}", T::summary())
    }
}
