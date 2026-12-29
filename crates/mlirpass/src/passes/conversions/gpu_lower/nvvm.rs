//! nvvm 的 gpu op 规则（上游 `LowerGpuOpsToNVVMOps.cpp`）：
//! - thread_id / block_id / block_dim / grid_dim → `nvvm.read.ptx.sreg.{tid,ctaid,ntid,nctaid}.*`（i32，范围同上游
//!   `getIndexOpRange`：Id 类 `[0, n)`；Dim 类已知大小为 `[n, n + 1)`、只有 `upper_bound` 为 `[1, ub + 1)`），再扩到 index；
//! - lane_id → `nvvm.read.ptx.sreg.laneid range <i32, 0, 32>`（有 `upper_bound` 时用它）；
//! - barrier：workgroup → `nvvm.barrier`，subgroup → `nvvm.bar.warp.sync -1`，具名屏障取 (id, 线程数) 两项；
//! - shuffle → `nvvm.shfl.sync`（`valid` 有用处时要结构体结果再拆）；ballot → `nvvm.vote.sync ballot`（i64 再 zext）。

use mlirformat::dialects::llvm::IntegerOverflowFlags;
use mlircontext::{At, Context};
use crate::consts::IrBuild;
use alloc::boxed::Box;
use alloc::format;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, TypeData, OpId, Sym, Ty};
use mlirformat::dialects::{gpu, llvm, nvvm};
use mlirformat::{Cursor, Printer};

use crate::passes::conversions::{Cast, LlvmTypes};
use super::index::{I32, known, range, to_index, upper_bound};
use crate::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable, types: LlvmTypes) {
    t.add(Index(types)).add(BlockId(types)).add(BlockDim(types)).add(GridDim(types)).add(LaneId(types)).add(Barrier).add(Shuffle).add(Ballot);
}

/// 扩展属性正文的最后一个词（`#gpu<dim x>` → `x`）
fn word<'s>(ctx: &Context, a: Attr) -> &'s str {
    let AttrData::Extended { ext, .. } = ctx.attr_data(a) else { return "" };
    ext.body.as_deref().unwrap_or("").trim_matches(|c| c == '<' || c == '>' || c == ' ').rsplit(' ').next().unwrap_or("")
}

fn dim(ctx: &Context, a: Attr) -> usize {
    match word(ctx, a) {
        "y" => 1,
        "z" => 2,
        _ => 0,
    }
}

fn nvvm_attr(ctx: &Context, body: &str) -> Attr {
    crate::consts::raw_attr(ctx, "nvvm", &format!("<{body}>"))
}

/// 四种索引类 op 合在一条规则里：先按 op 种类取（种类，维，上界）
struct Index(LlvmTypes);

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Tid,
    Ctaid,
    Ntid,
    Nctaid,
}

impl Index {
    fn lower(&self, rw: &mut Rewriter<'_, '_>, op: OpId, kind: Kind, d: usize, ub: Option<i64>) {
        let ctx = rw.ctx();
        let grid = matches!(kind, Kind::Ctaid | Kind::Nctaid);
        let is_dim = matches!(kind, Kind::Ntid | Kind::Nctaid);
        let k = known(rw, op, grid, d);
        let range = match (is_dim, k, ub) {
            (true, Some(n), _) => Some(range(ctx, 32, n, n + 1)),
            (true, None, Some(u)) => Some(range(ctx, 32, 1, u + 1)),
            (false, _, Some(u)) => Some(range(ctx, 32, 0, u)),
            (false, Some(n), None) => Some(range(ctx, 32, 0, n)),
            _ => None,
        };
        let v = match (kind, d) {
            (Kind::Tid, 0) => Cast::make(rw, op, &nvvm::ThreadIdXOp { range, res: Ty::I32, ..Default::default() }),
            (Kind::Tid, 1) => Cast::make(rw, op, &nvvm::ThreadIdYOp { range, res: Ty::I32, ..Default::default() }),
            (Kind::Tid, _) => Cast::make(rw, op, &nvvm::ThreadIdZOp { range, res: Ty::I32, ..Default::default() }),
            (Kind::Ctaid, 0) => Cast::make(rw, op, &nvvm::BlockIdXOp { range, res: Ty::I32, ..Default::default() }),
            (Kind::Ctaid, 1) => Cast::make(rw, op, &nvvm::BlockIdYOp { range, res: Ty::I32, ..Default::default() }),
            (Kind::Ctaid, _) => Cast::make(rw, op, &nvvm::BlockIdZOp { range, res: Ty::I32, ..Default::default() }),
            (Kind::Ntid, 0) => Cast::make(rw, op, &nvvm::BlockDimXOp { range, res: Ty::I32, ..Default::default() }),
            (Kind::Ntid, 1) => Cast::make(rw, op, &nvvm::BlockDimYOp { range, res: Ty::I32, ..Default::default() }),
            (Kind::Ntid, _) => Cast::make(rw, op, &nvvm::BlockDimZOp { range, res: Ty::I32, ..Default::default() }),
            (Kind::Nctaid, 0) => Cast::make(rw, op, &nvvm::GridDimXOp { range, res: Ty::I32, ..Default::default() }),
            (Kind::Nctaid, 1) => Cast::make(rw, op, &nvvm::GridDimYOp { range, res: Ty::I32, ..Default::default() }),
            (Kind::Nctaid, _) => Cast::make(rw, op, &nvvm::GridDimZOp { range, res: Ty::I32, ..Default::default() }),
        };
        let v = to_index(rw, op, v, 32, &self.0);
        Cast::replace(rw, op, &[v]);
    }
}

impl<'a> Rule<'a> for Index {
    type Root = gpu::ThreadIdOp;

    fn rewrite(&self, r: &gpu::ThreadIdOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        self.lower(rw, op, Kind::Tid, dim(ctx, &r.dimension), upper_bound(ctx, &r.upper_bound));
        true
    }
}

struct BlockId(LlvmTypes);

impl<'a> Rule<'a> for BlockId {
    type Root = gpu::BlockIdOp;

    fn rewrite(&self, r: &gpu::BlockIdOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        Index(self.0).lower(rw, op, Kind::Ctaid, dim(ctx, &r.dimension), upper_bound(ctx, &r.upper_bound));
        true
    }
}

struct BlockDim(LlvmTypes);

impl<'a> Rule<'a> for BlockDim {
    type Root = gpu::BlockDimOp;

    fn rewrite(&self, r: &gpu::BlockDimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        Index(self.0).lower(rw, op, Kind::Ntid, dim(ctx, &r.dimension), upper_bound(ctx, &r.upper_bound));
        true
    }
}

struct GridDim(LlvmTypes);

impl<'a> Rule<'a> for GridDim {
    type Root = gpu::GridDimOp;

    fn rewrite(&self, r: &gpu::GridDimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        Index(self.0).lower(rw, op, Kind::Nctaid, dim(ctx, &r.dimension), upper_bound(ctx, &r.upper_bound));
        true
    }
}

/// warp 宽度（同上游 `kWarpSize`）
const WARP_SIZE: i64 = 32;

struct LaneId(LlvmTypes);

impl<'a> Rule<'a> for LaneId {
    type Root = gpu::LaneIdOp;

    fn rewrite(&self, r: &gpu::LaneIdOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let hi = upper_bound(ctx, &r.upper_bound).unwrap_or(WARP_SIZE);
        let v = Cast::make(rw, op, &nvvm::LaneIdOp { range: Some(range(ctx, 32, 0, hi)), res: Ty::I32, ..Default::default() });
        let v = to_index(rw, op, v, 32, &self.0);
        Cast::replace(rw, op, &[v]);
        true
    }
}

struct Barrier;

impl<'a> Rule<'a> for Barrier {
    type Root = gpu::BarrierOp;

    fn rewrite(&self, r: &gpu::BarrierOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if let [named] = r.named_barrier[..] {
            let named = Cast::to(rw, named, Cursor::fixed_type(ctx, "!llvm.struct<(i32, i32)>"), op);
            let h_res = I32;
            let id = Cast::make(rw, op, &llvm::ExtractValueOp { container: named, position: crate::passes::conversions::positions(ctx, &[0]), res: h_res, ..Default::default() });
            let h_res = I32;
            let n = Cast::make(rw, op, &llvm::ExtractValueOp { container: named, position: crate::passes::conversions::positions(ctx, &[1]), res: h_res, ..Default::default() });
            rw.create(&nvvm::BarrierOp { barrier_id: Some(id), number_of_threads: Some(n), ..Default::default() }, op);
        } else {
            match r.scope.as_ref().map_or("workgroup", word) {
                "workgroup" => {
                    rw.create(&nvvm::BarrierOp::default(), op);
                }
                "subgroup" => {
                    let mask = rw.llvm_const_bits(ctx, 32, u64::MAX, At::Before(op));
                    rw.create(&nvvm::SyncWarpOp { mask, ..Default::default() }, op);
                }
                _ => return false,
            }
        }
        rw.erase(op);
        true
    }
}

struct Shuffle;

impl<'a> Rule<'a> for Shuffle {
    type Root = gpu::ShuffleOp;

    fn rewrite(&self, r: &gpu::ShuffleOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ty = r.shuffle_result.clone();
        let none = IntegerOverflowFlags::none;
        let one = rw.llvm_const_bits(ctx, 32, (1) as u64, At::Before(op));
        let minus1 = rw.llvm_const_bits(ctx, 32, u64::MAX, At::Before(op));
        let thirty_two = rw.llvm_const_bits(ctx, 32, (32) as u64, At::Before(op));
        let h_res = I32;
        let lead = Cast::make(rw, op, &llvm::SubOp { lhs: thirty_two, rhs: r.width, overflow_flags: none, res: h_res, ..Default::default() });
        let h_res = I32;
        let mask = Cast::make(rw, op, &llvm::LShrOp { lhs: minus1, rhs: lead, res: h_res, ..Default::default() });
        let mode = word(ctx, &r.mode);
        let h_res = I32;
        let clamp = if mode == "up" { lead } else { Cast::make(rw, op, &llvm::SubOp { lhs: r.width, rhs: one, overflow_flags: none, res: h_res, ..Default::default() }) };
        let kind = nvvm_attr(ctx, &format!("shfl_kind {}", if mode == "xor" { "bfly" } else { mode }));
        let valid = rw.ssa().op(op).results()[1];
        let used = rw.ssa().value(valid).has_uses();
        let res = if used { Cursor::fixed_type(ctx, &format!("!llvm.struct<({ty}, i1)>", ty = Printer::type_text(ctx, ty))) } else { ty.clone() };
        let shfl = Cast::make(
            rw,
            op,
            &nvvm::ShflOp { thread_mask: mask, val: r.value, offset: r.offset, mask_and_clamp: clamp, kind, return_value_and_is_valid: used, res: res, ..Default::default() },
        );
        if used {
            let h_res = ty;
            let v = Cast::make(rw, op, &llvm::ExtractValueOp { container: shfl, position: crate::passes::conversions::positions(ctx, &[0]), res: h_res, ..Default::default() });
            let p = Cast::make(rw, op, &llvm::ExtractValueOp { container: shfl, position: crate::passes::conversions::positions(ctx, &[1]), res: mlircontext::Ty::I1, ..Default::default() });
            Cast::replace(rw, op, &[v, p]);
        } else {
            // valid 没有用处：随便给个值顶上（不会被用到）
            let f = Cast::make(rw, op, &llvm::ConstantOp { value: ctx.attr(AttrData::int(0.into(), Some(Ty::I1))), res: mlircontext::Ty::I1, ..Default::default() });
            Cast::replace(rw, op, &[shfl, f]);
        }
        true
    }
}

struct Ballot;

impl<'a> Rule<'a> for Ballot {
    type Root = gpu::BallotOp;

    fn rewrite(&self, r: &gpu::BallotOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let wide = match ctx.ty_data(r.result) {
            TypeData::Integer { width: 32, .. } => false,
            TypeData::Integer { width: 64, .. } => true,
            _ => return false,
        };
        let mask = rw.llvm_const_bits(ctx, 32, u64::MAX, At::Before(op));
        let v = Cast::make(rw, op, &nvvm::VoteSyncOp { mask, pred: r.predicate, kind: nvvm_attr(ctx, "vote_sync_kind ballot"), res: Ty::I32, ..Default::default() });
        let v = if wide { Cast::make(rw, op, &llvm::ZExtOp { arg: v, res: r.result, ..Default::default() }) } else { v };
        Cast::replace(rw, op, &[v]);
        true
    }
}
