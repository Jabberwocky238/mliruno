//! `transform.gpu.map_forall_to_blocks` and `transform.gpu.map_nested_forall_to_threads`
//! (GPUTransformOps.cpp, GPU/TransformOps/Utils.cpp): `scf.forall` loops mapped to the block,
//! warpgroup, warp, thread or lane ids of a `gpu.launch`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::interfaces::transform_interfaces::TransformOpInterface;
use mlirformat::interfaces::types::{Diagnosed, Ofr, Payload, TransformResults, TransformState};
use mlirformat::interfaces::Implementations;
use mlirformat::transform::{MapForallToBlocks, MapNestedForallToThreads};
use mlirformat::{arith, gpu, gpu_hand, math, scf, AffineExpr, AffineMap, Attribute, Type};

use crate::{Body, BodyCx, Def, OpId, Rewriter, ValueId};

pub(super) fn implement(i: &mut Implementations) {
    mlirformat::implement!(i, BodyCx, MapForallToBlocks: TransformOpInterface);
    mlirformat::implement!(i, BodyCx, MapNestedForallToThreads: TransformOpInterface);
}

const MAX_TOTAL_BLOCKDIM: i64 = 1024;
const MAX_BLOCKDIM: [i64; 3] = [1024, 1024, 64];
const MAX_TOTAL_GRIDDIM: i64 = 2147483647;
const MAX_GRIDDIM: [i64; 3] = [2147483647, 65535, 65535];
const WARPS_PER_GROUP: i64 = 4;
/// `MappingId::LinearDim0`
const LINEAR_DIM0: i64 = 3;
/// `getMaxEnumValForMappingId`
const MAX_MAPPING_ID: i64 = 12;
/// `GPUMappingMaskAttr::getMaxNumPhysicalIds`
const MASK_IDS: i64 = 64;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Block,
    Warpgroup,
    Warp,
    Thread,
    Lane,
}

/// A `DeviceMappingAttrInterface`: its kind and `MappingId`
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Mapping {
    kind: Kind,
    id: i64,
}

impl Mapping {
    fn linear(self) -> bool {
        self.id >= LINEAR_DIM0
    }

    fn relative(self) -> usize {
        (if self.linear() { self.id - LINEAR_DIM0 } else { self.id }) as usize
    }
}

/// An entry of a `mapping` array
enum Device {
    Map(Mapping),
    Mask(u64),
}

fn device(a: &Attribute<'_>) -> Option<Device> {
    let s = format!("{a}");
    let (name, rest) = s.strip_prefix("#gpu.")?.split_once('<')?;
    let body = rest.strip_suffix('>')?.trim();
    if name == "mask" {
        let hex = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X"));
        return match hex {
            Some(h) => u64::from_str_radix(h, 16).ok(),
            None => body.parse().ok(),
        }
        .map(Device::Mask);
    }
    let kind = match name {
        "block" => Kind::Block,
        "warpgroup" => Kind::Warpgroup,
        "warp" => Kind::Warp,
        "thread" => Kind::Thread,
        "lane" => Kind::Lane,
        _ => return None,
    };
    let id = match body {
        "x" => 0,
        "y" => 1,
        "z" => 2,
        l => LINEAR_DIM0 + l.strip_prefix("linear_dim_")?.parse::<i64>().ok()?,
    };
    Some(Device::Map(Mapping { kind, id }))
}

/// What an `scf.forall` to map is
struct Forall {
    op: OpId,
    mapping: Option<Vec<String>>,
    maps: Vec<Mapping>,
    masks: Vec<u64>,
    upper: Option<Vec<i64>>,
    normalized: bool,
    rank: usize,
    results: usize,
}

impl Forall {
    fn of(b: &Body<'_>, op: OpId) -> Option<Self> {
        let f = b[op].typed::<scf::ForallOp>()?;
        let statics = crate::view_like::statics;
        let mixed = |s: &Attribute<'_>, d: &[ValueId]| -> Vec<Option<i64>> {
            let mut it = d.iter();
            statics(s).into_iter().map(|c| if c == mlirformat::Dim::DYNAMIC { it.next().and_then(|v| b.int_constant(*v)).map(|v| v as i64) } else { Some(c) }).collect()
        };
        let lower = mixed(&f.static_lower_bound, &f.dynamic_lower_bound);
        let upper = mixed(&f.static_upper_bound, &f.dynamic_upper_bound);
        let step = mixed(&f.static_step, &f.dynamic_step);
        let normalized = lower.iter().all(|l| *l == Some(0)) && step.iter().all(|s| *s == Some(1));
        let (mut maps, mut masks) = (Vec::new(), Vec::new());
        let mapping = match &f.mapping {
            Some(Attribute::Array(xs)) => {
                for x in xs {
                    match device(x) {
                        Some(Device::Map(m)) => maps.push(m),
                        Some(Device::Mask(m)) => masks.push(m),
                        None => {}
                    }
                }
                Some(xs.iter().map(|x| format!("{x}")).collect())
            }
            _ => None,
        };
        Some(Forall { op, mapping, maps, masks, upper: upper.into_iter().collect(), normalized, rank: lower.len(), results: f.results.len() })
    }

    fn linear(&self) -> bool {
        self.maps.first().is_some_and(|m| m.linear())
    }

    fn mask(&self) -> Option<u64> {
        self.masks.first().copied()
    }
}

fn definite(op: OpId, m: impl Into<String>) -> Diagnosed {
    Diagnosed::Definite(Some(op), m.into())
}

/// `checkMappingAttributeTypes`
fn check_mapping_types(op: OpId, f: &Forall, blocks: bool) -> Result<(), Diagnosed> {
    let Some(mapping) = &f.mapping else { return Err(definite(op, "scf.forall op requires a mapping attribute")) };
    let has = |k: Kind| f.maps.iter().any(|m| m.kind == k);
    let count = [Kind::Block, Kind::Warpgroup, Kind::Warp, Kind::Thread, Kind::Lane].into_iter().filter(|k| has(*k)).count();
    if count > 1 {
        return Err(definite(op, "cannot mix different mapping types, use nesting"));
    }
    if blocks && !has(Kind::Block) {
        return Err(definite(op, "scf.forall op requires a mapping attribute of kind 'block'"));
    }
    if !blocks && !has(Kind::Lane) && !has(Kind::Thread) && !has(Kind::Warp) && !has(Kind::Warpgroup) {
        return Err(definite(op, "scf.forall op requires a mapping attribute of kind 'thread' or 'warp'"));
    }
    for (i, a) in mapping.iter().enumerate() {
        if mapping[..i].contains(a) {
            return Err(definite(op, "duplicate attribute, cannot map different loops to the same mapping id"));
        }
    }
    if f.maps.iter().any(|m| m.linear()) && !f.maps.iter().all(|m| m.linear()) {
        return Err(definite(op, "cannot mix linear and non-linear mapping modes"));
    }
    if f.mask().is_some() && !f.linear() {
        return Err(definite(op, "device masking is only available in linear mapping mode"));
    }
    Ok(())
}

/// `verifyGpuMapping`
fn verify_mapping(op: OpId, f: &Forall, blocks: bool) -> Result<(), Diagnosed> {
    check_mapping_types(op, f, blocks)?;
    if !f.normalized {
        return Err(definite(op, "unsupported non-normalized loops"));
    }
    if f.results > 0 {
        return Err(definite(op, "only bufferized scf.forall can be mapped"));
    }
    let max = if f.linear() { MAX_MAPPING_ID - 2 } else { 3 };
    if f.rank as i64 > max {
        return Err(definite(op, format!("scf.forall with rank > {max} does not lower for the specified mapping attribute type")));
    }
    if f.upper.is_none() {
        return Err(definite(op, "requires statically sized, normalized forall op"));
    }
    Ok(())
}

/// A `GpuIdBuilder`
struct IdBuilder {
    kind: Kind,
    linear: bool,
    mask: Option<u64>,
    /// The ids one mapping id spans: the threads of a warp or warpgroup
    multiplicity: i64,
}

impl IdBuilder {
    /// `mappingAttributes`
    fn attributes(&self) -> Vec<Mapping> {
        let ids = if self.linear || self.kind == Kind::Lane { LINEAR_DIM0..=MAX_MAPPING_ID } else { 0..=2 };
        ids.map(|id| Mapping { kind: self.kind, id }).collect()
    }

    fn thread(&self) -> bool {
        self.kind != Kind::Block
    }

    /// The `ThreadIdOp` or `BlockIdOp` of dimension `d`
    fn id(&self, rw: &mut Rewriter<'_, '_>, d: &str) -> ValueId {
        let dimension = Attribute::dialect_with("gpu", format_args!("dim {d}"));
        if self.thread() {
            rw.put(gpu::ThreadIdOp { dimension, result: Type::Index, ..Default::default() })
        } else {
            rw.put(gpu::BlockIdOp { dimension, result: Type::Index, ..Default::default() })
        }
    }

    /// `idBuilder`: the mapping ids and the predicates of the active ones
    fn build(&self, rw: &mut Rewriter<'_, '_>, sizes: &[i64], basis: &[i64]) -> Result<(Vec<ValueId>, Vec<ValueId>), String> {
        match (self.kind, self.linear) {
            (Kind::Lane, _) => self.lanes(rw, sizes, basis),
            (_, true) => self.linear_ids(rw, sizes, basis),
            (_, false) => self.ids_3d(rw, sizes, basis),
        }
    }

    /// `buildLinearId`
    fn linear_id(&self, rw: &mut Rewriter<'_, '_>, basis: &[i64]) -> ValueId {
        let ids = [self.id(rw, "x"), self.id(rw, "y"), self.id(rw, "z")];
        let (d0, d1, d2, s0, s1) = (AffineExpr::Dim(0), AffineExpr::Dim(1), AffineExpr::Dim(2), AffineExpr::Sym(0), AffineExpr::Sym(1));
        let e = d0.add(d1.mul(s0.clone())).add(d2.mul(s0).mul(s1));
        let map = AffineMap { dims: 3, syms: 2, results: vec![e] };
        let r = rw.composed_folded_apply(map, &[Ofr::V(ids[0]), Ofr::V(ids[1]), Ofr::V(ids[2]), Ofr::C(basis[0]), Ofr::C(basis[1])]);
        value(rw, r)
    }

    /// The delinearized ids of `linear` over `sizes`
    fn delinearize(rw: &mut Rewriter<'_, '_>, linear: ValueId, sizes: &[i64]) -> Vec<ValueId> {
        let reverse: Vec<i64> = sizes.iter().rev().copied().collect();
        let mut strides = vec![1i64; reverse.len()];
        for i in (0..reverse.len().saturating_sub(1)).rev() {
            strides[i] = strides[i + 1] * reverse[i + 1];
        }
        let mut e = AffineExpr::Dim(0);
        let mut exprs = Vec::new();
        for s in strides {
            exprs.push(e.clone().floor_div(AffineExpr::Const(s)));
            e = e.modulo(AffineExpr::Const(s));
        }
        exprs.into_iter().rev().map(|e| rw.composed_apply(AffineMap { dims: 1, syms: 0, results: vec![e] }, &[Ofr::V(linear)])).collect()
    }

    /// `commonLinearIdBuilderFn`
    fn linear_ids(&self, rw: &mut Rewriter<'_, '_>, sizes: &[i64], basis: &[i64]) -> Result<(Vec<ValueId>, Vec<ValueId>), String> {
        if self.mask.is_some() && basis.iter().product::<i64>() > MASK_IDS * self.multiplicity {
            return Err(format!("mask representation too short to capture all physical ids: {MASK_IDS}"));
        }
        let physical = self.linear_id(rw, basis);
        let scaled = rw.composed_folded_apply(AffineMap { dims: 1, syms: 0, results: vec![AffineExpr::Dim(0).floor_div(AffineExpr::Const(self.multiplicity))] }, &[Ofr::V(physical)]);
        let mut scaled = value(rw, scaled);
        let mut scaled_i64 = None;
        if let Some(mask) = self.mask {
            let i64t = Type::int(64);
            let s = rw.put(arith::IndexCastUI { input: scaled, in_ty: Type::Index, out: i64t.clone(), ..Default::default() });
            scaled_i64 = Some(s);
            let logical = logical_id(rw, mask, s);
            scaled = rw.put(arith::IndexCastUI { input: logical, in_ty: i64t, out: Type::Index, ..Default::default() });
        }
        let ids = Self::delinearize(rw, scaled, sizes);
        let predicates = match (self.mask, scaled_i64) {
            (Some(mask), Some(s)) => vec![active_predicate(rw, mask, s)],
            _ => predicates(rw, &[physical], &[sizes.iter().product::<i64>() * self.multiplicity], &[basis.iter().product::<i64>()])?,
        };
        Ok((ids, predicates))
    }

    /// `common3DIdBuilderFn`
    fn ids_3d(&self, rw: &mut Rewriter<'_, '_>, sizes: &[i64], basis: &[i64]) -> Result<(Vec<ValueId>, Vec<ValueId>), String> {
        let ids = vec![self.id(rw, "x"), self.id(rw, "y"), self.id(rw, "z")];
        let mut scaled = ids.clone();
        let s = rw.composed_folded_apply(AffineMap { dims: 1, syms: 0, results: vec![AffineExpr::Dim(0).floor_div(AffineExpr::Const(self.multiplicity))] }, &[Ofr::V(ids[0])]);
        scaled[0] = value(rw, s);
        let mut in_basis = sizes.to_vec();
        in_basis[0] *= self.multiplicity;
        let p = predicates(rw, &ids, &in_basis, basis)?;
        Ok((scaled, p))
    }

    /// `laneIdBuilderFn`
    fn lanes(&self, rw: &mut Rewriter<'_, '_>, sizes: &[i64], basis: &[i64]) -> Result<(Vec<ValueId>, Vec<ValueId>), String> {
        let physical = self.linear_id(rw, basis);
        let lane = rw.composed_folded_apply(AffineMap { dims: 1, syms: 0, results: vec![AffineExpr::Dim(0).modulo(AffineExpr::Const(self.multiplicity))] }, &[Ofr::V(physical)]);
        let lane = value(rw, lane);
        let ids = Self::delinearize(rw, lane, sizes);
        let p = predicates(rw, &[lane], &[sizes.iter().product::<i64>()], &[basis.iter().product::<i64>()])?;
        Ok((ids, p))
    }
}

fn index(rw: &mut Rewriter<'_, '_>, v: i64) -> ValueId {
    rw.put(arith::Constant { value: Attribute::index(v), result: Type::Index, ..Default::default() })
}

fn i64_const(rw: &mut Rewriter<'_, '_>, v: i64) -> ValueId {
    rw.put(arith::Constant { value: Attribute::i64(v), result: Type::int(64), ..Default::default() })
}

/// `getValueOrCreateConstantIndexOp`
fn value(rw: &mut Rewriter<'_, '_>, o: Ofr) -> ValueId {
    match o {
        Ofr::V(v) => v,
        Ofr::C(c) => index(rw, c),
    }
}

/// `GPUMappingMaskAttr::createLogicalLinearMappingId`
fn logical_id(rw: &mut Rewriter<'_, '_>, mask: u64, physical: ValueId) -> ValueId {
    let t = Type::int(64);
    let m = i64_const(rw, mask as i64);
    let one = i64_const(rw, 1);
    let filter = rw.put(arith::ShLI { lhs: one, rhs: physical, result: t.clone(), ..Default::default() });
    let filter = rw.put(arith::SubI { lhs: filter, rhs: one, result: t.clone(), ..Default::default() });
    let filtered = rw.put(arith::AndI { lhs: m, rhs: filter, result: t.clone(), ..Default::default() });
    rw.put(math::CtPopOp { operand: filtered, result: t, ..Default::default() })
}

/// `GPUMappingMaskAttr::createIsActiveIdPredicate`
fn active_predicate(rw: &mut Rewriter<'_, '_>, mask: u64, physical: ValueId) -> ValueId {
    let t = Type::int(64);
    let m = i64_const(rw, mask as i64);
    let one = i64_const(rw, 1);
    let filter = rw.put(arith::ShLI { lhs: one, rhs: physical, result: t.clone(), ..Default::default() });
    let filtered = rw.put(arith::AndI { lhs: m, rhs: filter, result: t.clone(), ..Default::default() });
    let zero = i64_const(rw, 0);
    rw.put(arith::CmpI { predicate: arith::CmpIPredicate::ne, lhs: filtered, rhs: zero, ty: t, result: Type::int(1), ..Default::default() })
}

/// `buildPredicates`
fn predicates(rw: &mut Rewriter<'_, '_>, ids: &[ValueId], active: &[i64], available: &[i64]) -> Result<Vec<ValueId>, String> {
    let mut out = Vec::new();
    for ((id, a), av) in ids.iter().zip(active).zip(available) {
        if a > av {
            return Err(String::from(
                "Trying to map to fewer GPU threads than loop iterations but overprovisioning is not yet supported. Try additional tiling before mapping or map to more threads.",
            ));
        }
        if a == av {
            continue;
        }
        let c = index(rw, *a);
        out.push(rw.put(arith::CmpI { predicate: arith::CmpIPredicate::ult, lhs: *id, rhs: c, ty: Type::Index, result: Type::int(1), ..Default::default() }));
    }
    Ok(out)
}

/// `rewriteOneForallCommonImpl`: `f` replaced by its body on the ids `builder` makes at the
/// insertion point; the sizes of the mapping, sorted by mapping id
fn rewrite_forall(rw: &mut Rewriter<'_, '_>, op: OpId, f: &Forall, available: &[i64], builder: &IdBuilder) -> Result<Vec<i64>, Diagnosed> {
    let mut sizes = f.upper.clone().unwrap_or_default();
    let mut attrs: Vec<Mapping> = Vec::new();
    for m in &f.maps {
        if !attrs.contains(m) {
            attrs.push(*m);
        }
    }
    let max = attrs.iter().max_by_key(|m| m.id).copied();
    let max_linear = max.filter(|m| m.linear());
    for a in builder.attributes() {
        if max_linear.is_some_and(|m| m.id < a.id) {
            continue;
        }
        if attrs.contains(&a) {
            continue;
        }
        attrs.push(a);
        sizes.push(1);
    }
    let mut keyed: Vec<(i64, i64)> = attrs.iter().map(|m| m.id).zip(sizes.iter().copied()).collect();
    keyed.sort_by_key(|(k, _)| *k);
    let sorted: Vec<i64> = keyed.into_iter().map(|(_, s)| s).collect();
    let provided = !available.is_empty();
    let mut basis = available.to_vec();
    if !provided {
        basis = sorted.clone();
        while basis.len() < 3 {
            basis.push(1);
        }
    }
    let (ids, preds) = builder.build(rw, &sorted, &basis).map_err(|m| definite(op, m))?;
    let args: Vec<ValueId> = attrs[..f.rank].iter().map(|m| ids[m.relative()]).collect();
    let mut predicate: Option<ValueId> = None;
    if provided {
        for p in preds {
            predicate = Some(match predicate {
                Some(q) => rw.put(arith::AndI { lhs: q, rhs: p, result: Type::int(1), ..Default::default() }),
                None => p,
            });
        }
    }
    let region = rw.body[f.op].regions()[0];
    let source = rw.body[region].blocks[0];
    if let Some(t) = rw.body.last_op(source) {
        rw.erase_op(t);
    }
    match predicate {
        Some(p) => {
            let i = rw.build_if_then(p, &mut |_| {});
            let then = rw.body[rw.body[i].regions()[0]].blocks[0];
            let y = rw.body.last_op(then);
            rw.inline_block_before(source, then, y, &args);
        }
        None => {
            let ip = rw.ip.expect("an insertion point");
            rw.inline_block_before(source, ip.block, ip.before, &args);
        }
    }
    rw.erase_op(f.op);
    Ok(sorted)
}

/// The dimension index of a `gpu.thread_id` or `gpu.block_dim`
fn dimension(a: &Attribute<'_>) -> Option<usize> {
    let s = format!("{a}");
    ["x", "y", "z"].iter().position(|d| s.ends_with(&format!("dim {d}>")))
}

/// `checkGpuLimits`
fn check_limits(op: OpId, grid: [Option<i64>; 3], block: [Option<i64>; 3]) -> Result<(), Diagnosed> {
    let g = grid.map(|d| d.unwrap_or(1));
    let bl = block.map(|d| d.unwrap_or(1));
    if bl.iter().product::<i64>() > MAX_TOTAL_BLOCKDIM || g.iter().product::<i64>() > MAX_TOTAL_GRIDDIM || (0..3).any(|i| bl[i] > MAX_BLOCKDIM[i] || g[i] > MAX_GRIDDIM[i]) {
        return Err(Diagnosed::Silenceable(
            Some(op),
            format!("Trying to launch a GPU kernel with grid_dims = ({}, {}, {}) block_dims = ({}, {}, {}). It is larger than the limits.", g[0], g[1], g[2], bl[0], bl[1], bl[2]),
        ));
    }
    Ok(())
}

/// `alterGpuLaunch`: the sizes given set on `launch`
fn alter_launch(rw: &mut Rewriter<'_, '_>, op: OpId, launch: OpId, grid: [Option<i64>; 3], block: [Option<i64>; 3]) -> Result<(), Diagnosed> {
    check_limits(op, grid, block)?;
    let Some(l) = rw.body[launch].typed::<gpu_hand::LaunchOp>() else { return Ok(()) };
    let bx = l.block_size_x;
    let saved = rw.ip;
    match rw.body[bx].def {
        Def::Result(d, _) => rw.set_after(d),
        Def::Arg(blk, _) => rw.set_start(blk),
    }
    let g: Vec<Option<ValueId>> = grid.iter().map(|d| d.map(|v| index(rw, v))).collect();
    let b: Vec<Option<ValueId>> = block.iter().map(|d| d.map(|v| index(rw, v))).collect();
    rw.ip = saved;
    rw.body.update::<gpu_hand::LaunchOp>(launch, |l| {
        for (slot, v) in [&mut l.grid_size_x, &mut l.grid_size_y, &mut l.grid_size_z].into_iter().zip(&g) {
            if let Some(v) = v {
                *slot = *v;
            }
        }
        for (slot, v) in [&mut l.block_size_x, &mut l.block_size_y, &mut l.block_size_z].into_iter().zip(&b) {
            if let Some(v) = v {
                *slot = *v;
            }
        }
    });
    Ok(())
}

/// `createGpuLaunch` with all sizes one, at the insertion point
fn create_launch(rw: &mut Rewriter<'_, '_>) -> OpId {
    let one = index(rw, 1);
    let region = rw.new_region();
    let launch = gpu_hand::LaunchOp { grid_size_x: one, grid_size_y: one, grid_size_z: one, block_size_x: one, block_size_y: one, block_size_z: one, body: region, index_ty: Type::Index, i32_ty: Type::int(32), ..Default::default() };
    rw.emit_with(alloc::boxed::Box::new(launch), |b, o| {
        let r = b.add_region(o);
        let blk = b.add_block(r, &vec![(Type::Index, None); 12]);
        let t = b.emit(gpu::TerminatorOp { ..Default::default() });
        b.insert(t, blk, None);
    })
}

/// The ops nested in `root` (and it), post-order
fn ops_in(b: &Body<'_>, root: OpId) -> Vec<OpId> {
    let mut ops = Vec::new();
    b.walk_post(root, &mut |o| ops.push(o));
    ops
}

/// `findTopLevelForallOp`
fn top_level_forall(b: &Body<'_>, target: OpId) -> Option<OpId> {
    let mut found = Vec::new();
    for o in ops_in(b, target) {
        if !b[o].is::<scf::ForallOp>() {
            continue;
        }
        let mut p = b.parent_op(o);
        let mut nested = false;
        while let Some(x) = p {
            if b[x].is::<scf::ForallOp>() {
                nested = true;
                break;
            }
            p = b.parent_op(x);
        }
        if !nested {
            found.push(o);
        }
    }
    if found.len() == 1 { found.pop() } else { None }
}

fn dense(a: &Option<Attribute<'_>>) -> Vec<i64> {
    a.as_ref().map(crate::view_like::statics).unwrap_or_default()
}

/// `transform.gpu.map_forall_to_blocks`
impl<'a> TransformOpInterface<'a, BodyCx> for MapForallToBlocks<'a> {
    fn apply(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, results: &mut TransformResults<'a>, state: &mut TransformState<'a>) -> Diagnosed {
        let mut out = Vec::new();
        for target in state.payload_ops(self.target).to_vec() {
            match blocks_one(self, rw, op, target) {
                Ok(l) => out.push(l),
                Err(d) => return d,
            }
        }
        results.set(rw.body[op].results[0], Payload::Ops(out));
        Diagnosed::Success
    }

    fn allows_repeated_handle_operands(&self, _: &Body<'a>, _: OpId) -> bool {
        false
    }
}

/// `MapForallToBlocks::applyToOne`
fn blocks_one<'a>(t: &MapForallToBlocks<'a>, rw: &mut Rewriter<'_, 'a>, op: OpId, target: OpId) -> Result<OpId, Diagnosed> {
    {
        let this = t;
        let mut launch = rw.body[target].is::<gpu_hand::LaunchOp>().then_some(target);
        if !this.generate_gpu_launch && launch.is_none() {
            return Err(Diagnosed::Silenceable(Some(op), String::from("Given target is not gpu.launch, set `generate_gpu_launch` attribute")));
        }
        let Some(mut top) = top_level_forall(rw.body, target) else {
            return Err(Diagnosed::Silenceable(Some(op), String::from("could not find a unique topLevel scf.forall")));
        };
        let mut grid = dense(&this.grid_dims);
        if !this.generate_gpu_launch && grid.len() != 3 {
            return Err(definite(op, "transform require size-3 mapping"));
        }
        rw.set_before(top);
        if this.generate_gpu_launch {
            let l = create_launch(rw);
            let body = rw.body[rw.body[l].regions()[0]].blocks[0];
            let mut map = crate::Mapping::default();
            let c = rw.body.clone_op(top, &mut map);
            let first = rw.body.block_ops(body).first().copied();
            match first {
                Some(f) => rw.body.insert_before(c, f),
                None => rw.body.insert(c, body, None),
            }
            rw.erase_op(top);
            top = c;
            launch = Some(l);
        }
        let Some(launch) = launch else { return Err(definite(op, "no gpu.launch")) };
        let Some(f) = Forall::of(rw.body, top) else { return Err(definite(op, "not an scf.forall")) };
        let builder = IdBuilder { kind: Kind::Block, linear: f.mapping.is_some() && f.linear(), mask: f.mask(), multiplicity: 1 };
        // mapForallToBlocksImpl
        verify_mapping(op, &f, true)?;
        let parent = rw.body[top].parent.expect("placed");
        rw.set_start(parent);
        let zero = index(rw, 0);
        rw.set_before(top);
        let sizes = rewrite_forall(rw, op, &f, &grid, &builder)?;
        if grid.is_empty() {
            grid = sizes.clone();
            while grid.len() < 3 {
                grid.push(1);
            }
        }
        for o in rw.body.block_ops(parent).into_iter().flat_map(|o| ops_in(rw.body, o)).collect::<Vec<_>>() {
            let Some(d) = rw.body[o].typed::<gpu::BlockDimOp>().and_then(|d| dimension(&d.dimension)) else { continue };
            if sizes.get(d) == Some(&1) {
                let r = rw.body[o].results[0];
                rw.replace_all_uses(r, zero);
            }
        }
        alter_launch(rw, op, launch, [Some(grid[0]), Some(grid[1]), Some(grid[2])], [None; 3])?;
        Ok(launch)
    }
}

/// `transform.gpu.map_nested_forall_to_threads`
impl<'a> TransformOpInterface<'a, BodyCx> for MapNestedForallToThreads<'a> {
    fn apply(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, results: &mut TransformResults<'a>, state: &mut TransformState<'a>) -> Diagnosed {
        let mut out = Vec::new();
        for target in state.payload_ops(self.target).to_vec() {
            match threads_one(self, rw, op, target) {
                Ok(l) => out.push(l),
                Err(d) => return d,
            }
        }
        results.set(rw.body[op].results[0], Payload::Ops(out));
        Diagnosed::Success
    }

    fn allows_repeated_handle_operands(&self, _: &Body<'a>, _: OpId) -> bool {
        false
    }
}

/// `MapNestedForallToThreads::applyToOne`
fn threads_one<'a>(t: &MapNestedForallToThreads<'a>, rw: &mut Rewriter<'_, 'a>, op: OpId, target: OpId) -> Result<OpId, Diagnosed> {
    {
        let this = t;
        if !rw.body[target].is::<gpu_hand::LaunchOp>() {
            return Err(Diagnosed::Silenceable(Some(op), String::from("Given target is not a gpu.launch")));
        }
        let dims = dense(&this.block_dims);
        let get = |i: usize| dims.get(i).copied();
        check_limits(op, [None; 3], [get(0), get(1), get(2)])?;
        alter_launch(rw, op, target, [None; 3], [get(0), get(1), get(2)])?;
        let warp = this.warp_size.as_ref().and_then(|a| a.int().ok()).map_or(32, |v| v as i64);
        let sync = !matches!(this.sync_after_distribute, Some(Attribute::Bool(false)));
        let body = rw.body[rw.body[target].regions()[0]].blocks[0];
        rw.set_start(body);
        // mapNestedForallToThreadsImpl
        if dims.len() != 3 {
            return Err(definite(op, "requires size-3 thread mapping"));
        }
        let zero = index(rw, 0);
        let foralls: Vec<OpId> = ops_in(rw.body, target).into_iter().filter(|o| rw.body[*o].is::<scf::ForallOp>()).collect();
        for fo in foralls {
            if rw.body[fo].erased {
                continue;
            }
            map_one_to_threads(rw, op, fo, &dims, warp, sync)?;
        }
        for o in ops_in(rw.body, target) {
            let Some(d) = rw.body[o].typed::<gpu::ThreadIdOp>().and_then(|t| dimension(&t.dimension)) else { continue };
            if dims[d] == 1 {
                let r = rw.body[o].results[0];
                rw.replace_all_uses(r, zero);
            }
        }
        Ok(target)
    }
}

/// `mapOneForallToThreadsImpl`
fn map_one_to_threads(rw: &mut Rewriter<'_, '_>, op: OpId, fo: OpId, dims: &[i64], warp: i64, sync: bool) -> Result<(), Diagnosed> {
    let Some(f) = Forall::of(rw.body, fo) else { return Ok(()) };
    verify_mapping(op, &f, false)?;
    // getThreadIdBuilder
    let first = f.maps[0];
    let linear = first.linear();
    let Some(upper) = f.upper.clone().filter(|_| f.normalized) else { return Err(definite(op, "requires statically sized, normalized forall op")) };
    let factor = match first.kind {
        Kind::Warpgroup => WARPS_PER_GROUP * warp,
        Kind::Warp => warp,
        _ => 1,
    };
    // checkMappingSpec
    if dims.iter().any(|d| *d <= 0) {
        return Err(definite(op, "block/grid sizes must be strictly positive"));
    }
    if !linear && dims[0] % factor != 0 {
        return Err(definite(op, format!("3-D mapping: size of threadIdx.x must be a multiple of {factor}")));
    }
    let required = if upper.contains(&0) { 0 } else { upper.iter().product::<i64>() * factor };
    let available: i64 = dims.iter().product();
    if required > available {
        return Err(definite(op, format!("the number of required parallel resources (blocks or threads) {required} overflows the number of available resources {available}")));
    }
    let builder = match first.kind {
        Kind::Warpgroup => IdBuilder { kind: Kind::Warpgroup, linear, mask: f.mask(), multiplicity: WARPS_PER_GROUP * warp },
        Kind::Warp => IdBuilder { kind: Kind::Warp, linear, mask: f.mask(), multiplicity: warp },
        Kind::Lane => IdBuilder { kind: Kind::Lane, linear: true, mask: None, multiplicity: warp },
        _ => IdBuilder { kind: Kind::Thread, linear, mask: f.mask(), multiplicity: 1 },
    };
    rw.set_after(fo);
    rewrite_forall(rw, op, &f, dims, &builder)?;
    if sync {
        rw.emit(gpu::BarrierOp { ..Default::default() });
    }
    Ok(())
}
