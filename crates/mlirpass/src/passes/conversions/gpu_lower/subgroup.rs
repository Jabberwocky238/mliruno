//! 子组类 op（上游 `GPUSubgroupIdOpToROCDL`、`GPUSubgroupBroadcastOpToROCDL`、`GPUBallotOpToROCDL`、
//! `GPUShuffleOpLowering`）。
//!
//! - subgroup_id：gfx12+ 为 `rocdl.wave.id`；之前按 `(tid.x + dim.x × (tid.y + dim.y × tid.z)) / wavefrontsize`；
//! - subgroup_broadcast：`readlane` / `readfirstlane`（只做 readlane 直接支持的类型）；
//! - ballot：i32 / i64 → `rocdl.ballot`；
//! - shuffle：`ds_bpermute`，目标 lane 越界时取自己；值按 32 位拆开（32 位直接 bitcast，64 位经 `vector<2xi32>`）。

use alloc::vec::Vec;

use mlircontext::{Attribute, FloatKind, OpId, Type, ValueId};
use mlirformat::dialects::{gpu, llvm, rocdl};
use mlirformat::OverflowFlags;

use super::super::{Cast, LlvmTypes};
use super::index::{I32, LOCAL_SIZE, id_range, lane_id, ockl_dim, to_index};
use crate::{Chipset, Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable, types: LlvmTypes, chipset: Chipset) {
    t.add(SubgroupId(types, chipset)).add(Broadcast(types)).add(Ballot).add(Shuffle);
}

fn word<'s>(a: &'s Attribute<'_>) -> &'s str {
    let Attribute::Extended { ext, .. } = a else { return "" };
    ext.body.as_deref().unwrap_or("").trim_matches(|c| c == '<' || c == '>' || c == ' ').rsplit(' ').next().unwrap_or("")
}

fn i32c(rw: &mut Rewriter<'_, '_>, op: OpId, v: i64) -> ValueId {
    Cast::make(rw, op, &llvm::ConstantOp { value: Attribute::of_int(v.into(), I32), res: I32, ..Default::default() })
}

struct SubgroupId(LlvmTypes, Chipset);

impl<'a> Rule<'a> for SubgroupId {
    type Root = gpu::SubgroupIdOp;

    fn rewrite(&self, r: &gpu::SubgroupIdOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let v = if self.1.major >= 12 {
            let range = r.upper_bound.as_ref().and_then(|a| a.int().ok()).and_then(|n| i64::try_from(n).ok()).map(|n| super::index::range(32, 0, n));
            Cast::make(rw, op, &rocdl::WaveIdOp { range, res: I32, ..Default::default() })
        } else {
            let tx = Cast::make(rw, op, &rocdl::ThreadIdXOp { range: id_range(rw, op, false, 0, &None), res: I32, ..Default::default() });
            let ty = Cast::make(rw, op, &rocdl::ThreadIdYOp { range: id_range(rw, op, false, 1, &None), res: I32, ..Default::default() });
            let tz = Cast::make(rw, op, &rocdl::ThreadIdZOp { range: id_range(rw, op, false, 2, &None), res: I32, ..Default::default() });
            let flags = OverflowFlags::NSW.union(OverflowFlags::NUW);
            let dim = |rw: &mut Rewriter<'_, 'a>, d| {
                let v = ockl_dim(rw, op, LOCAL_SIZE, d, None, true);
                Cast::make(rw, op, &llvm::TruncOp { arg: v, overflow_flags: flags, res: I32, ..Default::default() })
            };
            let dx = dim(rw, 0);
            let dy = dim(rw, 1);
            let a = Cast::make(rw, op, &llvm::MulOp { lhs: dy, rhs: tz, overflow_flags: flags, res: I32, ..Default::default() });
            let b = Cast::make(rw, op, &llvm::AddOp { lhs: ty, rhs: a, overflow_flags: flags, res: I32, ..Default::default() });
            let c = Cast::make(rw, op, &llvm::MulOp { lhs: dx, rhs: b, overflow_flags: flags, res: I32, ..Default::default() });
            let lin = Cast::make(rw, op, &llvm::AddOp { lhs: tx, rhs: c, overflow_flags: flags, res: I32, ..Default::default() });
            let size = Cast::make(rw, op, &rocdl::WavefrontSizeOp { res: I32, ..Default::default() });
            Cast::make(rw, op, &llvm::UDivOp { lhs: lin, rhs: size, res: I32, ..Default::default() })
        };
        let v = to_index(rw, op, v, 32, &self.0);
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// readlane 直接支持的类型（上游 `isSupportedReadLaneType`）
fn readlane_ok(t: &Type<'_>) -> bool {
    match t {
        Type::Float(FloatKind::F16 | FloatKind::BF16 | FloatKind::F32 | FloatKind::F64) => true,
        Type::Integer { width, .. } => matches!(width, 16 | 32 | 64),
        _ if mlircontext::VectorType::try_from(t).is_ok() => {
            let e = t.element_type();
            let n: i64 = t.shape().map_or(0, |d| d.iter().map(|x| if let mlircontext::Dim::Static(n) = x { *n } else { 0 }).product());
            matches!(e, Type::Integer { width: 32, .. }) || (n == 2 && matches!(e, Type::Float(FloatKind::F16 | FloatKind::BF16) | Type::Integer { width: 16, .. }))
        }
        _ => t.to_string().starts_with("!llvm.ptr"),
    }
}

struct Broadcast(LlvmTypes);

impl<'a> Rule<'a> for Broadcast {
    type Root = gpu::SubgroupBroadcastOp;

    fn rewrite(&self, r: &gpu::SubgroupBroadcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = self.0.convert(&r.result);
        // 不直接支持的窄整数先 zext 到 i32，读完再截回（上游 `LLVM::decomposeValue`）
        let narrow = matches!(ty, Type::Integer { width, .. } if width < 32);
        if !narrow && !readlane_ok(&ty) {
            return false;
        }
        let src = Cast::to(rw, r.src, &ty, op);
        let (src, lty) = if narrow { (Cast::make(rw, op, &llvm::ZExtOp { arg: src, res: I32, ..Default::default() }), I32) } else { (src, ty.clone()) };
        let v = match (word(&r.broadcast_type), &r.lane[..]) {
            ("specific_lane", [lane]) => Cast::make(rw, op, &rocdl::ReadlaneOp { src0: src, src1: *lane, res: lty, ..Default::default() }),
            _ => Cast::make(rw, op, &rocdl::ReadfirstlaneOp { src, res: lty, ..Default::default() }),
        };
        let v = if narrow { Cast::make(rw, op, &llvm::TruncOp { arg: v, res: ty, ..Default::default() }) } else { v };
        Cast::replace(rw, op, &[v]);
        true
    }
}

struct Ballot;

impl<'a> Rule<'a> for Ballot {
    type Root = gpu::BallotOp;

    fn rewrite(&self, r: &gpu::BallotOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !matches!(r.result, Type::Integer { width: 32 | 64, .. }) {
            return false;
        }
        let v = Cast::make(rw, op, &rocdl::BallotOp { pred: r.predicate, res: r.result.clone(), ..Default::default() });
        Cast::replace(rw, op, &[v]);
        true
    }
}

fn bits(t: &Type<'_>) -> Option<u32> {
    match t {
        Type::Integer { width, .. } => Some(*width),
        Type::Float(FloatKind::F32) => Some(32),
        Type::Float(FloatKind::F64) => Some(64),
        _ => None,
    }
}

struct Shuffle;

impl<'a> Rule<'a> for Shuffle {
    type Root = gpu::ShuffleOp;

    fn rewrite(&self, r: &gpu::ShuffleOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = r.shuffle_result.clone();
        let Some(n) = bits(&ty).filter(|b| *b == 32 || *b == 64) else { return false };
        let none = OverflowFlags::NONE;
        let src = lane_id(rw, op);
        let zero = i32c(rw, op, 0);
        let neg = Cast::make(rw, op, &llvm::SubOp { lhs: zero, rhs: r.width, overflow_flags: none, res: I32, ..Default::default() });
        let add = Cast::make(rw, op, &llvm::AddOp { lhs: src, rhs: r.width, overflow_flags: none, res: I32, ..Default::default() });
        let limit = Cast::make(rw, op, &llvm::AndOp { lhs: add, rhs: neg, res: I32, ..Default::default() });
        let dst = match word(&r.mode) {
            "up" => Cast::make(rw, op, &llvm::SubOp { lhs: src, rhs: r.offset, overflow_flags: none, res: I32, ..Default::default() }),
            "down" => Cast::make(rw, op, &llvm::AddOp { lhs: src, rhs: r.offset, overflow_flags: none, res: I32, ..Default::default() }),
            "xor" => Cast::make(rw, op, &llvm::XOrOp { lhs: src, rhs: r.offset, res: I32, ..Default::default() }),
            _ => r.offset,
        };
        let active = Cast::make(rw, op, &llvm::ICmpOp { lhs: dst, rhs: limit, predicate: llvm::ICmpPredicate::Slt, res: Type::int(1), ..Default::default() });
        let sel = Cast::make(rw, op, &llvm::SelectOp { condition: active, true_value: dst, false_value: src, res: I32, ..Default::default() });
        let two = i32c(rw, op, 2);
        let lane = Cast::make(rw, op, &llvm::ShlOp { lhs: sel, rhs: two, overflow_flags: none, res: I32, ..Default::default() });
        let v = if n == 32 {
            let x = if matches!(ty, Type::Integer { .. }) { r.value } else { Cast::make(rw, op, &llvm::BitcastOp { arg: r.value, res: I32, ..Default::default() }) };
            let s = Cast::make(rw, op, &rocdl::DsBpermuteOp { index: lane, src: x, res: I32, ..Default::default() });
            if matches!(ty, Type::Integer { .. }) { s } else { Cast::make(rw, op, &llvm::BitcastOp { arg: s, res: ty.clone(), ..Default::default() }) }
        } else {
            let v2 = mlirformat::Cursor::fixed_type("vector<2xi32>");
            let x = Cast::make(rw, op, &llvm::BitcastOp { arg: r.value, res: v2.clone(), ..Default::default() });
            let mut acc = Cast::make(rw, op, &llvm::PoisonOp { res: v2.clone(), ..Default::default() });
            let mut parts = Vec::new();
            for i in 0..2 {
                let idx = i32c(rw, op, i);
                let e = Cast::make(rw, op, &llvm::ExtractElementOp { vector: x, position: idx, res: I32, ..Default::default() });
                parts.push(Cast::make(rw, op, &rocdl::DsBpermuteOp { index: lane, src: e, res: I32, ..Default::default() }));
            }
            for (i, p) in parts.into_iter().enumerate() {
                let idx = i32c(rw, op, i as i64);
                acc = Cast::make(rw, op, &llvm::InsertElementOp { vector: acc, value: p, position: idx, res: v2.clone(), ..Default::default() });
            }
            Cast::make(rw, op, &llvm::BitcastOp { arg: acc, res: ty.clone(), ..Default::default() })
        };
        Cast::replace(rw, op, &[v, active]);
        true
    }
}
