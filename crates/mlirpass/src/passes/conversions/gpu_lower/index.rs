//! 索引类 op：thread_id / block_id → `rocdl.workitem.id.*` / `workgroup.id.*`，block_dim / grid_dim → 调
//! `__ockl_get_local_size` / `__ockl_get_num_groups`，lane_id → `mbcnt.lo` + `mbcnt.hi`，subgroup_size →
//! `rocdl.wavefrontsize`；结果再扩 / 截到 `index` 的位宽（上游 `index_lowering::OpLowering`、`GPUDimOpToOcklCall`、
//! `GPULaneIdOpToROCDL`、`GPUSubgroupSizeOpToROCDL`）。

use crate::consts::CtxBuild;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, TypeData, Sym, OpId, Signedness, Ty, ValueId, Context};
use mlirformat::dialects::{arith, gpu, llvm, rocdl};
use mlircontext::{At, StaticSingleAssignment};

use crate::passes::conversions::{Build, Cast, LlvmTypes};
use crate::{Chipset, PassCx, Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable, types: LlvmTypes, chipset: Chipset) {
    t.add(ThreadId(types)).add(BlockId(types)).add(BlockDim(types)).add(GridDim(types)).add(LaneId(types)).add(SubgroupSize(types, chipset));
}

/// 转换前的贪心改写：gpu.global_id 展开
pub(super) fn register_common(t: &mut RuleTable) {
    t.add(GlobalId);
}

pub(super) const I32: Ty = Ty::I32;
const I64: Ty = Ty::I64;

const fn int(ctx: &Context, width: u32) -> Ty {
    ctx.ty(TypeData::Integer { signedness: Signedness::Signless, width })
}

pub(super) const LOCAL_SIZE: &str = "__ockl_get_local_size";
const NUM_GROUPS: &str = "__ockl_get_num_groups";

/// 每个块一维最多的线程数（同上游 `kMaxThreadsPerBlockDim`）
const MAX_THREADS_PER_BLOCK_DIM: i64 = 1024;

/// `#llvm.constant_range<iN, lo, hi>`
pub(super) fn range(ctx: &Context, bits: u32, lo: i64, hi: i64) -> Attr {
    let ext = crate::consts::raw_attr(ctx, "llvm.constant_range", &format!("<i{bits}, {lo}, {hi}>"));
    ext
}

/// 只有一个结果的 `res_attrs`：`[{attrs..}]`
fn res_attrs(ctx: &Context, attrs: Vec<(Sym, Attr)>) -> Attr {
    ctx.attr(AttrData::Array(vec![AttrData::Dict(attrs.into_iter().collect())].into_iter().map(|a| ctx.attr(a)).collect()))
}

/// `#gpu<dim x>` 的维号
fn dim(ctx: &Context, a: Attr) -> usize {
    let AttrData::Extended { ext, .. } = ctx.attr_data(a) else { return 0 };
    match ext.body.as_deref().unwrap_or("").trim_matches(|c| c == '<' || c == '>').rsplit(' ').next() {
        Some("y") => 1,
        Some("z") => 2,
        _ => 0,
    }
}

/// 外层函数上已知的块（`grid` 为假）/ 网格大小第 `d` 维（上游 `getKnownDimensionSizeAround`）：
/// gpu.func 的固有属性优先，其次任意函数上的 `gpu.known_block_size` / `gpu.known_grid_size`
pub(super) fn known(rw: &Rewriter<'_, '_>, op: OpId, grid: bool, d: usize) -> Option<i64> {
    let ctx = rw.ctx();
    let ssa = rw.ssa();
    let name = if grid { "gpu.known_grid_size" } else { "gpu.known_block_size" };
    for p in ssa.op(op).ancestors() {
        let a = if let Some(g) = ssa.op(p).get::<gpu::Func>() {
            if grid { g.known_grid_size.clone() } else { g.known_block_size.clone() }
        } else {
            None
        };
        let a = a.or_else(|| ssa.op(p).data().attr(ssa.ctx(), name).cloned());
        if let Some(AttrData::DenseArray { values, .. }) = a.map(|x| ctx.attr_data(x)) {
            return values.get(d).and_then(|&v| v.try_into().ok());
        }
    }
    None
}

/// Id 类的范围：已知大小或 `upper_bound`（后者优先）给 `[0, n)`
pub(super) fn id_range(rw: &Rewriter<'_, '_>, op: OpId, grid: bool, d: usize, ub: &Option<Attr>) -> Option<Attr> {
    let ctx = rw.ctx();
    upper_bound(ctx, ub).or_else(|| known(rw, op, grid, d)).map(|n| range(ctx, 32, 0, n))
}

pub(super) fn upper_bound(ctx: &Context, a: &Option<Attr>) -> Option<i64> {
    a.as_ref().and_then(|a| ctx.attr_data(*a).as_i64()).and_then(|v| i64::try_from(v).ok())
}

/// i32 / i64 结果扩或截到 `index` 的位宽（上游 `truncOrExtToLLVMType`）
pub(super) fn to_index(rw: &mut Rewriter<'_, '_>, op: OpId, v: ValueId, from: u32, t: &LlvmTypes) -> ValueId {
    let ctx = rw.ctx();
    let bits = t.index_bits();
    if bits > from {
        let h_res = int(ctx, bits);
        Cast::make(rw, op, &llvm::SExtOp { arg: v, res: h_res, ..Default::default() })
    } else if bits < from {
        let h_res = int(ctx, bits);
        Cast::make(rw, op, &llvm::TruncOp { arg: v, res: h_res, ..Default::default() })
    } else {
        v
    }
}

struct ThreadId(LlvmTypes);

impl<'a> Rule<'a> for ThreadId {
    type Root = gpu::ThreadIdOp;

    fn rewrite(&self, r: &gpu::ThreadIdOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let range = id_range(rw, op, false, dim(ctx, &r.dimension), &r.upper_bound);
        let v = match dim(ctx, &r.dimension) {
            0 => Cast::make(rw, op, &rocdl::ThreadIdXOp { range, res: Ty::I32, ..Default::default() }),
            1 => Cast::make(rw, op, &rocdl::ThreadIdYOp { range, res: Ty::I32, ..Default::default() }),
            _ => Cast::make(rw, op, &rocdl::ThreadIdZOp { range, res: Ty::I32, ..Default::default() }),
        };
        let v = to_index(rw, op, v, 32, &self.0);
        Cast::replace(rw, op, &[v]);
        true
    }
}

struct BlockId(LlvmTypes);

impl<'a> Rule<'a> for BlockId {
    type Root = gpu::BlockIdOp;

    fn rewrite(&self, r: &gpu::BlockIdOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let range = id_range(rw, op, true, dim(ctx, &r.dimension), &r.upper_bound);
        let v = match dim(ctx, &r.dimension) {
            0 => Cast::make(rw, op, &rocdl::BlockIdXOp { range, res: Ty::I32, ..Default::default() }),
            1 => Cast::make(rw, op, &rocdl::BlockIdYOp { range, res: Ty::I32, ..Default::default() }),
            _ => Cast::make(rw, op, &rocdl::BlockIdZOp { range, res: Ty::I32, ..Default::default() }),
        };
        let v = to_index(rw, op, v, 32, &self.0);
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// 调 ockl 取块 / 网格大小（上游 `getKnownOrOcklDim`）；`block`：块大小，没有上界时也给 `[1, 1025)`
pub(super) fn ockl_dim(rw: &mut Rewriter<'_, '_>, op: OpId, name: &str, d: usize, ub: Option<i64>, block: bool) -> ValueId {
    let ctx = rw.ctx();
    if let Some(n) = known(rw, op, !block, d) {
        return Cast::make(rw, op, &llvm::ConstantOp { value: ctx.attr(AttrData::int(n.into(), Some(I64))), res: I64, ..Default::default() });
    }
    let c = Cast::make(rw, op, &llvm::ConstantOp { value: ctx.attr(AttrData::int((d as i64).into(), Some(I32))), res: I32, ..Default::default() });
    let range = match (ub, block) {
        (Some(n), _) => Some(range(ctx, 64, 1, n + 1)),
        (None, true) => Some(range(ctx, 64, 1, MAX_THREADS_PER_BLOCK_DIM + 1)),
        (None, false) => None,
    };
    let res_attrs = range.map(|r| res_attrs(ctx, vec![(ctx.sym("llvm.range"), r)]));
    let call = llvm::CallOp {
        callee: Some(ctx.attr(AttrData::SymbolRef((vec![ctx.sym(&name)]).into()))),
        callee_operands: vec![c],
        res_attrs,
        result: vec![I64],
        ..Default::default()
    };
    Cast::make(rw, op, &call)
}

struct BlockDim(LlvmTypes);

impl<'a> Rule<'a> for BlockDim {
    type Root = gpu::BlockDimOp;

    fn rewrite(&self, r: &gpu::BlockDimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let v = ockl_dim(rw, op, LOCAL_SIZE, dim(ctx, &r.dimension), upper_bound(ctx, &r.upper_bound), true);
        let v = to_index(rw, op, v, 64, &self.0);
        Cast::replace(rw, op, &[v]);
        true
    }
}

struct GridDim(LlvmTypes);

impl<'a> Rule<'a> for GridDim {
    type Root = gpu::GridDimOp;

    fn rewrite(&self, r: &gpu::GridDimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let v = ockl_dim(rw, op, NUM_GROUPS, dim(ctx, &r.dimension), upper_bound(ctx, &r.upper_bound), false);
        let v = to_index(rw, op, v, 64, &self.0);
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// `mbcnt.lo(-1, 0)` 再 `mbcnt.hi(-1, ·)`（上游 `getLaneId`）
pub(super) fn lane_id(rw: &mut Rewriter<'_, '_>, op: OpId) -> ValueId {
    let ctx = rw.ctx();
    let zero = Cast::make(rw, op, &llvm::ConstantOp { value: ctx.attr(AttrData::int(0.into(), Some(I32))), res: I32, ..Default::default() });
    let minus1 = Cast::make(rw, op, &llvm::ConstantOp { value: ctx.attr(AttrData::int((-1i64).into(), Some(I32))), res: I32, ..Default::default() });
    let attrs = |hi: i64| res_attrs(ctx, vec![(ctx.sym("llvm.noundef"), Attr::UNIT), (ctx.sym("llvm.range"), range(ctx, 32, 0, hi))]);
    let lo = Cast::make(rw, op, &rocdl::MbcntLoOp { in0: minus1, in1: zero, res_attrs: Some(attrs(32)), res: Ty::I32, ..Default::default() });
    Cast::make(rw, op, &rocdl::MbcntHiOp { in0: minus1, in1: lo, res_attrs: Some(attrs(64)), res: Ty::I32, ..Default::default() })
}

struct LaneId(LlvmTypes);

impl<'a> Rule<'a> for LaneId {
    type Root = gpu::LaneIdOp;

    fn rewrite(&self, _: &gpu::LaneIdOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let v = lane_id(rw, op);
        let v = to_index(rw, op, v, 32, &self.0);
        Cast::replace(rw, op, &[v]);
        true
    }
}

struct SubgroupSize(LlvmTypes, Chipset);

impl<'a> Rule<'a> for SubgroupSize {
    type Root = gpu::SubgroupSizeOp;

    fn rewrite(&self, r: &gpu::SubgroupSizeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let lo = if self.1.major < 10 { 64 } else { 32 };
        let range = upper_bound(ctx, &r.upper_bound).map(|n| range(ctx, 32, lo, n + 1));
        let v = Cast::make(rw, op, &rocdl::WavefrontSizeOp { range, res: Ty::I32, ..Default::default() });
        let v = to_index(rw, op, v, 32, &self.0);
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// 模块 `m` 里调了 ockl 函数时，在开头声明它（`(i32) -> i64`）
pub(super) fn declare(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, m: OpId, t: &LlvmTypes) {
    let ctx = cx.ctx();
    let called = |ssa: &StaticSingleAssignment<'_>, name: &str| {
        ssa.op(m).preorder().any(|o| ssa.op(o).get::<llvm::CallOp>().is_some_and(|c| matches!(c.callee.map(|x| ctx.attr_data(x)), Some(AttrData::SymbolRef(p)) if p.len() == 1 && p[0] == *name)))
    };
    let mut need = Vec::new();
    for name in [NUM_GROUPS, LOCAL_SIZE] {
        if called(ssa, name) {
            need.push(name);
        }
    }
    let Some(&r) = ssa.op(m).regions().first() else { return };
    let Some(&top) = ssa.region(r).blocks().first() else { return };
    let existing: Vec<String> = ssa.block(top).ops().filter_map(|o| ssa.op(o).get::<llvm::LLVMFuncOp>()).filter_map(|f| match ctx.attr_data(f.sym_name) {
            AttrData::Str { text: lit, .. } => Some(String::from(ctx.sym_str(*lit))),
            _ => None,
        }).collect();
    let mut b = Build::new(ssa, cx.dialects());
    for name in need {
        if existing.iter().any(|e| e == name) {
            continue;
        }
        let ty = t.func_type(ctx, &[I32], &[I64]);
        b.op(&llvm::LLVMFuncOp { sym_name: ctx.str_attr(&name), function_type: ctx.attr(AttrData::Type(ty)), ..Default::default() }, At::Start(top));
    }
}

/// `gpu.global_id` → `block_id × block_dim + thread_id`（上游 `GpuGlobalIdRewriter`，之后各自再降级）
struct GlobalId;

impl<'a> Rule<'a> for GlobalId {
    type Root = gpu::GlobalIdOp;

    fn rewrite(&self, r: &gpu::GlobalIdOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let index = r.result.clone();
        let bid = rw.create_value(&gpu::BlockIdOp { dimension: r.dimension.clone(), result: index, ..Default::default() }, op);
        let bdim = rw.create_value(&gpu::BlockDimOp { dimension: r.dimension.clone(), result: index, ..Default::default() }, op);
        let mul = rw.create_value(&arith::MulI { lhs: bid, rhs: bdim, result: index, ..Default::default() }, op);
        let tid = rw.create_value(&gpu::ThreadIdOp { dimension: r.dimension.clone(), result: index, ..Default::default() }, op);
        let add = rw.create_value(&arith::AddI { lhs: tid, rhs: mul, result: index, ..Default::default() }, op);
        rw.replace(op, &[add]);
        true
    }
}
