//! VectorToGPU.cpp: vector ops on 2-D vectors that feed `vector.contract` turned into
//! `gpu.subgroup_mma_*` ops, or with `use-nvgpu` into `nvgpu.mma.sync` and the loads and stores
//! of its distributed fragments (NVGPU/Utils/MMAUtils.cpp); and
//! `populateVectorContractCanonicalizeMatmulToMMT`

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::interfaces::types::Ofr;
use mlirformat::{arith, gpu, memref, nvgpu, scf, scf_hand, vector, AffineExpr, AffineMap, Attribute, Const, Dim, FloatKind, Scalar, ShapedKind, Trait, Type};

use crate::layout::MemrefLayout;
use crate::{Body, OpId, PatternSet, Rewriter, ValueId};

fn d(i: u32) -> AffineExpr {
    AffineExpr::Dim(i)
}

/// `AffineMap::inferFromExprList` of `(m, n, k)` maps: each a pair of dims
fn infer(maps: [[u32; 2]; 3]) -> Vec<AffineMap> {
    maps.iter().map(|m| AffineMap { dims: 3, syms: 0, results: vec![d(m[0]), d(m[1])] }).collect()
}

const M: u32 = 0;
const N: u32 = 1;
const K: u32 = 2;

fn contract_maps(c: &vector::ContractionOp<'_>) -> Option<Vec<AffineMap>> {
    match &c.indexing_maps {
        Attribute::Array(a) => a.iter().map(|m| AffineMap::try_from(m).ok()).collect(),
        _ => None,
    }
}

/// Whether the iterators are `[parallel, parallel, reduction]`
fn gemm_iterators(a: &Attribute<'_>) -> bool {
    let Attribute::Array(xs) = a else { return false };
    let names: Vec<String> = xs.iter().map(|x| format!("{x}")).collect();
    names.len() == 3 && names[0].contains("parallel") && names[1].contains("parallel") && names[2].contains("reduction")
}

fn maps_attr(maps: &[AffineMap]) -> Attribute<'static> {
    Attribute::Array(maps.iter().map(Attribute::from).collect())
}

fn shape(t: &Type<'_>) -> Vec<i64> {
    t.dims().unwrap_or_default()
}

fn is_vector(t: &Type<'_>) -> bool {
    matches!(t, Type::Shaped(s) if s.kind == ShapedKind::Vector)
}

fn bits(t: &Type<'_>) -> i64 {
    t.element_type().bit_width().unwrap_or(0) as i64
}

/// `vector<shape x elem>`
fn vec_of<'a>(shape: &[i64], elem: Type<'a>) -> Type<'a> {
    Type::vector(shape, &vec![false; shape.len()], elem)
}

fn transposed<'a>(t: &Type<'a>) -> Type<'a> {
    let s = shape(t);
    vec_of(&[s[1], s[0]], t.element_type().clone())
}

/// `CanonicalizeContractMatmulToMMT` and `PrepareContractToGPUMMA`: the contraction made
/// `{mk, nk, mn}` (`mmt`) or `{mk, kn, mn}` with transposes of its operands
fn canonicalize_matmul<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, c: &vector::ContractionOp<'a>, mmt: bool) -> bool {
    if !gemm_iterators(&c.iterator_types) {
        return false;
    }
    let Some(maps) = contract_maps(c) else { return false };
    let canonical = if mmt { infer([[M, K], [N, K], [M, N]]) } else { infer([[M, K], [K, N], [M, N]]) };
    if maps == canonical {
        return false;
    }
    let (mut lhs, mut rhs) = (c.lhs, c.rhs);
    rw.set_before(op);
    // (transpose lhs, transpose rhs, swap first)
    let cases: [([[u32; 2]; 3], bool, bool, bool); 8] = if mmt {
        [
            ([[M, K], [K, N], [M, N]], false, true, false),
            ([[K, M], [N, K], [M, N]], true, false, false),
            ([[K, M], [K, N], [M, N]], true, true, false),
            ([[K, M], [K, N], [N, M]], true, true, true),
            ([[K, M], [N, K], [N, M]], false, true, true),
            ([[M, K], [K, N], [N, M]], true, false, true),
            ([[M, K], [N, K], [N, M]], false, false, true),
            ([[M, K], [N, K], [M, N]], false, false, false),
        ]
    } else {
        [
            ([[M, K], [N, K], [M, N]], false, true, false),
            ([[K, M], [K, N], [M, N]], true, false, false),
            ([[K, M], [N, K], [M, N]], true, true, false),
            ([[M, K], [K, N], [N, M]], true, true, true),
            ([[M, K], [N, K], [N, M]], false, true, true),
            ([[K, M], [K, N], [N, M]], true, false, true),
            ([[K, M], [N, K], [N, M]], false, false, true),
            ([[M, K], [K, N], [M, N]], false, false, false),
        ]
    };
    let Some(&(_, tl, tr, swap)) = cases[..7].iter().find(|(m, ..)| maps == infer(*m)) else { return false };
    if swap {
        core::mem::swap(&mut lhs, &mut rhs);
    }
    // the upstream patterns transpose the rhs first
    if tr {
        rhs = transpose(rw, rhs, mmt);
    }
    if tl {
        lhs = transpose(rw, lhs, mmt);
    }
    let (lt, rt, at) = (rw.body[lhs].ty.clone(), rw.body[rhs].ty.clone(), rw.body[c.acc].ty.clone());
    let new = vector::ContractionOp {
        lhs,
        rhs,
        acc: c.acc,
        indexing_maps: maps_attr(&canonical),
        iterator_types: c.iterator_types.clone(),
        kind: Some(Attribute::dialect("vector.kind", "<add>")),
        lhs_ty: lt,
        rhs_ty: rt,
        acc_ty: at.clone(),
        result: at,
        ..Default::default()
    };
    rw.replace_by(op, new);
    true
}

/// A `vector.transpose` of `v`; under `mmt`, of the input of the sign or zero extension `v` is
fn transpose<'a>(rw: &mut Rewriter<'_, 'a>, v: ValueId, through_ext: bool) -> ValueId {
    let make = |rw: &mut Rewriter<'_, 'a>, v: ValueId| {
        let t = rw.body[v].ty.clone();
        rw.put(vector::TransposeOp { vector: v, permutation: Attribute::dense_i64(&[1, 0]), vector_ty: t.clone(), result: transposed(&t), ..Default::default() })
    };
    if through_ext {
        if let Some(e) = rw.body.def_of::<arith::ExtSI>(v).map(|o| rw.body[o].typed::<arith::ExtSI>().cloned().expect("an extsi")) {
            let t = make(rw, e.input);
            let out = vec_of(&shape(&rw.body[t].ty), rw.body[v].ty.element_type().clone());
            let tt = rw.body[t].ty.clone();
            return rw.put(arith::ExtSI { input: t, in_ty: tt, out, ..Default::default() });
        }
        if let Some(e) = rw.body.def_of::<arith::ExtUI>(v).map(|o| rw.body[o].typed::<arith::ExtUI>().cloned().expect("an extui")) {
            let t = make(rw, e.input);
            let out = vec_of(&shape(&rw.body[t].ty), rw.body[v].ty.element_type().clone());
            let tt = rw.body[t].ty.clone();
            return rw.put(arith::ExtUI { input: t, in_ty: tt, out, ..Default::default() });
        }
    }
    make(rw, v)
}

pub struct VectorToGpu;

#[crate::patterns]
impl VectorToGpu {
    /// `PrepareContractToGPUMMA`
    #[rewrite(vector::ContractionOp)]
    fn prepare_contract_to_gpu_mma<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, c: vector::ContractionOp<'a>) -> bool {
        canonicalize_matmul(rw, op, &c, false)
    }

    /// `CanonicalizeContractMatmulToMMT`
    #[rewrite(vector::ContractionOp)]
    fn canonicalize_contract_matmul_to_m_m_t<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, c: vector::ContractionOp<'a>) -> bool {
        canonicalize_matmul(rw, op, &c, true)
    }

    /// `CombineTransferReadOpTranspose`
    #[rewrite(vector::TransposeOp)]
    fn combine_transfer_read_op_transpose<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, t: vector::TransposeOp<'a>) -> bool {
        combine_read_transpose(rw, op, &t)
    }
}

/// The kind of the extension a value comes from
#[derive(Clone, Copy, PartialEq)]
enum Ext {
    S,
    U,
    F,
}

fn ext_of(b: &Body<'_>, v: ValueId) -> Option<(Ext, ValueId)> {
    let o = b.def_op(v)?;
    if let Some(e) = b[o].typed::<arith::ExtSI>() {
        return Some((Ext::S, e.input));
    }
    if let Some(e) = b[o].typed::<arith::ExtUI>() {
        return Some((Ext::U, e.input));
    }
    b[o].typed::<arith::ExtF>().map(|e| (Ext::F, e.input))
}

fn perm_values(a: &Attribute<'_>) -> Vec<i64> {
    a.dense_values().unwrap_or_default()
}

fn combine_read_transpose<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, t: &vector::TransposeOp<'a>) -> bool {
    let mut source = t.vector;
    let mut result_ty = t.result.clone();
    let ext = ext_of(rw.body, source);
    if let Some((_, input)) = ext {
        source = input;
        result_ty = vec_of(&shape(&result_ty), rw.body[source].ty.element_type().clone());
    }
    let Some(r) = rw.body.def_op(source).and_then(|o| rw.body[o].typed::<vector::TransferReadOp>().cloned()) else { return false };
    let Ok(read_map) = AffineMap::try_from(&r.permutation_map) else { return false };
    if read_map.results.is_empty() || !r.mask.is_empty() || out_of_bounds(&read_map, &r.in_bounds) {
        return false;
    }
    let perm = perm_values(&t.permutation);
    let pmap = AffineMap { dims: perm.len() as u32, syms: 0, results: perm.iter().map(|p| d(*p as u32)).collect() };
    let new_map = pmap.compose(&read_map);
    rw.set_before(op);
    let read = vector::TransferReadOp {
        base: r.base,
        indices: r.indices.clone(),
        padding: r.padding,
        mask: r.mask.clone(),
        permutation_map: Attribute::from(&new_map),
        in_bounds: r.in_bounds.clone(),
        base_ty: r.base_ty.clone(),
        indices_ty: r.indices_ty.clone(),
        padding_ty: r.padding_ty.clone(),
        mask_ty: r.mask_ty.clone(),
        vector: result_ty.clone(),
        ..Default::default()
    };
    let mut result = rw.put(read);
    if let Some((k, _)) = ext {
        let out = t.result.clone();
        result = match k {
            Ext::S => rw.put(arith::ExtSI { input: result, in_ty: result_ty, out, ..Default::default() }),
            Ext::U => rw.put(arith::ExtUI { input: result, in_ty: result_ty, out, ..Default::default() }),
            Ext::F => rw.put(arith::ExtF { input: result, in_ty: result_ty, out, ..Default::default() }),
        };
    }
    rw.replace_op(op, &[result]);
    true
}

impl VectorToGpu {
    /// `populatePrepareVectorToMMAPatterns`
    pub fn prepare(set: &mut PatternSet, use_nvgpu: bool) {
        if use_nvgpu {
            set.add(CanonicalizeContractMatmulToMMT).add(CombineTransferReadOpTranspose);
        } else {
            set.add(PrepareContractToGpuMma).add(CombineTransferReadOpTranspose);
        }
    }
}

/// `hasOutOfBoundsDim`: a dim of the transfer not known in bounds (a broadcast one always is)
fn out_of_bounds(map: &AffineMap, in_bounds: &Attribute<'_>) -> bool {
    let flags: Vec<bool> = match in_bounds {
        Attribute::Array(xs) => xs.iter().map(|x| matches!(x, Attribute::Bool(true))).collect(),
        _ => Vec::new(),
    };
    map.results.iter().enumerate().any(|(i, r)| !matches!(r, AffineExpr::Const(_)) && !flags.get(i).copied().unwrap_or(false))
}

fn is_minor_identity(map: &AffineMap) -> bool {
    let n = map.results.len() as u32;
    map.dims >= n && map.results.iter().enumerate().all(|(i, r)| *r == d(map.dims - n + i as u32))
}

/// The role of a value in the contraction that uses it
#[derive(Clone, Copy, PartialEq)]
enum Role {
    A,
    B,
    C,
}

struct WarpMatrix<'a> {
    ty: Type<'a>,
    role: Role,
}

/// `FragmentElementInfo`
struct Fragment<'a> {
    register: Type<'a>,
    elements_per_register: i64,
    register_bits: i64,
    registers: i64,
}

/// `LdMatrixParams`
struct LdParams<'a> {
    fragment: Type<'a>,
    contiguous_reduction: bool,
    num_tiles: i64,
}

/// The ops this conversion reads: the IR and use lists
struct Mma<'r, 'b, 'a> {
    rw: &'r mut Rewriter<'b, 'a>,
    mapping: BTreeMap<ValueId, ValueId>,
}

fn users(b: &Body<'_>, op: OpId) -> Vec<OpId> {
    b[op].results.iter().flat_map(|r| b.use_list(*r).into_iter().map(|u| u.op)).collect()
}

fn one_user(b: &Body<'_>, op: OpId) -> Option<OpId> {
    let us: Vec<_> = b[op].results.iter().flat_map(|r| b[*r].uses.iter().map(|u| u.op)).collect();
    (us.len() == 1).then(|| us[0])
}

/// `getUserContract`
fn user_contract(b: &Body<'_>, op: OpId) -> Option<OpId> {
    users(b, op).into_iter().find(|u| b[*u].is::<vector::ContractionOp>())
}

/// `getWarpMatrixInfo`
fn warp_matrix<'a>(b: &Body<'a>, op: OpId) -> Option<WarpMatrix<'a>> {
    let ty = if let Some(w) = b[op].typed::<vector::TransferWriteOp>() {
        w.value_to_store_ty.clone()
    } else if b[op].is::<vector::TransferReadOp>() || b[op].is::<vector::ContractionOp>() || b[op].is::<vector::ExtractStridedSliceOp>() || b[op].is::<arith::Constant>() {
        b[b[op].results[0]].ty.clone()
    } else {
        return None;
    };
    let mut role = Role::C;
    if let Some(c) = user_contract(b, op).and_then(|c| b[c].typed::<vector::ContractionOp>()) {
        let r = b[op].results.first().copied();
        if r == Some(c.lhs) {
            role = Role::A;
        } else if r == Some(c.rhs) {
            role = Role::B;
        }
    }
    Some(WarpMatrix { ty, role })
}

/// `inferTileWidthInBits`
fn tile_width(w: &WarpMatrix<'_>) -> i64 {
    let acc = w.role == Role::C;
    let b = bits(&w.ty);
    if acc && b == 32 {
        return 256;
    }
    if b == 64 {
        return if acc { 512 } else { 256 };
    }
    128
}

fn registers(w: &WarpMatrix<'_>) -> i64 {
    let s = shape(&w.ty);
    (s[0] / 8) * (s[1] * bits(&w.ty)) / tile_width(w)
}

/// `getMmaSyncRegisterType`
fn register_type<'a>(w: &WarpMatrix<'a>) -> Option<Fragment<'a>> {
    let acc = w.role == Role::C;
    let el = w.ty.element_type();
    let f = |register: Type<'a>, e: i64, bits: i64| Some(Fragment { register, elements_per_register: e, register_bits: bits, registers: registers(w) });
    match el {
        Type::Float(FloatKind::F16) => f(vec_of(&[2], el.clone()), 2, 32),
        Type::Float(FloatKind::F64) => if acc { f(vec_of(&[2], el.clone()), 2, 128) } else { f(el.clone(), 1, 64) },
        Type::Integer { width: 8, .. } => f(vec_of(&[4], Type::int(8)), 4, 32),
        Type::Integer { width: 4, .. } => f(vec_of(&[8], Type::int(4)), 8, 32),
        Type::Integer { width: 32, .. } => f(vec_of(&[2], Type::int(32)), 2, 64),
        Type::Float(FloatKind::F32) => if acc { f(vec_of(&[2], el.clone()), 2, 64) } else { f(el.clone(), 1, 32) },
        _ => None,
    }
}

/// `getMmaSyncVectorOperandType`
fn operand_type<'a>(f: &Fragment<'a>) -> Type<'a> {
    let el = if is_vector(&f.register) { f.register.element_type().clone() } else { f.register.clone() };
    vec_of(&[f.registers, f.elements_per_register], el)
}

/// `getLaneIdAndValueIdToOperandCoord`
fn lane_value_coords(w: &WarpMatrix<'_>) -> Option<AffineMap> {
    let reg = register_type(w)?;
    let el_bits = bits(&w.ty);
    let per_register = reg.register_bits / el_bits;
    let line = tile_width(w);
    let s = shape(&w.ty);
    let per_line = line / el_bits;
    let tiles0 = s[0] / 8;
    let (lane, value) = (d(0), d(1));
    let register = value.clone().floor_div(AffineExpr::Const(per_register));
    let tile_row = register.clone().modulo(AffineExpr::Const(tiles0)).mul_const(8);
    let tile_col = register.floor_div(AffineExpr::Const(tiles0)).mul_const(per_line);
    let r0 = tile_row.add(lane.clone().floor_div(AffineExpr::Const(4)));
    let r1 = tile_col.add(lane.modulo(AffineExpr::Const(4)).mul_const(per_register)).add(value.modulo(AffineExpr::Const(per_register)));
    Some(AffineMap { dims: 2, syms: 0, results: vec![r0.simplify(2, 0), r1.simplify(2, 0)] })
}

/// `getLdMatrixParams`
fn ld_params<'a>(w: &WarpMatrix<'a>, transpose: bool) -> Option<LdParams<'a>> {
    let s = shape(&w.ty);
    let b = bits(&w.ty);
    let contiguous_reduction = !transpose;
    let num_tiles = if contiguous_reduction { (s[0] / 8) * ((s[1] * b) / 128) } else { (s[1] / 8) * ((s[0] * b) / 128) };
    (num_tiles != 0).then(|| LdParams { fragment: w.ty.clone(), contiguous_reduction, num_tiles })
}

/// `getLaneIdToLdMatrixMatrixCoord`
fn ld_coords(p: &LdParams<'_>) -> AffineMap {
    let per128 = 128 / bits(&p.fragment);
    let s = shape(&p.fragment);
    let idx = if p.contiguous_reduction { 0 } else { 1 };
    let strided = d(0).modulo(AffineExpr::Const(s[idx]));
    let contiguous = d(0).floor_div(AffineExpr::Const(s[idx])).mul_const(per128);
    let results = if p.contiguous_reduction { vec![strided, contiguous] } else { vec![contiguous, strided] };
    AffineMap { dims: 1, syms: 0, results }
}

fn row_major_strides(t: &Type<'_>) -> Option<Vec<i64>> {
    let Type::Shaped(s) = t else { return None };
    if s.kind != ShapedKind::MemRef {
        return None;
    }
    Some(s.strides_and_offset()?.0)
}

/// `getStaticallyKnownRowStride`
fn row_stride(t: &Type<'_>, map: &AffineMap) -> Option<i64> {
    let Type::Shaped(s) = t else { return None };
    if s.kind != ShapedKind::MemRef {
        return None;
    }
    if s.shape.as_ref().map_or(0, |x| x.len()) < 2 {
        return Some(0);
    }
    let (strides, _) = s.strides_and_offset()?;
    if strides.last() != Some(&1) {
        return None;
    }
    if map.results.len() != 2 {
        return None;
    }
    let mut index = strides.len();
    for r in &map.results {
        match r {
            AffineExpr::Const(c) => return if *c != 0 { None } else { Some(0) },
            AffineExpr::Dim(p) => index = index.min(*p as usize),
            _ => return None,
        }
    }
    if index + 1 >= strides.len() {
        return None;
    }
    let stride = strides[index];
    (stride != Dim::DYNAMIC).then_some(stride)
}

fn read_supports(b: &Body<'_>, op: OpId, r: &vector::TransferReadOp<'_>) -> bool {
    let Ok(map) = AffineMap::try_from(&r.permutation_map) else { return false };
    if !r.mask.is_empty() || out_of_bounds(&map, &r.in_bounds) || shape(&r.vector).len() != 2 {
        return false;
    }
    if row_stride(&r.base_ty, &map).is_none() {
        return false;
    }
    if matches!(r.vector.element_type(), Type::Integer { width: 8, .. }) {
        let ok = one_user(b, op).is_some_and(|u| b[u].is::<arith::ExtSI>() || b[u].is::<arith::ExtUI>());
        if !ok {
            return false;
        }
    }
    map.results.contains(&d(map.dims - 1))
}

fn write_supports(w: &vector::TransferWriteOp<'_>) -> bool {
    let Ok(map) = AffineMap::try_from(&w.permutation_map) else { return false };
    if map.results.is_empty() {
        return false;
    }
    if !w.mask.is_empty() || out_of_bounds(&map, &w.in_bounds) || shape(&w.value_to_store_ty).len() != 2 {
        return false;
    }
    if row_stride(&w.base_ty, &map).is_none_or(|s| s == 0) {
        return false;
    }
    map.results.get(1) == Some(&d(map.dims - 1))
}

/// `canLowerToWarpMatrixOperation`
fn warp_read(r: &vector::TransferReadOp<'_>) -> bool {
    let Ok(map) = AffineMap::try_from(&r.permutation_map) else { return false };
    if !r.mask.is_empty() || out_of_bounds(&map, &r.in_bounds) {
        return false;
    }
    let s = shape(&r.vector);
    if s.len() != 2 || s.iter().any(|x| *x < 0) {
        return false;
    }
    row_major_strides(&r.base_ty).is_some_and(|st| st.last() == Some(&1))
}

fn warp_write(w: &vector::TransferWriteOp<'_>) -> bool {
    let Ok(map) = AffineMap::try_from(&w.permutation_map) else { return false };
    if !w.mask.is_empty() || out_of_bounds(&map, &w.in_bounds) || map.results.is_empty() {
        return false;
    }
    let s = shape(&w.value_to_store_ty);
    if s.len() != 2 || s.iter().any(|x| *x < 0) || !is_minor_identity(&map) {
        return false;
    }
    row_major_strides(&w.base_ty).is_some_and(|st| st.last() == Some(&1))
}

/// `convertElementwiseOpToMMA`
fn elementwise_kind(b: &Body<'_>, op: OpId) -> Option<&'static str> {
    let n = &b[op];
    Some(if n.is::<arith::AddF>() {
        "addf"
    } else if n.is::<arith::AddI>() {
        "addi"
    } else if n.is::<arith::DivF>() {
        "divf"
    } else if n.is::<arith::DivSI>() {
        "divs"
    } else if n.is::<arith::DivUI>() {
        "divu"
    } else if n.is::<arith::ExtF>() {
        "extf"
    } else if n.is::<arith::MaximumF>() {
        "maxf"
    } else if n.is::<arith::MinimumF>() {
        "minf"
    } else if n.is::<arith::MulF>() {
        "mulf"
    } else if n.is::<arith::MulI>() {
        "muli"
    } else if n.is::<arith::NegF>() {
        "negatef"
    } else if n.is::<arith::SubF>() {
        "subf"
    } else if n.is::<arith::SubI>() {
        "subi"
    } else if n.is::<arith::TruncF>() {
        "truncf"
    } else {
        return None;
    })
}

/// `supportsMMaMatrixType`
fn supports(b: &Body<'_>, op: OpId, nvgpu: bool) -> bool {
    let n = &b[op];
    if n.is::<scf_hand::For>() || n.is::<scf::YieldOp>() {
        return true;
    }
    if let Some(r) = n.typed::<vector::TransferReadOp>() {
        return if nvgpu { warp_read(r) } else { read_supports(b, op, r) };
    }
    if let Some(w) = n.typed::<vector::TransferWriteOp>() {
        return if nvgpu { warp_write(w) } else { write_supports(w) };
    }
    if n.is::<vector::ExtractStridedSliceOp>() {
        return nvgpu && slice_supports(b, op);
    }
    if let Some(c) = n.typed::<vector::ContractionOp>() {
        if !gemm_iterators(&c.iterator_types) {
            return false;
        }
        let want = if nvgpu { infer([[M, K], [N, K], [M, N]]) } else { infer([[M, K], [K, N], [M, N]]) };
        return contract_maps(c).is_some_and(|m| m == want);
    }
    if let Some(c) = n.typed::<arith::Constant>() {
        return shape(&c.result).len() == 2 && is_vector(&c.result) && Const::try_from(&c.value).is_ok_and(|k| k.elements && k.is_splat());
    }
    if let Some(bc) = n.typed::<vector::BroadcastOp>() {
        return shape(&bc.vector).len() == 2;
    }
    if n.is::<arith::ExtSI>() || n.is::<arith::ExtUI>() {
        let input = n.operands()[0];
        if b.def_of::<vector::TransferReadOp>(input).is_none() {
            return false;
        }
        return users(b, op).iter().all(|u| b[*u].is::<vector::ContractionOp>());
    }
    if n.is::<arith::ExtF>() || n.is::<arith::TruncF>() {
        return true;
    }
    elementwise_kind(b, op).is_some()
}

/// `extractStridedSliceSupportsMMAMatrixType`
fn slice_supports(b: &Body<'_>, op: OpId) -> bool {
    let Some(w) = warp_matrix(b, op) else { return false };
    let Some(c) = user_contract(b, op).and_then(|c| b[c].typed::<vector::ContractionOp>()) else { return false };
    let t = &b[b[op].results[0]].ty;
    match w.role {
        Role::B => *t == b[c.rhs].ty,
        Role::C => *t == b[c.acc].ty,
        Role::A => false,
    }
}

fn has_vector_result(b: &Body<'_>, op: OpId) -> bool {
    b[op].results.iter().any(|r| is_vector(&b[*r].ty))
}

fn has_vector_operand(b: &Body<'_>, op: OpId) -> bool {
    b[op].operands().iter().any(|v| is_vector(&b[*v].ty))
}

/// `getBackwardSlice` with the filter `hasVectorDest`, not inclusive
fn backward_slice(b: &Body<'_>, op: OpId, slice: &mut Vec<OpId>) {
    fn go(b: &Body<'_>, op: OpId, visited: &mut BTreeSet<OpId>, slice: &mut Vec<OpId>) {
        if b.has(op, Trait::IsIsolatedFromAbove) || !has_vector_result(b, op) {
            return;
        }
        for v in b[op].operands().iter().copied() {
            match b.def_op(v) {
                Some(d) => {
                    if !slice.contains(&d) && visited.insert(d) {
                        go(b, d, visited, slice);
                    } else {
                        visited.remove(&d);
                    }
                }
                None => {
                    let crate::Def::Arg(blk, _) = b[v].def else { continue };
                    if let Some(p) = b.block_owner(blk)
                        && !slice.contains(&p)
                    {
                        let rs = b[p].regions();
                        if rs.len() == 1 && b[rs[0]].blocks.len() == 1 {
                            go(b, p, visited, slice);
                        }
                    }
                }
            }
        }
        if !slice.contains(&op) {
            slice.push(op);
        }
    }
    let mut visited = BTreeSet::new();
    visited.insert(op);
    go(b, op, &mut visited, slice);
    slice.retain(|o| *o != op);
}

fn forward_impl(b: &Body<'_>, op: OpId, visited: &mut BTreeSet<OpId>, slice: &mut Vec<OpId>) {
    if !has_vector_operand(b, op) {
        return;
    }
    for r in b[op].regions() {
        for blk in b[r].blocks.to_vec() {
            for o in b.block_ops(blk) {
                if !slice.contains(&o) && visited.insert(o) {
                    forward_impl(b, o, visited, slice);
                }
            }
        }
    }
    for u in users(b, op) {
        if !slice.contains(&u) && visited.insert(u) {
            forward_impl(b, u, visited, slice);
        }
    }
    if !slice.contains(&op) {
        slice.push(op);
    }
}

/// `getForwardSlice` of an op, not inclusive
fn forward_slice(b: &Body<'_>, op: OpId, slice: &mut Vec<OpId>) {
    let mut visited = BTreeSet::new();
    visited.insert(op);
    forward_impl(b, op, &mut visited, slice);
    slice.retain(|o| *o != op);
    slice.reverse();
}

/// `getForwardSlice` of a value
fn forward_slice_of(b: &Body<'_>, v: ValueId, slice: &mut Vec<OpId>) {
    let mut visited = BTreeSet::new();
    for u in b.use_list(v) {
        visited.insert(u.op);
        forward_impl(b, u.op, &mut visited, slice);
    }
    slice.reverse();
}

/// `getSliceContract`
fn slice_contract(b: &Body<'_>, op: OpId) -> Vec<OpId> {
    let mut slice = vec![op];
    let mut i = 0;
    while i != slice.len() {
        let cur = slice[i];
        let mut back = Vec::new();
        backward_slice(b, cur, &mut back);
        for o in back {
            if !slice.contains(&o) {
                slice.push(o);
            }
        }
        let mut fwd = Vec::new();
        if b[cur].is::<scf_hand::For>() {
            for r in b[cur].results.to_vec() {
                forward_slice_of(b, r, &mut fwd);
            }
            let region = b[cur].regions()[0];
            let blk = b[region].blocks[0];
            for a in b[blk].args[1..].to_vec() {
                forward_slice_of(b, a, &mut fwd);
            }
        } else {
            forward_slice(b, cur, &mut fwd);
        }
        for o in fwd {
            if !slice.contains(&o) {
                slice.push(o);
            }
        }
        i += 1;
    }
    slice
}

/// `getOpToConvert`
fn ops_to_convert(b: &Body<'_>, root: OpId, nvgpu: bool) -> Vec<OpId> {
    let mut all = Vec::new();
    b.walk_post(root, &mut |o| all.push(o));
    let mut to_convert: Vec<OpId> = Vec::new();
    for o in all {
        if !b[o].is::<vector::ContractionOp>() && elementwise_kind(b, o).is_none() {
            continue;
        }
        if to_convert.contains(&o) {
            continue;
        }
        let deps = slice_contract(b, o);
        if deps.iter().any(|d| !supports(b, *d, nvgpu)) {
            continue;
        }
        for d in deps {
            if !to_convert.contains(&d) {
                to_convert.push(d);
            }
        }
    }
    b.topological_sort(&to_convert)
}

/// `inferFragType`
fn frag_type(b: &Body<'_>, op: OpId) -> &'static str {
    if let Some(u) = one_user(b, op)
        && b.has(u, Trait::Elementwise)
    {
        return frag_type(b, u);
    }
    for u in users(b, op) {
        let Some(c) = b[u].typed::<vector::ContractionOp>() else { continue };
        let r = b[op].results[0];
        if c.lhs == r {
            return "AOp";
        }
        if c.rhs == r {
            return "BOp";
        }
    }
    "COp"
}

fn mma_matrix(shape: &[i64], elem: &Type<'_>, frag: &str) -> Type<'static> {
    let dims: Vec<String> = shape.iter().map(|x| format!("{x}")).collect();
    Type::try_from(format!("!gpu.mma_matrix<{}x{elem}, \"{frag}\">", dims.join("x")).as_str()).expect("an mma matrix type").owned()
}

impl<'a> Mma<'_, '_, 'a> {
    fn b(&self) -> &Body<'a> {
        self.rw.body
    }

    fn index(&mut self, v: i64) -> ValueId {
        self.rw.put(arith::Constant { value: Attribute::index(v), result: Type::Index, ..Default::default() })
    }

    fn lane_id(&mut self) -> ValueId {
        self.rw.put(gpu::LaneIdOp { result: Type::Index, ..Default::default() })
    }

    /// `getXferIndices`
    fn xfer_indices(&mut self, indices: &[ValueId], perm: &AffineMap, offsets: &AffineMap, dim_values: &[ValueId]) -> Vec<ValueId> {
        let mut out = indices.to_vec();
        let mut k = 0;
        for r in &perm.results {
            let AffineExpr::Dim(p) = r else { continue };
            let prev = out[*p as usize];
            let mut dims: Vec<Ofr> = dim_values.iter().map(|v| Ofr::V(*v)).collect();
            dims.push(Ofr::V(prev));
            let map = AffineMap { dims: offsets.dims + 1, syms: 0, results: vec![d(offsets.dims).add(offsets.results[k].clone())] };
            k += 1;
            out[*p as usize] = self.rw.composed_apply(map, &dims);
        }
        out
    }

    fn convert_read(&mut self, op: OpId, r: vector::TransferReadOp<'a>) -> bool {
        self.rw.set_before(op);
        let Ok(map) = AffineMap::try_from(&r.permutation_map) else { return false };
        let Some(stride) = row_stride(&r.base_ty, &map) else { return false };
        let transpose = map.dims != 0 && map.results.first() == Some(&d(map.dims - 1));
        let mut result = self.b()[op].results[0];
        let mut el = r.vector.element_type().clone();
        let frag = frag_type(self.b(), op);
        if let Some(u) = one_user(self.b(), op) {
            let signed = self.b()[u].is::<arith::ExtSI>();
            if signed || self.b()[u].is::<arith::ExtUI>() {
                let w = el.bit_width().unwrap_or(0);
                el = Type::try_from(format!("{}i{w}", if signed { "s" } else { "u" }).as_str()).expect("an integer type").owned();
                result = self.b()[u].results[0];
            }
        }
        let ty = mma_matrix(&shape(&r.vector), &el, frag);
        let load = self.rw.put(gpu::SubgroupMmaLoadMatrixOp { src_memref: r.base, indices: r.indices.clone(), lead_dimension: Attribute::index(stride), transpose, src_memref_ty: r.base_ty.clone(), indices_ty: Type::Index, res: ty, ..Default::default() });
        self.mapping.insert(result, load);
        true
    }

    fn convert_write(&mut self, op: OpId, w: vector::TransferWriteOp<'a>) -> bool {
        self.rw.set_before(op);
        let Ok(map) = AffineMap::try_from(&w.permutation_map) else { return false };
        let Some(stride) = row_stride(&w.base_ty, &map) else { return false };
        let Some(&m) = self.mapping.get(&w.value_to_store) else { return false };
        let mt = self.b()[m].ty.clone();
        self.rw.emit(gpu::SubgroupMmaStoreMatrixOp { src: m, dst_memref: w.base, indices: w.indices.clone(), lead_dimension: Attribute::index(stride), transpose: false, src_ty: mt, dst_memref_ty: w.base_ty.clone(), indices_ty: Type::Index, ..Default::default() });
        self.rw.erase_op(op);
        true
    }

    fn convert_contract(&mut self, op: OpId, c: vector::ContractionOp<'a>) -> bool {
        self.rw.set_before(op);
        let (Some(&a), Some(&bb), Some(&cc)) = (self.mapping.get(&c.lhs), self.mapping.get(&c.rhs), self.mapping.get(&c.acc)) else { return false };
        let (at, bt, ct) = (self.b()[a].ty.clone(), self.b()[bb].ty.clone(), self.b()[cc].ty.clone());
        let mm = self.rw.put(gpu::SubgroupMmaComputeOp { op_a: a, op_b: bb, op_c: cc, op_a_ty: at, op_b_ty: bt, res: ct, ..Default::default() });
        let r = self.b()[op].results[0];
        self.mapping.insert(r, mm);
        true
    }

    fn convert_contract_sync(&mut self, op: OpId, c: vector::ContractionOp<'a>) -> bool {
        self.rw.set_before(op);
        let (Some(&a), Some(&bb), Some(&cc)) = (self.mapping.get(&c.lhs), self.mapping.get(&c.rhs), self.mapping.get(&c.acc)) else { return false };
        let (ls, rs) = (shape(&self.b()[c.lhs].ty), shape(&self.b()[c.rhs].ty));
        let (m, n, k) = (ls[0], rs[0], ls[1]);
        let (at, bt, ct) = (self.b()[a].ty.clone(), self.b()[bb].ty.clone(), self.b()[cc].ty.clone());
        let mm = self.rw.put(nvgpu::MmaSyncOp { matrix_a: a, matrix_b: bb, matrix_c: cc, mma_shape: Attribute::int_array(&[m, n, k]), matrix_a_ty: at, matrix_b_ty: bt, matrix_c_ty: ct.clone(), res: ct, ..Default::default() });
        let r = self.b()[op].results[0];
        self.mapping.insert(r, mm);
        true
    }

    fn splat_scalar(&self, c: &arith::Constant<'a>) -> Option<(Attribute<'a>, Type<'a>)> {
        let k = Const::try_from(&c.value).ok()?;
        let el = c.result.element_type().clone();
        let v = k.splat_value()?;
        Some((Attribute::from(Const::scalar(v, el.clone())), el))
    }

    fn convert_constant(&mut self, op: OpId, c: arith::Constant<'a>) -> bool {
        self.rw.set_before(op);
        let Some((value, el)) = self.splat_scalar(&c) else { return false };
        let scalar = self.rw.put(arith::Constant { value, result: el.clone(), ..Default::default() });
        let frag = frag_type(self.b(), op);
        let ty = mma_matrix(&shape(&c.result), &el, frag);
        let m = self.rw.put(gpu::SubgroupMmaConstantMatrixOp { value: scalar, value_ty: el, res: ty, ..Default::default() });
        let r = self.b()[op].results[0];
        self.mapping.insert(r, m);
        true
    }

    fn convert_constant_sync(&mut self, op: OpId, c: arith::Constant<'a>) -> bool {
        self.rw.set_before(op);
        let Some(w) = warp_matrix(self.b(), op) else { return false };
        let Some(reg) = register_type(&w) else { return false };
        let vt = operand_type(&reg);
        let Ok(k) = Const::try_from(&c.value) else { return false };
        let Some(v) = k.splat_value().filter(|_| k.elements) else { return false };
        let value = Attribute::from(Const::splat(v, vt.clone()));
        let m = self.rw.put(arith::Constant { value, result: vt, ..Default::default() });
        let r = self.b()[op].results[0];
        self.mapping.insert(r, m);
        true
    }

    fn convert_broadcast(&mut self, op: OpId, bc: vector::BroadcastOp<'a>) -> bool {
        self.rw.set_before(op);
        let frag = frag_type(self.b(), op);
        let ty = mma_matrix(&shape(&bc.vector), bc.vector.element_type(), frag);
        let m = self.rw.put(gpu::SubgroupMmaConstantMatrixOp { value: bc.source, value_ty: bc.source_ty.clone(), res: ty, ..Default::default() });
        let r = self.b()[op].results[0];
        self.mapping.insert(r, m);
        true
    }

    /// `convertForOp`
    fn convert_for(&mut self, op: OpId) -> bool {
        let inits: Vec<ValueId> = self.b()[op].typed::<scf_hand::For>().map(|f| f.init_args.clone()).unwrap_or_default();
        let mut new_operands = Vec::new();
        let mut arg_mapping = Vec::new();
        for (i, v) in inits.iter().enumerate() {
            let Some(&m) = self.mapping.get(v) else { continue };
            arg_mapping.push((i, inits.len() + new_operands.len()));
            new_operands.push(m);
        }
        let types: Vec<Type<'a>> = new_operands.iter().map(|v| self.b()[*v].ty.clone()).collect();
        let new = self.rw.with_extra(op, &new_operands, &types);
        let region = self.b()[new].regions()[0];
        let blk = self.b()[region].blocks[0];
        for t in &types {
            self.rw.body.add_arg(blk, t.clone());
        }
        for (from, to) in arg_mapping {
            let (rf, rt) = (self.b()[new].results[from], self.b()[new].results[to]);
            self.mapping.insert(rf, rt);
            let (af, at) = (self.b()[blk].args[from + 1], self.b()[blk].args[to + 1]);
            self.mapping.insert(af, at);
        }
        true
    }

    /// `convertYieldOp`
    fn convert_yield(&mut self, op: OpId) -> bool {
        self.rw.set_before(op);
        let Some(parent) = self.b().parent_op(op) else { return false };
        let inits: Vec<ValueId> = self.b()[parent].typed::<scf_hand::For>().map(|f| f.init_args.clone()).unwrap_or_default();
        let operands = self.b()[op].operands().to_vec();
        let mut out = operands.clone();
        for (i, v) in operands.iter().enumerate() {
            let Some(&m) = self.mapping.get(v) else { continue };
            out[i] = inits[i];
            out.push(m);
        }
        let types: Vec<Type<'a>> = out.iter().map(|v| self.b()[*v].ty.clone()).collect();
        self.rw.emit(scf::YieldOp { results: out, results_ty: types, ..Default::default() });
        self.rw.erase_op(op);
        true
    }

    fn convert_elementwise(&mut self, op: OpId, kind: &str) -> bool {
        self.rw.set_before(op);
        let mut args = Vec::new();
        for v in self.b()[op].operands().to_vec() {
            let Some(&m) = self.mapping.get(&v) else { return false };
            args.push(m);
        }
        let mut ty = self.b()[args[0]].ty.clone();
        if kind == "extf" || kind == "truncf" {
            let rt = self.b()[self.b()[op].results[0]].ty.clone();
            let frag = match &ty {
                Type::Extended(e) => e.inner().and_then(|i| i.rsplit_once(',')).map(|(_, f)| String::from(f.trim().trim_matches('"'))).unwrap_or_default(),
                _ => String::new(),
            };
            let s = shape(&rt);
            ty = mma_matrix(&s, rt.element_type(), &frag);
        }
        let args_ty: Vec<Type<'a>> = args.iter().map(|v| self.b()[*v].ty.clone()).collect();
        let e = self.rw.put(gpu::SubgroupMmaElementwiseOp { args, op_type: Attribute::dialect("gpu", &format!("<mma_element_wise {kind}>")), args_ty, res: ty, ..Default::default() });
        let r = self.b()[op].results[0];
        self.mapping.insert(r, e);
        true
    }

    fn read_to_loads(&mut self, op: OpId, r: vector::TransferReadOp<'a>) -> bool {
        self.rw.set_before(op);
        let Some(w) = warp_matrix(self.b(), op) else { return false };
        let shared = match &r.base_ty {
            Type::Shaped(s) => s.memory_space().is_some_and(|a| crate::AddressSpace::try_from(a) == Ok(crate::AddressSpace::Workgroup)),
            _ => false,
        };
        let mut ld = shared && tile_width(&w) == 128;
        let Ok(map) = AffineMap::try_from(&r.permutation_map) else { return false };
        let s = shape(&r.vector);
        let b = bits(&r.vector);
        if !is_minor_identity(&map) && (b != 16 || s[1] < 8 || s[0] * b < 128) {
            ld = false;
        }
        if ld { self.ld_matrix_loads(op, r, w, map) } else { self.non_ld_matrix_loads(op, r, w, map) }
    }

    /// `creatLdMatrixCompatibleLoads`
    fn ld_matrix_loads(&mut self, op: OpId, r: vector::TransferReadOp<'a>, w: WarpMatrix<'a>, map: AffineMap) -> bool {
        let Some(reg) = register_type(&w) else { return false };
        if map.results.len() != 2 {
            return false;
        }
        let (AffineExpr::Dim(a), AffineExpr::Dim(bb)) = (&map.results[0], &map.results[1]) else { return false };
        let transpose = a > bb;
        let Some(params) = ld_params(&w, transpose) else { return false };
        let lane = self.lane_id();
        let offsets = ld_coords(&params);
        let vt = operand_type(&reg);
        let indices = self.xfer_indices(&r.indices, &map, &offsets, &[lane]);
        let l = self.rw.put(nvgpu::LdMatrixOp { src_memref: r.base, indices, transpose: Attribute::Bool(transpose), num_tiles: Attribute::integer(params.num_tiles.into(), Type::int(32)), src_memref_ty: r.base_ty.clone(), indices_ty: Type::Index, res: vt, ..Default::default() });
        let res = self.b()[op].results[0];
        self.mapping.insert(res, l);
        true
    }

    /// `createNonLdMatrixLoads`
    fn non_ld_matrix_loads(&mut self, op: OpId, r: vector::TransferReadOp<'a>, w: WarpMatrix<'a>, map: AffineMap) -> bool {
        let Some(reg) = register_type(&w) else { return false };
        let lane = self.lane_id();
        let mut loaded = reg.register.clone();
        let vt = operand_type(&reg);
        let el = vt.element_type().clone();
        let z = match &el {
            Type::Float(k) => Scalar::Float(mlirformat::ApFloat::from_f64(*k, 0.0).expect("a float zero")),
            t => Scalar::Int(mlirformat::ApInt::new(t.bit_width().unwrap_or(64), 0)),
        };
        let zero = Attribute::from(Const::scalar(z, el.clone()));
        let fill = self.rw.put(arith::Constant { value: zero, result: el.clone(), ..Default::default() });
        let mut result = self.rw.put(vector::BroadcastOp { source: fill, source_ty: el.clone(), vector: vt.clone(), ..Default::default() });
        let vs = shape(&vt);
        if is_minor_identity(&map) {
            if !is_vector(&loaded) {
                loaded = vec_of(&[1], loaded);
            }
            for i in 0..vs[0] {
                let Some(coords) = lane_value_coords(&w) else { return false };
                let value_id = self.index(i * reg.elements_per_register);
                let idx = self.xfer_indices(&r.indices, &map, &coords, &[lane, value_id]);
                let e = self.rw.put(vector::LoadOp { base: r.base, indices: idx, base_ty: r.base_ty.clone(), indices_ty: Type::Index, result: loaded.clone(), ..Default::default() });
                result = self.rw.put(vector::InsertOp { value_to_store: e, dest: result, static_position: Attribute::dense_i64(&[i]), value_to_store_ty: loaded.clone(), dynamic_position_ty: Type::Index, result: vt.clone(), ..Default::default() });
            }
        } else {
            if is_vector(&loaded) {
                loaded = loaded.element_type().clone();
            }
            for i in 0..vs[0] {
                for inner in 0..vs[1] {
                    let value_id = self.index(i * reg.elements_per_register + inner);
                    let Some(coords) = lane_value_coords(&w) else { return false };
                    let idx = self.xfer_indices(&r.indices, &map, &coords, &[lane, value_id]);
                    let e = self.rw.put(memref::LoadOp { memref: r.base, indices: idx, memref_ty: r.base_ty.clone(), indices_ty: Type::Index, result: loaded.clone(), ..Default::default() });
                    result = self.rw.put(vector::InsertOp { value_to_store: e, dest: result, static_position: Attribute::dense_i64(&[i, inner]), value_to_store_ty: loaded.clone(), dynamic_position_ty: Type::Index, result: vt.clone(), ..Default::default() });
                }
            }
        }
        let res = self.b()[op].results[0];
        self.mapping.insert(res, result);
        true
    }

    /// `convertTransferWriteToStores`
    fn write_to_stores(&mut self, op: OpId, wr: vector::TransferWriteOp<'a>) -> bool {
        self.rw.set_before(op);
        let Some(&m) = self.mapping.get(&wr.value_to_store) else { return false };
        let Some(w) = warp_matrix(self.b(), op) else { return false };
        let Some(reg) = register_type(&w) else { return false };
        let vt = operand_type(&reg);
        let Ok(map) = AffineMap::try_from(&wr.permutation_map) else { return false };
        let lane = self.lane_id();
        let mt = self.b()[m].ty.clone();
        let row = vec_of(&[shape(&vt)[1]], vt.element_type().clone());
        for i in 0..shape(&vt)[0] {
            let value_id = self.index(i * reg.elements_per_register);
            let Some(coords) = lane_value_coords(&w) else { return false };
            let e = self.rw.put(vector::ExtractOp { source: m, static_position: Attribute::dense_i64(&[i]), source_ty: mt.clone(), dynamic_position_ty: Type::Index, result: row.clone(), ..Default::default() });
            let idx = self.xfer_indices(&wr.indices, &map, &coords, &[lane, value_id]);
            self.rw.emit(vector::StoreOp { value_to_store: e, base: wr.base, indices: idx, value_to_store_ty: row.clone(), base_ty: wr.base_ty.clone(), indices_ty: Type::Index, ..Default::default() });
        }
        self.rw.erase_op(op);
        true
    }

    /// `convertExtractStridedSlice`
    fn extract_strided_slice(&mut self, op: OpId, s: vector::ExtractStridedSliceOp<'a>) -> bool {
        self.rw.set_before(op);
        let Some(w) = warp_matrix(self.b(), op) else { return false };
        let Some(frag) = register_type(&w) else { return false };
        let Some(read) = self.b().def_of::<vector::TransferReadOp>(s.source) else { return false };
        let Some(rw_info) = warp_matrix(self.b(), read) else { return false };
        if register_type(&rw_info).is_none() {
            return false;
        }
        let rv = self.b()[read].results[0];
        let Some(&src) = self.mapping.get(&rv) else { return false };
        let offsets = s.offsets.int_values().unwrap_or_default();
        let warp_shape = shape(&s.source_ty);
        let mut slice_offset = [0i64, 0];
        if offsets[0] != 0 && offsets[1] != 0 {
            return false;
        }
        if offsets[0] != 0 {
            slice_offset[0] = warp_shape[0] / offsets[0];
        } else if offsets[1] != 0 {
            slice_offset[0] = warp_shape[1] / offsets[1];
        }
        let slice_shape = [frag.registers, frag.elements_per_register];
        let st = self.b()[src].ty.clone();
        let rt = vec_of(&slice_shape, st.element_type().clone());
        let n = self.rw.put(vector::ExtractStridedSliceOp { source: src, offsets: Attribute::int_array(&slice_offset), sizes: Attribute::int_array(&slice_shape), strides: Attribute::int_array(&[1, 1]), source_ty: st, result: rt, ..Default::default() });
        let r = self.b()[op].results[0];
        self.mapping.insert(r, n);
        true
    }
}

/// `convertVectorToMMAOps`
pub fn convert_vector_to_mma(rw: &mut Rewriter<'_, '_>, root: OpId) {
    let ops = ops_to_convert(rw.body, root, false);
    let mut c = Mma { rw, mapping: BTreeMap::new() };
    for op in ops {
        let node = c.b()[op].op.clone_box();
        let n = &*node;
        if let Some(r) = mlirformat::downcast_ref::<vector::TransferReadOp>(n) {
            c.convert_read(op, r.clone());
        } else if let Some(w) = mlirformat::downcast_ref::<vector::TransferWriteOp>(n) {
            c.convert_write(op, w.clone());
        } else if let Some(k) = mlirformat::downcast_ref::<vector::ContractionOp>(n) {
            c.convert_contract(op, k.clone());
        } else if let Some(k) = mlirformat::downcast_ref::<arith::Constant>(n) {
            c.convert_constant(op, k.clone());
        } else if let Some(k) = mlirformat::downcast_ref::<vector::BroadcastOp>(n) {
            c.convert_broadcast(op, k.clone());
        } else if mlirformat::downcast_ref::<scf_hand::For>(n).is_some() {
            c.convert_for(op);
        } else if mlirformat::downcast_ref::<scf::YieldOp>(n).is_some() {
            c.convert_yield(op);
        } else if let Some(k) = elementwise_kind(c.b(), op) {
            c.convert_elementwise(op, k);
        }
    }
}

/// `convertVectorToNVVMCompatibleMMASync`
pub fn convert_vector_to_mma_sync(rw: &mut Rewriter<'_, '_>, root: OpId) -> Result<(), String> {
    let ops = ops_to_convert(rw.body, root, true);
    let mut c = Mma { rw, mapping: BTreeMap::new() };
    for op in ops {
        let node = c.b()[op].op.clone_box();
        let n = &*node;
        let ok = if let Some(r) = mlirformat::downcast_ref::<vector::TransferReadOp>(n) {
            c.read_to_loads(op, r.clone())
        } else if let Some(w) = mlirformat::downcast_ref::<vector::TransferWriteOp>(n) {
            c.write_to_stores(op, w.clone())
        } else if let Some(s) = mlirformat::downcast_ref::<vector::ExtractStridedSliceOp>(n) {
            c.extract_strided_slice(op, s.clone())
        } else if let Some(k) = mlirformat::downcast_ref::<vector::ContractionOp>(n) {
            c.convert_contract_sync(op, k.clone())
        } else if mlirformat::downcast_ref::<scf_hand::For>(n).is_some() {
            c.convert_for(op)
        } else if mlirformat::downcast_ref::<scf::YieldOp>(n).is_some() {
            c.convert_yield(op)
        } else if let Some(k) = mlirformat::downcast_ref::<arith::Constant>(n) {
            c.convert_constant_sync(op, k.clone())
        } else {
            false
        };
        if !ok {
            return Err(format!("'{}' op failed to convert op during vector-to-nvgpu conversion", c.b()[op].name()));
        }
    }
    Ok(())
}

// ---- moved here as it was from crates/mlirpass/src/legacy/passes/vector/convert_vector_to_gpu.rs, to port onto SSA<O> ----

use crate::{pass, Body, GreedyConfig, OpId, PatternSet, Quiet, Rewriter, VectorToGpu};

/// ConvertVectorToGPUPass (VectorToGPU.cpp)
#[pass("convert-vector-to-gpu")]
pub struct ConvertVectorToGpu {
    #[opt("use-nvgpu")]
    use_nvgpu: bool,
}

impl crate::Run for ConvertVectorToGpu {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), mlirformat::Error> {
        let mut set = PatternSet::default();
        VectorToGpu::prepare(&mut set, self.use_nvgpu);
        for r in body[op].regions() {
            body.apply_greedily(r, &set, &GreedyConfig::default());
        }
        let mut quiet = Quiet;
        let mut rw = Rewriter::new(body, &mut quiet);
        if self.use_nvgpu {
            crate::convert_vector_to_mma_sync(&mut rw, op).map_err(mlirformat::Error)?;
            return Ok(());
        }
        crate::convert_vector_to_mma(&mut rw, op);
        Ok(())
    }
}
