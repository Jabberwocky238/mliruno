//! linalg 方言非结构化 op 自己的结构约束（`LinalgOps.cpp`），写在各 op 的 `traits(..)` 里（SPEC 6.4、12.17.3）。报错同上游。
//! 结构化 op（generic 与具名 op）的检查在 `structured.rs`。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Context, Dim, OpId, Shaped, ShapedKind, Type, ValueId};

use super::{Generic, WinogradConv2DFmr};
use crate::{Constraint, SsaCfg, VerifyMsg};

/// 不实现 LinalgOp 接口的 linalg op（其余 linalg op——generic、map / reduce 等、具名 op——都是）
const NOT_LINALG_OPS: [&str; 8] = ["index", "yield", "softmax", "pack", "unpack", "winograd_filter_transform", "winograd_input_transform", "winograd_output_transform"];

/// `op` 是实现 LinalgOp 接口的 linalg op
fn is_linalg_op(ssa: &SsaCfg<'_>, op: OpId) -> bool {
    ssa.op(op).name().strip_prefix("linalg.").is_some_and(|n| !NOT_LINALG_OPS.contains(&n))
}

/// 静态的各维（动态为 [`Dim::DYNAMIC`]）
fn shape(ty: &Type<'_>) -> Option<Vec<i64>> {
    ty.dims()
}

/// 上游 `verifyCompatibleShape`（两组维）：秩相同、静态的维相同
fn compatible(a: &[i64], b: &[i64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| *x == Dim::DYNAMIC || *y == Dim::DYNAMIC || x == y)
}

fn int(a: &Attribute<'_>) -> Option<i64> {
    a.int_value().and_then(|v| i64::try_from(v).ok())
}

/// `linalg.index`：父 op 实现 LinalgOp，维号小于它的循环数（`IndexOp::verify`）。循环数只对 `linalg.generic` 查（取 `iterator_types` 的个数）
pub struct LinalgIndex;

impl Constraint<(&Attribute<'static>,)> for LinalgIndex {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (dim,): (&Attribute<'static>,)) -> Result<(), String> {
        let Some(parent) = ssa.op(op).parent_op().filter(|&p| is_linalg_op(ssa, p)) else {
            return Err(String::from("expected parent op with LinalgOp interface"));
        };
        let Some(g) = ssa.op(parent).get::<Generic>() else { return Ok(()) };
        let loops = match &g.iterator_types {
            Attribute::Array(xs) => xs.len() as i64,
            _ => return Ok(()),
        };
        match int(dim) {
            Some(d) if d >= loops => Err(format!("expected dim ({d}) to be lower than the number of loops ({loops}) of the enclosing LinalgOp")),
            _ => Ok(()),
        }
    }
}

/// `linalg.yield`：父 op 实现 LinalgOp，产出个数与类型同它的输出（最后一组操作数）的元素类型（`YieldOp::verify` / `verifyYield`）
pub struct LinalgYield;

impl Constraint<(&Vec<ValueId>,)> for LinalgYield {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (values,): (&Vec<ValueId>,)) -> Result<(), String> {
        let Some(parent) = ssa.op(op).parent_op() else { return Ok(()) };
        let p = ssa.op(parent);
        if p.regions().len() != 1 || ssa.region(p.regions()[0]).blocks().is_empty() {
            return Err(String::from("expected single non-empty parent region"));
        }
        if !is_linalg_op(ssa, parent) {
            return Err(String::from("expected parent op with LinalgOp interface"));
        }
        // 目标风格的 op：最后一组操作数是输出（outs / init）
        let groups = p.data().group_sizes(mlircontext::Part::Operands).to_vec();
        let n_out = groups.last().copied().unwrap_or(0) as usize;
        let operands = p.operands();
        let outs = &operands[operands.len() - n_out..];
        if values.len() != outs.len() {
            return Err(format!("expected number of yield values ({}) to match the number of inits / outs operands of the enclosing LinalgOp ({})", values.len(), outs.len()));
        }
        for (i, (v, o)) in values.iter().zip(outs).enumerate() {
            let ot = ssa.value(*o).ty();
            let elem = match ot.shaped() {
                Some(s) if s.kind == ShapedKind::MemRef || (s.kind == ShapedKind::Tensor && s.shape.is_some()) => ot.element_type(),
                _ => ot,
            };
            let vt = ssa.value(*v).ty();
            if vt != elem {
                return Err(format!("type of yield operand {} ('{vt}') doesn't match the element type of the enclosing linalg.generic op ('{elem}')", i + 1));
            }
        }
        Ok(())
    }
}

/// `linalg.softmax`：输出形状同输入，维号在秩内（`SoftmaxOp::verify`）
pub struct Softmax;

impl Constraint<(&ValueId, &ValueId, &Attribute<'static>)> for Softmax {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, output, dimension): (&ValueId, &ValueId, &Attribute<'static>)) -> Result<(), String> {
        let (Some(a), Some(b)) = (shape(ssa.value(*input).ty()), shape(ssa.value(*output).ty())) else { return Ok(()) };
        if !compatible(&a, &b) {
            return Err(String::from("incompatible output shape"));
        }
        match int(dimension) {
            Some(d) if d < 0 || d >= a.len() as i64 => Err(String::from("incorrect dimension specified")),
            _ => Ok(()),
        }
    }
}

/// `linalg.pack` / `linalg.unpack` 的通用检查（`commonVerifierPackAndUnPackOp`，上游是 emitError）：`unpacked` 是未打包的一边
/// （pack 的源、unpack 的目标），`packed` 是另一边
fn pack_unpack(ssa: &SsaCfg<'_>, unpacked: ValueId, packed: ValueId, results: usize, inner_tiles: usize, outer_dims_perm: Option<&Attribute<'static>>, inner_dims_pos: &Attribute<'static>, static_tiles: &Attribute<'static>) -> Result<(), VerifyMsg> {
    let (ut, pt) = (ssa.value(unpacked).ty(), ssa.value(packed).ty());
    let (Some(us), Some(ps)) = (ut.shaped(), pt.shaped()) else { return Ok(()) };
    let (Some(ushape), Some(pshape)) = (us.shape.as_ref(), ps.shape.as_ref()) else {
        return Err(VerifyMsg::plain("expected both source and destination to have rank"));
    };
    let tensor = us.kind == ShapedKind::Tensor && ps.kind == ShapedKind::Tensor;
    let buffer = us.kind == ShapedKind::MemRef && ps.kind == ShapedKind::MemRef;
    if !tensor && !buffer {
        return Err(VerifyMsg::plain("mixing tensor and buffer semantics is not allowed"));
    }
    if tensor && results != 1 {
        return Err(VerifyMsg::plain(format!("expected 1 result, got {results}")));
    }
    if buffer && results != 0 {
        return Err(VerifyMsg::plain(format!("expected 0 results, got {results}")));
    }
    let tiles = static_tiles.dense_values().unwrap_or_default();
    let _ = inner_tiles;
    if tiles.contains(&0) {
        return Err(VerifyMsg::plain("invalid zero tile factor"));
    }
    let rank = ushape.len();
    let pos = inner_dims_pos.dense_values().unwrap_or_default();
    let perm = outer_dims_perm.and_then(Attribute::dense_values).unwrap_or_default();
    let invalid = |v: &[i64]| {
        let mut seen = v.to_vec();
        seen.sort_unstable();
        seen.dedup();
        v.len() > rank || seen.len() != v.len() || v.iter().any(|&d| d < 0 || d >= rank as i64)
    };
    if invalid(&pos) {
        return Err(VerifyMsg::plain("invalid inner_dims_pos vector"));
    }
    if invalid(&perm) {
        return Err(VerifyMsg::plain("invalid outer_dims_perm vector"));
    }
    if !perm.is_empty() && perm.len() != rank {
        return Err(VerifyMsg::plain("outer_dims_perm must be a permutation or empty"));
    }
    if tiles.len() > rank {
        return Err(VerifyMsg::plain("tiling factors must be less than or equal to the input rank for pack or output rank for unpack"));
    }
    if tiles.len() != pos.len() {
        return Err(VerifyMsg::plain("tiling factors must equal the number of dimensions to tile"));
    }
    let expected_rank = rank + tiles.len();
    if expected_rank != pshape.len() {
        return Err(VerifyMsg::plain(format!("packed rank != (unpacked rank + num tiling factors), got {} != {expected_rank}", pshape.len())));
    }
    let packed_dims: Vec<i64> = pshape.iter().map(|d| i64::from(d)).collect();
    for (i, (&dim, &tile)) in packed_dims[packed_dims.len() - tiles.len()..].iter().zip(&tiles).enumerate() {
        if tile != Dim::DYNAMIC {
            if dim != tile {
                return Err(VerifyMsg::plain(format!("mismatch in inner tile sizes specified and shaped of tiled dimension in the packed type at index {i}: got {dim} != {tile}")));
            }
        } else if dim != Dim::DYNAMIC {
            return Err(VerifyMsg::plain(format!("mismatch in inner tile sizes specified at index {i}: got static shape {dim} but dynamic tile size")));
        }
    }
    // 上游 PackOp::inferPackedShape
    let mut expected: Vec<i64> = ushape.iter().map(|d| i64::from(d)).collect();
    for (k, &p) in pos.iter().enumerate() {
        let p = p as usize;
        if expected[p] == Dim::DYNAMIC {
            continue;
        }
        if tiles[k] == Dim::DYNAMIC {
            expected[p] = Dim::DYNAMIC;
            continue;
        }
        expected[p] = (expected[p] + tiles[k] - 1).div_euclid(tiles[k]);
    }
    if !perm.is_empty() {
        expected = perm.iter().map(|&i| expected[i as usize]).collect();
    }
    expected.extend(&tiles);
    if !compatible(&expected, &packed_dims) {
        let kind = if tensor { ShapedKind::Tensor } else { ShapedKind::MemRef };
        let make = |dims: &[i64]| Type::Shaped(alloc::boxed::Box::new(Shaped { kind, shape: Some(dims.iter().map(|&d| Dim::from(d)).collect()), elem: us.elem.clone(), extras: Vec::new() }));
        return Err(VerifyMsg::plain(format!("expected '{}' for the packed domain value, got '{}'", make(&expected), make(&packed_dims))));
    }
    Ok(())
}

/// `linalg.unpack`：`UnPackOp::verify`
pub struct UnPack;

type UnPackArgs<'f> = (&'f ValueId, &'f ValueId, &'f Vec<ValueId>, &'f Option<Attribute<'static>>, &'f Attribute<'static>, &'f Attribute<'static>, &'f Vec<Type<'static>>);

impl Constraint<UnPackArgs<'_>> for UnPack {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, dest, inner_tiles, perm, pos, tiles, result): UnPackArgs<'_>) -> Result<(), VerifyMsg> {
        pack_unpack(ssa, *dest, *source, result.len(), inner_tiles.len(), perm.as_ref(), pos, tiles)
    }
}

/// winograd 的 (m, r)
fn fmr(f: &WinogradConv2DFmr) -> (i64, i64) {
    match f {
        WinogradConv2DFmr::F23 => (2, 3),
        WinogradConv2DFmr::F43 => (4, 3),
        WinogradConv2DFmr::F25 => (2, 5),
    }
}

/// `linalg.winograd_filter_transform`：`WinogradFilterTransformOp::verify`（滤波器 (F, H, W, C)，输出 (alphaH, alphaW, C, F)）
pub struct WinogradFilter;

impl Constraint<(&ValueId, &ValueId, &WinogradConv2DFmr)> for WinogradFilter {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (filter, output, f): (&ValueId, &ValueId, &WinogradConv2DFmr)) -> Result<(), String> {
        let (Some(fs), Some(os)) = (shape(ssa.value(*filter).ty()), shape(ssa.value(*output).ty())) else { return Ok(()) };
        if fs.len() != 4 {
            return Ok(());
        }
        let (m, r) = fmr(f);
        let (h, w) = (fs[1], fs[2]);
        if h != r && h != 1 {
            return Err(String::from("expect filter height either equals to r or 1"));
        }
        if w != r && w != 1 {
            return Err(String::from("expect filter width either equals to r or 1"));
        }
        if h == 1 && w == 1 {
            return Err(String::from("expect either filter height or width equals to r"));
        }
        let expected = [if h == r { m + r - 1 } else { 1 }, if w == r { m + r - 1 } else { 1 }, fs[3], fs[0]];
        if !compatible(&expected, &os) {
            return Err(String::from("the output shape is not expected"));
        }
        Ok(())
    }
}

/// `linalg.winograd_input_transform`：`WinogradInputTransformOp::verify`（输入 (N, H, W, C)，输出 (alphaH, alphaW, tileH, tileW, N, C)）
pub struct WinogradInput;

impl Constraint<(&ValueId, &ValueId, &WinogradConv2DFmr)> for WinogradInput {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, output, f): (&ValueId, &ValueId, &WinogradConv2DFmr)) -> Result<(), String> {
        let (Some(is), Some(os)) = (shape(ssa.value(*input).ty()), shape(ssa.value(*output).ty())) else { return Ok(()) };
        if is.len() != 4 || os.len() != 6 {
            return Ok(());
        }
        let (m, r) = fmr(f);
        let tile = m + r - 1;
        let (left, right) = (os[0] != 1, os[1] != 1);
        let mut expected = [is[1]; 6];
        let mut side = |v: i64, transform: bool, alpha: usize, t: usize| {
            if v == Dim::DYNAMIC {
                expected[alpha] = tile;
                expected[t] = Dim::DYNAMIC;
            } else {
                expected[alpha] = if transform { tile } else { 1 };
                expected[t] = if transform { (v - (r - 1)) / m } else { v };
            }
        };
        side(is[1], left, 0, 2);
        side(is[2], right, 1, 3);
        expected[4] = is[0];
        expected[5] = is[3];
        if !compatible(&expected, &os) {
            return Err(String::from("the output shape is not expected"));
        }
        Ok(())
    }
}

/// `linalg.winograd_output_transform`：`WinogradOutputTransformOp::verify`（值 (alphaH, alphaW, tileH, tileW, N, F)，输出 (N, H, W, F)）
pub struct WinogradOutput;

impl Constraint<(&ValueId, &ValueId, &WinogradConv2DFmr)> for WinogradOutput {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (value, output, f): (&ValueId, &ValueId, &WinogradConv2DFmr)) -> Result<(), String> {
        let (Some(vs), Some(os)) = (shape(ssa.value(*value).ty()), shape(ssa.value(*output).ty())) else { return Ok(()) };
        if vs.len() != 6 || os.len() != 4 {
            return Ok(());
        }
        let (m, r) = fmr(f);
        let (vh, vw, th, tw) = (vs[0], vs[1], vs[2], vs[3]);
        let (left, right) = (vh != 1, vw != 1);
        let mut expected = [vh; 4];
        if vh == Dim::DYNAMIC || th == Dim::DYNAMIC {
            expected[1] = Dim::DYNAMIC;
        } else {
            if vh != if left { m + r - 1 } else { 1 } {
                return Err(String::from("expect input height equals to input tile size"));
            }
            expected[1] = if left { m } else { 1 } * th;
        }
        if vw == Dim::DYNAMIC || tw == Dim::DYNAMIC {
            expected[2] = Dim::DYNAMIC;
        } else {
            if vw != if right { m + r - 1 } else { 1 } {
                return Err(String::from("expect input width equals to input tile size"));
            }
            expected[2] = if right { m } else { 1 } * tw;
        }
        expected[0] = vs[4];
        expected[3] = vs[5];
        if !compatible(&expected, &os) {
            return Err(String::from("the output shape is not expected"));
        }
        Ok(())
    }
}
