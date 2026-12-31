//! linalg 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `LinalgOps.cpp`。报错同上游。
//!
//! `#[mlir::linalg_named]` 给每个命名 op 生成 `traits(StructuredMaps(..))` 与 `verify(StructuredOp(..))`。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, Context, ShapedKind, Ty, TypeData};

use crate::{AffineBin as Bin, AffineExpr, AffineMap, Const, Constraint, Printer, Shaped, VerifyMsg};
use crate::dialects::linalg::{NamedParts, WinogradConv2DFmr};

/// indexing map 与循环范围的检查，`traits` 与 `verifys` 里的约束共用
pub(crate) struct LoopMaps;

impl LoopMaps {
    /// 操作数的秩（非 shaped 为 0）
    pub(crate) fn rank(ctx: &Context, ty: Ty) -> usize {
        Shaped::of(ty, ctx).and_then(|s| s.rank()).unwrap_or(0)
    }

    /// 上游 `IndexingMapOpInterface::verifyImpl` 与循环维数一致的部分
    pub(crate) fn check_maps(ctx: &Context, operands: &[Ty], maps: &[AffineMap]) -> Result<(), String> {
        LoopMaps::pure(ctx, operands)?;
        if maps.len() != operands.len() {
            return Err(format!("expected the number of indexing_map ({}) to be equal to the number of input/output operands ({})", maps.len(), operands.len()));
        }
        for (k, (m, &v)) in maps.iter().zip(operands).enumerate() {
            if m.syms != 0 {
                return Err(format!("unexpected symbols in indexing_map #{k}"));
            }
            let r = LoopMaps::rank(ctx, v);
            if m.results.len() != r {
                return Err(format!("expected operand #{k} rank ({r}) to match the result rank of indexing_map ({})", m.results.len()));
            }
        }
        let loops = maps.first().map_or(0, |m| m.dims);
        for (k, m) in maps.iter().enumerate() {
            if m.dims != loops {
                return Err(format!("expected indexing_map #{k} to have {loops} dim(s) to match the number of loops"));
            }
        }
        LoopMaps::loop_ranges(ctx, operands, maps, loops)
    }

    /// 上游 `IndexingMapOpInterface::verifyImpl` 的形状一致：各循环维的范围取第一个恰为该维的结果所在的形状大小
    /// （`getShapesToLoopsMap`，取不全即不可逆，此时不查），再按 maps 推出每个操作数各维的范围与它的形状比对
    pub(crate) fn loop_ranges(ctx: &Context, operands: &[Ty], maps: &[AffineMap], loops: u32) -> Result<(), String> {
        let shapes: Vec<Vec<i64>> = operands.iter().map(|&v| Shaped::dims_of(v, ctx).unwrap_or_default()).collect();
        let mut end: Vec<Option<i64>> = (0..loops).map(|_| None).collect();
        for (m, sh) in maps.iter().zip(&shapes) {
            for (r, &size) in m.results.iter().zip(sh) {
                if let AffineExpr::Dim(d) = r {
                    if let Some(slot) = end.get_mut(usize::try_from(*d).unwrap_or(usize::MAX)) {
                        slot.get_or_insert(size);
                    }
                }
            }
        }
        let Some(end) = end.into_iter().collect::<Option<Vec<i64>>>() else { return Ok(()) };
        if end.contains(&Shaped::DYNAMIC) {
            return Ok(());
        }
        let last: Vec<i64> = end.iter().map(|n| n - 1).collect();
        let first = alloc::vec![0i64; last.len()];
        for (k, (m, sh)) in maps.iter().zip(&shapes).enumerate() {
            for (dim, (r, &size)) in m.results.iter().zip(sh).enumerate() {
                if size == Shaped::DYNAMIC || size == 0 {
                    continue;
                }
                let (Some(a), Some(b)) = (LoopMaps::eval(r, &first), LoopMaps::eval(r, &last)) else { continue };
                if a.min(b) < 0 {
                    return Err(format!("unexpected result less than 0 at expression #{dim} in {m}"));
                }
                let inferred = a.max(b) + 1;
                if matches!(r, AffineExpr::Dim(_)) {
                    if inferred != size {
                        return Err(format!("inferred input/output operand #{k} has shape's dimension #{dim} to be {inferred}, but found {size}"));
                    }
                } else if inferred > size {
                    return Err(format!("inferred input/output operand #{k} has shape's dimension #{dim} to be greater than or equal to {inferred}, but found {size}"));
                }
            }
        }
        Ok(())
    }

    /// 循环维取值 `vals` 下表达式的值
    pub(crate) fn eval(e: &AffineExpr, vals: &[i64]) -> Option<i64> {
        Some(match e {
            AffineExpr::Dim(d) => *vals.get(usize::try_from(*d).ok()?)?,
            AffineExpr::Const(c) => *c,
            AffineExpr::Sym(_) => return None,
            AffineExpr::Bin(op, a, b) => {
                let (a, b) = (LoopMaps::eval(a, vals)?, LoopMaps::eval(b, vals)?);
                match op {
                    Bin::Add => a.checked_add(b)?,
                    Bin::Mul => a.checked_mul(b)?,
                    Bin::Mod => a.checked_rem_euclid(b)?,
                    Bin::FloorDiv => a.checked_div_euclid(b)?,
                    Bin::CeilDiv => -((-a).checked_div_euclid(b)?),
                }
            }
        })
    }

    /// 操作数里张量与缓冲不混用；上游 `verifyStructuredOpInterface` 先查它，再比对 maps
    pub(crate) fn pure(ctx: &Context, operands: &[Ty]) -> Result<(), String> {
        let has = |kind| operands.iter().any(|&t| LoopMaps::kind(ctx, t) == Some(kind));
        if has(ShapedKind::Tensor) && has(ShapedKind::MemRef) {
            return Err(String::from("expected to have pure tensor or buffer semantics"));
        }
        Ok(())
    }

    fn kind(ctx: &Context, ty: Ty) -> Option<ShapedKind> {
        Shaped::of(ty, ctx).map(|s| s.kind)
    }
}

/// 上游 `verifyCompatibleShape`（两组维）：秩相同、静态的维相同
fn compatible(a: &[i64], b: &[i64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| *x == Shaped::DYNAMIC || *y == Shaped::DYNAMIC || x == y)
}

/// `linalg.softmax`：输出形状同输入，维号在秩内（`SoftmaxOp::verify`）
pub struct Softmax;

impl Constraint<(Ty, Ty, &Attr)> for Softmax {
    fn check(ctx: &Context, (input, output, dimension): (Ty, Ty, &Attr)) -> Result<(), String> {
        let (Some(a), Some(b)) = (Shaped::dims_of(input, ctx), Shaped::dims_of(output, ctx)) else { return Ok(()) };
        if !compatible(&a, &b) {
            return Err(String::from("incompatible output shape"));
        }
        match ctx.attr_data(*dimension).as_i64() {
            Some(d) if d < 0 || d >= a.len() as i64 => Err(String::from("incorrect dimension specified")),
            _ => Ok(()),
        }
    }
}

/// `linalg.pack` / `linalg.unpack` 的通用检查（`commonVerifierPackAndUnPackOp`，上游是 emitError）：`unpacked` 是未打包的一边
/// （pack 的源、unpack 的目标），`packed` 是另一边
fn pack_unpack(ctx: &Context, unpacked: Ty, packed: Ty, results: usize, inner_tiles: usize, outer_dims_perm: Option<Attr>, inner_dims_pos: Attr, static_tiles: Attr) -> Result<(), VerifyMsg> {
    let (ut, pt) = (unpacked, packed);
    let (Some(us), Some(ps)) = (Shaped::of(ut, ctx), Shaped::of(pt, ctx)) else { return Ok(()) };
    let (Some(ushape), Some(pshape)) = (us.dims(), ps.dims()) else {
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
    let tiles = Const::ints_of(ctx, static_tiles).unwrap_or_default();
    let _ = inner_tiles;
    if tiles.contains(&0) {
        return Err(VerifyMsg::plain("invalid zero tile factor"));
    }
    let rank = ushape.len();
    let pos = Const::ints_of(ctx, inner_dims_pos).unwrap_or_default();
    let perm = outer_dims_perm.and_then(|a| Const::ints_of(ctx, a)).unwrap_or_default();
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
    for (i, (&dim, &tile)) in pshape[pshape.len() - tiles.len()..].iter().zip(&tiles).enumerate() {
        if tile != Shaped::DYNAMIC {
            if dim != tile {
                return Err(VerifyMsg::plain(format!("mismatch in inner tile sizes specified and shaped of tiled dimension in the packed type at index {i}: got {dim} != {tile}")));
            }
        } else if dim != Shaped::DYNAMIC {
            return Err(VerifyMsg::plain(format!("mismatch in inner tile sizes specified at index {i}: got static shape {dim} but dynamic tile size")));
        }
    }
    // 上游 PackOp::inferPackedShape
    let mut expected = ushape;
    for (k, &p) in pos.iter().enumerate() {
        let p = p as usize;
        if expected[p] == Shaped::DYNAMIC {
            continue;
        }
        if tiles[k] == Shaped::DYNAMIC {
            expected[p] = Shaped::DYNAMIC;
            continue;
        }
        expected[p] = (expected[p] + tiles[k] - 1).div_euclid(tiles[k]);
    }
    if !perm.is_empty() {
        expected = perm.iter().map(|&i| expected[i as usize]).collect();
    }
    expected.extend(&tiles);
    if !compatible(&expected, &pshape) {
        let kind = if tensor { ShapedKind::Tensor } else { ShapedKind::MemRef };
        let make = |dims: &[i64]| Printer::type_text(ctx, ctx.ty(TypeData::Shaped { kind, shape: Some(dims.iter().map(|&d| Shaped::dim(d)).collect()), elem: us.elem, extras: Default::default() }));
        return Err(VerifyMsg::plain(format!("expected '{}' for the packed domain value, got '{}'", make(&expected), make(&pshape))));
    }
    Ok(())
}

/// `linalg.unpack`：`UnPackOp::verify`
pub struct UnPack;

type UnPackArgs<'f> = (Ty, Ty, &'f [Ty], &'f Option<Attr>, &'f Attr, &'f Attr, &'f [Ty]);

impl Constraint<UnPackArgs<'_>> for UnPack {
    fn check(ctx: &Context, (source, dest, inner_tiles, perm, pos, tiles, result): UnPackArgs<'_>) -> Result<(), VerifyMsg> {
        pack_unpack(ctx, dest, source, result.len(), inner_tiles.len(), *perm, *pos, *tiles)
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

impl Constraint<(Ty, Ty, &WinogradConv2DFmr)> for WinogradFilter {
    fn check(ctx: &Context, (filter, output, f): (Ty, Ty, &WinogradConv2DFmr)) -> Result<(), String> {
        let (Some(fs), Some(os)) = (Shaped::dims_of(filter, ctx), Shaped::dims_of(output, ctx)) else { return Ok(()) };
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

impl Constraint<(Ty, Ty, &WinogradConv2DFmr)> for WinogradInput {
    fn check(ctx: &Context, (input, output, f): (Ty, Ty, &WinogradConv2DFmr)) -> Result<(), String> {
        let (Some(is), Some(os)) = (Shaped::dims_of(input, ctx), Shaped::dims_of(output, ctx)) else { return Ok(()) };
        if is.len() != 4 || os.len() != 6 {
            return Ok(());
        }
        let (m, r) = fmr(f);
        let tile = m + r - 1;
        let (left, right) = (os[0] != 1, os[1] != 1);
        let mut expected = [is[1]; 6];
        let mut side = |v: i64, transform: bool, alpha: usize, t: usize| {
            if v == Shaped::DYNAMIC {
                expected[alpha] = tile;
                expected[t] = Shaped::DYNAMIC;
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

impl Constraint<(Ty, Ty, &WinogradConv2DFmr)> for WinogradOutput {
    fn check(ctx: &Context, (value, output, f): (Ty, Ty, &WinogradConv2DFmr)) -> Result<(), String> {
        let (Some(vs), Some(os)) = (Shaped::dims_of(value, ctx), Shaped::dims_of(output, ctx)) else { return Ok(()) };
        if vs.len() != 6 || os.len() != 4 {
            return Ok(());
        }
        let (m, r) = fmr(f);
        let (vh, vw, th, tw) = (vs[0], vs[1], vs[2], vs[3]);
        let (left, right) = (vh != 1, vw != 1);
        let mut expected = [vh; 4];
        if vh == Shaped::DYNAMIC || th == Shaped::DYNAMIC {
            expected[1] = Shaped::DYNAMIC;
        } else {
            if vh != if left { m + r - 1 } else { 1 } {
                return Err(String::from("expect input height equals to input tile size"));
            }
            expected[1] = if left { m } else { 1 } * th;
        }
        if vw == Shaped::DYNAMIC || tw == Shaped::DYNAMIC {
            expected[2] = Shaped::DYNAMIC;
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

/// 写了（或缺省填上）的 `indexing_maps`：个数等于操作数个数、没有符号、维数一致、结果个数等于操作数的秩
pub struct StructuredMaps;

impl Constraint<(&[Ty], &[Ty], &Option<Attr>)> for StructuredMaps {
    fn check(ctx: &Context, (ins, outs, maps): (&[Ty], &[Ty], &Option<Attr>)) -> Result<(), String> {
        let Some(maps) = maps.and_then(|a| NamedParts::maps_of(ctx, a)) else { return Ok(()) };
        LoopMaps::check_maps(ctx, &[ins, outs].concat(), &maps)
    }
}

/// 逐元素命名 op（秩多态）：标量操作数的 map 没有结果，其余是输出秩的恒等 map
pub struct ElementwiseMaps;

impl Constraint<(&[Ty], &[Ty])> for ElementwiseMaps {
    fn check(ctx: &Context, (ins, outs): (&[Ty], &[Ty])) -> Result<(), String> {
        let operands = [ins, outs].concat();
        let Some(&out) = outs.first() else { return Ok(()) };
        let r = u32::try_from(LoopMaps::rank(ctx, out)).unwrap_or(0);
        let maps: Vec<AffineMap> = operands
            .iter()
            .map(|&v| {
                let results = if Shaped::of(v, ctx).is_some() { (0..r).map(AffineExpr::Dim).collect() } else { Vec::new() };
                AffineMap { dims: r, syms: 0, results }
            })
            .collect();
        LoopMaps::check_maps(ctx, &operands, &maps)
    }
}

/// 表达式里有没有循环维 `d`（上游 `isFunctionOfDim`）
fn involves(e: &AffineExpr, d: u32) -> bool {
    match e {
        AffineExpr::Dim(x) => *x == d,
        AffineExpr::Bin(_, a, b) => involves(a, d) || involves(b, d),
        _ => false,
    }
}

/// `dims` 维、结果为各维的 map
fn map_of(dims: u32, results: &[u32]) -> AffineMap {
    AffineMap { dims, syms: 0, results: results.iter().map(|&d| AffineExpr::Dim(d)).collect() }
}

/// 结果都在缺省 map 的结果里（上游 `areResultExprsSubsetOf`）
fn subset(m: &AffineMap, default: &AffineMap) -> bool {
    m.results.iter().all(|r| default.results.contains(r))
}

/// 写了的 maps；与缺省相同（没有自定义）时为 `None`
fn user_maps(ctx: &Context, maps: &Option<Attr>, defaults: &[AffineMap]) -> Option<Vec<AffineMap>> {
    let maps = NamedParts::maps_of(ctx, (*maps)?)?;
    (maps != defaults).then_some(maps)
}

/// `linalg.matmul`
pub struct MatmulMaps;

impl Constraint<(&Option<Attr>,)> for MatmulMaps {
    fn check(ctx: &Context, (maps,): (&Option<Attr>,)) -> Result<(), String> {
        let defaults = [map_of(3, &[0, 2]), map_of(3, &[2, 1]), map_of(3, &[0, 1])];
        let Some(maps) = user_maps(ctx, maps, &defaults) else { return Ok(()) };
        for i in 0..2 {
            let (Some(m), d) = (maps.get(i), &defaults[i]) else { continue };
            if !subset(m, d) {
                return Err(String::from("Unexpected dim expression in map result."));
            }
            if m.results.len() < d.results.len() && !(m.results.len() == 1 && involves(&m.results[0], m.dims.saturating_sub(1))) {
                return Err(String::from("Invalid broadcast requested, should be (d2)."));
            }
        }
        Ok(())
    }
}

/// 上游 `isValidLhsRhsBroadcastMap`（batch_matmul / batch_reduce_matmul）：批、m、n、k 是 d0..d3
fn batch_broadcast_ok(m: &AffineMap, lhs: bool) -> bool {
    match &m.results[..] {
        [e] => involves(e, 3),
        [a, b] if lhs => (involves(a, 0) || involves(a, 1)) && involves(b, 3),
        [a, b] => (involves(a, 0) && involves(b, 3)) || (involves(a, 3) && involves(b, 2)),
        _ => false,
    }
}

/// 上游 `verifyExtendedBatchVariantMatmulSemantic`；`reduce` 为 batch_reduce_matmul（输出是二维）
fn batch_maps(maps: &[AffineMap], defaults: &[AffineMap; 3], reduce: bool) -> Result<(), String> {
    if maps.len() != 3 {
        return Err(String::from("Indexing_map attribute must have 3 affine maps."));
    }
    for (i, (m, d)) in maps.iter().zip(defaults).enumerate() {
        if i == 2 {
            let want = if reduce { 2 } else { 3 };
            if m.results.len() != want {
                return Err(format!("expects {want} dims, but got ({}).", m.results.len()));
            }
            let ok = if reduce { involves(&m.results[0], 1) && involves(&m.results[1], 2) } else { (0..3).all(|k| involves(&m.results[k], u32::try_from(k).unwrap_or(0))) };
            if !ok {
                return Err(String::from("Invalid output map result dimension."));
            }
            continue;
        }
        if !subset(m, d) {
            return Err(String::from("Unexpected result dim expression (outside the set of default result dims)."));
        }
        if m.results.len() > 3 {
            return Err(String::from("no. of result dim expressions exceeds 3."));
        }
        if m.results.len() < d.results.len() {
            if !batch_broadcast_ok(m, i == 0) {
                return Err(String::from("Invalid broadcast requested."));
            }
        } else if !m.results.first().is_some_and(|e| involves(e, 0)) {
            return Err(String::from("Invalid batch dimension expression."));
        }
    }
    Ok(())
}

/// `linalg.batch_matmul`
pub struct BatchMatmulMaps;

impl Constraint<(&Option<Attr>,)> for BatchMatmulMaps {
    fn check(ctx: &Context, (maps,): (&Option<Attr>,)) -> Result<(), String> {
        let defaults = [map_of(4, &[0, 1, 3]), map_of(4, &[0, 3, 2]), map_of(4, &[0, 1, 2])];
        match user_maps(ctx, maps, &defaults) {
            Some(m) => batch_maps(&m, &defaults, false),
            None => Ok(()),
        }
    }
}

/// `linalg.batch_reduce_matmul`
pub struct BatchReduceMatmulMaps;

impl Constraint<(&Option<Attr>,)> for BatchReduceMatmulMaps {
    fn check(ctx: &Context, (maps,): (&Option<Attr>,)) -> Result<(), String> {
        let defaults = [map_of(4, &[0, 1, 3]), map_of(4, &[0, 3, 2]), map_of(4, &[1, 2])];
        match user_maps(ctx, maps, &defaults) {
            Some(m) => batch_maps(&m, &defaults, true),
            None => Ok(()),
        }
    }
}
