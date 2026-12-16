//! 索引类 op：thread_id / block_id → `rocdl.workitem.id.*` / `workgroup.id.*`，block_dim / grid_dim → 调
//! `__ockl_get_local_size` / `__ockl_get_num_groups`，lane_id → `mbcnt.lo` + `mbcnt.hi`，subgroup_size →
//! `rocdl.wavefrontsize`；结果再扩 / 截到 `index` 的位宽（上游 `index_lowering::OpLowering`、`GPUDimOpToOcklCall`、
//! `GPULaneIdOpToROCDL`、`GPUSubgroupSizeOpToROCDL`）。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attribute, Extended, NamedAttr, OpId, Signedness, Str, Type, ValueId};
use mlirformat::dialects::{arith, gpu, llvm, rocdl};
use mlirformat::{At, SsaCfg};

use super::super::{Build, Cast, LlvmTypes};
use crate::{Chipset, PassCx, Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable, types: LlvmTypes, chipset: Chipset) {
    t.add(ThreadId(types)).add(BlockId(types)).add(BlockDim(types)).add(GridDim(types)).add(LaneId(types)).add(SubgroupSize(types, chipset));
}

/// 转换前的贪心改写：gpu.global_id 展开
pub(super) fn register_common(t: &mut RuleTable) {
    t.add(GlobalId);
}

pub(super) const I32: Type<'static> = int(32);
const I64: Type<'static> = int(64);

const fn int(width: u32) -> Type<'static> {
    Type::Integer { signedness: Signedness::Signless, width }
}

pub(super) const LOCAL_SIZE: &str = "__ockl_get_local_size";
const NUM_GROUPS: &str = "__ockl_get_num_groups";

/// 每个块一维最多的线程数（同上游 `kMaxThreadsPerBlockDim`）
const MAX_THREADS_PER_BLOCK_DIM: i64 = 1024;

/// `#llvm.constant_range<iN, lo, hi>`
pub(super) fn range(bits: u32, lo: i64, hi: i64) -> Attribute<'static> {
    let ext = Extended { name: Str::from("llvm.constant_range"), body: Some(Str::from(format!("<i{bits}, {lo}, {hi}>"))), params: Vec::new() };
    Attribute::Extended { ext: Box::new(ext), ty: None }
}

/// 只有一个结果的 `res_attrs`：`[{attrs..}]`
fn res_attrs(attrs: Vec<NamedAttr<'static>>) -> Attribute<'static> {
    Attribute::Array(vec![Attribute::Dict(attrs.into_iter().collect())].into_iter().collect())
}

/// `#gpu<dim x>` 的维号
fn dim(a: &Attribute<'_>) -> usize {
    let Attribute::Extended { ext, .. } = a else { return 0 };
    match ext.body.as_deref().unwrap_or("").trim_matches(|c| c == '<' || c == '>').rsplit(' ').next() {
        Some("y") => 1,
        Some("z") => 2,
        _ => 0,
    }
}

/// 外层函数上已知的块（`grid` 为假）/ 网格大小第 `d` 维（上游 `getKnownDimensionSizeAround`）：
/// gpu.func 的固有属性优先，其次任意函数上的 `gpu.known_block_size` / `gpu.known_grid_size`
pub(super) fn known(rw: &Rewriter<'_, '_>, op: OpId, grid: bool, d: usize) -> Option<i64> {
    let ssa = rw.ssa();
    let name = if grid { "gpu.known_grid_size" } else { "gpu.known_block_size" };
    for p in ssa.op(op).ancestors() {
        let a = if let Some(g) = ssa.op(p).get::<gpu::Func>() {
            if grid { g.known_grid_size.clone() } else { g.known_block_size.clone() }
        } else {
            None
        };
        let a = a.or_else(|| ssa.op(p).attrs().iter().find(|x| x.name == name).and_then(|x| x.value.clone()));
        if let Some(Attribute::DenseArray { values, .. }) = a {
            return values.get(d).and_then(|&v| v.try_into().ok());
        }
    }
    None
}

/// Id 类的范围：已知大小或 `upper_bound`（后者优先）给 `[0, n)`
pub(super) fn id_range(rw: &Rewriter<'_, '_>, op: OpId, grid: bool, d: usize, ub: &Option<Attribute<'_>>) -> Option<Attribute<'static>> {
    upper_bound(ub).or_else(|| known(rw, op, grid, d)).map(|n| range(32, 0, n))
}

pub(super) fn upper_bound(a: &Option<Attribute<'_>>) -> Option<i64> {
    a.as_ref().and_then(|a| a.as_i64()).and_then(|v| i64::try_from(v).ok())
}

/// i32 / i64 结果扩或截到 `index` 的位宽（上游 `truncOrExtToLLVMType`）
pub(super) fn to_index(rw: &mut Rewriter<'_, '_>, op: OpId, v: ValueId, from: u32, t: &LlvmTypes) -> ValueId {
    let bits = t.index_bits();
    if bits > from {
        Cast::make(rw, op, &llvm::SExtOp { arg: v, res: int(bits), ..Default::default() })
    } else if bits < from {
        Cast::make(rw, op, &llvm::TruncOp { arg: v, res: int(bits), ..Default::default() })
    } else {
        v
    }
}

struct ThreadId(LlvmTypes);

impl<'a> Rule<'a> for ThreadId {
    type Root = gpu::ThreadIdOp;

    fn rewrite(&self, r: &gpu::ThreadIdOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let range = id_range(rw, op, false, dim(&r.dimension), &r.upper_bound);
        let v = match dim(&r.dimension) {
            0 => Cast::make(rw, op, &rocdl::ThreadIdXOp { range, res: I32, ..Default::default() }),
            1 => Cast::make(rw, op, &rocdl::ThreadIdYOp { range, res: I32, ..Default::default() }),
            _ => Cast::make(rw, op, &rocdl::ThreadIdZOp { range, res: I32, ..Default::default() }),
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
        let range = id_range(rw, op, true, dim(&r.dimension), &r.upper_bound);
        let v = match dim(&r.dimension) {
            0 => Cast::make(rw, op, &rocdl::BlockIdXOp { range, res: I32, ..Default::default() }),
            1 => Cast::make(rw, op, &rocdl::BlockIdYOp { range, res: I32, ..Default::default() }),
            _ => Cast::make(rw, op, &rocdl::BlockIdZOp { range, res: I32, ..Default::default() }),
        };
        let v = to_index(rw, op, v, 32, &self.0);
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// 调 ockl 取块 / 网格大小（上游 `getKnownOrOcklDim`）；`block`：块大小，没有上界时也给 `[1, 1025)`
pub(super) fn ockl_dim(rw: &mut Rewriter<'_, '_>, op: OpId, name: &str, d: usize, ub: Option<i64>, block: bool) -> ValueId {
    if let Some(n) = known(rw, op, !block, d) {
        return Cast::make(rw, op, &llvm::ConstantOp { value: Attribute::of_int(n.into(), I64), res: I64, ..Default::default() });
    }
    let c = Cast::make(rw, op, &llvm::ConstantOp { value: Attribute::of_int((d as i64).into(), I32), res: I32, ..Default::default() });
    let range = match (ub, block) {
        (Some(n), _) => Some(range(64, 1, n + 1)),
        (None, true) => Some(range(64, 1, MAX_THREADS_PER_BLOCK_DIM + 1)),
        (None, false) => None,
    };
    let res_attrs = range.map(|r| res_attrs(vec![NamedAttr { name: Str::from("llvm.range"), value: Some(r) }]));
    let call = llvm::CallOp {
        callee: Some(Attribute::SymbolRef(vec![Str::from(String::from(name))])),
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
        let v = ockl_dim(rw, op, LOCAL_SIZE, dim(&r.dimension), upper_bound(&r.upper_bound), true);
        let v = to_index(rw, op, v, 64, &self.0);
        Cast::replace(rw, op, &[v]);
        true
    }
}

struct GridDim(LlvmTypes);

impl<'a> Rule<'a> for GridDim {
    type Root = gpu::GridDimOp;

    fn rewrite(&self, r: &gpu::GridDimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let v = ockl_dim(rw, op, NUM_GROUPS, dim(&r.dimension), upper_bound(&r.upper_bound), false);
        let v = to_index(rw, op, v, 64, &self.0);
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// `mbcnt.lo(-1, 0)` 再 `mbcnt.hi(-1, ·)`（上游 `getLaneId`）
pub(super) fn lane_id(rw: &mut Rewriter<'_, '_>, op: OpId) -> ValueId {
    let zero = Cast::make(rw, op, &llvm::ConstantOp { value: Attribute::of_int(0.into(), I32), res: I32, ..Default::default() });
    let minus1 = Cast::make(rw, op, &llvm::ConstantOp { value: Attribute::of_int((-1i64).into(), I32), res: I32, ..Default::default() });
    let attrs = |hi: i64| res_attrs(vec![NamedAttr { name: Str::from("llvm.noundef"), value: None }, NamedAttr { name: Str::from("llvm.range"), value: Some(range(32, 0, hi)) }]);
    let lo = Cast::make(rw, op, &rocdl::MbcntLoOp { in0: minus1, in1: zero, res_attrs: Some(attrs(32)), res: I32, ..Default::default() });
    Cast::make(rw, op, &rocdl::MbcntHiOp { in0: minus1, in1: lo, res_attrs: Some(attrs(64)), res: I32, ..Default::default() })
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
        let lo = if self.1.major < 10 { 64 } else { 32 };
        let range = upper_bound(&r.upper_bound).map(|n| range(32, lo, n + 1));
        let v = Cast::make(rw, op, &rocdl::WavefrontSizeOp { range, res: I32, ..Default::default() });
        let v = to_index(rw, op, v, 32, &self.0);
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// 模块 `m` 里调了 ockl 函数时，在开头声明它（`(i32) -> i64`）
pub(super) fn declare(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, m: OpId, t: &LlvmTypes) {
    let called = |ssa: &SsaCfg<'_>, name: &str| {
        ssa.op(m).preorder().any(|o| ssa.op(o).get::<llvm::CallOp>().is_some_and(|c| matches!(&c.callee, Some(Attribute::SymbolRef(p)) if p.len() == 1 && *p[0] == *name)))
    };
    let mut need = Vec::new();
    for name in [NUM_GROUPS, LOCAL_SIZE] {
        if called(ssa, name) {
            need.push(name);
        }
    }
    let Some(&r) = ssa.op(m).regions().first() else { return };
    let Some(&top) = ssa.region(r).blocks().first() else { return };
    let existing: Vec<String> = ssa.block(top).ops().filter_map(|o| ssa.op(o).get::<llvm::LLVMFuncOp>()).filter_map(|f| match f.sym_name {
            Attribute::Str { lit, .. } => Some(String::from(&*lit)),
            _ => None,
        }).collect();
    let mut b = Build::new(ssa, cx.dialects());
    for name in need {
        if existing.iter().any(|e| e == name) {
            continue;
        }
        let ty = t.func_type(&[I32], &[I64]);
        b.op(&llvm::LLVMFuncOp { sym_name: Attribute::Str { lit: Str::from(name), ty: None }, function_type: Attribute::Type(ty), ..Default::default() }, At::Start(top));
    }
}

/// `gpu.global_id` → `block_id × block_dim + thread_id`（上游 `GpuGlobalIdRewriter`，之后各自再降级）
struct GlobalId;

impl<'a> Rule<'a> for GlobalId {
    type Root = gpu::GlobalIdOp;

    fn rewrite(&self, r: &gpu::GlobalIdOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let index = r.result.clone();
        let result_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(index));
        let result_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(result_ty));
        let bid = rw.create_value(&gpu::BlockIdOp { dimension: r.dimension.clone(), result: result_ty, ..Default::default() }, op);
        let result_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(index));
        let result_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(result_ty));
        let bdim = rw.create_value(&gpu::BlockDimOp { dimension: r.dimension.clone(), result: result_ty, ..Default::default() }, op);
        let mul = rw.create_value(&arith::MulI { lhs: bid, rhs: bdim, result: rw.ssa().interners().legacy_type(index).clone(), ..Default::default() }, op);
        let result_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(index));
        let result_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(result_ty));
        let tid = rw.create_value(&gpu::ThreadIdOp { dimension: r.dimension.clone(), result: result_ty, ..Default::default() }, op);
        let add = rw.create_value(&arith::AddI { lhs: tid, rhs: mul, result: rw.ssa().interners().legacy_type(index).clone(), ..Default::default() }, op);
        rw.replace(op, &[add]);
        true
    }
}
