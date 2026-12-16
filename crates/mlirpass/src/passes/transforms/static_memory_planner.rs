//! `StaticMemoryPlanner`：函数里静态形状、在同一块里有唯一 `memref.dealloc` 的 `memref.alloc` 合进一块 i8 竞技场，
//! 各自换成竞技场上某个偏移处的 `memref.view`，原来的分配、释放删掉（MLIR 的 `-static-memory-planner-analysis`，
//! `StaticMemoryPlannerAnalysis.cpp`、`StaticMemoryPlanning.cpp`）。
//!
//! - 偏移：`trivial` 依次排开（按各自对齐）；`best-fit` 按块内的生存区间（分配到释放的 op 序号）复用空洞，取最小的合适空洞。
//! - 竞技场：`allocate` 在第一个分配处建 `memref.alloc() {alignment = 各对齐的最小公倍数} : memref<总大小xi8>`；
//!   `arg` 用函数第一个参数（须是一维 `memref<..xi8>`）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Dim, IntoStatic, MemRefType, OpId, Shaped, ShapedKind, ShapedType, Ty, Type, ValueId};
use mlirformat::dialects::{arith, func, memref};
use mlirformat::{Exec, SsaCfg};

use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// 偏移的排法
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MemoryPlannerAlgorithm {
    /// 依次排开
    #[default]
    Trivial,
    /// 按生存区间复用空洞
    BestFit,
}

/// 竞技场从哪来
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ArenaMode {
    /// 新建一个 `memref.alloc`
    #[default]
    Allocate,
    /// 用函数第一个参数
    Arg,
}

/// 同块分配 / 释放对合进静态竞技场
pub struct StaticMemoryPlanner {
    algorithm: MemoryPlannerAlgorithm,
    arena: ArenaMode,
    behaviors: Behaviors,
}

impl Default for StaticMemoryPlanner {
    fn default() -> Self {
        Self::new(MemoryPlannerAlgorithm::default(), ArenaMode::default())
    }
}

impl StaticMemoryPlanner {
    pub fn new(algorithm: MemoryPlannerAlgorithm, arena: ArenaMode) -> Self {
        Self { algorithm, arena, behaviors: Behaviors::upstream() }
    }
}

impl Pass for StaticMemoryPlanner {
    fn name(&self) -> &str {
        "static-memory-planner-analysis"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let funcs: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<func::FuncOp>()).collect();
        for f in funcs {
            let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
            Planning { rw: &mut rw, func: f, algorithm: self.algorithm, arena: self.arena }.run().map_err(|m| PassError::new(self.name(), m).at(f))?;
        }
        Ok(())
    }
}

/// 一个候选分配
struct Candidate {
    alloc: OpId,
    dealloc: OpId,
    size: i64,
    alignment: i64,
    /// 块里分配、释放的 op 序号
    start: i64,
    end: i64,
}

/// 规划一个函数
struct Planning<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    func: OpId,
    algorithm: MemoryPlannerAlgorithm,
    arena: ArenaMode,
}

impl Planning<'_, '_, '_> {
    fn run(&mut self) -> Result<(), String> {
        let ssa = self.rw.ssa();
        let Some(fop) = ssa.op(self.func).get::<func::FuncOp>() else { return Ok(()) };
        if fop.function_type.function().is_some_and(|ft| ft.results.iter().any(|t| MemRefType::try_from(t).is_ok())) {
            return Err(String::from("static-memory-planner does not support functions with memref return types"));
        }
        let candidates = self.candidates();
        if candidates.is_empty() {
            return Ok(());
        }
        let offsets = match self.algorithm {
            MemoryPlannerAlgorithm::Trivial => Self::trivial(&candidates),
            MemoryPlannerAlgorithm::BestFit => Self::best_fit(&candidates),
        };
        let total = candidates.iter().zip(&offsets).map(|(c, &o)| o + c.size).max().unwrap_or(0);
        let align = candidates.iter().fold(1i64, |l, c| Self::lcm(l, c.alignment));
        let arena = self.arena_value(candidates[0].alloc, total, align)?;
        for (c, &off) in candidates.iter().zip(&offsets) {
            let ty = self.rw.ssa().value(self.rw.ssa().op(c.alloc).result(0)).ty().clone().into_static();
            let shift = self.rw.create_value(&arith::Constant { value: Attribute::index(off), result: Ty::INDEX, ..Default::default() }, c.alloc);
            let result_ty = self.rw.ssa().interners().legacy_ty(&ty);
            let view = self.rw.create_value(&memref::ViewOp { source: arena, byte_shift: shift, sizes: Vec::new(), result: result_ty, ..Default::default() }, c.alloc);
            self.rw.replace(c.alloc, &[view]);
            self.rw.erase(c.dealloc);
        }
        Ok(())
    }

    /// 静态形状、唯一释放在同一块里的分配（按出现次序）
    fn candidates(&self) -> Vec<Candidate> {
        let ssa = self.rw.ssa();
        let mut out = Vec::new();
        for o in ssa.op(self.func).preorder() {
            let Some(a) = ssa.op(o).get::<memref::AllocOp>() else { continue };
            let Ok(mt) = MemRefType::try_from(self.rw.ssa().interners().legacy_type(a.memref)) else { continue };
            if !mt.has_static_shape() {
                continue;
            }
            let v = ssa.op(o).result(0);
            let deallocs: Vec<OpId> = ssa.value(v).uses().iter().map(|u| u.op).filter(|&u| ssa.op(u).is::<memref::DeallocOp>()).collect();
            let [d] = deallocs[..] else { continue };
            let blk = ssa.op(o).parent_block();
            if ssa.op(d).parent_block() != blk {
                continue;
            }
            let elems: i64 = mt.shape().unwrap_or_default().iter().map(|d| if let Dim::Static(n) = d { *n } else { 0 }).product();
            let bits = mt.elem().bit_width().unwrap_or(0) as i64;
            let alignment = a.alignment.as_ref().and_then(|x| x.as_i64()).map_or(1, |x| x as i64);
            let (mut start, mut end) = (0, 0);
            if let Some(b) = blk {
                for (i, x) in ssa.block(b).ops().enumerate() {
                    if x == o {
                        start = i as i64;
                    }
                    if x == d {
                        end = i as i64;
                    }
                }
            }
            out.push(Candidate { alloc: o, dealloc: d, size: (elems * bits + 7) / 8, alignment, start, end });
        }
        out
    }

    /// 向上对齐
    fn align_to(x: i64, a: i64) -> i64 {
        if a <= 1 { x } else { (x + a - 1) / a * a }
    }

    /// 最小公倍数
    fn lcm(a: i64, b: i64) -> i64 {
        let (mut x, mut y) = (a, b);
        while y != 0 {
            (x, y) = (y, x % y);
        }
        if x == 0 { 0 } else { a / x * b }
    }

    /// 上游 `trivialMemoryPlanner`
    fn trivial(cs: &[Candidate]) -> Vec<i64> {
        let mut cur = 0;
        cs.iter()
            .map(|c| {
                cur = Self::align_to(cur, c.alignment);
                let o = cur;
                cur += c.size;
                o
            })
            .collect()
    }

    /// 上游 `bestFitMemoryPlanner`
    fn best_fit(cs: &[Candidate]) -> Vec<i64> {
        let mut order: Vec<usize> = (0..cs.len()).collect();
        order.sort_by_key(|&i| cs[i].start);
        // 已放的：(偏移, 大小, 释放序号)
        let mut placed: Vec<(i64, i64, i64)> = Vec::new();
        let mut offsets = alloc::vec![0; cs.len()];
        let mut arena_end = 0;
        for i in order {
            let c = &cs[i];
            let mut occupied: Vec<(i64, i64)> = placed.iter().filter(|p| p.2 > c.start).map(|p| (p.0, p.0 + p.1)).collect();
            occupied.sort();
            let (mut best, mut best_gap) = (-1i64, i64::MAX);
            let mut gap_start = 0;
            for &(s, e) in &occupied {
                let aligned = Self::align_to(gap_start, c.alignment);
                if aligned >= s {
                    gap_start = gap_start.max(e);
                    continue;
                }
                let gap = s - aligned;
                if gap >= c.size && gap < best_gap {
                    best_gap = gap;
                    best = aligned;
                }
                gap_start = gap_start.max(e);
            }
            let trailing = Self::align_to(gap_start, c.alignment);
            if trailing + c.size <= arena_end && arena_end - trailing < best_gap {
                best = trailing;
            }
            if best < 0 {
                best = trailing;
            }
            offsets[i] = best;
            placed.push((best, c.size, c.end));
            arena_end = arena_end.max(best + c.size);
        }
        offsets
    }

    /// 竞技场：新建分配或取函数第一个参数
    fn arena_value(&mut self, first: OpId, total: i64, align: i64) -> Result<ValueId, String> {
        match self.arena {
            ArenaMode::Allocate => {
                let ty = Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(alloc::vec![Dim::Static(total)]), elem: alloc::boxed::Box::new(Type::int(8)), extras: Vec::new() }));
                Ok(self.rw.create_value(&memref::AllocOp { alignment: Some(Attribute::i64(align)), memref: self.rw.ssa().interners().legacy_ty(&ty), ..Default::default() }, first))
            }
            ArenaMode::Arg => {
                let ssa = self.rw.ssa();
                let entry = ssa.op(self.func).regions().first().and_then(|&r| ssa.region(r).blocks().first().copied());
                let Some(&arg) = entry.and_then(|b| ssa.block(b).args().first()) else {
                    return Err(String::from("arena-mode=arg requires at least one function argument"));
                };
                let ok = MemRefType::try_from(ssa.value(arg).ty()).is_ok_and(|m| m.rank() == Some(1) && *m.elem() == Type::int(8));
                if !ok {
                    return Err(String::from("arena-mode=arg requires first argument to be memref<...xi8>"));
                }
                Ok(arg)
            }
        }
    }
}

impl MemoryPlannerAlgorithm {
    /// 选项值 `trivial` / `best-fit`
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "trivial" => Ok(Self::Trivial),
            "best-fit" => Ok(Self::BestFit),
            _ => Err(format!("不认识的 algorithm：{s}（可用：trivial、best-fit）")),
        }
    }
}

impl ArenaMode {
    /// 选项值 `allocate` / `arg`
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "allocate" => Ok(Self::Allocate),
            "arg" => Ok(Self::Arg),
            _ => Err(format!("invalid arena-mode: '{s}' (must be 'allocate' or 'arg')")),
        }
    }
}
