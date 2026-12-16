//! `use-nvgpu`：换成 `nvgpu.ldmatrix` / `nvgpu.mma.sync` 与逐 lane 的读写（MLIR `convertVectorToNVVMCompatibleMMASync`，
//! 片段推导照 `NVGPU/Utils/MMAUtils.cpp`）

use crate::consts::IrBuild;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AffineExpr, AffineMap, Attribute, Const, FloatKind, OpId, Scalar, Ty, Type};
use mlirformat::SsaCfg;
use mlirformat::dialects::{arith, gpu, memref, nvgpu, vector};

use super::slice::user_contract;
use super::{Mapping, fixed_dims, index, is_vec, minor_identity, perm_map, xfer_indices};
use crate::Rewriter;

const THREADS_PER_ROW: i64 = 4;
const ROWS_PER_TILE: i64 = 8;

#[derive(Clone, Copy, PartialEq)]
enum Role {
    A,
    B,
    C,
}

/// MLIR `WarpMatrixInfo`
struct Warp {
    shape: Vec<i64>,
    elem: Type<'static>,
    role: Role,
}

/// MLIR `FragmentElementInfo`
struct Frag {
    /// 寄存器的 llvm 类型：标量或向量
    reg: Type<'static>,
    per_reg: i64,
    reg_bits: i64,
    regs: i64,
}

fn bits(t: &Type<'_>) -> i64 {
    t.bit_width().map_or(0, i64::from)
}

/// op 的 warp 矩阵信息（MLIR `getWarpMatrixInfo`）
fn warp_info(ssa: &SsaCfg<'_>, o: OpId) -> Option<Warp> {
    let r = ssa.op(o);
    let ty = if let Some(w) = r.get::<vector::TransferWriteOp>() {
        ssa.value(w.value_to_store).ty().owned()
    } else if r.is::<vector::TransferReadOp>() || r.is::<vector::ContractionOp>() || r.is::<vector::ExtractStridedSliceOp>() || r.is::<arith::Constant>() {
        ssa.value(r.result(0)).ty().owned()
    } else {
        return None;
    };
    let mut role = Role::C;
    if let Some(c) = user_contract(ssa, o).and_then(|c| ssa.op(c).get::<vector::ContractionOp>()) {
        let res = r.results().first().copied();
        if Some(c.lhs) == res {
            role = Role::A;
        } else if Some(c.rhs) == res {
            role = Role::B;
        }
    }
    Some(Warp { shape: fixed_dims(&ty)?, elem: ty.element_type().owned(), role })
}

/// MLIR `inferTileWidthInBits`
fn tile_width(w: &Warp) -> i64 {
    let acc = w.role == Role::C;
    let b = bits(&w.elem);
    if acc && b == 32 {
        return 256;
    }
    if b == 64 {
        return if acc { 512 } else { 256 };
    }
    128
}

fn num_regs(w: &Warp) -> i64 {
    (w.shape[0] / ROWS_PER_TILE) * (w.shape[1] * bits(&w.elem)) / tile_width(w)
}

/// MLIR `getMmaSyncRegisterType`
fn reg_type(w: &Warp) -> Option<Frag> {
    let acc = w.role == Role::C;
    let n = num_regs(w);
    let v = |k: i64, t: Type<'static>| Type::vector(&[k], &[], t);
    let e = &w.elem;
    let f = |reg, per_reg, reg_bits| Some(Frag { reg, per_reg, reg_bits, regs: n });
    match (e, bits(e)) {
        (Type::Float(_), 16) if *e == Type::Float(FloatKind::F16) => f(v(2, Type::Float(FloatKind::F16)), 2, 32),
        (Type::Float(_), 64) => {
            if acc {
                f(v(2, Type::Float(FloatKind::F64)), 2, 128)
            } else {
                f(Type::Float(FloatKind::F64), 1, 64)
            }
        }
        (_, 8) if e.int_width().is_some() => f(v(4, Type::int(8)), 4, 32),
        (_, 4) if e.int_width().is_some() => f(v(8, Type::int(4)), 8, 32),
        (_, 32) if e.int_width().is_some() => f(v(2, Type::int(32)), 2, 64),
        (Type::Float(_), 32) if *e == Type::Float(FloatKind::F32) => {
            if acc {
                f(v(2, Type::Float(FloatKind::F32)), 2, 64)
            } else {
                f(Type::Float(FloatKind::F32), 1, 32)
            }
        }
        _ => None,
    }
}

/// mma.sync 的操作数向量类型：`寄存器数 x 每寄存器元素`（MLIR `getMmaSyncVectorOperandType`）
fn operand_type(f: &Frag) -> Type<'static> {
    let elem = if is_vec(&f.reg) { f.reg.element_type().owned() } else { f.reg.clone() };
    Type::vector(&[f.regs, f.per_reg], &[], elem)
}

/// lane 号与值号 → 矩阵坐标（MLIR `getLaneIdAndValueIdToOperandCoord`）
fn lane_value_coord(w: &Warp) -> Option<AffineMap> {
    let f = reg_type(w)?;
    let eb = bits(&w.elem);
    let per_reg = f.reg_bits / eb;
    let line = tile_width(w);
    let per_line = line / eb;
    let tiles0 = w.shape[0] / ROWS_PER_TILE;
    let (lane, value) = (AffineExpr::Dim(0), AffineExpr::Dim(1));
    let reg = value.clone().floor_div(AffineExpr::Const(per_reg));
    let tile_row = reg.clone().modulo(AffineExpr::Const(tiles0)).mul(AffineExpr::Const(8));
    let tile_col = reg.floor_div(AffineExpr::Const(tiles0)).mul(AffineExpr::Const(per_line));
    let row = tile_row.add(lane.clone().floor_div(AffineExpr::Const(THREADS_PER_ROW)));
    let col = tile_col.add(lane.modulo(AffineExpr::Const(THREADS_PER_ROW)).mul(AffineExpr::Const(per_reg))).add(value.modulo(AffineExpr::Const(per_reg)));
    Some(AffineMap { dims: 2, syms: 0, results: vec![row, col] })
}

/// `extract_strided_slice` 能映射成 mma.sync 片段（MLIR `extractStridedSliceSupportsMMAMatrixType`）
pub(super) fn extract_ok(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let Some(w) = warp_info(ssa, o) else { return false };
    let Some(c) = user_contract(ssa, o).and_then(|c| ssa.op(c).get::<vector::ContractionOp>()) else { return false };
    let res = ssa.value(ssa.op(o).result(0)).ty();
    match w.role {
        Role::B => res == ssa.value(c.rhs).ty(),
        Role::C => res == ssa.value(c.acc).ty(),
        Role::A => false,
    }
}

fn shared_memory(ty: &Type<'_>) -> bool {
    let Ok(m) = mlircontext::MemRefType::try_from(ty) else { return false };
    matches!(m.memory_space(), Some(Attribute::Extended { ext, .. }) if &*ext.name == "gpu.address_space" && ext.body.as_deref().map(str::trim) == Some("<workgroup>"))
}

pub(super) fn convert(rw: &mut Rewriter<'_, '_>, map: &mut Mapping, op: OpId) -> bool {
    let r = rw.ssa().op(op);
    if r.is::<vector::TransferReadOp>() {
        read(rw, map, op).is_some()
    } else if r.is::<vector::TransferWriteOp>() {
        write(rw, map, op).is_some()
    } else if r.is::<vector::ExtractStridedSliceOp>() {
        extract(rw, map, op).is_some()
    } else if let Some(c) = r.get::<vector::ContractionOp>() {
        let (Some(a), Some(b), Some(acc)) = (map.get(c.lhs), map.get(c.rhs), map.get(c.acc)) else { return false };
        let (ls, rs) = (fixed_dims(&rw.ty_of(c.lhs)).unwrap_or_default(), fixed_dims(&rw.ty_of(c.rhs)).unwrap_or_default());
        let (m, n, k) = (ls[0], rs[0], ls[1]);
        let res = rw.ssa().interners().legacy_ty(&rw.ty_of(acc));
        let old = r.result(0);
        let shape = Attribute::Array(vec![Attribute::integer(i128::from(m), Type::int(64)), Attribute::integer(i128::from(n), Type::int(64)), Attribute::integer(i128::from(k), Type::int(64))]);
        let v = rw.create_value(&nvgpu::MmaSyncOp { matrix_a: a, matrix_b: b, matrix_c: acc, mma_shape: shape, res, ..Default::default() }, op);
        map.set(old, v);
        true
    } else if r.is::<arith::Constant>() {
        constant(rw, map, op).is_some()
    } else {
        false
    }
}

fn constant(rw: &mut Rewriter<'_, '_>, map: &mut Mapping, op: OpId) -> Option<()> {
    let w = warp_info(rw.ssa(), op)?;
    let f = reg_type(&w)?;
    let k = rw.ssa().op(op).get::<arith::Constant>()?;
    let cv = Const::try_from(&k.value).ok().filter(|c| c.elements && c.is_splat())?;
    let t = operand_type(&f);
    let h_result = rw.ssa().interners().legacy_ty(&t);
    let v = rw.create_value(&arith::Constant { value: Attribute::from(Const::splat(cv.values[0], t.clone())), result: h_result, ..Default::default() }, op);
    map.set(rw.ssa().op(op).result(0), v);
    Some(())
}

fn read(rw: &mut Rewriter<'_, '_>, map: &mut Mapping, op: OpId) -> Option<()> {
    let w = warp_info(rw.ssa(), op)?;
    let t = rw.ssa().op(op).get::<vector::TransferReadOp>()?;
    let pm = perm_map(&t.permutation_map)?;
    let mut ld = shared_memory(&rw.ty_of(t.base)) && tile_width(&w) == 128;
    let shape = fixed_dims(rw.ssa().interners().legacy_type(t.vector))?;
    let eb = bits(rw.ssa().interners().legacy_type(t.vector).element_type());
    if !minor_identity(&pm) && (eb != 16 || shape[1] < 8 || shape[0] * eb < 128) {
        ld = false;
    }
    if ld { ldmatrix(rw, map, op, &w, &t, &pm) } else { plain_loads(rw, map, op, &w, &t, &pm) }
}

/// `nvgpu.ldmatrix`（MLIR `creatLdMatrixCompatibleLoads`）
fn ldmatrix(rw: &mut Rewriter<'_, '_>, map: &mut Mapping, op: OpId, w: &Warp, t: &vector::TransferReadOp, pm: &AffineMap) -> Option<()> {
    let f = reg_type(w)?;
    // 是否转置：两个结果都是维，前者位置更大
    let [AffineExpr::Dim(dm), AffineExpr::Dim(dn)] = pm.results[..] else { return None };
    let transpose = dm > dn;
    let eb = bits(&w.elem);
    let reduction_contig = !transpose;
    let tiles = if reduction_contig { (w.shape[0] / ROWS_PER_TILE) * ((w.shape[1] * eb) / 128) } else { (w.shape[1] / ROWS_PER_TILE) * ((w.shape[0] * eb) / 128) };
    if tiles == 0 {
        return None;
    }
    let result_ty = Ty::INDEX;
    let lane = rw.create_value(&gpu::LaneIdOp { result: result_ty, ..Default::default() }, op);
    // lane 号 → 矩阵坐标（MLIR `getLaneIdToLdMatrixMatrixCoord`）
    let per128 = 128 / eb;
    let idx = if reduction_contig { 0 } else { 1 };
    let d0 = AffineExpr::Dim(0);
    let strided = d0.clone().modulo(AffineExpr::Const(w.shape[idx]));
    let contiguous = d0.floor_div(AffineExpr::Const(w.shape[idx])).mul(AffineExpr::Const(per128));
    let results = if reduction_contig { vec![strided, contiguous] } else { vec![contiguous, strided] };
    let offsets = AffineMap { dims: 1, syms: 0, results };
    let indices = xfer_indices(rw, pm, &t.indices, &offsets, &[lane], op);
    let ld = nvgpu::LdMatrixOp {
        src_memref: t.base,
        indices,
        transpose: Attribute::Bool(transpose),
        num_tiles: Attribute::integer(i128::from(tiles), Type::int(32)),
        res: rw.ssa().interners().legacy_ty(&operand_type(&f)),
        ..Default::default()
    };
    let v = rw.create_value(&ld, op);
    map.set(rw.ssa().op(op).result(0), v);
    Some(())
}

/// 逐寄存器（转置时逐元素）读（MLIR `createNonLdMatrixLoads`）
fn plain_loads(rw: &mut Rewriter<'_, '_>, map: &mut Mapping, op: OpId, w: &Warp, t: &vector::TransferReadOp, pm: &AffineMap) -> Option<()> {
    let f = reg_type(w)?;
    let result_ty = Ty::INDEX;
    let lane = rw.create_value(&gpu::LaneIdOp { result: result_ty, ..Default::default() }, op);
    let vt = operand_type(&f);
    let ve = vt.element_type().owned();
    let h_result = rw.ssa().interners().legacy_ty(&ve);
    let fill = rw.create_value(&arith::Constant { value: Attribute::from(Const { ty: ve.clone(), values: vec![Scalar::zero(&ve)?], elements: false }), result: h_result, ..Default::default() }, op);
    let vector_ty = rw.ssa().interners().legacy_ty(&vt);
    let mut result = rw.create_value(&vector::BroadcastOp { source: fill, vector: vector_ty, ..Default::default() }, op);
    let vshape = fixed_dims(&vt)?;
    if minor_identity(pm) {
        let loaded = if is_vec(&f.reg) { f.reg.clone() } else { Type::vector(&[1], &[], f.reg.clone()) };
        for i in 0..vshape[0] {
            let coords = lane_value_coord(w)?;
            let id = index(rw, i * f.per_reg, op);
            let idx = xfer_indices(rw, pm, &t.indices, &coords, &[lane, id], op);
            let result_ty = rw.ssa().interners().legacy_ty(&loaded);
            let el = rw.create_value(&vector::LoadOp { base: t.base, indices: idx, result: result_ty, ..Default::default() }, op);
            result = rw.create_value(&vector::InsertOp { value_to_store: el, dest: result, static_position: Attribute::dense_i64(&[i]), result: rw.ssa().interners().legacy_ty(&vt), ..Default::default() }, op);
        }
    } else {
        let loaded = if is_vec(&f.reg) { f.reg.element_type().owned() } else { f.reg.clone() };
        for i in 0..vshape[0] {
            for j in 0..vshape[1] {
                let id = index(rw, i * f.per_reg + j, op);
                let coords = lane_value_coord(w)?;
                let idx = xfer_indices(rw, pm, &t.indices, &coords, &[lane, id], op);
                let result_ty = rw.ssa().interners().legacy_ty(&loaded);
                let el = rw.create_value(&memref::LoadOp { memref: t.base, indices: idx, result: result_ty, ..Default::default() }, op);
                result = rw.create_value(&vector::InsertOp { value_to_store: el, dest: result, static_position: Attribute::dense_i64(&[i, j]), result: rw.ssa().interners().legacy_ty(&vt), ..Default::default() }, op);
            }
        }
    }
    map.set(rw.ssa().op(op).result(0), result);
    Some(())
}

/// 逐寄存器写（MLIR `convertTransferWriteToStores`）
fn write(rw: &mut Rewriter<'_, '_>, map: &Mapping, op: OpId) -> Option<()> {
    let t = rw.ssa().op(op).get::<vector::TransferWriteOp>()?;
    let m = map.get(t.value_to_store)?;
    let w = warp_info(rw.ssa(), op)?;
    let f = reg_type(&w)?;
    let vt = operand_type(&f);
    let pm = perm_map(&t.permutation_map)?;
    let result_ty = Ty::INDEX;
    let lane = rw.create_value(&gpu::LaneIdOp { result: result_ty, ..Default::default() }, op);
    let row = Type::vector(&[f.per_reg], &[], vt.element_type().owned());
    for i in 0..fixed_dims(&vt)?[0] {
        let id = index(rw, i * f.per_reg, op);
        let coords = lane_value_coord(&w)?;
        let result_ty = rw.ssa().interners().legacy_ty(&row);
        let el = rw.create_value(&vector::ExtractOp { source: m, static_position: Attribute::dense_i64(&[i]), result: result_ty, ..Default::default() }, op);
        let idx = xfer_indices(rw, &pm, &t.indices, &coords, &[lane, id], op);
        rw.create(&vector::StoreOp { value_to_store: el, base: t.base, indices: idx, ..Default::default() }, op);
    }
    rw.erase(op);
    Some(())
}

/// 从 ldmatrix 的结果里切出 mma.sync 片段（MLIR `convertExtractStridedSlice`）
fn extract(rw: &mut Rewriter<'_, '_>, map: &mut Mapping, op: OpId) -> Option<()> {
    let w = warp_info(rw.ssa(), op)?;
    let f = reg_type(&w)?;
    let e = rw.ssa().op(op).get::<vector::ExtractStridedSliceOp>()?;
    let read = rw.ssa().value(e.source).defining_op().filter(|&d| rw.ssa().op(d).is::<vector::TransferReadOp>())?;
    reg_type(&warp_info(rw.ssa(), read)?)?;
    let src = map.get(rw.ssa().op(read).result(0))?;
    let ints = |a: &Attribute<'_>| a.ints().unwrap_or_default();
    let offs = ints(&e.offsets);
    let warp_shape = fixed_dims(&rw.ty_of(e.source))?;
    let mut slice_off = [0i64, 0];
    if offs[0] != 0 && offs[1] != 0 {
        return None;
    }
    if offs[0] != 0 {
        slice_off[0] = warp_shape[0] / offs[0];
    } else if offs[1] != 0 {
        slice_off[0] = warp_shape[1] / offs[1];
    }
    let shape = [f.regs, f.per_reg];
    let result = Type::vector(&shape, &[], rw.ty_of(src).element_type().owned());
    let n = vector::ExtractStridedSliceOp {
        source: src,
        offsets: Attribute::int_array(&slice_off),
        sizes: Attribute::int_array(&shape),
        strides: Attribute::int_array(&[1, 1]),
        result: rw.ssa().interners().legacy_ty(&result),
        ..Default::default()
    };
    let v = rw.create_value(&n, op);
    map.set(rw.ssa().op(op).result(0), v);
    Some(())
}

