//! 子组类 op（上游 `GPUSubgroupIdOpToROCDL`、`GPUSubgroupBroadcastOpToROCDL`、`GPUBallotOpToROCDL`、
//! `GPUShuffleOpLowering`）。
//!
//! - subgroup_id：gfx12+ 为 `rocdl.wave.id`；之前按 `(tid.x + dim.x × (tid.y + dim.y × tid.z)) / wavefrontsize`；
//! - subgroup_broadcast：`readlane` / `readfirstlane`（只做 readlane 直接支持的类型）；
//! - ballot：i32 / i64 → `rocdl.ballot`；
//! - shuffle：`ds_bpermute`，目标 lane 越界时取自己；值按 32 位拆开（32 位直接 bitcast，64 位经 `vector<2xi32>`）。

use mlircontext::At;
use crate::consts::IrBuild;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, FloatKind, OpId, Ty, TypeData, ValueId};
use mlirformat::dialects::{gpu, llvm, rocdl};
use mlirformat::dialects::llvm::LlvmType;
use mlirformat::OverflowFlags;

use crate::passes::conversions::{Cast, LlvmTypes};
use super::index::{I32, LOCAL_SIZE, id_range, lane_id, ockl_dim, to_index};
use crate::{Chipset, Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable, types: LlvmTypes, chipset: Chipset) {
    t.add(SubgroupId(types, chipset)).add(Broadcast(types)).add(Ballot).add(Shuffle);
}

fn word<'s>(a: Attr) -> &'s str {
    let AttrData::Extended { ext, .. } = a else { return "" };
    ext.body.as_deref().unwrap_or("").trim_matches(|c| c == '<' || c == '>' || c == ' ').rsplit(' ').next().unwrap_or("")
}

struct SubgroupId(LlvmTypes, Chipset);

impl<'a> Rule<'a> for SubgroupId {
    type Root = gpu::SubgroupIdOp;

    fn rewrite(&self, r: &gpu::SubgroupIdOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let v = if self.1.major >= 12 {
            let range = r.upper_bound.as_ref().and_then(|a| a.as_i64()).and_then(|n| i64::try_from(n).ok()).map(|n| super::index::range(32, 0, n));
            Cast::make(rw, op, &rocdl::WaveIdOp { range, res: Ty::I32, ..Default::default() })
        } else {
            let tx = Cast::make(rw, op, &rocdl::ThreadIdXOp { range: id_range(rw, op, false, 0, &None), res: Ty::I32, ..Default::default() });
            let ty = Cast::make(rw, op, &rocdl::ThreadIdYOp { range: id_range(rw, op, false, 1, &None), res: Ty::I32, ..Default::default() });
            let tz = Cast::make(rw, op, &rocdl::ThreadIdZOp { range: id_range(rw, op, false, 2, &None), res: Ty::I32, ..Default::default() });
            let flags = OverflowFlags::NSW.union(OverflowFlags::NUW);
            let dim = |rw: &mut Rewriter<'_, 'a>, d| {
                let v = ockl_dim(rw, op, LOCAL_SIZE, d, None, true);
                let h_res = rw.ssa().cfg().interners().legacy_ty(&I32);
                Cast::make(rw, op, &llvm::TruncOp { arg: v, overflow_flags: flags, res: h_res, ..Default::default() })
            };
            let dx = dim(rw, 0);
            let dy = dim(rw, 1);
            let h_res = rw.ssa().cfg().interners().legacy_ty(&I32);
            let a = Cast::make(rw, op, &llvm::MulOp { lhs: dy, rhs: tz, overflow_flags: flags, res: h_res, ..Default::default() });
            let h_res = rw.ssa().cfg().interners().legacy_ty(&I32);
            let b = Cast::make(rw, op, &llvm::AddOp { lhs: ty, rhs: a, overflow_flags: flags, res: h_res, ..Default::default() });
            let h_res = rw.ssa().cfg().interners().legacy_ty(&I32);
            let c = Cast::make(rw, op, &llvm::MulOp { lhs: dx, rhs: b, overflow_flags: flags, res: h_res, ..Default::default() });
            let h_res = rw.ssa().cfg().interners().legacy_ty(&I32);
            let lin = Cast::make(rw, op, &llvm::AddOp { lhs: tx, rhs: c, overflow_flags: flags, res: h_res, ..Default::default() });
            let size = Cast::make(rw, op, &rocdl::WavefrontSizeOp { res: Ty::I32, ..Default::default() });
            let h_res = rw.ssa().cfg().interners().legacy_ty(&I32);
            Cast::make(rw, op, &llvm::UDivOp { lhs: lin, rhs: size, res: h_res, ..Default::default() })
        };
        let v = to_index(rw, op, v, 32, &self.0);
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// readlane 直接支持的类型（上游 `isSupportedReadLaneType`）
fn readlane_ok(t: Ty) -> bool {
    match t {
        TypeData::Float(FloatKind::F16 | FloatKind::BF16 | FloatKind::F32 | FloatKind::F64) => true,
        TypeData::Integer { width, .. } => matches!(width, 16 | 32 | 64),
        _ if Shaped::vector(t).is_ok() => {
            let e = t.element_type();
            let n: i64 = t.shape().map_or(0, |d| d.iter().map(|x| if let mlircontext::Dim::Static(n) = x { *n } else { 0 }).product());
            matches!(e, TypeData::Integer { width: 32, .. }) || (n == 2 && matches!(e, TypeData::Float(FloatKind::F16 | FloatKind::BF16) | TypeData::Integer { width: 16, .. }))
        }
        _ => t.llvm_ptr_space().is_some(),
    }
}

/// `!llvm.struct<(..)>` / `!llvm.array<N x T>` 的各成员类型；别的类型为 `None`
fn members(t: Ty) -> Option<Vec<Ty>> {
    if let Some(s) = t.llvm_struct_fields() {
        // 只拆字面、不 packed 的结构体
        return if s.name.is_none() && !s.packed { s.fields } else { None };
    }
    let n = usize::try_from(t.llvm_array_len()?).ok()?;
    Some(alloc::vec![t.llvm_array_elem()?; n])
}

fn width(t: Ty) -> Option<u32> {
    if t.shaped().is_some() {
        return Some(t.element_type().bit_width()? * u32::try_from(t.element_count()?).ok()?);
    }
    t.bit_width()
}

fn plain(t: Ty) -> bool {
    width(t).is_some() && (t.shaped().is_some() || matches!(t, TypeData::Integer { .. } | TypeData::Float(_)))
}

fn bitcast(rw: &mut Rewriter<'_, '_>, op: OpId, v: ValueId, to: Ty) -> ValueId {
    let h_res = rw.ssa().cfg().interners().legacy_ty(&to);
    Cast::make(rw, op, &llvm::BitcastOp { arg: v, res: h_res, ..Default::default() })
}

/// 值拆成若干 `dst`（MLIR `decomposeValueImpl`）：聚合逐成员拆，指针等不定长的原样，数值按位宽 zext / 拆向量
fn decompose(rw: &mut Rewriter<'_, '_>, op: OpId, src: ValueId, dst: Ty, out: &mut Vec<ValueId>) {
    let st = rw.ssa().value(src).ty();
    if *st == *dst {
        out.push(src);
        return;
    }
    if let Some(ms) = members(st) {
        for (i, m) in ms.into_iter().enumerate() {
            let h_res = rw.ssa().cfg().interners().legacy_ty(&m);
            let e = Cast::make(rw, op, &llvm::ExtractValueOp { container: src, position: Attribute::dense_i64(&[i as i64]), res: h_res, ..Default::default() });
            decompose(rw, op, e, dst, out);
        }
        return;
    }
    if !plain(st) {
        out.push(src);
        return;
    }
    let (sb, db) = (width(st).unwrap_or(0), width(dst).unwrap_or(32));
    if sb == db {
        out.push(bitcast(rw, op, src, dst.clone()));
        return;
    }
    let mut src = src;
    if db > sb {
        if *st != Type::int(sb) {
            src = bitcast(rw, op, src, Type::int(sb));
        }
        let h_res = rw.ssa().cfg().interners().legacy_ty(&Type::int(db));
        out.push(Cast::make(rw, op, &llvm::ZExtOp { arg: src, res: h_res, ..Default::default() }));
        return;
    }
    let n = sb.div_ceil(db);
    if n * db != sb {
        if *st != Type::int(sb) {
            src = bitcast(rw, op, src, Type::int(sb));
        }
        let h_res = rw.ssa().cfg().interners().legacy_ty(&Type::int(n * db));
        src = Cast::make(rw, op, &llvm::ZExtOp { arg: src, res: h_res, ..Default::default() });
    }
    let v = bitcast(rw, op, src, Type::vector(&[i64::from(n)], &[], dst.clone()));
    for i in 0..n {
        let idx = rw.llvm_const_bits(32, (i64::from(i)) as u64, At::Before(op));
        let h_res = rw.ssa().cfg().interners().legacy_ty(&dst);
        out.push(Cast::make(rw, op, &llvm::ExtractElementOp { vector: v, position: idx, res: h_res, ..Default::default() }));
    }
}

/// [`decompose`] 的反操作（MLIR `composeValueImpl`）
fn compose(rw: &mut Rewriter<'_, '_>, op: OpId, src: &[ValueId], k: &mut usize, dst: Ty) -> ValueId {
    if let Some(ms) = members(dst) {
        let mut res = Cast::make(rw, op, &llvm::PoisonOp { res: rw.ssa().cfg().interners().legacy_ty(&dst), ..Default::default() });
        for (i, m) in ms.iter().enumerate() {
            let f = compose(rw, op, src, k, m);
            let h_res = rw.ssa().cfg().interners().legacy_ty(&dst);
            res = Cast::make(rw, op, &llvm::InsertValueOp { container: res, value: f, position: Attribute::dense_i64(&[i as i64]), res: h_res, ..Default::default() });
        }
        return res;
    }
    if !plain(dst) {
        *k += 1;
        return src[*k - 1];
    }
    let db = width(dst).unwrap_or(32);
    let front = src[*k];
    let ft = rw.ssa().value(front).ty().owned();
    if ft == *dst {
        *k += 1;
        return front;
    }
    let fb = width(&ft).unwrap_or(32);
    if fb >= db {
        *k += 1;
        let mut res = front;
        if db < fb {
            if ft != Type::int(fb) {
                res = bitcast(rw, op, res, Type::int(fb));
            }
            let h_res = rw.ssa().cfg().interners().legacy_ty(&Type::int(db));
            res = Cast::make(rw, op, &llvm::TruncOp { arg: res, res: h_res, ..Default::default() });
        }
        if rw.ssa().value(res).ty() != dst {
            res = bitcast(rw, op, res, dst.clone());
        }
        return res;
    }
    let n = db.div_ceil(fb);
    let vt = Type::vector(&[i64::from(n)], &[], ft);
    let mut res = Cast::make(rw, op, &llvm::PoisonOp { res: rw.ssa().cfg().interners().legacy_ty(&vt), ..Default::default() });
    for i in 0..n {
        let idx = rw.llvm_const_bits(32, (i64::from(i)) as u64, At::Before(op));
        let h_res = rw.ssa().cfg().interners().legacy_ty(&vt);
        res = Cast::make(rw, op, &llvm::InsertElementOp { vector: res, value: src[*k], position: idx, res: h_res, ..Default::default() });
        *k += 1;
    }
    if n * fb != db {
        res = bitcast(rw, op, res, Type::int(n * fb));
        let h_res = rw.ssa().cfg().interners().legacy_ty(&Type::int(db));
        res = Cast::make(rw, op, &llvm::TruncOp { arg: res, res: h_res, ..Default::default() });
        if *dst != Type::int(db) {
            res = bitcast(rw, op, res, dst.clone());
        }
    } else if rw.ssa().value(res).ty() != dst {
        res = bitcast(rw, op, res, dst.clone());
    }
    res
}

struct Broadcast(LlvmTypes);

impl<'a> Rule<'a> for Broadcast {
    type Root = gpu::SubgroupBroadcastOp;

    fn rewrite(&self, r: &gpu::SubgroupBroadcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = self.0.convert(rw.ssa().cfg().interners().legacy_type(r.result));
        let src = Cast::to(rw, r.src, &ty, op);
        let lane = match (word(&r.broadcast_type), &r.lane[..]) {
            ("specific_lane", [lane]) => Some(*lane),
            _ => None,
        };
        let read = |rw: &mut Rewriter<'_, 'a>, v: ValueId| {
            let t = rw.ssa().value(v).ty();
            match lane {
                Some(l) => Cast::make(rw, op, &rocdl::ReadlaneOp { src0: v, src1: l, res: t, ..Default::default() }),
                None => Cast::make(rw, op, &rocdl::ReadfirstlaneOp { src: v, res: t, ..Default::default() }),
            }
        };
        if readlane_ok(&ty) {
            let v = read(rw, src);
            Cast::replace(rw, op, &[v]);
            return true;
        }
        // 拆成 i32 逐个读，再拼回（上游 `LLVM::decomposeValue` / `composeValue`）
        let mut parts = Vec::new();
        decompose(rw, op, src, &I32, &mut parts);
        let results: Vec<ValueId> = parts.into_iter().map(|v| read(rw, v)).collect();
        let mut k = 0;
        let v = compose(rw, op, &results, &mut k, &ty);
        Cast::replace(rw, op, &[v]);
        true
    }
}

struct Ballot;

impl<'a> Rule<'a> for Ballot {
    type Root = gpu::BallotOp;

    fn rewrite(&self, r: &gpu::BallotOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !matches!(rw.ssa().cfg().interners().legacy_type(r.result), TypeData::Integer { width: 32 | 64, .. }) {
            return false;
        }
        let v = Cast::make(rw, op, &rocdl::BallotOp { pred: r.predicate, res: r.result, ..Default::default() });
        Cast::replace(rw, op, &[v]);
        true
    }
}

fn bits(t: Ty) -> Option<u32> {
    match t {
        TypeData::Integer { width, .. } => Some(*width),
        Ty::F32 => Some(32),
        Ty::F64 => Some(64),
        _ => None,
    }
}

struct Shuffle;

impl<'a> Rule<'a> for Shuffle {
    type Root = gpu::ShuffleOp;

    fn rewrite(&self, r: &gpu::ShuffleOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = r.shuffle_result.clone();
        let Some(n) = bits(rw.ssa().cfg().interners().legacy_type(ty)).filter(|b| *b == 32 || *b == 64) else { return false };
        let none = OverflowFlags::NONE;
        let src = lane_id(rw, op);
        let zero = rw.llvm_const_bits(32, (0) as u64, At::Before(op));
        let h_res = rw.ssa().cfg().interners().legacy_ty(&I32);
        let neg = Cast::make(rw, op, &llvm::SubOp { lhs: zero, rhs: r.width, overflow_flags: none, res: h_res, ..Default::default() });
        let h_res = rw.ssa().cfg().interners().legacy_ty(&I32);
        let add = Cast::make(rw, op, &llvm::AddOp { lhs: src, rhs: r.width, overflow_flags: none, res: h_res, ..Default::default() });
        let h_res = rw.ssa().cfg().interners().legacy_ty(&I32);
        let limit = Cast::make(rw, op, &llvm::AndOp { lhs: add, rhs: neg, res: h_res, ..Default::default() });
        let dst = match word(&r.mode) {
            "up" => {
                let h_res = rw.ssa().cfg().interners().legacy_ty(&I32);
                Cast::make(rw, op, &llvm::SubOp { lhs: src, rhs: r.offset, overflow_flags: none, res: h_res, ..Default::default() })
            }
            "down" => {
                let h_res = rw.ssa().cfg().interners().legacy_ty(&I32);
                Cast::make(rw, op, &llvm::AddOp { lhs: src, rhs: r.offset, overflow_flags: none, res: h_res, ..Default::default() })
            }
            "xor" => {
                let h_res = rw.ssa().cfg().interners().legacy_ty(&I32);
                Cast::make(rw, op, &llvm::XOrOp { lhs: src, rhs: r.offset, res: h_res, ..Default::default() })
            }
            _ => r.offset,
        };
        let active = Cast::make(rw, op, &llvm::ICmpOp { lhs: dst, rhs: limit, predicate: llvm::ICmpPredicate::Slt, res: mlircontext::Ty::I1, ..Default::default() });
        let h_res = rw.ssa().cfg().interners().legacy_ty(&I32);
        let sel = Cast::make(rw, op, &llvm::SelectOp { condition: active, true_value: dst, false_value: src, res: h_res, ..Default::default() });
        let two = rw.llvm_const_bits(32, (2) as u64, At::Before(op));
        let h_res = rw.ssa().cfg().interners().legacy_ty(&I32);
        let lane = Cast::make(rw, op, &llvm::ShlOp { lhs: sel, rhs: two, overflow_flags: none, res: h_res, ..Default::default() });
        let v = if n == 32 {
            let h_res = rw.ssa().cfg().interners().legacy_ty(&I32);
            let x = if matches!(rw.ssa().cfg().interners().legacy_type(ty), TypeData::Integer { .. }) { r.value } else { Cast::make(rw, op, &llvm::BitcastOp { arg: r.value, res: h_res, ..Default::default() }) };
            let s = Cast::make(rw, op, &rocdl::DsBpermuteOp { index: lane, src: x, res: Ty::I32, ..Default::default() });
            if matches!(rw.ssa().cfg().interners().legacy_type(ty), TypeData::Integer { .. }) { s } else { Cast::make(rw, op, &llvm::BitcastOp { arg: s, res: ty, ..Default::default() }) }
        } else {
            let v2 = mlirformat::Cursor::fixed_type("vector<2xi32>");
            let h_res = rw.ssa().cfg().interners().legacy_ty(&v2);
            let x = Cast::make(rw, op, &llvm::BitcastOp { arg: r.value, res: h_res, ..Default::default() });
            let mut acc = Cast::make(rw, op, &llvm::PoisonOp { res: rw.ssa().cfg().interners().legacy_ty(&v2), ..Default::default() });
            let mut parts = Vec::new();
            for i in 0..2 {
                let idx = rw.llvm_const_bits(32, (i) as u64, At::Before(op));
                let h_res = rw.ssa().cfg().interners().legacy_ty(&I32);
                let e = Cast::make(rw, op, &llvm::ExtractElementOp { vector: x, position: idx, res: h_res, ..Default::default() });
                parts.push(Cast::make(rw, op, &rocdl::DsBpermuteOp { index: lane, src: e, res: Ty::I32, ..Default::default() }));
            }
            for (i, p) in parts.into_iter().enumerate() {
                let idx = rw.llvm_const_bits(32, (i as i64) as u64, At::Before(op));
                let h_res = rw.ssa().cfg().interners().legacy_ty(&v2);
                acc = Cast::make(rw, op, &llvm::InsertElementOp { vector: acc, value: p, position: idx, res: h_res, ..Default::default() });
            }
            Cast::make(rw, op, &llvm::BitcastOp { arg: acc, res: ty, ..Default::default() })
        };
        Cast::replace(rw, op, &[v, active]);
        true
    }
}
