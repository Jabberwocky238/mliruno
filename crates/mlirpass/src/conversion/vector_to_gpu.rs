//! `convert-vector-to-gpu` (upstream `VectorToGPU.cpp`): vector ops on 2-D vectors that feed a
//! `vector.contract` turned into `gpu.subgroup_mma_*` ops, or with `use-nvgpu` into
//! `nvgpu.mma.sync` and the loads and stores of its distributed fragments
//! (NVGPU/Utils/MMAUtils.cpp); the contraction and transpose canonicalizations first
//!
//! `use-nvgpu` only picks the patterns (by name) and which conversion runs: the conversion walks
//! the ops of the slices to convert itself, in topological order, as upstream does.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{AffineExpr, AffineMap, ApFloat, ApInt, Attribute, Const, Contains, Def, Dim, FloatKind, OpId, Scalar, ShapedKind, Type, ValueId, SSA};
use mlirformat::{affine, arith, gpu, memref, nvgpu, scf, vector, Ofr, Read};
use moremath::Executor;

use crate::analysis::MemrefLayout;
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_greedily, Folding, GreedyConfig, Pattern, Rewriter, Rewrites, Selection};

/// The ops the conversion looks at or makes
pub(crate) trait VectorGpuRegistry<'a>:
    mlirformat::Registry<'a>
    + Contains<vector::ContractionOp<'a>> + Contains<vector::TransposeOp<'a>> + Contains<vector::TransferReadOp<'a>> + Contains<vector::TransferWriteOp<'a>> + Contains<vector::ExtractStridedSliceOp<'a>> + Contains<vector::BroadcastOp<'a>> + Contains<vector::LoadOp<'a>> + Contains<vector::StoreOp<'a>> + Contains<vector::ExtractOp<'a>> + Contains<vector::InsertOp<'a>>
    + Contains<arith::ExtSI<'a>> + Contains<arith::ExtUI<'a>> + Contains<arith::ExtF<'a>> + Contains<arith::TruncF<'a>> + Contains<arith::Constant<'a>> + Contains<arith::AddF<'a>> + Contains<arith::AddI<'a>> + Contains<arith::DivF<'a>> + Contains<arith::DivSI<'a>> + Contains<arith::DivUI<'a>> + Contains<arith::MaximumF<'a>> + Contains<arith::MinimumF<'a>> + Contains<arith::MulF<'a>> + Contains<arith::MulI<'a>> + Contains<arith::NegF<'a>> + Contains<arith::SubF<'a>> + Contains<arith::SubI<'a>>
    + Contains<gpu::SubgroupMmaLoadMatrixOp<'a>> + Contains<gpu::SubgroupMmaStoreMatrixOp<'a>> + Contains<gpu::SubgroupMmaComputeOp<'a>> + Contains<gpu::SubgroupMmaConstantMatrixOp<'a>> + Contains<gpu::SubgroupMmaElementwiseOp<'a>> + Contains<gpu::LaneIdOp<'a>>
    + Contains<nvgpu::MmaSyncOp<'a>> + Contains<nvgpu::LdMatrixOp<'a>> + Contains<memref::LoadOp<'a>>
    + Contains<scf::For<'a>> + Contains<scf::YieldOp<'a>> + Contains<affine::Apply<'a>>
{
}

impl<'a, O> VectorGpuRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + Contains<vector::ContractionOp<'a>> + Contains<vector::TransposeOp<'a>> + Contains<vector::TransferReadOp<'a>> + Contains<vector::TransferWriteOp<'a>> + Contains<vector::ExtractStridedSliceOp<'a>> + Contains<vector::BroadcastOp<'a>> + Contains<vector::LoadOp<'a>> + Contains<vector::StoreOp<'a>> + Contains<vector::ExtractOp<'a>> + Contains<vector::InsertOp<'a>>
        + Contains<arith::ExtSI<'a>> + Contains<arith::ExtUI<'a>> + Contains<arith::ExtF<'a>> + Contains<arith::TruncF<'a>> + Contains<arith::Constant<'a>> + Contains<arith::AddF<'a>> + Contains<arith::AddI<'a>> + Contains<arith::DivF<'a>> + Contains<arith::DivSI<'a>> + Contains<arith::DivUI<'a>> + Contains<arith::MaximumF<'a>> + Contains<arith::MinimumF<'a>> + Contains<arith::MulF<'a>> + Contains<arith::MulI<'a>> + Contains<arith::NegF<'a>> + Contains<arith::SubF<'a>> + Contains<arith::SubI<'a>>
        + Contains<gpu::SubgroupMmaLoadMatrixOp<'a>> + Contains<gpu::SubgroupMmaStoreMatrixOp<'a>> + Contains<gpu::SubgroupMmaComputeOp<'a>> + Contains<gpu::SubgroupMmaConstantMatrixOp<'a>> + Contains<gpu::SubgroupMmaElementwiseOp<'a>> + Contains<gpu::LaneIdOp<'a>>
        + Contains<nvgpu::MmaSyncOp<'a>> + Contains<nvgpu::LdMatrixOp<'a>> + Contains<memref::LoadOp<'a>>
        + Contains<scf::For<'a>> + Contains<scf::YieldOp<'a>> + Contains<affine::Apply<'a>>
{
}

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

fn shape(t: &Type<'_>) -> Vec<i64> {
    t.dims().unwrap_or_default()
}

fn is_vector(t: &Type<'_>) -> bool {
    matches!(t, Type::Shaped(s) if s.kind == ShapedKind::Vector)
}

fn bits(t: &Type<'_>) -> i64 {
    t.element_type().bit_width().unwrap_or(0) as i64
}

fn vec_of<'a>(shape: &[i64], elem: Type<'a>) -> Type<'a> {
    Type::vector(shape, &vec![false; shape.len()], elem)
}

fn transposed<'a>(t: &Type<'a>) -> Type<'a> {
    let s = shape(t);
    vec_of(&[s[1], s[0]], t.element_type().clone())
}

fn type_of<'a>(text: &str) -> Option<Type<'a>> {
    <Type<'_> as Read<'_>>::from_text(text).ok().map(mlircontext::IntoStatic::into_static)
}

fn mma_matrix<'a>(shape: &[i64], elem: &Type<'_>, frag: &str) -> Option<Type<'a>> {
    let dims: Vec<String> = shape.iter().map(|x| format!("{x}")).collect();
    type_of(&format!("!gpu.mma_matrix<{}x{elem}, \"{frag}\">", dims.join("x")))
}

/// A transfer op's map, in-bounds flags, mask, base and its type, indices, and its vector type
struct Xfer<'a> {
    map: AffineMap,
    in_bounds: Attribute<'a>,
    masked: bool,
    base: ValueId,
    base_ty: Type<'a>,
    indices: Vec<ValueId>,
    vt: Type<'a>,
}

fn xfer<'a, O: VectorGpuRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<Xfer<'a>> {
    if let Some(r) = ssa.get::<vector::TransferReadOp<'a>>(op) {
        let p = vector::TransferReadOp::parts(ssa, op);
        return Some(Xfer { map: AffineMap::try_from(&r.permutation_map).ok()?, in_bounds: r.in_bounds.clone(), masked: !p.mask.is_empty(), base: p.base, base_ty: p.base_ty, indices: p.indices, vt: p.vector });
    }
    let w = ssa.get::<vector::TransferWriteOp<'a>>(op)?;
    let p = vector::TransferWriteOp::parts(ssa, op);
    Some(Xfer { map: AffineMap::try_from(&w.permutation_map).ok()?, in_bounds: w.in_bounds.clone(), masked: !p.mask.is_empty(), base: p.base, base_ty: p.base_ty, indices: p.indices, vt: p.value_to_store_ty })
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

/// A `vector.transpose` of `v`; under `through_ext`, of the input of the sign or zero extension
/// `v` is, extended again
fn transpose<'a, O: VectorGpuRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId, through_ext: bool) -> ValueId {
    let make = |rw: &mut Rewriter<'_, 'a, O>, v: ValueId| {
        let t = rw.ssa().value_type(v).clone();
        rw.put(vector::TransposeOp { permutation: Attribute::dense_i64(&[1, 0]) }, vector::TransposeOp::state(vector::TransposeOpParts { vector: v, vector_ty: t.clone(), result: transposed(&t) }, Vec::new(), None))
    };
    if through_ext && let Some(e) = rw.ssa().defining_op(v) {
        let ssa = rw.ssa();
        let signed = ssa.is::<arith::ExtSI<'a>>(e);
        if signed || ssa.is::<arith::ExtUI<'a>>(e) {
            let input = ssa.operand(e, 0);
            let el = ssa.value_type(v).element_type().clone();
            let t = make(rw, input);
            let tt = rw.ssa().value_type(t).clone();
            let out = vec_of(&shape(&tt), el);
            return if signed {
                rw.put(arith::ExtSI::default(), arith::ExtSI::state(arith::ExtSIParts { input: t, in_ty: tt, out }, Vec::new(), None))
            } else {
                rw.put(arith::ExtUI::default(), arith::ExtUI::state(arith::ExtUIParts { input: t, in_ty: tt, out }, Vec::new(), None))
            };
        }
    }
    make(rw, v)
}

/// `CanonicalizeContractMatmulToMMT` (`mmt`) and `PrepareContractToGPUMMA`: the contraction
/// made `{mk, nk, mn}` or `{mk, kn, mn}` by transposes of its operands
fn canonicalize_matmul<'a, O: VectorGpuRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, mmt: bool) -> bool {
    let Some(c) = rw.ssa().get::<vector::ContractionOp<'a>>(op).cloned() else { return false };
    if !gemm_iterators(&c.iterator_types) {
        return false;
    }
    let Some(maps) = contract_maps(&c) else { return false };
    let canonical = if mmt { infer([[M, K], [N, K], [M, N]]) } else { infer([[M, K], [K, N], [M, N]]) };
    if maps == canonical {
        return false;
    }
    let p = vector::ContractionOp::parts(rw.ssa(), op);
    let (mut lhs, mut rhs) = (p.lhs, p.rhs);
    // (the maps, transpose lhs, transpose rhs, swap first)
    let cases: [([[u32; 2]; 3], bool, bool, bool); 7] = if mmt {
        [
            ([[M, K], [K, N], [M, N]], false, true, false),
            ([[K, M], [N, K], [M, N]], true, false, false),
            ([[K, M], [K, N], [M, N]], true, true, false),
            ([[K, M], [K, N], [N, M]], true, true, true),
            ([[K, M], [N, K], [N, M]], false, true, true),
            ([[M, K], [K, N], [N, M]], true, false, true),
            ([[M, K], [N, K], [N, M]], false, false, true),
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
        ]
    };
    let Some(&(_, tl, tr, swap)) = cases.iter().find(|(m, ..)| maps == infer(*m)) else { return false };
    rw.set_before(op);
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
    let ssa = rw.ssa();
    let (lhs_ty, rhs_ty) = (ssa.value_type(lhs).clone(), ssa.value_type(rhs).clone());
    let new = vector::ContractionOp { indexing_maps: Attribute::Array(canonical.iter().map(Attribute::from).collect()), kind: Some(Attribute::dialect("vector.kind", "<add>")), ..c };
    let parts = vector::ContractionOpParts { lhs, rhs, acc: p.acc, lhs_ty, rhs_ty, acc_ty: p.acc_ty.clone(), result: p.acc_ty };
    rw.replace_with(op, new, vector::ContractionOp::state(parts, Vec::new(), None));
    true
}

/// `CombineTransferReadOpTranspose`: a transpose (through an extension) of an unmasked in-bounds
/// read one read of the composed map
fn combine_read_transpose<'a, O: VectorGpuRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let ssa = rw.ssa();
    let Some(t) = ssa.get::<vector::TransposeOp<'a>>(op) else { return false };
    let mut source = ssa.operand(op, 0);
    let res_ty = ssa.value_type(ssa.result(op, 0)).clone();
    let mut result_ty = res_ty.clone();
    let ext = ssa.defining_op(source).and_then(|e| {
        let k = if ssa.is::<arith::ExtSI<'a>>(e) { 0 } else if ssa.is::<arith::ExtUI<'a>>(e) { 1 } else if ssa.is::<arith::ExtF<'a>>(e) { 2 } else { return None };
        Some((k, e))
    });
    if let Some((_, e)) = ext {
        source = ssa.operand(e, 0);
        result_ty = vec_of(&shape(&result_ty), ssa.value_type(source).element_type().clone());
    }
    let Some(read) = ssa.defining_op(source).filter(|r| ssa.is::<vector::TransferReadOp<'a>>(*r)) else { return false };
    let Some(x) = xfer(ssa, read) else { return false };
    if x.map.results.is_empty() || x.masked || out_of_bounds(&x.map, &x.in_bounds) {
        return false;
    }
    let perm = t.permutation.dense_values().unwrap_or_default();
    let pmap = AffineMap { dims: perm.len() as u32, syms: 0, results: perm.iter().map(|p| d(*p as u32)).collect() };
    let new_map = pmap.compose(&x.map);
    let Some(old) = ssa.get::<vector::TransferReadOp<'a>>(read).cloned() else { return false };
    let parts = vector::TransferReadOpParts { vector: result_ty.clone(), ..vector::TransferReadOp::parts(ssa, read) };
    rw.set_before(op);
    let mut result = rw.put(vector::TransferReadOp { permutation_map: Attribute::from(&new_map), ..old }, vector::TransferReadOp::state(parts, Vec::new(), None));
    if let Some((k, _)) = ext {
        let (in_ty, out) = (result_ty, res_ty);
        result = match k {
            0 => rw.put(arith::ExtSI::default(), arith::ExtSI::state(arith::ExtSIParts { input: result, in_ty, out }, Vec::new(), None)),
            1 => rw.put(arith::ExtUI::default(), arith::ExtUI::state(arith::ExtUIParts { input: result, in_ty, out }, Vec::new(), None)),
            _ => rw.put(arith::ExtF::default(), arith::ExtF::state(arith::ExtFParts { input: result, in_ty, out }, Vec::new(), None)),
        };
    }
    rw.replace_op(op, &[result]);
    true
}

/// `PrepareContractToGPUMMA`
pub struct PrepareContractToGpuMma;

/// `CanonicalizeContractMatmulToMMT`
pub struct CanonicalizeContractMatmulToMmt;

/// `CombineTransferReadOpTranspose`
pub struct CombineTransferReadOpTranspose;

impl<'a, O: VectorGpuRegistry<'a>> Pattern<'a, O> for PrepareContractToGpuMma {
    const NAME: &'static str = "PrepareContractToGPUMMA";

    fn matches(op: &O) -> bool {
        Contains::<vector::ContractionOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        canonicalize_matmul(rw, op, false)
    }
}

impl<'a, O: VectorGpuRegistry<'a>> Pattern<'a, O> for CanonicalizeContractMatmulToMmt {
    const NAME: &'static str = "CanonicalizeContractMatmulToMMT";

    fn matches(op: &O) -> bool {
        Contains::<vector::ContractionOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        canonicalize_matmul(rw, op, true)
    }
}

impl<'a, O: VectorGpuRegistry<'a>> Pattern<'a, O> for CombineTransferReadOpTranspose {
    const NAME: &'static str = "CombineTransferReadOpTranspose";

    fn matches(op: &O) -> bool {
        Contains::<vector::TransposeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        combine_read_transpose(rw, op)
    }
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

fn users<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId) -> Vec<OpId> {
    ssa.results(op).iter().flat_map(|r| ssa.uses(*r).iter().map(|u| u.op)).collect()
}

fn one_user<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId) -> Option<OpId> {
    let us = users(ssa, op);
    (us.len() == 1).then(|| us[0])
}

/// `getUserContract`
fn user_contract<'a, O: VectorGpuRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<OpId> {
    users(ssa, op).into_iter().find(|u| ssa.is::<vector::ContractionOp<'a>>(*u))
}

/// `getWarpMatrixInfo`
fn warp_matrix<'a, O: VectorGpuRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<WarpMatrix<'a>> {
    let ty = if ssa.is::<vector::TransferWriteOp<'a>>(op) {
        vector::TransferWriteOp::parts(ssa, op).value_to_store_ty
    } else if ssa.is::<vector::TransferReadOp<'a>>(op) || ssa.is::<vector::ContractionOp<'a>>(op) || ssa.is::<vector::ExtractStridedSliceOp<'a>>(op) || ssa.is::<arith::Constant<'a>>(op) {
        ssa.value_type(ssa.result(op, 0)).clone()
    } else {
        return None;
    };
    let mut role = Role::C;
    if let Some(c) = user_contract(ssa, op) {
        let r = ssa.results(op).first().copied();
        if r == Some(ssa.operand(c, 0)) {
            role = Role::A;
        } else if r == Some(ssa.operand(c, 1)) {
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
    if strides.last() != Some(&1) || map.results.len() != 2 {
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

fn read_supports<'a, O: VectorGpuRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, x: &Xfer<'a>) -> bool {
    if x.masked || out_of_bounds(&x.map, &x.in_bounds) || shape(&x.vt).len() != 2 || row_stride(&x.base_ty, &x.map).is_none() {
        return false;
    }
    if matches!(x.vt.element_type(), Type::Integer { width: 8, .. }) {
        let ok = one_user(ssa, op).is_some_and(|u| ssa.is::<arith::ExtSI<'a>>(u) || ssa.is::<arith::ExtUI<'a>>(u));
        if !ok {
            return false;
        }
    }
    x.map.dims > 0 && x.map.results.contains(&d(x.map.dims - 1))
}

fn write_supports(x: &Xfer<'_>) -> bool {
    if x.map.results.is_empty() || x.masked || out_of_bounds(&x.map, &x.in_bounds) || shape(&x.vt).len() != 2 {
        return false;
    }
    if row_stride(&x.base_ty, &x.map).is_none_or(|s| s == 0) {
        return false;
    }
    x.map.dims > 0 && x.map.results.get(1) == Some(&d(x.map.dims - 1))
}

/// `canLowerToWarpMatrixOperation` of a read
fn warp_read(x: &Xfer<'_>) -> bool {
    if x.masked || out_of_bounds(&x.map, &x.in_bounds) {
        return false;
    }
    let s = shape(&x.vt);
    if s.len() != 2 || s.iter().any(|v| *v < 0) {
        return false;
    }
    row_major_strides(&x.base_ty).is_some_and(|st| st.last() == Some(&1))
}

/// `canLowerToWarpMatrixOperation` of a write
fn warp_write(x: &Xfer<'_>) -> bool {
    if x.masked || out_of_bounds(&x.map, &x.in_bounds) || x.map.results.is_empty() {
        return false;
    }
    let s = shape(&x.vt);
    if s.len() != 2 || s.iter().any(|v| *v < 0) || !is_minor_identity(&x.map) {
        return false;
    }
    row_major_strides(&x.base_ty).is_some_and(|st| st.last() == Some(&1))
}

/// `convertElementwiseOpToMMA`'s kind of `op`
fn elementwise_kind<'a, O: VectorGpuRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<&'static str> {
    Some(if ssa.is::<arith::AddF<'a>>(op) {
        "addf"
    } else if ssa.is::<arith::AddI<'a>>(op) {
        "addi"
    } else if ssa.is::<arith::DivF<'a>>(op) {
        "divf"
    } else if ssa.is::<arith::DivSI<'a>>(op) {
        "divs"
    } else if ssa.is::<arith::DivUI<'a>>(op) {
        "divu"
    } else if ssa.is::<arith::ExtF<'a>>(op) {
        "extf"
    } else if ssa.is::<arith::MaximumF<'a>>(op) {
        "maxf"
    } else if ssa.is::<arith::MinimumF<'a>>(op) {
        "minf"
    } else if ssa.is::<arith::MulF<'a>>(op) {
        "mulf"
    } else if ssa.is::<arith::MulI<'a>>(op) {
        "muli"
    } else if ssa.is::<arith::NegF<'a>>(op) {
        "negatef"
    } else if ssa.is::<arith::SubF<'a>>(op) {
        "subf"
    } else if ssa.is::<arith::SubI<'a>>(op) {
        "subi"
    } else if ssa.is::<arith::TruncF<'a>>(op) {
        "truncf"
    } else {
        return None;
    })
}

/// `supportsMMaMatrixType`
fn supports<'a, O: VectorGpuRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, nvgpu: bool) -> bool {
    if ssa.is::<scf::For<'a>>(op) || ssa.is::<scf::YieldOp<'a>>(op) {
        return true;
    }
    if ssa.is::<vector::TransferReadOp<'a>>(op) {
        let Some(x) = xfer(ssa, op) else { return false };
        return if nvgpu { warp_read(&x) } else { read_supports(ssa, op, &x) };
    }
    if ssa.is::<vector::TransferWriteOp<'a>>(op) {
        let Some(x) = xfer(ssa, op) else { return false };
        return if nvgpu { warp_write(&x) } else { write_supports(&x) };
    }
    if ssa.is::<vector::ExtractStridedSliceOp<'a>>(op) {
        return nvgpu && slice_supports(ssa, op);
    }
    if let Some(c) = ssa.get::<vector::ContractionOp<'a>>(op) {
        if !gemm_iterators(&c.iterator_types) {
            return false;
        }
        let want = if nvgpu { infer([[M, K], [N, K], [M, N]]) } else { infer([[M, K], [K, N], [M, N]]) };
        return contract_maps(c).is_some_and(|m| m == want);
    }
    if let Some(c) = ssa.get::<arith::Constant<'a>>(op) {
        let rt = ssa.value_type(ssa.result(op, 0));
        return shape(rt).len() == 2 && is_vector(rt) && Const::try_from(&c.value).is_ok_and(|k| k.elements && k.is_splat());
    }
    if ssa.is::<vector::BroadcastOp<'a>>(op) {
        return shape(ssa.value_type(ssa.result(op, 0))).len() == 2;
    }
    if ssa.is::<arith::ExtSI<'a>>(op) || ssa.is::<arith::ExtUI<'a>>(op) {
        let input = ssa.operand(op, 0);
        if !ssa.defining_op(input).is_some_and(|d| ssa.is::<vector::TransferReadOp<'a>>(d)) {
            return false;
        }
        return users(ssa, op).iter().all(|u| ssa.is::<vector::ContractionOp<'a>>(*u));
    }
    if ssa.is::<arith::ExtF<'a>>(op) || ssa.is::<arith::TruncF<'a>>(op) {
        return true;
    }
    elementwise_kind(ssa, op).is_some()
}

/// `extractStridedSliceSupportsMMAMatrixType`
fn slice_supports<'a, O: VectorGpuRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    let Some(w) = warp_matrix(ssa, op) else { return false };
    let Some(c) = user_contract(ssa, op) else { return false };
    let t = ssa.value_type(ssa.result(op, 0));
    match w.role {
        Role::B => t == ssa.value_type(ssa.operand(c, 1)),
        Role::C => t == ssa.value_type(ssa.operand(c, 2)),
        Role::A => false,
    }
}

fn has_vector_result<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId) -> bool {
    ssa.results(op).iter().any(|r| is_vector(ssa.value_type(*r)))
}

fn has_vector_operand<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId) -> bool {
    ssa.operands(op).iter().any(|v| is_vector(ssa.value_type(*v)))
}

fn backward_go<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId, visited: &mut BTreeSet<OpId>, slice: &mut Vec<OpId>) {
    if ssa.spec(op).traits.set.is_isolated_from_above || !has_vector_result(ssa, op) {
        return;
    }
    for v in ssa.operands(op).to_vec() {
        match ssa.defining_op(v) {
            Some(dop) => {
                if !slice.contains(&dop) && visited.insert(dop) {
                    backward_go(ssa, dop, visited, slice);
                } else {
                    visited.remove(&dop);
                }
            }
            None => {
                let Def::Arg(blk, _) = ssa.def(v) else { continue };
                if let Some(p) = ssa.block_parent_op(blk)
                    && !slice.contains(&p)
                {
                    let rs = ssa.regions(p);
                    if rs.len() == 1 && ssa.blocks(rs[0]).len() == 1 {
                        backward_go(ssa, p, visited, slice);
                    }
                }
            }
        }
    }
    if !slice.contains(&op) {
        slice.push(op);
    }
}

/// `getBackwardSlice` with the filter `hasVectorDest`, not inclusive
fn backward_slice<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId, slice: &mut Vec<OpId>) {
    let mut visited = BTreeSet::new();
    visited.insert(op);
    backward_go(ssa, op, &mut visited, slice);
    slice.retain(|o| *o != op);
}

fn forward_impl<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId, visited: &mut BTreeSet<OpId>, slice: &mut Vec<OpId>) {
    if !has_vector_operand(ssa, op) {
        return;
    }
    for &r in ssa.regions(op) {
        for &blk in ssa.blocks(r) {
            for o in ssa.block_ops(blk).collect::<Vec<_>>() {
                if !slice.contains(&o) && visited.insert(o) {
                    forward_impl(ssa, o, visited, slice);
                }
            }
        }
    }
    for u in users(ssa, op) {
        if !slice.contains(&u) && visited.insert(u) {
            forward_impl(ssa, u, visited, slice);
        }
    }
    if !slice.contains(&op) {
        slice.push(op);
    }
}

/// `getForwardSlice` of an op, not inclusive
fn forward_slice<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId, slice: &mut Vec<OpId>) {
    let mut visited = BTreeSet::new();
    visited.insert(op);
    forward_impl(ssa, op, &mut visited, slice);
    slice.retain(|o| *o != op);
    slice.reverse();
}

/// `getForwardSlice` of a value
fn forward_slice_of<O: mlircontext::Registry>(ssa: &SSA<'_, O>, v: ValueId, slice: &mut Vec<OpId>) {
    let mut visited = BTreeSet::new();
    for u in ssa.uses(v).to_vec() {
        visited.insert(u.op);
        forward_impl(ssa, u.op, &mut visited, slice);
    }
    slice.reverse();
}

/// `getSliceContract`
fn slice_contract<'a, O: VectorGpuRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Vec<OpId> {
    let mut slice = vec![op];
    let mut i = 0;
    while i != slice.len() {
        let cur = slice[i];
        let mut back = Vec::new();
        backward_slice(ssa, cur, &mut back);
        for o in back {
            if !slice.contains(&o) {
                slice.push(o);
            }
        }
        let mut fwd = Vec::new();
        if ssa.is::<scf::For<'a>>(cur) {
            for r in ssa.results(cur).to_vec() {
                forward_slice_of(ssa, r, &mut fwd);
            }
            if let Some(&blk) = ssa.regions(cur).first().and_then(|r| ssa.blocks(*r).first()) {
                for a in ssa.args(blk).get(1..).unwrap_or(&[]).to_vec() {
                    forward_slice_of(ssa, a, &mut fwd);
                }
            }
        } else {
            forward_slice(ssa, cur, &mut fwd);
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

/// `getOpToConvert`: the slices of contractions and elementwise ops all of whose ops convert, in
/// topological order (here: the order of a walk before what is in them)
fn ops_to_convert<'a, O: VectorGpuRegistry<'a>>(ssa: &SSA<'a, O>, root: OpId, nvgpu: bool) -> Vec<OpId> {
    let mut to_convert: Vec<OpId> = Vec::new();
    for o in ssa.postorder(root) {
        if (!ssa.is::<vector::ContractionOp<'a>>(o) && elementwise_kind(ssa, o).is_none()) || to_convert.contains(&o) {
            continue;
        }
        let deps = slice_contract(ssa, o);
        if deps.iter().any(|dop| !supports(ssa, *dop, nvgpu)) {
            continue;
        }
        for dop in deps {
            if !to_convert.contains(&dop) {
                to_convert.push(dop);
            }
        }
    }
    let order: BTreeMap<OpId, usize> = ssa.preorder(root).into_iter().enumerate().map(|(i, o)| (o, i)).collect();
    to_convert.sort_by_key(|o| order.get(o).copied().unwrap_or(usize::MAX));
    to_convert
}

/// `inferFragType`
fn frag_type<'a, O: VectorGpuRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> &'static str {
    if let Some(u) = one_user(ssa, op)
        && ssa.spec(u).traits.set.elementwise
    {
        return frag_type(ssa, u);
    }
    let r = ssa.result(op, 0);
    for u in users(ssa, op) {
        if !ssa.is::<vector::ContractionOp<'a>>(u) {
            continue;
        }
        if ssa.operand(u, 0) == r {
            return "AOp";
        }
        if ssa.operand(u, 1) == r {
            return "BOp";
        }
    }
    "COp"
}

/// The conversion of the ops to convert, with what each converted value maps to
struct Mma<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
    mapping: BTreeMap<ValueId, ValueId>,
}

impl<'a, O: VectorGpuRegistry<'a>> Mma<'_, '_, 'a, O> {
    fn ssa(&self) -> &SSA<'a, O> {
        self.rw.ssa()
    }

    fn ty(&self, v: ValueId) -> Type<'a> {
        self.ssa().value_type(v).clone()
    }

    fn index(&mut self, v: i64) -> ValueId {
        self.rw.put(arith::Constant { value: Attribute::index(v) }, arith::Constant::state(arith::ConstantParts { result: Type::Index }, Vec::new(), None))
    }

    fn lane_id(&mut self) -> ValueId {
        self.rw.put(gpu::LaneIdOp::default(), gpu::LaneIdOp::state(gpu::LaneIdOpParts { result: Type::Index }, Vec::new(), None))
    }

    fn const_index(&self, v: ValueId) -> Option<i64> {
        let dop = self.ssa().defining_op(v)?;
        let c = self.ssa().get::<arith::Constant<'a>>(dop)?;
        i64::try_from(Const::try_from(&c.value).ok()?.as_int()?.signed()).ok()
    }

    /// `map` (one result) of `dims`: a constant where the dims it reads are, else an
    /// `affine.apply` (upstream `makeComposedAffineApply`, without composing with the applies that
    /// make them)
    fn apply(&mut self, map: AffineMap, dims: &[Ofr]) -> ValueId {
        let mut operands = Vec::new();
        let exprs: Vec<AffineExpr> = dims
            .iter()
            .map(|o| match o {
                Ofr::C(c) => AffineExpr::Const(*c),
                Ofr::V(v) => match self.const_index(*v) {
                    Some(c) => AffineExpr::Const(c),
                    None => {
                        operands.push(*v);
                        d(operands.len() as u32 - 1)
                    }
                },
            })
            .collect();
        let e = map.results[0].replace(&exprs, &[]).simplify(operands.len() as u32, 0);
        if let AffineExpr::Const(c) = e {
            return self.index(c);
        }
        let map = Attribute::from(&AffineMap { dims: operands.len() as u32, syms: 0, results: vec![e] });
        self.rw.put(affine::Apply { map }, affine::Apply::state(affine::ApplyParts { map_operands: operands, operands_ty: Type::Index, result: Type::Index }, Vec::new(), None))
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
            out[*p as usize] = self.apply(map, &dims);
        }
        out
    }

    fn convert_read(&mut self, op: OpId) -> bool {
        self.rw.set_before(op);
        let Some(x) = xfer(self.ssa(), op) else { return false };
        let Some(stride) = row_stride(&x.base_ty, &x.map) else { return false };
        let transpose = x.map.dims != 0 && x.map.results.first() == Some(&d(x.map.dims - 1));
        let mut result = self.ssa().result(op, 0);
        let mut el = x.vt.element_type().clone();
        let frag = frag_type(self.ssa(), op);
        if let Some(u) = one_user(self.ssa(), op) {
            let signed = self.ssa().is::<arith::ExtSI<'a>>(u);
            if signed || self.ssa().is::<arith::ExtUI<'a>>(u) {
                let w = el.bit_width().unwrap_or(0);
                let Some(t) = type_of(&format!("{}i{w}", if signed { "s" } else { "u" })) else { return false };
                el = t;
                result = self.ssa().result(u, 0);
            }
        }
        let Some(res) = mma_matrix(&shape(&x.vt), &el, frag) else { return false };
        let parts = gpu::SubgroupMmaLoadMatrixOpParts { src_memref: x.base, indices: x.indices, src_memref_ty: x.base_ty, indices_ty: Type::Index, res };
        let load = self.rw.put(gpu::SubgroupMmaLoadMatrixOp { lead_dimension: Attribute::index(stride), transpose }, gpu::SubgroupMmaLoadMatrixOp::state(parts, Vec::new(), None));
        self.mapping.insert(result, load);
        true
    }

    fn convert_write(&mut self, op: OpId) -> bool {
        self.rw.set_before(op);
        let Some(x) = xfer(self.ssa(), op) else { return false };
        let Some(stride) = row_stride(&x.base_ty, &x.map) else { return false };
        let value = self.ssa().operand(op, 0);
        let Some(&m) = self.mapping.get(&value) else { return false };
        let src_ty = self.ty(m);
        let parts = gpu::SubgroupMmaStoreMatrixOpParts { src: m, dst_memref: x.base, indices: x.indices, src_ty, dst_memref_ty: x.base_ty, indices_ty: Type::Index };
        self.rw.create(gpu::SubgroupMmaStoreMatrixOp { lead_dimension: Attribute::index(stride), transpose: false }, gpu::SubgroupMmaStoreMatrixOp::state(parts, Vec::new(), None));
        self.rw.erase_op(op);
        true
    }

    fn mapped3(&self, op: OpId) -> Option<(ValueId, ValueId, ValueId)> {
        let ssa = self.ssa();
        Some((*self.mapping.get(&ssa.operand(op, 0))?, *self.mapping.get(&ssa.operand(op, 1))?, *self.mapping.get(&ssa.operand(op, 2))?))
    }

    fn convert_contract(&mut self, op: OpId) -> bool {
        self.rw.set_before(op);
        let Some((a, b, c)) = self.mapped3(op) else { return false };
        let (op_a_ty, op_b_ty, res) = (self.ty(a), self.ty(b), self.ty(c));
        let parts = gpu::SubgroupMmaComputeOpParts { op_a: a, op_b: b, op_c: c, op_a_ty, op_b_ty, res };
        let mm = self.rw.put(gpu::SubgroupMmaComputeOp::default(), gpu::SubgroupMmaComputeOp::state(parts, Vec::new(), None));
        let r = self.ssa().result(op, 0);
        self.mapping.insert(r, mm);
        true
    }

    fn convert_contract_sync(&mut self, op: OpId) -> bool {
        self.rw.set_before(op);
        let Some((a, b, c)) = self.mapped3(op) else { return false };
        let ssa = self.ssa();
        let (ls, rs) = (shape(ssa.value_type(ssa.operand(op, 0))), shape(ssa.value_type(ssa.operand(op, 1))));
        let (m, n, k) = (ls[0], rs[0], ls[1]);
        let (matrix_a_ty, matrix_b_ty, matrix_c_ty) = (self.ty(a), self.ty(b), self.ty(c));
        let parts = nvgpu::MmaSyncOpParts { matrix_a: a, matrix_b: b, matrix_c: c, matrix_a_ty, matrix_b_ty, res: matrix_c_ty.clone(), matrix_c_ty };
        let mm = self.rw.put(nvgpu::MmaSyncOp { mma_shape: Attribute::int_array(&[m, n, k]), tf32_enabled: false }, nvgpu::MmaSyncOp::state(parts, Vec::new(), None));
        let r = self.ssa().result(op, 0);
        self.mapping.insert(r, mm);
        true
    }

    fn splat_scalar(&self, op: OpId) -> Option<(Attribute<'a>, Type<'a>)> {
        let c = self.ssa().get::<arith::Constant<'a>>(op)?;
        let k = Const::try_from(&c.value).ok()?;
        let el = self.ssa().value_type(self.ssa().result(op, 0)).element_type().clone();
        let v = k.splat_value()?;
        Some((Attribute::from(Const::scalar(v, el.clone())), el))
    }

    fn constant(&mut self, value: Attribute<'a>, result: Type<'a>) -> ValueId {
        self.rw.put(arith::Constant { value }, arith::Constant::state(arith::ConstantParts { result }, Vec::new(), None))
    }

    fn convert_constant(&mut self, op: OpId) -> bool {
        self.rw.set_before(op);
        let Some((value, el)) = self.splat_scalar(op) else { return false };
        let scalar = self.constant(value, el.clone());
        let frag = frag_type(self.ssa(), op);
        let Some(res) = mma_matrix(&shape(&self.ty(self.ssa().result(op, 0))), &el, frag) else { return false };
        let m = self.rw.put(gpu::SubgroupMmaConstantMatrixOp::default(), gpu::SubgroupMmaConstantMatrixOp::state(gpu::SubgroupMmaConstantMatrixOpParts { value: scalar, value_ty: el, res }, Vec::new(), None));
        let r = self.ssa().result(op, 0);
        self.mapping.insert(r, m);
        true
    }

    fn convert_constant_sync(&mut self, op: OpId) -> bool {
        self.rw.set_before(op);
        let Some(w) = warp_matrix(self.ssa(), op) else { return false };
        let Some(reg) = register_type(&w) else { return false };
        let vt = operand_type(&reg);
        let Some(c) = self.ssa().get::<arith::Constant<'a>>(op) else { return false };
        let Ok(k) = Const::try_from(&c.value) else { return false };
        let Some(v) = k.splat_value().filter(|_| k.elements) else { return false };
        let m = self.constant(Attribute::from(Const::splat(v, vt.clone())), vt);
        let r = self.ssa().result(op, 0);
        self.mapping.insert(r, m);
        true
    }

    fn convert_broadcast(&mut self, op: OpId) -> bool {
        self.rw.set_before(op);
        let frag = frag_type(self.ssa(), op);
        let p = vector::BroadcastOp::parts(self.ssa(), op);
        let Some(res) = mma_matrix(&shape(&p.vector), p.vector.element_type(), frag) else { return false };
        let m = self.rw.put(gpu::SubgroupMmaConstantMatrixOp::default(), gpu::SubgroupMmaConstantMatrixOp::state(gpu::SubgroupMmaConstantMatrixOpParts { value: p.source, value_ty: p.source_ty, res }, Vec::new(), None));
        let r = self.ssa().result(op, 0);
        self.mapping.insert(r, m);
        true
    }

    /// `convertForOp`: the loop remade with the mapped iteration arguments added
    fn convert_for(&mut self, op: OpId) -> bool {
        let p = scf::For::parts(self.ssa(), op);
        let Some(f) = self.ssa().get::<scf::For<'a>>(op).cloned() else { return false };
        let n = p.init_args.len();
        let mut new_operands = Vec::new();
        let mut arg_mapping = Vec::new();
        for (i, v) in p.init_args.iter().enumerate() {
            let Some(&m) = self.mapping.get(v) else { continue };
            arg_mapping.push((i, n + new_operands.len()));
            new_operands.push(m);
        }
        let types: Vec<Type<'a>> = new_operands.iter().map(|v| self.ty(*v)).collect();
        let old_region = p.region;
        let region = self.rw.modify(op, |s| s.create_region());
        let mut init_args = p.init_args.clone();
        init_args.extend(&new_operands);
        let mut results = p.results.clone();
        results.extend(types.iter().cloned());
        self.rw.set_before(op);
        let parts = scf::ForParts { init_args, region, results, ..p };
        let new = self.rw.create(f, scf::For::state(parts, Vec::new(), None));
        let new_region = self.ssa().regions(new)[0];
        self.rw.inline_region(old_region, new_region, 0);
        let Some(&blk) = self.ssa().blocks(new_region).first() else { return false };
        for t in &types {
            let t = t.clone();
            self.rw.modify(new, |s| s.add_arg(blk, t, None));
        }
        let old_results: Vec<ValueId> = self.ssa().results(new)[..n].to_vec();
        self.rw.replace_op(op, &old_results);
        for (from, to) in arg_mapping {
            let ssa = self.ssa();
            let (rf, rt) = (ssa.result(new, from), ssa.result(new, to));
            let (af, at) = (ssa.args(blk)[from + 1], ssa.args(blk)[to + 1]);
            self.mapping.insert(rf, rt);
            self.mapping.insert(af, at);
        }
        true
    }

    /// `convertYieldOp`: the mapped values yielded in addition
    fn convert_yield(&mut self, op: OpId) -> bool {
        self.rw.set_before(op);
        let Some(parent) = self.ssa().parent_op(op) else { return false };
        let inits: Vec<ValueId> = scf::For::parts(self.ssa(), parent).init_args;
        let operands: Vec<ValueId> = self.ssa().operands(op).to_vec();
        let mut out = operands.clone();
        for (i, v) in operands.iter().enumerate() {
            let Some(&m) = self.mapping.get(v) else { continue };
            out[i] = inits[i];
            out.push(m);
        }
        let results_ty = out.iter().map(|v| self.ty(*v)).collect();
        self.rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: out, results_ty }, Vec::new(), None));
        self.rw.erase_op(op);
        true
    }

    fn convert_elementwise(&mut self, op: OpId, kind: &str) -> bool {
        self.rw.set_before(op);
        let mut args = Vec::new();
        for v in self.ssa().operands(op).to_vec() {
            let Some(&m) = self.mapping.get(&v) else { return false };
            args.push(m);
        }
        let mut res = self.ty(args[0]);
        if kind == "extf" || kind == "truncf" {
            let rt = self.ty(self.ssa().result(op, 0));
            let frag = match &res {
                Type::Extended(e) => e.inner().and_then(|i| i.rsplit_once(',')).map(|(_, f)| String::from(f.trim().trim_matches('"'))).unwrap_or_default(),
                _ => String::new(),
            };
            let Some(t) = mma_matrix(&shape(&rt), rt.element_type(), &frag) else { return false };
            res = t;
        }
        let args_ty = args.iter().map(|v| self.ty(*v)).collect();
        let e = self.rw.put(gpu::SubgroupMmaElementwiseOp { op_type: Attribute::dialect("gpu", &format!("<mma_element_wise {kind}>")) }, gpu::SubgroupMmaElementwiseOp::state(gpu::SubgroupMmaElementwiseOpParts { args, args_ty, res }, Vec::new(), None));
        let r = self.ssa().result(op, 0);
        self.mapping.insert(r, e);
        true
    }

    fn read_to_loads(&mut self, op: OpId) -> bool {
        self.rw.set_before(op);
        let Some(w) = warp_matrix(self.ssa(), op) else { return false };
        let Some(x) = xfer(self.ssa(), op) else { return false };
        let shared = match &x.base_ty {
            Type::Shaped(s) => s.memory_space().is_some_and(|a| format!("{a}") == "#gpu.address_space<workgroup>"),
            _ => false,
        };
        let mut ld = shared && tile_width(&w) == 128;
        let s = shape(&x.vt);
        let b = bits(&x.vt);
        if !is_minor_identity(&x.map) && (b != 16 || s[1] < 8 || s[0] * b < 128) {
            ld = false;
        }
        if ld { self.ld_matrix_loads(op, &x, &w) } else { self.non_ld_matrix_loads(op, &x, &w) }
    }

    /// `creatLdMatrixCompatibleLoads`
    fn ld_matrix_loads(&mut self, op: OpId, x: &Xfer<'a>, w: &WarpMatrix<'a>) -> bool {
        let Some(reg) = register_type(w) else { return false };
        if x.map.results.len() != 2 {
            return false;
        }
        let (AffineExpr::Dim(a), AffineExpr::Dim(b)) = (&x.map.results[0], &x.map.results[1]) else { return false };
        let transpose = a > b;
        let Some(params) = ld_params(w, transpose) else { return false };
        let lane = self.lane_id();
        let offsets = ld_coords(&params);
        let res = operand_type(&reg);
        let indices = self.xfer_indices(&x.indices, &x.map, &offsets, &[lane]);
        let parts = nvgpu::LdMatrixOpParts { src_memref: x.base, indices, src_memref_ty: x.base_ty.clone(), indices_ty: Type::Index, res };
        let l = self.rw.put(nvgpu::LdMatrixOp { transpose: Attribute::Bool(transpose), num_tiles: Attribute::integer(params.num_tiles.into(), Type::int(32)) }, nvgpu::LdMatrixOp::state(parts, Vec::new(), None));
        let r = self.ssa().result(op, 0);
        self.mapping.insert(r, l);
        true
    }

    fn vinsert(&mut self, v: ValueId, dest: ValueId, pos: &[i64]) -> ValueId {
        let (value_to_store_ty, result) = (self.ty(v), self.ty(dest));
        let parts = vector::InsertOpParts { value_to_store: v, dest, dynamic_position: Vec::new(), value_to_store_ty, dynamic_position_ty: Type::Index, result };
        self.rw.put(vector::InsertOp { static_position: Attribute::dense_i64(pos) }, vector::InsertOp::state(parts, Vec::new(), None))
    }

    /// `createNonLdMatrixLoads`
    fn non_ld_matrix_loads(&mut self, op: OpId, x: &Xfer<'a>, w: &WarpMatrix<'a>) -> bool {
        let Some(reg) = register_type(w) else { return false };
        let lane = self.lane_id();
        let mut loaded = reg.register.clone();
        let vt = operand_type(&reg);
        let el = vt.element_type().clone();
        let z = match &el {
            Type::Float(k) => ApFloat::from_f64(*k, 0.0).map(Scalar::Float),
            t => Some(Scalar::Int(ApInt::new(t.bit_width().unwrap_or(64), 0))),
        };
        let Some(z) = z else { return false };
        let fill = self.constant(Attribute::from(Const::scalar(z, el.clone())), el.clone());
        let mut result = self.rw.put(vector::BroadcastOp::default(), vector::BroadcastOp::state(vector::BroadcastOpParts { source: fill, source_ty: el, vector: vt.clone() }, Vec::new(), None));
        let vs = shape(&vt);
        let Some(coords) = lane_value_coords(w) else { return false };
        if is_minor_identity(&x.map) {
            if !is_vector(&loaded) {
                loaded = vec_of(&[1], loaded);
            }
            for i in 0..vs[0] {
                let value_id = self.index(i * reg.elements_per_register);
                let idx = self.xfer_indices(&x.indices, &x.map, &coords, &[lane, value_id]);
                let parts = vector::LoadOpParts { base: x.base, indices: idx, base_ty: x.base_ty.clone(), indices_ty: Type::Index, result: loaded.clone() };
                let e = self.rw.put(vector::LoadOp::default(), vector::LoadOp::state(parts, Vec::new(), None));
                result = self.vinsert(e, result, &[i]);
            }
        } else {
            if is_vector(&loaded) {
                loaded = loaded.element_type().clone();
            }
            for i in 0..vs[0] {
                for inner in 0..vs[1] {
                    let value_id = self.index(i * reg.elements_per_register + inner);
                    let idx = self.xfer_indices(&x.indices, &x.map, &coords, &[lane, value_id]);
                    let parts = memref::LoadOpParts { memref: x.base, indices: idx, memref_ty: x.base_ty.clone(), indices_ty: Type::Index, result: loaded.clone() };
                    let e = self.rw.put(memref::LoadOp::default(), memref::LoadOp::state(parts, Vec::new(), None));
                    result = self.vinsert(e, result, &[i, inner]);
                }
            }
        }
        let r = self.ssa().result(op, 0);
        self.mapping.insert(r, result);
        true
    }

    /// `convertTransferWriteToStores`
    fn write_to_stores(&mut self, op: OpId) -> bool {
        self.rw.set_before(op);
        let value = self.ssa().operand(op, 0);
        let Some(&m) = self.mapping.get(&value) else { return false };
        let Some(w) = warp_matrix(self.ssa(), op) else { return false };
        let Some(reg) = register_type(&w) else { return false };
        let Some(x) = xfer(self.ssa(), op) else { return false };
        let vt = operand_type(&reg);
        let lane = self.lane_id();
        let mt = self.ty(m);
        let row = vec_of(&[shape(&vt)[1]], vt.element_type().clone());
        let Some(coords) = lane_value_coords(&w) else { return false };
        for i in 0..shape(&vt)[0] {
            let value_id = self.index(i * reg.elements_per_register);
            let parts = vector::ExtractOpParts { source: m, dynamic_position: Vec::new(), source_ty: mt.clone(), dynamic_position_ty: Type::Index, result: row.clone() };
            let e = self.rw.put(vector::ExtractOp { static_position: Attribute::dense_i64(&[i]) }, vector::ExtractOp::state(parts, Vec::new(), None));
            let idx = self.xfer_indices(&x.indices, &x.map, &coords, &[lane, value_id]);
            let parts = vector::StoreOpParts { value_to_store: e, base: x.base, indices: idx, value_to_store_ty: row.clone(), base_ty: x.base_ty.clone(), indices_ty: Type::Index };
            self.rw.create(vector::StoreOp::default(), vector::StoreOp::state(parts, Vec::new(), None));
        }
        self.rw.erase_op(op);
        true
    }

    /// `convertExtractStridedSlice`
    fn extract_strided_slice(&mut self, op: OpId) -> bool {
        self.rw.set_before(op);
        let ssa = self.ssa();
        let Some(w) = warp_matrix(ssa, op) else { return false };
        let Some(frag) = register_type(&w) else { return false };
        let Some(s) = ssa.get::<vector::ExtractStridedSliceOp<'a>>(op).cloned() else { return false };
        let source = ssa.operand(op, 0);
        let Some(read) = ssa.defining_op(source).filter(|r| ssa.is::<vector::TransferReadOp<'a>>(*r)) else { return false };
        let Some(read_info) = warp_matrix(ssa, read) else { return false };
        if register_type(&read_info).is_none() {
            return false;
        }
        let Some(&src) = self.mapping.get(&ssa.result(read, 0)) else { return false };
        let offsets = s.offsets.int_values().unwrap_or_default();
        let warp_shape = shape(ssa.value_type(source));
        if offsets.len() < 2 || (offsets[0] != 0 && offsets[1] != 0) {
            return false;
        }
        let mut slice_offset = [0i64, 0];
        if offsets[0] != 0 {
            slice_offset[0] = warp_shape[0] / offsets[0];
        } else if offsets[1] != 0 {
            slice_offset[0] = warp_shape[1] / offsets[1];
        }
        let slice_shape = [frag.registers, frag.elements_per_register];
        let st = self.ty(src);
        let result = vec_of(&slice_shape, st.element_type().clone());
        let op2 = vector::ExtractStridedSliceOp { offsets: Attribute::int_array(&slice_offset), sizes: Attribute::int_array(&slice_shape), strides: Attribute::int_array(&[1, 1]) };
        let n = self.rw.put(op2, vector::ExtractStridedSliceOp::state(vector::ExtractStridedSliceOpParts { source: src, source_ty: st, result }, Vec::new(), None));
        let r = self.ssa().result(op, 0);
        self.mapping.insert(r, n);
        true
    }
}

/// `convertVectorToMMAOps`
fn convert_vector_to_mma<'a, O: VectorGpuRegistry<'a>>(ssa: &mut SSA<'a, O>, root: OpId) {
    let ops = ops_to_convert(ssa, root, false);
    let mut rw = Rewriter::new(ssa);
    let mut c = Mma { rw: &mut rw, mapping: BTreeMap::new() };
    for op in ops {
        if !c.ssa().contains(op) {
            continue;
        }
        let ssa = c.ssa();
        if ssa.is::<vector::TransferReadOp<'a>>(op) {
            c.convert_read(op);
        } else if ssa.is::<vector::TransferWriteOp<'a>>(op) {
            c.convert_write(op);
        } else if ssa.is::<vector::ContractionOp<'a>>(op) {
            c.convert_contract(op);
        } else if ssa.is::<arith::Constant<'a>>(op) {
            c.convert_constant(op);
        } else if ssa.is::<vector::BroadcastOp<'a>>(op) {
            c.convert_broadcast(op);
        } else if ssa.is::<scf::For<'a>>(op) {
            c.convert_for(op);
        } else if ssa.is::<scf::YieldOp<'a>>(op) {
            c.convert_yield(op);
        } else if let Some(k) = elementwise_kind(ssa, op) {
            c.convert_elementwise(op, k);
        }
    }
}

/// `convertVectorToNVVMCompatibleMMASync`
fn convert_vector_to_mma_sync<'a, O: VectorGpuRegistry<'a>>(ssa: &mut SSA<'a, O>, root: OpId) -> Result<(), String> {
    let ops = ops_to_convert(ssa, root, true);
    let mut rw = Rewriter::new(ssa);
    let mut c = Mma { rw: &mut rw, mapping: BTreeMap::new() };
    for op in ops {
        if !c.ssa().contains(op) {
            continue;
        }
        let ssa = c.ssa();
        let ok = if ssa.is::<vector::TransferReadOp<'a>>(op) {
            c.read_to_loads(op)
        } else if ssa.is::<vector::TransferWriteOp<'a>>(op) {
            c.write_to_stores(op)
        } else if ssa.is::<vector::ExtractStridedSliceOp<'a>>(op) {
            c.extract_strided_slice(op)
        } else if ssa.is::<vector::ContractionOp<'a>>(op) {
            c.convert_contract_sync(op)
        } else if ssa.is::<scf::For<'a>>(op) {
            c.convert_for(op)
        } else if ssa.is::<scf::YieldOp<'a>>(op) {
            c.convert_yield(op)
        } else if ssa.is::<arith::Constant<'a>>(op) {
            c.convert_constant_sync(op)
        } else {
            false
        };
        if !ok {
            return Err(format!("'{}' op failed to convert op during vector-to-nvgpu conversion", c.ssa().name(op)));
        }
    }
    Ok(())
}

/// `convert-vector-to-gpu`: option `use-nvgpu`
pub struct ConvertVectorToGpu;

impl<'a, O: Rewrites<'a> + VectorGpuRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertVectorToGpu {
    const NAME: &'static str = "convert-vector-to-gpu";
    const OPTIONS: &'static [&'static str] = &["use-nvgpu"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let nvgpu = matches!(options.get("use-nvgpu"), Some("" | "true" | "1"));
        let keep = |n: &str| match n {
            "CanonicalizeContractMatmulToMMT" => nvgpu,
            "PrepareContractToGPUMMA" => !nvgpu,
            _ => true,
        };
        let patterns: Selection<'a, O, (PrepareContractToGpuMma, (CanonicalizeContractMatmulToMmt, (CombineTransferReadOpTranspose, ())))> = Selection::filtered(keep);
        let _ = apply_greedily::<O, _, Folding>(ssa, op, &patterns, &GreedyConfig::default());
        if nvgpu {
            return convert_vector_to_mma_sync(ssa, op).map_err(mlircontext::Error);
        }
        convert_vector_to_mma(ssa, op);
        Ok(())
    }
}
