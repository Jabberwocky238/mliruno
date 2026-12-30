//! `RematerializeConstants`（`llvm-remat-constants`）：选指令前把便宜的常量（`llvm.mlir.constant` 整数 / 浮点、
//! `llvm.mlir.zero`、`llvm.mlir.addressof`）复制到每个用到它的块里，块内的使用改用本块的副本。
//!
//! LLVM 里常量不是指令，选指令（SelectionDAG）按块就地物化；这里的常量是 op，经 CSE / LICM 后多半集中在函数入口，
//! 活跃区间跨过整个函数，寄存器不够时溢出到栈上、在循环里反复读回。按块复制后每份只活在本块里。
//! 作为分支实参传给后继块参数的，算在分支所在的块；`llvm.switch` 的例外：带常量实参的边先拆出一个只有一条跳转的块
//! （[`split_switch_edges`]），常量落在那个块里，只在走到这一路时才物化。使用在不含常量所在块的循环里时，副本退到循环外（循环头的直接支配者），
//! 不在循环里每圈重算（相当于 LLVM 的 MachineLICM 把物化提出循环）。只用在本块的不动；复制后原来的没人用了就删掉。
//! 浮点常量池的读（[`pool_load`]）同样按块复制。
//! 一个循环要提出去的常量超过 [`HOIST_LIMIT`] 个时，64 位以内的整数常量不提、就地复制到用处（同 LLVM：MachineLICM 看
//! 寄存器压力，`MOVi64imm` 不论几条指令都可重新物化：sha256 的 64 个、sha512 的 80 个轮常量全提到循环外就全溢出到栈上、
//! 每次读回来；LLVM 的 compress512 环里就地拼 80 个 64 位常量，环外一个不留）。

use mlirformat::Const;
use crate::consts::CtxBuild;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{AttrData, BlockId, IdMap, OpId, RegionId, Traits, ValueId};
use mlirformat::dialects::llvm;
use mlircontext::{At, Mapping, StaticSingleAssignment};

use crate::passes::conversions::Build;

use crate::analysis::{loops, nest, Cfg};
use crate::passes::manager::{isolated_children, run_each};
use crate::{Pass, PassCx, PassError};

/// 一个循环至多提出这么多个常量（超过时便宜的不提，见模块说明）
const HOIST_LIMIT: usize = 8;

/// 64 位以内的整数常量（mov / movn + 至多三条 movk；同 LLVM `MOVi64imm` 可重新物化）
fn reg_int(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let ctx = ssa.ctx();
    let Some(c) = ssa.op(o).get::<llvm::ConstantOp>() else { return false };
    matches!(ctx.attr_data(c.value), AttrData::Int { .. } | AttrData::WideInt { .. })
        && ctx.scalar_int_width(c.res).is_some_and(|w| w <= 64)
}

/// 绝对值小于 4096 的整数常量
fn small_int(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let ctx = ssa.ctx();
    let Some(c) = ssa.op(o).get::<llvm::ConstantOp>() else { return false };
    matches!(ctx.attr_data(c.value), AttrData::Int { .. }) && ctx.attr_data(c.value).as_i64().is_some_and(|v| v.unsigned_abs() < 4096)
}

/// 便宜常量按块复制
pub struct RematerializeConstants;

impl RematerializeConstants {
    pub fn new() -> Self {
        Self
    }
}

impl Default for RematerializeConstants {
    fn default() -> Self {
        Self::new()
    }
}

/// 可以随处复制的常量 op
fn cheap(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let ctx = ssa.ctx();
    let op = ssa.op(o);
    op.is::<llvm::ZeroOp>() || op.is::<llvm::AddressOfOp>() || op.get::<llvm::ConstantOp>().is_some_and(|c| matches!(ctx.attr_data(c.value), AttrData::Int { .. } | AttrData::WideInt { .. } | AttrData::Float { .. } | AttrData::Bool(_))) || pool_load(ssa, o)
}

/// `llvm.switch` 带常量实参的边拆开：新块里只有一条 `llvm.br ^去向(实参..)`，switch 改去新块、不带实参；去向与实参都相同的边
/// 共用一个新块（之后选指令按“同一去向”合并区间 / 位测试的照旧）。
///
/// 常量原来算在 switch 所在的块：各路的常量在分支之前全部物化，活过整棵比较树。gimli 的 `DwAt::static_string`
/// （281 路，各传一个串的地址和长度）入口先做 281 对 adrp / add，寄存器占满后 switch 的值溢出到栈上、每次比较前读回
/// （14136 字节；LLVM 4768）。拆开后常量由下面的按块复制落到新块里，只在走到这一路时物化
fn split_switch_edges<'a>(ssa: &mut StaticSingleAssignment<'_>, cx: PassCx<'_>, r: RegionId) {
    let ctx = cx.ctx();
    let switches: Vec<OpId> = ssa.region(r).blocks().iter().filter_map(|&b| ssa.block(b).last_op()).filter(|&o| ssa.op(o).is::<llvm::SwitchOp>()).collect();
    for sw in switches {
        let Some(mut s) = ssa.op(sw).get::<llvm::SwitchOp>() else { continue };
        let Some(segments) = Const::ints_of(ctx, s.case_operand_segments) else { continue };
        if segments.len() != s.case_destinations.len() {
            continue;
        }
        // 各边：（去向，实参）；第 0 条是 default
        let mut edges: Vec<(BlockId, Vec<ValueId>)> = alloc::vec![(s.default_destination, core::mem::take(&mut s.default_operands))];
        let mut rest = &s.case_operands[..];
        for (&d, &n) in s.case_destinations.iter().zip(&segments) {
            let (head, tail) = rest.split_at(n as usize);
            edges.push((d, head.to_vec()));
            rest = tail;
        }
        let constant = |ssa: &StaticSingleAssignment<'_>, v: ValueId| ssa.value(v).defining_op().is_some_and(|o| cheap(ssa, o));
        if !edges.iter().any(|(_, ops)| ops.iter().any(|&v| constant(ssa, v))) {
            continue;
        }
        let mut pads: Vec<((BlockId, Vec<ValueId>), BlockId)> = Vec::new();
        for e in &mut edges {
            if !e.1.iter().any(|&v| constant(ssa, v)) {
                continue;
            }
            let pad = match pads.iter().find(|(x, _)| x == e) {
                Some(&(_, b)) => b,
                None => {
                    let b = ssa.region_mut(r).add_block();
                    Build::new(ssa, cx.dialects()).op(&llvm::BrOp { dest: e.0, dest_operands: e.1.clone(), ..Default::default() }, At::End(b));
                    pads.push((e.clone(), b));
                    b
                }
            };
            *e = (pad, Vec::new());
        }
        let mut edges = edges.into_iter();
        let (dest, ops) = edges.next().expect("第 0 条是 default");
        (s.default_destination, s.default_operands) = (dest, ops);
        let (dests, ops): (Vec<BlockId>, Vec<Vec<ValueId>>) = edges.unzip();
        s.case_operand_segments = ctx.dense_array(32, &ops.iter().map(|o| o.len() as i32).collect::<Vec<_>>());
        s.case_destinations = dests;
        s.case_operands = ops.concat();
        Build::new(ssa, cx.dialects()).op(&s, At::Before(sw));
        ssa.op_mut(sw).erase();
    }
}

/// 读浮点常量池（`llvm-float-const-pool` 的 `load (gep @__fp_pool.*[常量])`）：池是只读常量，读可以随处复制
/// （同 LLVM 把常量池的读当可重新物化）。池在中端开头建，GVN / LICM 把各块的读合并、提到入口，
/// libm 的 rem_pio2 一进函数就读出全部 15 个常量；这里按块复制回用到它的块（基址的 adrp 仍留在原处）
fn pool_load(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let ctx = ssa.ctx();
    let Some(addr) = llvm::LoadOp::addr_of(ssa, o) else { return false };
    if crate::analysis::ordered(ssa, o) != Some(false) {
        return false;
    }
    let Some(g) = ssa.value(addr).defining::<llvm::GEPOp>().filter(|g| g.dynamic_indices.is_empty()) else { return false };
    let Some(a) = ssa.value(g.base).defining::<llvm::AddressOfOp>() else { return false };
    matches!(ctx.attr_data(a.global_name), AttrData::SymbolRef(p) if p.len() == 1 && ctx.sym_str(p[0]).starts_with("__fp_pool."))
}

/// `users` 里在块 `blk` 中（直接在块里，不看嵌套 region）的、最靠前的那个
fn first_use_in(ssa: &StaticSingleAssignment<'_>, blk: mlircontext::BlockId, users: impl Iterator<Item = OpId>) -> Option<OpId> {
    let mut best: Option<OpId> = None;
    for o in users {
        if ssa.op(o).parent_block() != Some(blk) {
            continue;
        }
        best = match best {
            Some(b) if ssa.op(b).is_before(o) => Some(b),
            _ => Some(o),
        };
    }
    best
}

impl<E: Executor + Sync> Pass<E> for RematerializeConstants {
    fn name(&self) -> &str {
        "llvm-remat-constants"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            let children = isolated_children(ctx, ssa, op);
            return run_each((exec, cx), self, ssa, children);
        }
        for r in ssa.op(op).regions().to_vec() {
            split_switch_edges(ssa, cx, r);
            let Some(cfg) = Cfg::new(ssa, r) else { continue };
            let lps = loops(&cfg);
            let (inner, parent) = nest(&cfg, &lps);
            // 含 `b` 不含 `home` 的最里层循环：沿嵌套树从 `b` 的最里层循环往外找
            let escape = |b: usize, home: usize| {
                let mut k = inner[b];
                while let Some(i) = k {
                    if !lps[i].contains(home) {
                        return Some(i);
                    }
                    k = parent[i];
                }
                None
            };
            // 要三条以上指令才装得出的整数常量（64 位魔数，mov + 三条 movk）不按块各复制一份，
            // 只在各用处块的最近公共支配者放一份（同 LLVM 物化一次一直用）：ryu format64 里 10^8 / 10^4 的除法魔数在
            // 四个块里各装一次，一次调用走过其中几块，movk 执行数是 LLVM 的 2.1 倍
            // 循环里定义的常量（之后的 pass 就地造的，如 llvm-div-by-constant 在除法处放的魔数）
            // 先挪到入口块首，再按下面的规则复制 / 提到循环外；原来只提定义在循环外的，循环里的每圈重做（kern::json 的
            // `% 44` 魔数 mov + 三条 movk 与 44、0x1000000 在 1677 万圈的环里每圈都装）。只挪没有 operand 的（不挪常量池的读）
            if let Some(&entry) = cfg.blocks.first()
            {
                let in_loop: Vec<OpId> = cfg
                    .blocks
                    .iter()
                    .filter(|&&b| cfg.index(b).is_some_and(|k| inner[k].is_some()))
                    .flat_map(|&b| ssa.block(b).ops().collect::<Vec<_>>())
                    .filter(|&o| cheap(ssa, o) && ssa.op(o).operands().is_empty())
                    .collect();
                for c in in_loop {
                    ssa.op_mut(c).move_to(mlircontext::At::Start(entry));
                }
            }
            let consts: Vec<OpId> = cfg.blocks.iter().flat_map(|&b| ssa.block(b).ops().collect::<Vec<_>>()).filter(|&o| cheap(ssa, o)).collect();
            // 各循环要提出去的常量个数（按常量计，一个常量在一个循环里只算一次）
            let mut hoisted = alloc::vec![0usize; lps.len()];
            for &c in &consts {
                // 小整数（|c| < 4096）多半直接编进用处的立即数（移位量、add / sub / cmp 的 12 位立即数），不占寄存器，不算：
                // itoa 的 u64 循环里 1、2、4、11、19、999 等十来个小常量把 10000 / 5243 / 100 也挤进了循环每圈重做
                if small_int(ssa, c) {
                    continue;
                }
                let Some(home) = ssa.op(c).parent_block().and_then(|b| cfg.index(b)) else { continue };
                let mut seen: Vec<usize> = Vec::new();
                for u in ssa.value(ssa.op(c).results()[0]).uses() {
                    let Some(b) = ssa.op(u.op).parent_block().and_then(|b| cfg.index(b)) else { continue };
                    if let Some(i) = escape(b, home).filter(|i| !seen.contains(i)) {
                        seen.push(i);
                        hoisted[i] += 1;
                    }
                }
            }
            for c in consts {
                // 整数常量在提出太多常量的循环里就地复制
                let stay_in = reg_int(ssa, c);
                let Some(home) = ssa.op(c).parent_block().and_then(|b| cfg.index(b)) else { continue };
                let res = ssa.op(c).results()[0];
                // 每个使用放副本的块：使用所在的块，在不含 home 的循环里时退到循环头的直接支配者
                let mut by_block: IdMap<usize, Vec<(OpId, usize)>> = IdMap::default();
                for u in ssa.value(res).uses() {
                    let Some(mut b) = ssa.op(u.op).parent_block().and_then(|b| cfg.index(b)) else { continue };
                    if !cfg.reachable(b) {
                        continue;
                    }
                    while let Some(i) = escape(b, home) {
                        if stay_in && hoisted[i] > HOIST_LIMIT {
                            break;
                        }
                        let Some(d) = cfg.idom(lps[i].header) else { break };
                        b = d;
                    }
                    if b != home {
                        by_block.entry(b).or_default().push((u.op, u.index as usize));
                    }
                }
                // 保持 by_block 原来的次序（开关关着时产物逐字节不变）
                let mut groups: Vec<(usize, Vec<(OpId, usize)>)> = by_block.into_iter().collect();
                let dear = ssa.op(c).get::<llvm::ConstantOp>().is_some_and(|k| matches!(ctx.attr_data(k.value), AttrData::Int { .. } | AttrData::WideInt { .. })) && !stay_in;
                if dear && groups.len() >= 2 {
                    // 各用处块（与 home 里剩下的用处）的最近公共支配者
                    let left_home = ssa.value(res).uses().len() > groups.iter().map(|g| g.1.len()).sum::<usize>();
                    let mut ncd = groups[0].0;
                    let others: Vec<usize> = groups[1..].iter().map(|g| g.0).chain(left_home.then_some(home)).collect();
                    for y in others {
                        while !cfg.dominates(ncd, y) {
                            let Some(d) = cfg.idom(ncd) else { break };
                            ncd = d;
                        }
                    }
                    if ncd == home {
                        // 原来那份就支配所有用处：不复制
                        groups.clear();
                    } else if cfg.dominates(ncd, groups[0].0) {
                        let all: Vec<(OpId, usize)> = groups.drain(..).flat_map(|g| g.1).collect();
                        groups.push((ncd, all));
                    }
                }
                for (b, uses) in groups {
                    let blk = cfg.blocks[b];
                    let copy = ssa.op_mut(c).clone_op(&mut Mapping::new());
                    // 放在本块里第一个用处前（用处都在更里层的循环里时放块首）：活跃区间从用处才开始
                    let first = first_use_in(ssa, blk, uses.iter().map(|&(o, _)| o));
                    let at = first.or_else(|| ssa.block(blk).first_op()).map_or(At::End(blk), At::Before);
                    ssa.op_mut(copy).insert(at);
                    let nr = ssa.op(copy).results()[0];
                    for (o, i) in uses {
                        ssa.op_mut(o).set_operand(i, nr);
                    }
                }
                if !ssa.value(res).has_uses() {
                    ssa.op_mut(c).erase();
                } else {
                    // 留在本块的：挪到本块里第一个用处前（同 LLVM 在用处旁物化）。sha256 的 64 个轮常量全在函数开头物化、
                    // 活到各自那一轮，展开后一个块里同时活着 89 个值（60 个是常量），寄存器分配大量溢出
                    let blk = cfg.blocks[home];
                    let users: Vec<OpId> = ssa.value(res).uses().iter().map(|u| u.op).collect();
                    if let Some(f) = first_use_in(ssa, blk, users.into_iter()) {
                        if ssa.op(c).is_before(f) && ssa.op(c).next() != Some(f) {
                            ssa.op_mut(c).detach();
                            ssa.op_mut(c).insert(At::Before(f));
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(RematerializeConstants::new()).run((&crate::test_exec(), PassCx::new(&ctx, &ds, &crate::Behaviors::upstream(&ds))), &mut ssa).unwrap();
        ds.print((&crate::test_exec(), &ctx), &ssa, false)
    }

    /// 入口的 7 只在出口块用：搬进出口块；循环体里用的 1 不进循环，退到循环前（入口）不动
    #[test]
    fn per_block_not_into_loops() {
        let src = r#"llvm.func @f(%n: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c7 = llvm.mlir.constant(7 : i64) : i64
  llvm.br ^bb1(%c0 : i64)
^bb1(%i: i64):
  %go = llvm.icmp "ult" %i, %n : i64
  llvm.cond_br %go, ^bb2, ^bb3
^bb2:
  %next = llvm.add %i, %c1 : i64
  llvm.br ^bb1(%next : i64)
^bb3:
  %r = llvm.add %i, %c7 : i64
  llvm.return %r : i64
}
"#;
        let out = run(src);
        let exit = out.split("^bb3:").nth(1).unwrap();
        assert!(exit.contains("constant(7"), "{out}");
        let body = out.split("^bb2:").nth(1).unwrap().split("^bb3:").next().unwrap();
        assert!(!body.contains("constant"), "{out}");
        assert_eq!(out.matches("constant(1 ").count(), 1, "{out}");
    }

    /// 浮点常量池的读在入口（GVN / LICM 提上来的），两个分支各用一个：读复制进各自的分支，入口不再读
    #[test]
    fn pool_loads_per_block() {
        let src = r#"module {
  llvm.mlir.global private constant @__fp_pool.f(dense<[4614253070214989087, 4613303441197561744]> : tensor<2xi64>) : !llvm.array<2 x i64>
  llvm.func @f(%c: i1, %x: f64) -> f64 {
    %p = llvm.mlir.addressof @__fp_pool.f : !llvm.ptr
    %g0 = llvm.getelementptr %p[0] : (!llvm.ptr) -> !llvm.ptr, i8
    %a = llvm.load %g0 : !llvm.ptr -> f64
    %g1 = llvm.getelementptr %p[8] : (!llvm.ptr) -> !llvm.ptr, i8
    %b = llvm.load %g1 : !llvm.ptr -> f64
    llvm.cond_br %c, ^bb1, ^bb2
  ^bb1:
    %r1 = llvm.fmul %x, %a : f64
    llvm.return %r1 : f64
  ^bb2:
    %r2 = llvm.fadd %x, %b : f64
    llvm.return %r2 : f64
  }
}
"#;
        let got = run(src);
        let entry = &got[got.find("llvm.func @f").expect("函数")..got.find("^bb1:").expect("分支")];
        assert!(!entry.contains("llvm.load"), "入口不再读：{got}");
        assert_eq!(got.matches("llvm.load").count(), 2, "{got}");
    }

    /// 循环里用 10 个两条指令以内的常量（超过 HOIST_LIMIT）：就地复制进循环，不全提到循环外（sha256 的轮常量）
    #[test]
    fn many_cheap_constants_stay_in_loop() {
        let src = r#"llvm.func @f(%n: i32, %x: i32) -> i32 {
  %c0 = llvm.mlir.constant(0 : i32) : i32
  %c1 = llvm.mlir.constant(1 : i32) : i32
  %k0 = llvm.mlir.constant(5000 : i32) : i32
  %k1 = llvm.mlir.constant(5001 : i32) : i32
  %k2 = llvm.mlir.constant(5002 : i32) : i32
  %k3 = llvm.mlir.constant(5003 : i32) : i32
  %k4 = llvm.mlir.constant(5004 : i32) : i32
  %k5 = llvm.mlir.constant(5005 : i32) : i32
  %k6 = llvm.mlir.constant(5006 : i32) : i32
  %k7 = llvm.mlir.constant(5007 : i32) : i32
  %k8 = llvm.mlir.constant(5008 : i32) : i32
  %k9 = llvm.mlir.constant(5009 : i32) : i32
  llvm.br ^bb1(%c0, %x : i32, i32)
^bb1(%i: i32, %s: i32):
  %go = llvm.icmp "ult" %i, %n : i32
  llvm.cond_br %go, ^bb2, ^bb3
^bb2:
  %a0 = llvm.add %s, %k0 : i32
  %a1 = llvm.add %a0, %k1 : i32
  %a2 = llvm.add %a1, %k2 : i32
  %a3 = llvm.add %a2, %k3 : i32
  %a4 = llvm.add %a3, %k4 : i32
  %a5 = llvm.add %a4, %k5 : i32
  %a6 = llvm.add %a5, %k6 : i32
  %a7 = llvm.add %a6, %k7 : i32
  %a8 = llvm.add %a7, %k8 : i32
  %a9 = llvm.add %a8, %k9 : i32
  %i1 = llvm.add %i, %c1 : i32
  llvm.br ^bb1(%i1, %a9 : i32, i32)
^bb3:
  llvm.return %s : i32
}
"#;
        let got = run(src);
        let body = &got[got.find("^bb2:").expect("循环体")..got.find("^bb3:").expect("出口")];
        assert!(body.matches("llvm.mlir.constant(500").count() == 10, "{got}");
    }

    /// switch 各路传的常量：带常量的边各拆出一个块，常量落在块里；去向与实参都相同的两路共用一个，不带常量的边不动
    #[test]
    fn switch_edge_constants() {
        let src = r#"llvm.mlir.global internal constant @a(0 : i8) : i8
llvm.mlir.global internal constant @b(0 : i8) : i8
llvm.func @f(%x: i32, %p: !llvm.ptr) -> !llvm.ptr {
  %pa = llvm.mlir.addressof @a : !llvm.ptr
  %pb = llvm.mlir.addressof @b : !llvm.ptr
  %null = llvm.mlir.zero : !llvm.ptr
  llvm.switch %x : i32, ^m(%null : !llvm.ptr) [
    1: ^m(%pa : !llvm.ptr),
    5: ^m(%pb : !llvm.ptr),
    9: ^m(%pa : !llvm.ptr),
    70: ^m(%p : !llvm.ptr)
  ]
^m(%r: !llvm.ptr):
  llvm.return %r : !llvm.ptr
}
"#;
        let got = run(src);
        let entry = &got[got.find("llvm.func @f").expect("f")..got.find("llvm.switch").expect("switch")];
        assert!(!entry.contains("llvm.mlir.addressof") && !entry.contains("llvm.mlir.zero"), "{got}");
        // 三个新块（空指针、@a、@b），各一份常量和一条跳转
        assert_eq!(got.matches("llvm.mlir.addressof").count(), 2, "{got}");
        assert_eq!(got.matches("llvm.br ^").count(), 3, "{got}");
        // 传参数 %p 的那一路不拆：switch 上只剩这一路带实参
        let sw = &got[got.find("llvm.switch").expect("switch")..got.find(']').expect("]")];
        assert_eq!(sw.matches(" : !llvm.ptr)").count(), 1, "{got}");
    }
}
