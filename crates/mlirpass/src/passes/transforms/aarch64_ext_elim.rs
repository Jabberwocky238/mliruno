//! `Aarch64ExtElim`（`aarch64-ext-elim`）：删掉多余的整数扩展。跑在选指令之后、调度之前，只看 aarch64 方言（机器层）。
//!
//! 各 op 的已知位 / 所需位 / 是不是扩展 / 常量值都是行为 [`Bits`](crate::behaviors::Bits)，实现在各 op 上
//! （`behaviors/bits/aarch64.rs`）；这里只用两种分析（[`BitsTable::known`] / [`BitsTable::demanded`]）做决定：
//! - 已知位：源值高位已经是 0 时零扩展是空操作；源值已经是从不多于这些位符号扩展来的时符号扩展是空操作；
//! - 所需位：扩展结果的所有使用者只看低 w 位时，扩展也是多余的；
//! - 扩展套扩展：外层扩展 w 位、内层扩展不少于 w 位时，外层直接读内层的源，内层没人用了就删；
//! - 同一块里物化同一个立即数（值与类型都相同）的，后面的改用前面的那份；
//! - 同一块里同一个比较（同 op、同操作数、同属性，结果有 NZCV）又做一次、中间没有别的写标志的 op 时，后面的改用前面的
//!   标志（选指令给每个使用者重发比较，同 LLVM 的 `cmp; csel; csel`）。
//!
//! 只替换类型相同的值（虚拟寄存器换虚拟寄存器），不碰物理寄存器。

use alloc::vec::Vec;

use mlirformat::dialects::aarch64::{AddImm, Gpr, Lo12, Nzcv};
use mlirformat::{Exec, SsaCfg};
use mlircontext::{BlockId, IdMap, OpId, RegionId, ValueId};

use crate::behaviors::BitsTable;
use crate::{BranchTable, Pass, PassCx, PassError};

/// aarch64 的多余扩展消除
pub struct Aarch64ExtElim {
    exp: Exp,
}

/// 试验开关（验证中，默认关；SPEC 12.18.1：建 pass 时读一次）
struct Exp {
    zrop: bool,
    subscmp: bool,
    subscmpx: bool,
    tstand: bool,
    frameoff: bool,
    prepair: bool,
    csetrt: bool,
    ccmp3: bool,
    ccmp: bool,
    csinc: bool,
    postreb: bool,
    inssplit: bool,
}

impl Exp {
    fn read() -> Self {
        let on = |k: &str| std::env::var_os(k).is_some();
        Self {
            zrop: on("MLIRUNO_EXP_ZROP"),
            subscmp: on("MLIRUNO_EXP_SUBSCMP"),
            subscmpx: on("MLIRUNO_EXP_SUBSCMPX"),
            tstand: on("MLIRUNO_EXP_TSTAND"),
            frameoff: on("MLIRUNO_EXP_FRAMEOFF"),
            prepair: on("MLIRUNO_EXP_PREPAIR"),
            csetrt: on("MLIRUNO_EXP_CSETRT"),
            ccmp3: on("MLIRUNO_EXP_CCMP3"),
            ccmp: on("MLIRUNO_EXP_CCMP"),
            csinc: on("MLIRUNO_EXP_CSINC"),
            postreb: on("MLIRUNO_EXP_POSTREB"),
            inssplit: on("MLIRUNO_EXP_INSSPLIT"),
        }
    }
}

impl Aarch64ExtElim {
    pub fn new() -> Self {
        Self { exp: Exp::read() }
    }
}

impl Pass for Aarch64ExtElim {
    fn name(&self) -> &str {
        "aarch64-ext-elim"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).collect();
        // 各步是 #[inline(never)] 的独立函数：每步只在这里调一次，全内联进 run 时单个函数 97 KB，拖慢 mliruno 自身的 release 编译
        let (table, branches) = (BitsTable::aarch64(), BranchTable::machine());
        for f in funcs {
            let Some(&region) = ssa.op(f).regions().first() else { continue };
            merge_consts(ssa, region, &table);
            // 试验开关（验证中，默认关）
            if self.exp.zrop {
                zero_operands(ssa, region);
            }
            sink_sub_into_cmp(ssa, region, cx.dialects());
            // 试验开关（验证中，默认关）
            if self.exp.subscmp {
                sub_with_cmp(ssa, region, cx.dialects(), self.exp.subscmpx);
            }
            // 试验开关（验证中，默认关）
            if self.exp.tstand {
                tst_and(ssa, region, cx.dialects());
            }
            // 试验开关（验证中，默认关，MLIRUNO_EXP_INSSPLIT）
            if self.exp.inssplit {
                split_ins_chains(ssa, region, cx.dialects());
            }
            post_index(ssa, region, cx.dialects(), self.exp.postreb);
            // 试验开关（验证中，默认关）
            // 帧对象上的整块读写（成块存储、16 字节的读）不经选指令的地址折叠：基址折回 sp_in（FRAMEOFF 的一部分）
            if self.exp.frameoff {
                uniform_entry_args(ssa, region, &branches);
                frame_base_fold(ssa, region, cx.dialects());
            }
            if self.exp.prepair {
                pair_loads(ssa, region, cx.dialects(), cx.ctx());
            }
            merge_flags(ssa, region);
            merge_flags_across(ssa, region);
            cset_add_to_cinc(ssa, region, cx.dialects());
            cset_branch(ssa, region, cx.dialects());
            // 试验开关（验证中，默认关）
            if self.exp.csetrt {
                cset_retest(ssa, region, cx.dialects());
            }
            // 试验开关（验证中，默认关）：多叶子版（验证过后取代下面两叶子的 ccmp_chain）
            if self.exp.ccmp3 {
                ccmp_tree(ssa, region, cx.dialects());
            }
            // 试验开关（验证中，默认关）
            if self.exp.ccmp {
                ccmp_chain(ssa, region, cx.dialects());
            }
            // 试验开关（验证中，默认关）
            if self.exp.csinc {
                csel_inc_to_csinc(ssa, region, cx.dialects());
            }
            // 删一个扩展可能让另一个也能删（链、所需位变小），做到不再变
            for _ in 0..8 {
                if !table.eliminate(ssa, region, &branches, replaceable) {
                    break;
                }
            }
        }
        Ok(())
    }
}

/// 扩展的结果能直接换成源值：都是虚拟寄存器，类型相同，或结果是 `x`、源是 `w`（SPEC 12.20.1：`x` 形式的 op 直接读
/// `w` 值，整个寄存器的高 32 位由已知位 / 所需位保证不影响结果）
fn replaceable(ssa: &SsaCfg<'_>, r: ValueId, src: ValueId) -> bool {
    let (Ok(a), Ok(b)) = (Gpr::try_from(ssa.value(r).ty()), Gpr::try_from(ssa.value(src).ty())) else { return false };
    a.num.is_none() && b.num.is_none() && (a.wide == b.wide || (a.wide && !b.wide))
}

/// 常量 0（`movz #0`，虚拟寄存器）作 operand、而那个位置的 31 号是零寄存器时，直接读零寄存器（入口块里不是第一个的
/// `!aarch64.x<31>` 参数），`movz` 没人用就删：条件选择的两个源、移位寄存器形式的加减与按位运算的两个源、乘加的三个源、
/// 存数的数据（基址那个位置的 31 号是 sp，不换）。skip_to_escape 的 `movz x19, #0` 占着寄存器活全程，只给 csel / subs 用
#[inline(never)]
fn zero_operands(ssa: &mut SsaCfg<'_>, region: RegionId) {
    let blocks = ssa.region(region).blocks().to_vec();
    let Some(&entry) = blocks.first() else { return };
    let x31 = |ssa: &SsaCfg<'_>, v: ValueId| Gpr::try_from(ssa.value(v).ty()).is_ok_and(|g| g.wide && g.num == Some(31));
    let args: Vec<ValueId> = ssa.block(entry).args().to_vec();
    let Some(zr) = args.iter().copied().filter(|&a| x31(ssa, a)).nth(1) else { return };
    // 各 op 里 31 号是零寄存器的 operand 位置
    let slots = |name: &str| -> &'static [usize] {
        match name {
            "aarch64.csel" | "aarch64.csinc" | "aarch64.csinv" | "aarch64.csneg" => &[0, 1],
            "aarch64.add_shift" | "aarch64.sub_shift" | "aarch64.adds_shift" | "aarch64.subs_shift" | "aarch64.and_shift" | "aarch64.ands_shift" | "aarch64.orr_shift" | "aarch64.orn_shift" | "aarch64.eor_shift" | "aarch64.bic_shift" => &[0, 1],
            "aarch64.madd" | "aarch64.msub" => &[0, 1, 2],
            "aarch64.str" | "aarch64.strb" | "aarch64.strh" => &[0],
            _ => &[],
        }
    };
    for b in blocks {
        for o in ssa.block(b).ops().collect::<Vec<_>>() {
            if !ssa.op(o).exists() {
                continue;
            }
            let Some(m) = ssa.op(o).get::<mlirformat::dialects::aarch64::Movz>() else { continue };
            if m.imm16 != 0 || m.rd.num.is_some() {
                continue;
            }
            let v = ssa.op(o).result(0);
            let uses: Vec<(OpId, usize)> = ssa.value(v).uses().iter().map(|u| (u.op, u.index as usize)).collect();
            for (u, i) in uses {
                if slots(ssa.op(u).name()).contains(&i) {
                    ssa.op_mut(u).set_operand(i, zr);
                }
            }
            if !ssa.value(v).has_uses() {
                ssa.op_mut(o).erase();
            }
        }
    }
}

/// op `o` 写 NZCV：结果里有标志，或调用 / 系统调用（标志不跨它们保存）。已删的 op（各窥孔按事先收集的列表扫描，
/// 前面合并时删掉的还在列表里）不写
fn writes_flags(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    if !ssa.op(o).exists() {
        return false;
    }
    let op = ssa.op(o);
    op.results().iter().any(|&r| Nzcv::try_from(ssa.value(r).ty()).is_ok()) || is_call(op.name()) || !op.regions().is_empty()
}

/// 调用 / 系统调用（标志不跨它们保存；也绝不合并：两次一样的调用不是同一个值）
fn is_call(name: &str) -> bool {
    matches!(name, "aarch64.bl" | "aarch64.blr" | "aarch64.invoke" | "aarch64.tail_b" | "aarch64.tail_br" | "aarch64.svc" | "aarch64.hvc" | "aarch64.brk")
}

/// 能合并的只有纯比较（白名单）：只写 NZCV、没有别的结果（cmp / cmn / tst 的数值结果是零寄存器）、无副作用、不读内存。
/// `adds` / `subs` 等有数值结果的也写 NZCV，不当比较合并；调用永远不合并
fn is_compare(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    const COMPARES: [&str; 16] = [
        "aarch64.subs_imm",
        "aarch64.subs_shift",
        "aarch64.subs_ext",
        "aarch64.adds_imm",
        "aarch64.adds_shift",
        "aarch64.adds_ext",
        "aarch64.ands_imm",
        "aarch64.ands_shift",
        "aarch64.fcmp",
        "aarch64.fcmp_zero",
        "aarch64.fcmpe",
        "aarch64.fcmpe_zero",
        "aarch64.ccmp_imm",
        "aarch64.ccmp_reg",
        "aarch64.ccmn_imm",
        "aarch64.ccmn_reg",
    ];
    if !ssa.op(o).exists() {
        return false;
    }
    let op = ssa.op(o);
    COMPARES.contains(&op.name())
        && op.regions().is_empty()
        && op.results().iter().all(|&r| {
            let t = ssa.value(r).ty();
            Nzcv::try_from(t).is_ok() || Gpr::try_from(t).is_ok_and(|g| g.num == Some(31))
        })
}

/// 沿寄存器拷贝（`add x, x, #0`，虚拟寄存器之间）找到原值
fn copy_root(ssa: &SsaCfg<'_>, mut v: ValueId) -> ValueId {
    while let Some(a) = ssa.value(v).defining::<AddImm>()
        && a.imm == Lo12::Imm(0)
        && !a.lsl12
        && Gpr::try_from(ssa.value(a.rn).ty()).is_ok_and(|g| g.num.is_none())
    {
        v = a.rn;
    }
    v
}

/// 逐道插入链（`ins v.b[i], v.b[j]` / `ins v.h[i], v.h[j]`，每一环的结果只给下一环当被插的向量，同一块里）有 8 环以上时
/// 按插入的道分成低半、高半两条从同一个起点出发的链，最后 `ins v.d[1], v'.d[1]` 拼起来：多一条，依赖链从 n 环降到约 n / 2 + 1。
/// 洗牌下降把十几个源的道逐个收进一个向量时整条串成一线（op_struct_aos 每圈 16 道的 `mov v9.b[k]`，每条都等上一条）
#[inline(never)]
fn split_ins_chains(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::UImm;
    use mlirformat::dialects::aarch64::{InsLaneB, InsLaneD, InsLaneH, VLaneD};
    // （被插的向量，源，换的道，取的道，道数）
    fn get(ssa: &SsaCfg<'_>, o: OpId) -> Option<(ValueId, ValueId, u32, u32, u32)> {
        if let Some(x) = ssa.op(o).get::<InsLaneB>() {
            return Some((x.acc, x.rn, x.index.0, x.from.0, 16));
        }
        let x = ssa.op(o).get::<InsLaneH>()?;
        Some((x.acc, x.rn, x.index.0, x.from.0, 8))
    }
    for b in ssa.region(region).blocks().to_vec() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for &end in &ops {
            if !ssa.op(end).exists() {
                continue;
            }
            let Some((_, _, _, _, n)) = get(ssa, end) else { continue };
            let r = ssa.op(end).result(0);
            // 链尾：结果不再被同类插入当被插的向量
            if ssa.value(r).uses().iter().any(|u| get(ssa, u.op).is_some_and(|g| g.0 == r && g.4 == n)) {
                continue;
            }
            let mut chain = alloc::vec![end];
            let mut cur = end;
            while let Some((acc, ..)) = get(ssa, cur)
                && let Some(d) = ssa.value(acc).defining_op()
                && ssa.op(d).parent_block() == Some(b)
                && ssa.value(acc).uses().len() == 1
                && get(ssa, d).is_some_and(|g| g.4 == n)
            {
                chain.push(d);
                cur = d;
            }
            if chain.len() < 8 {
                continue;
            }
            chain.reverse();
            let Some((base, ..)) = get(ssa, chain[0]) else { continue };
            let (lo, hi): (Vec<OpId>, Vec<OpId>) = chain.iter().partition(|&&o| get(ssa, o).is_some_and(|g| g.2 < n / 2));
            if lo.is_empty() || hi.is_empty() {
                continue;
            }
            let mut halves = [base, base];
            for (k, part) in [lo, hi].iter().enumerate() {
                for &o in part {
                    let Some((_, rn, i, j, _)) = get(ssa, o) else { continue };
                    let acc = halves[k];
                    let x = if n == 16 {
                        let rd = ssa.op(o).get::<InsLaneB>().map(|x| x.rd).unwrap_or_default();
                        dialects.create_op(ssa, &InsLaneB { acc, rn, index: UImm::<4>(i), from: UImm::<4>(j), rd, ..Default::default() }, mlirformat::At::Before(end))
                    } else {
                        let rd = ssa.op(o).get::<InsLaneH>().map(|x| x.rd).unwrap_or_default();
                        dialects.create_op(ssa, &InsLaneH { acc, rn, index: UImm::<3>(i), from: UImm::<3>(j), rd, ..Default::default() }, mlirformat::At::Before(end))
                    };
                    halves[k] = ssa.op(x).result(0);
                }
            }
            let m = dialects.create_op(ssa, &InsLaneD { acc: halves[0], rn: halves[1], index: UImm::<1>(1), from: UImm::<1>(1), rd: VLaneD::default(), ..Default::default() }, mlirformat::At::Before(end));
            let mv = ssa.op(m).result(0);
            ssa.value_mut(r).replace_all_uses(mv);
            for &o in chain.iter().rev() {
                ssa.op_mut(o).erase();
            }
        }
    }
}

/// 同一块里 `cmp a, #k`（`subs zr, a, #k`）与 `r = sub a, #k`（同宽、同一移位）：合成 `subs r, a, #k`——标志与原比较一模一样
/// （同一个减法）。比较在前、或减法的结果只在比较之后用时放在比较处；否则放在减法处，要求两者之间不写标志。bsearch 等倒数循环的
/// `sub x8, x3, #4; cmp x3, #4; b.ne`（LLVM 一条 `subs`）
#[inline(never)]
fn sub_with_cmp(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects, subscmpx: bool) {
    use mlirformat::dialects::aarch64::{SubImm, SubsImm};
    for b in ssa.region(region).blocks().to_vec() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for (j, &c) in ops.iter().enumerate() {
            if !ssa.op(c).exists() {
                continue;
            }
            let Some(cmp) = ssa.op(c).get::<SubsImm>() else { continue };
            if cmp.rd.num != Some(31) || ssa.value(ssa.op(c).result(0)).has_uses() {
                continue;
            }
            let same = |ssa: &SsaCfg<'_>, o: OpId| {
                ssa.op(o).get::<SubImm>().is_some_and(|x| x.rn == cmp.rn && x.imm12 == cmp.imm12 && x.lsl12 == cmp.lsl12 && x.rd.num.is_none() && x.rd.wide == cmp.rd.wide)
            };
            // 找同一块里同操作数、同立即数的 `sub`
            let found = ops.iter().enumerate().find_map(|(i, &o)| (o != c && ssa.op(o).exists() && same(ssa, o)).then_some((i, o)));
            let Some((i, s)) = found else {
                // 试验开关（验证中，默认关）：`sub` 在本块唯一的前驱里（循环头算减量、下一块比较：serde_json skip_to_escape 的
                // `sub x17, x3, #8 … cmp x3, #8`），结果只在本块比较之后用时，挪到比较处合成 `subs`
                if !subscmpx {
                    continue;
                }
                let preds: Vec<OpId> = ssa.block(b).preds().iter().map(|u| u.op).collect();
                let [t] = preds[..] else { continue };
                let Some(p) = ssa.op(t).parent_block() else { continue };
                let Some(s) = ssa.block(p).ops().find(|&o| ssa.op(o).exists() && same(ssa, o)) else { continue };
                let sv = ssa.op(s).result(0);
                let late = ssa.value(sv).uses().iter().all(|u| ops.iter().position(|&x| x == u.op).is_some_and(|q| q > j));
                if !late {
                    continue;
                }
                let rd = ssa.op(s).get::<SubImm>().map(|x| x.rd).unwrap_or_default();
                let n = dialects.create_op(ssa, &SubsImm { rn: cmp.rn, rd, imm12: cmp.imm12, lsl12: cmp.lsl12 }, mlirformat::At::Before(c));
                let (v, f) = (ssa.op(n).result(0), ssa.op(n).result(1));
                let cf = ssa.op(c).result(1);
                ssa.value_mut(sv).replace_all_uses(v);
                ssa.value_mut(cf).replace_all_uses(f);
                ssa.op_mut(s).erase();
                ssa.op_mut(c).erase();
                continue;
            };
            // 减法在前：结果只在比较之后用（同块更靠后，或在别的块）时放到比较处（bsearch 的倒数计数只当回边实参用，中间
            // 隔着一串比较 / csel）；否则放在减法处，要求两者之间不写标志
            let late_uses = || {
                let sv = ssa.op(s).result(0);
                ssa.value(sv).uses().iter().all(|u| match ops.iter().position(|&x| x == u.op) {
                    Some(p) => p > j,
                    None => ssa.op(u.op).parent_block() != Some(b),
                })
            };
            let at = if i < j {
                if late_uses() {
                    c
                } else if ops[i + 1..j].iter().any(|&x| writes_flags(ssa, x)) {
                    continue;
                } else {
                    s
                }
            } else {
                c
            };
            let rd = ssa.op(s).get::<SubImm>().map(|x| x.rd).unwrap_or_default();
            let n = dialects.create_op(ssa, &SubsImm { rn: cmp.rn, rd, imm12: cmp.imm12, lsl12: cmp.lsl12 }, mlirformat::At::Before(at));
            let (v, f) = (ssa.op(n).result(0), ssa.op(n).result(1));
            let (sv, cf) = (ssa.op(s).result(0), ssa.op(c).result(1));
            ssa.value_mut(sv).replace_all_uses(v);
            ssa.value_mut(cf).replace_all_uses(f);
            ssa.op_mut(s).erase();
            ssa.op_mut(c).erase();
        }
    }
}

/// `r = and a, #imm` …… `cmp r, #0`（`subs zr, r, #0` 或 `subs zr, r, zr`），标志只给看 Z / N 的条件码（eq / ne / mi / pl /
/// ge / lt / gt / le：V 两边都是 0，C 不同）用：比较换成 `tst a, #imm`（`ands zr, a, #imm`），`and` 没人用了就删。ryu format64
/// 的 128 位变量移位每次都 `cmp x12, xzr`（`x12 = x5 & 64`），三处比较各换一条 `tst`，省掉 `and` 和它占的寄存器
#[inline(never)]
fn tst_and(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64::{AndImm, AndsImm, BCond, Csel, Csinc, Csinv, Csneg, SubsImm, SubsShift};
    let zr = |ssa: &SsaCfg<'_>, v: ValueId| Gpr::try_from(ssa.value(v).ty()).is_ok_and(|g| g.num == Some(31));
    for b in ssa.region(region).blocks().to_vec() {
        for c in ssa.block(b).ops().collect::<Vec<_>>() {
            if !ssa.op(c).exists() {
                continue;
            }
            // （被比较的 r，比较的结果寄存器）
            let (r, rd) = if let Some(x) = ssa.op(c).get::<SubsImm>() {
                if x.imm12 != 0 || x.lsl12 {
                    continue;
                }
                (x.rn, x.rd)
            } else if let Some(x) = ssa.op(c).get::<SubsShift>() {
                if !zr(ssa, x.rm) || x.amount != 0 {
                    continue;
                }
                (x.rn, x.rd)
            } else {
                continue;
            };
            if rd.num != Some(31) || ssa.value(ssa.op(c).result(0)).has_uses() {
                continue;
            }
            let Some(a) = ssa.value(r).defining::<AndImm>() else { continue };
            if a.rd.num.is_some() || a.rd.wide != rd.wide {
                continue;
            }
            let flags = ssa.op(c).result(1);
            let zn = |k: u8| matches!(k, 0 | 1 | 4 | 5 | 10 | 11 | 12 | 13);
            let ok = ssa.value(flags).has_uses()
                && ssa.value(flags).uses().iter().all(|u| {
                    let o = ssa.op(u.op);
                    o.get::<BCond>().is_some_and(|x| zn(x.cond.0))
                        || o.get::<Csel>().is_some_and(|x| zn(x.cond.0))
                        || o.get::<Csinc>().is_some_and(|x| zn(x.cond.0))
                        || o.get::<Csinv>().is_some_and(|x| zn(x.cond.0))
                        || o.get::<Csneg>().is_some_and(|x| zn(x.cond.0))
                });
            if !ok {
                continue;
            }
            let and_op = ssa.value(r).defining_op();
            let n = dialects.create_op(ssa, &AndsImm { rn: a.rn, rd, imm: a.imm }, mlirformat::At::Before(c));
            let f = ssa.op(n).result(1);
            ssa.value_mut(flags).replace_all_uses(f);
            ssa.op_mut(c).erase();
            if let Some(d) = and_op
                && !ssa.value(r).has_uses()
            {
                ssa.op_mut(d).erase();
            }
        }
    }
}

/// `sub r, a, #k`（或 `add`）…… `cmp r, #0`，标志只给看 Z / N 的条件码（eq / ne / mi / pl）用，`r` 在两者之间没人用：
/// 把减法挪到比较跟前合成 `subs r, a, #k`（Z、N 与 `cmp r, #0` 相同，C、V 不同所以只认这几种条件码；中间隔着调用
/// 也行，调用不读写 `r`），同 LLVM 循环计数 `adds; b.ne`
#[inline(never)]
fn sink_sub_into_cmp(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64::{AddsImm, BCond, Csel, Csinc, SubImm, SubsImm};
    for b in ssa.region(region).blocks().to_vec() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for (j, &c) in ops.iter().enumerate() {
            if !ssa.op(c).exists() {
                continue;
            }
            let Some(cmp) = ssa.op(c).get::<SubsImm>() else { continue };
            if cmp.imm12 != 0 || cmp.lsl12 || cmp.rd.num.is_none() || ssa.value(ssa.op(c).result(0)).has_uses() {
                continue;
            }
            let flags = ssa.op(c).result(1);
            let zn = |k: u8| matches!(k, 0 | 1 | 4 | 5);
            let ok = ssa.value(flags).has_uses()
                && ssa.value(flags).uses().iter().all(|u| {
                    let o = ssa.op(u.op);
                    o.get::<BCond>().is_some_and(|x| zn(x.cond.0)) || o.get::<Csel>().is_some_and(|x| zn(x.cond.0)) || o.get::<Csinc>().is_some_and(|x| zn(x.cond.0))
                });
            if !ok {
                continue;
            }
            let r = cmp.rn;
            let Some(d) = ssa.value(r).defining_op() else { continue };
            let Some(i) = ops[..j].iter().position(|&x| x == d) else { continue };
            let (sub, a, k, rd) = if let Some(s) = ssa.op(d).get::<SubImm>() {
                (true, s.rn, s.imm12, s.rd)
            } else if let Some(s) = ssa.op(d).get::<AddImm>() {
                let Lo12::Imm(k) = s.imm else { continue };
                let Ok(k) = u16::try_from(k) else { continue };
                (false, s.rn, k, s.rd)
            } else {
                continue;
            };
            let lsl = ssa.op(d).get::<SubImm>().map(|s| s.lsl12).or(ssa.op(d).get::<AddImm>().map(|s| s.lsl12)).unwrap_or(true);
            if lsl || rd.num.is_some() || k >= 4096 {
                continue;
            }
            // 宽度相同；`r` 在减法和比较之间没人用
            if Gpr::try_from(ssa.value(r).ty()).ok().map(|g| g.wide) != Some(cmp.rd.wide) {
                continue;
            }
            if ops[i + 1..j].iter().any(|&x| ssa.op(x).exists() && ssa.op(x).operands().contains(&r)) {
                continue;
            }
            let n = if sub {
                dialects.create_op(ssa, &SubsImm { rn: a, rd, imm12: k, lsl12: false }, mlirformat::At::Before(c))
            } else {
                dialects.create_op(ssa, &AddsImm { rn: a, rd, imm12: k, lsl12: false }, mlirformat::At::Before(c))
            };
            let (v, f) = (ssa.op(n).result(0), ssa.op(n).result(1));
            ssa.value_mut(r).replace_all_uses(v);
            ssa.value_mut(flags).replace_all_uses(f);
            ssa.op_mut(c).erase();
            ssa.op_mut(d).erase();
        }
    }
}

/// 分配前的后变址（同 LLVM 在寄存器分配之前合成）：`ldr* rt, [a]` / `str* v, [a]` 之后同一块里的 `a' = add a, #k`
/// （`sub` 取 `-k`，`-256 <= k <= 255`），`a` 只给这两条用：合成 `ldr* rt, [a], #k`，回写的 `a'` 由寄存器分配
/// 与 `a` 放同一个寄存器（[`super::machine::MachineOp::tied_defs`]）。只给这两条用，所以中间没有别的读 `a`
#[inline(never)]
fn post_index(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects, rebase: bool) {
    use mlirformat::dialects::aarch64 as a64;
    // 支配树整个函数只算一次（这里只增删块内的 op，不动块和跳转）：原来每次跨块的支配查询都重建支配树（块数平方），
    // rust-analyzer hir-ty 两千块的函数一个就 300 秒
    let dom = RegionDom::new(ssa, region);
    for b in ssa.region(region).blocks().to_vec() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for (i, &o) in ops.iter().enumerate() {
            if !ssa.op(o).exists() {
                continue;
            }
            // （基址, 种类：0 ldr 1 ldrb 2 ldrh 3 str）
            let (base, kind) = if let Some(l) = ssa.op(o).get::<a64::Ldr>() {
                if l.unscaled || l.offset != Lo12::Imm(0) {
                    continue;
                }
                (l.rn, 0)
            } else if let Some(l) = ssa.op(o).get::<a64::Ldrb>() {
                if l.unscaled || l.offset != Lo12::Imm(0) {
                    continue;
                }
                (l.rn, 1)
            } else if let Some(l) = ssa.op(o).get::<a64::Ldrh>() {
                if l.unscaled || l.offset != Lo12::Imm(0) {
                    continue;
                }
                (l.rn, 2)
            } else if let Some(s) = ssa.op(o).get::<a64::Str>() {
                if s.unscaled || s.offset != Lo12::Imm(0) {
                    continue;
                }
                (s.rn, 3)
            } else {
                continue;
            };
            let uses: Vec<OpId> = ssa.value(base).uses().iter().map(|u| u.op).collect();
            if uses.iter().filter(|&&u| u == o).count() != 1 {
                continue;
            }
            // 加在读之后；没有的话，加在读之前也行（同一块，`p' = p + k` 在读之前算好、到读为止没人用——switch_dense 的
            // `add x0, x0, #1; ldrb w1, [x0]`，`p'` 只当回边实参）
            let after = ops[i + 1..].iter().find(|&&x| uses.contains(&x)).copied();
            // 按块当前的顺序看（前几轮删掉的 op 不在了，新插的后变址在里面）：加的结果在本块里只有读之后的 op 用
            let pre = || {
                let cur: Vec<OpId> = ssa.block(b).ops().collect();
                let at = cur.iter().position(|&x| x == o)?;
                let x = cur[..at].iter().rev().copied().find(|x| uses.contains(x) && (ssa.op(*x).is::<AddImm>() || ssa.op(*x).is::<a64::SubImm>()))?;
                let r = ssa.op(x).result(0);
                ssa.value(r).uses().iter().all(|u| cur.iter().position(|&y| y == u.op).is_none_or(|p| p > at)).then_some(x)
            };
            let a = match after {
                Some(a) => a,
                None => {
                    let Some(a) = pre() else { continue };
                    a
                }
            };
            // 除了读和加，基址的别的使用者都支配这次读（同块在前，或在支配它的块里，如循环头的 `cmp p, end`）：它们读的是
            // 旧值，读之后旧值只有加用（同 LLVM 的 `ldrb w, [x0], #1` 配 `cmp x0, x1`）。回写与基址 tied，万一旧值之后还活着
            // 寄存器分配会先拷贝，不会错，只是不划算
            let before = |u: &OpId| dom.op_properly_dominates(ssa, *u, o);
            // 基址加立即数（`add a, #k` / `sub a, #k`，虚拟的结果）：返回 k
            let imm_of = |u: OpId| -> Option<i64> {
                if let Some(x) = ssa.op(u).get::<AddImm>() {
                    match (x.rn == base, x.imm, x.lsl12, x.rd.num) {
                        (true, Lo12::Imm(k), false, None) => Some(k),
                        _ => None,
                    }
                } else if let Some(x) = ssa.op(u).get::<a64::SubImm>() {
                    (x.rn == base && !x.lsl12 && x.rd.num.is_none()).then(|| -i64::from(x.imm12))
                } else {
                    None
                }
            };
            // 试验开关（验证中，默认关）：读之后另有的基址加立即数（sort 分区循环回边传的"上一位置" `p + 8`，跟在
            // `str [p]; p' = p + 16` 后面）改成在回写的 `p'` 上加差值，不挡后变址（|k2| ≤ 3800、|k| ≤ 256，差值放得进 12 位）
            let later: Vec<OpId> = if rebase {
                uses.iter().copied().filter(|u| *u != o && *u != a && !before(u) && dom.op_properly_dominates(ssa, o, *u) && imm_of(*u).is_some_and(|k2| k2.abs() <= 3800)).collect()
            } else {
                Vec::new()
            };
            let ok = uses.iter().all(|u| *u == o || *u == a || before(u) || later.contains(u));
            if !ok || uses.iter().filter(|&&u| u == a).count() != 1 {
                continue;
            }
            let k = if let Some(x) = ssa.op(a).get::<AddImm>() {
                match (x.rn == base, x.imm, x.lsl12, x.rd.num) {
                    (true, Lo12::Imm(k), false, None) => Some((k, x.rd)),
                    _ => None,
                }
            } else if let Some(x) = ssa.op(a).get::<a64::SubImm>() {
                (x.rn == base && !x.lsl12 && x.rd.num.is_none()).then(|| (-i64::from(x.imm12), x.rd))
            } else {
                None
            };
            let Some((k, wb)) = k else { continue };
            // 基址是虚拟的通用寄存器（不是 sp / 固定寄存器）
            if !(-256..=255).contains(&k) || Gpr::try_from(ssa.value(base).ty()).ok().is_none_or(|g| g.num.is_some() || !g.wide) {
                continue;
            }
            let upd = ssa.op(a).result(0);
            let p = match kind {
                0 => {
                    let l = ssa.op(o).get::<a64::Ldr>().unwrap_or_default();
                    dialects.create_op(ssa, &a64::LdrPost { rt: l.rt, rn: base, wb, offset: k }, mlirformat::At::Before(o))
                }
                1 => {
                    let l = ssa.op(o).get::<a64::Ldrb>().unwrap_or_default();
                    dialects.create_op(ssa, &a64::LdrbPost { rt: l.rt, rn: base, wb, offset: k }, mlirformat::At::Before(o))
                }
                2 => {
                    let l = ssa.op(o).get::<a64::Ldrh>().unwrap_or_default();
                    dialects.create_op(ssa, &a64::LdrhPost { rt: l.rt, rn: base, wb, offset: k }, mlirformat::At::Before(o))
                }
                _ => {
                    let s = ssa.op(o).get::<a64::Str>().unwrap_or_default();
                    dialects.create_op(ssa, &a64::StrPost { data: s.data, kind: s.kind, rn: base, wb, offset: k }, mlirformat::At::Before(o))
                }
            };
            // 取数：结果依次是读出的值、回写的基址；存数只有回写的基址
            let news: Vec<ValueId> = ssa.op(p).results().to_vec();
            let olds: Vec<ValueId> = ssa.op(o).results().iter().copied().chain(core::iter::once(upd)).collect();
            if news.len() != olds.len() {
                ssa.op_mut(p).erase();
                continue;
            }
            let wb_new = news.last().copied();
            for (x, y) in olds.into_iter().zip(news) {
                ssa.value_mut(x).replace_all_uses(y);
            }
            ssa.op_mut(o).erase();
            ssa.op_mut(a).erase();
            // 读之后的基址加立即数改到回写值上：`a + k2` = `a' + (k2 - k)`
            if let Some(wbv) = wb_new {
                for u in later {
                    let k2 = if let Some(x) = ssa.op(u).get::<AddImm>() {
                        match x.imm { Lo12::Imm(v) => v, _ => continue }
                    } else if let Some(x) = ssa.op(u).get::<a64::SubImm>() {
                        -i64::from(x.imm12)
                    } else {
                        continue;
                    };
                    let d = k2 - k;
                    let rd = Gpr { wide: true, num: None };
                    let n = if d >= 0 {
                        dialects.create_op(ssa, &AddImm { rn: wbv, rd, imm: Lo12::Imm(d), lsl12: false }, mlirformat::At::Before(u))
                    } else {
                        dialects.create_op(ssa, &a64::SubImm { rn: wbv, rd, imm12: (-d) as u16, lsl12: false }, mlirformat::At::Before(u))
                    };
                    let (old, new) = (ssa.op(u).result(0), ssa.op(n).result(0));
                    ssa.value_mut(old).replace_all_uses(new);
                    ssa.op_mut(u).erase();
                }
            }
        }
    }
}

/// 一个平坦 region 的块支配关系，支配树只建一次（[`super::block_dominance::BlockDominance`] 每次查询都重建）
struct RegionDom {
    index: IdMap<BlockId, usize>,
    tree: moremath::DomTree,
}

impl RegionDom {
    fn new(ssa: &SsaCfg<'_>, region: RegionId) -> Self {
        let blocks = ssa.region(region).blocks().to_vec();
        let index: IdMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        let succs: Vec<Vec<usize>> = blocks
            .iter()
            .map(|&x| ssa.block(x).ops().last().map(|t| ssa.op(t).successors().iter().filter_map(|s| index.get(s).copied()).collect()).unwrap_or_default())
            .collect();
        let tree = moremath::DomTree::new(&succs[..], 0);
        Self { index, tree }
    }

    /// op `a` 严格支配 op `b`（`b` 在嵌套 region 里时先提到本 region 的祖先 op）
    fn op_properly_dominates(&self, ssa: &SsaCfg<'_>, a: OpId, b: OpId) -> bool {
        if a == b {
            return false;
        }
        let Some(ia) = ssa.op(a).parent_block().and_then(|x| self.index.get(&x).copied()) else { return false };
        let Some(b2) = core::iter::once(b).chain(ssa.op(b).ancestors()).find(|&o| ssa.op(o).parent_block().is_some_and(|x| self.index.contains_key(&x))) else {
            return false;
        };
        if b2 == a {
            return true;
        }
        let Some(x) = ssa.op(b2).parent_block().and_then(|x| self.index.get(&x).copied()) else { return false };
        if x == ia {
            return ssa.op(a).is_before(b2);
        }
        self.tree.strictly_dominates(ia, x)
    }
}

/// 分配前把同一块里两条相邻偏移的读（同宽的 `ldr w` / `ldr x`，同一基址，或基址是它经 `add x, y, #0` 的拷贝）合成一条
/// `ldp`，放在前一条的位置：两条之间不能有写内存、有序或访存不明的 op。分配后的 `pair_ldst` 只配紧挨着的两条，调度把
/// 读拉开、中间的寄存器又被占用后就配不上了（sha1 process 读消息块 16 条 `ldr w`，LLVM 是 8 条 `ldp w`，它分配前就让
/// 相邻的读成簇）
/// 每条入边都传同一个值、且那个值定义在入口块（支配全函数）的块参数：使用改读那个值（帧对象的地址经块参数传进循环时，
/// 循环里的读写才认得出基址是 `sub v, sp_in, #off`，见 [`frame_base_fold`]；kern::map 的 HashMap 槽）。参数本身留着、没人用
#[inline(never)]
fn uniform_entry_args(ssa: &mut SsaCfg<'_>, region: RegionId, branches: &BranchTable) {
    let blocks = ssa.region(region).blocks().to_vec();
    let Some(&entry) = blocks.first() else { return };
    let mut in_entry: Vec<ValueId> = ssa.block(entry).args().to_vec();
    for o in ssa.block(entry).ops() {
        in_entry.extend(ssa.op(o).results().iter().copied());
    }
    for &b in &blocks[1..] {
        let args = ssa.block(b).args().to_vec();
        if args.is_empty() {
            continue;
        }
        // 各入边传给本块的实参
        let mut incoming: Vec<Vec<ValueId>> = Vec::new();
        let mut ok = true;
        let preds: Vec<OpId> = ssa.block(b).preds().iter().map(|u| u.op).collect();
        for t in preds {
            let succs = ssa.op(t).successors().to_vec();
            for (i, &s) in succs.iter().enumerate() {
                if s != b {
                    continue;
                }
                match branches.operands(ssa, t, i) {
                    Some(vs) if vs.len() == args.len() => incoming.push(vs),
                    _ => ok = false,
                }
            }
        }
        if !ok || incoming.is_empty() {
            continue;
        }
        for (k, &a) in args.iter().enumerate() {
            let mut vals = incoming.iter().map(|vs| vs[k]).filter(|&v| v != a);
            let Some(x) = vals.next() else { continue };
            if vals.all(|v| v == x) && in_entry.contains(&x) && ssa.value(a).ty_id() == ssa.value(x).ty_id() {
                ssa.value_mut(a).replace_all_uses(x);
            }
        }
    }
}

/// `ldr` / `str` 的基址是帧对象 `sub v, sp_in, #off`（或 `add v, sp_in, #k`）、合起来的偏移放得进时直接以 `sp_in` 为基址
/// （同 LLVM 的 frame index + 常量偏移）。选指令的 FRAMEOFF 只管经 `address` 的读写；成块存储（HashMap 初始化的 4 条 `str`）、
/// 16 字节的读等直接以帧对象为基址，留下 `sub xN, x29, #0x48; ldr / ldp [xN]`（kern::map）。分配后的配对再把相邻的配成
/// `ldp` / `stp [x29, …]`；这里不出 `sp` 基址的 `ldp`（分配器只认 `ldr` / `str` 那样用 `sp`）
#[inline(never)]
fn frame_base_fold(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64::{DataKind, DataReg, FpSize, Ldr, Str, SubImm};
    let bytes = |k: DataKind| -> i64 {
        match k {
            DataKind::W => 4,
            DataKind::X => 8,
            DataKind::Fp(FpSize::B) => 1,
            DataKind::Fp(FpSize::H) => 2,
            DataKind::Fp(FpSize::S) => 4,
            DataKind::Fp(FpSize::D) => 8,
            DataKind::Fp(FpSize::Q) => 16,
        }
    };
    let kind_of = |r: DataReg| match r {
        DataReg::Gpr(g) => if g.wide { DataKind::X } else { DataKind::W },
        DataReg::Fpr(f) => DataKind::Fp(f.size),
    };
    let fits = |t: i64, sz: i64| (t >= 0 && t % sz == 0 && t / sz < 4096) || (-256..256).contains(&t);
    // 帧对象：（sp_in，相对它的偏移）
    let frame = |ssa: &SsaCfg<'_>, v: ValueId| -> Option<(ValueId, i64)> {
        let is_sp = |x: ValueId| Gpr::try_from(ssa.value(x).ty()).is_ok_and(|g| g.num == Some(31));
        if let Some(s) = ssa.value(v).defining::<SubImm>()
            && !s.lsl12 && s.rd.num.is_none() && is_sp(s.rn)
        {
            return Some((s.rn, -i64::from(s.imm12)));
        }
        let a = ssa.value(v).defining::<AddImm>()?;
        let Lo12::Imm(k) = a.imm else { return None };
        (!a.lsl12 && a.rd.num.is_none() && is_sp(a.rn)).then_some((a.rn, k))
    };
    for b in ssa.region(region).blocks().to_vec() {
        for o in ssa.block(b).ops().collect::<Vec<_>>() {
            if let Some(l) = ssa.op(o).get::<Ldr>()
                && let Lo12::Imm(k) = l.offset
                && let Some((sp, d)) = frame(ssa, l.rn)
                && fits(d + k, bytes(kind_of(l.rt)))
            {
                let n = dialects.create_op(ssa, &Ldr { rn: sp, offset: Lo12::Imm(d + k), ..l }, mlirformat::At::Before(o));
                let (old, new) = (ssa.op(o).result(0), ssa.op(n).result(0));
                ssa.value_mut(old).replace_all_uses(new);
                ssa.op_mut(o).erase();
            } else if let Some(s) = ssa.op(o).get::<Str>()
                && let Lo12::Imm(k) = s.offset
                && let Some((sp, d)) = frame(ssa, s.rn)
                && fits(d + k, bytes(s.kind))
            {
                dialects.create_op(ssa, &Str { rn: sp, offset: Lo12::Imm(d + k), ..s }, mlirformat::At::Before(o));
                ssa.op_mut(o).erase();
            }
        }
    }
}

#[inline(never)]
fn pair_loads(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects, ctx: &mlircontext::Context) {
    use mlirformat::dialects::aarch64 as a64;
    use mlirformat::AccessKind;
    // 往后最多看这么多条找另一半
    const WINDOW: usize = 64;
    let root = |ssa: &SsaCfg<'_>, mut v: ValueId| {
        while let Some(a) = ssa.value(v).defining::<AddImm>().filter(|a| a.imm == Lo12::Imm(0) && !a.lsl12) {
            v = a.rn;
        }
        v
    };
    // 能配的读：（基址的根，偏移，宽，虚拟寄存器的读）
    let cand = |ssa: &SsaCfg<'_>, o: OpId| -> Option<(ValueId, i64, bool)> {
        let l = ssa.op(o).get::<a64::Ldr>()?;
        let (a64::DataReg::Gpr(g), Lo12::Imm(k)) = (l.rt, l.offset) else { return None };
        // 基址是 `sp`（帧槽的读，自身或经拷贝）的不配：分配器只认 `ldr` 那样用 `sp`。入参（物理的 x0..x7 经拷贝）照配
        let base = root(ssa, l.rn);
        let is_sp = |v: ValueId| Gpr::try_from(ssa.value(v).ty()).is_ok_and(|b| b.num == Some(31));
        (!l.unscaled && g.num.is_none() && !is_sp(base) && !is_sp(l.rn)).then_some((base, k, g.wide))
    };
    let barrier = |ssa: &SsaCfg<'_>, o: OpId| match dialects.mem_access(ctx, ssa, o) {
        Some(acc) => acc.iter().any(|a| a.ordered || a.kind != AccessKind::Read),
        None => true,
    };
    for b in ssa.region(region).blocks().to_vec() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        let mut used = alloc::vec![false; ops.len()];
        for i in 0..ops.len() {
            if used[i] {
                continue;
            }
            let Some((base, k1, wide)) = cand(ssa, ops[i]) else { continue };
            let sz: i64 = if wide { 8 } else { 4 };
            let mut found = None;
            for j in i + 1..ops.len().min(i + 1 + WINDOW) {
                // 已配过的（删掉了）都是读，不挡
                if used[j] {
                    continue;
                }
                if let Some((b2, k2, w2)) = cand(ssa, ops[j])
                    && b2 == base && w2 == wide && (k2 == k1 + sz || k1 == k2 + sz)
                {
                    found = Some((j, k2));
                    break;
                }
                if barrier(ssa, ops[j]) {
                    break;
                }
            }
            let Some((j, k2)) = found else { continue };
            let k = k1.min(k2);
            if k % sz != 0 || !(-64 * sz..=63 * sz).contains(&k) {
                continue;
            }
            let (o1, o2) = (ops[i], ops[j]);
            let rn = ssa.op(o1).get::<a64::Ldr>().map(|l| l.rn).unwrap_or_default();
            let g = Gpr { wide, num: None };
            let p = dialects.create_op(ssa, &a64::Ldp { rn, rt: g, rt2: g, offset: k }, mlirformat::At::Before(o1));
            let (lo, hi) = if k1 < k2 { (o1, o2) } else { (o2, o1) };
            let (r0, r1) = (ssa.op(p).result(0), ssa.op(p).result(1));
            let (a, c) = (ssa.op(lo).result(0), ssa.op(hi).result(0));
            ssa.value_mut(a).replace_all_uses(r0);
            ssa.value_mut(c).replace_all_uses(r1);
            ssa.op_mut(o1).erase();
            ssa.op_mut(o2).erase();
            used[i] = true;
            used[j] = true;
        }
    }
}

/// 比较 `o` 与前面的 `p` 一样（同名、同属性、操作数同值），`o` 的数值结果（`cmp` 即 `subs zr, …` 丢弃的差）没人用
fn same_compare(ssa: &SsaCfg<'_>, p: OpId, o: OpId) -> bool {
    ssa.op(p).name() == ssa.op(o).name()
        && ssa.op(p).operands().len() == ssa.op(o).operands().len()
        && ssa.op(p).operands().iter().zip(ssa.op(o).operands()).all(|(&x, &y)| copy_root(ssa, x) == copy_root(ssa, y))
        && ssa.op(o).regions().is_empty()
        && { let (x, y) = (ssa.op(p).data(), ssa.op(o).data()); x.same_attrs(y) && x.result_types() == y.result_types() }
        && ssa.op(o).results().iter().all(|&r| !ssa.value(r).has_uses() || Gpr::try_from(ssa.value(r).ty()).map_or(true, |g| g.num.is_none()))
}

/// `o` 写的 NZCV
fn flags_of(ssa: &SsaCfg<'_>, o: OpId) -> Option<ValueId> {
    ssa.op(o).results().iter().copied().find(|&r| Nzcv::try_from(ssa.value(r).ty()).is_ok())
}

/// 同一块里两次一样的比较 `c1` …… `c2`，中间隔着别的比较组（比较和读它标志的 op）：把中间的组（连同块内排在 `c2`
/// 最后一个读者之前、用到它们结果的纯运算）挪到 `c2` 最后一个读者之后，`c2` 的读者改读 `c1` 的标志、删掉 `c2`
/// （同 LLVM 把读同一个标志的 op 排在一起；调度保持 NZCV 的先后，不会再排回去）。u128 按变量移位要测 `s & 64`、给几个
/// `csel` 用（ryu format64）
#[inline(never)]
fn merge_flags_across(ssa: &mut SsaCfg<'_>, region: RegionId) {
    for b in ssa.region(region).blocks().to_vec() {
        'again: loop {
            let ops: Vec<OpId> = ssa.block(b).ops().collect();
            let pos = |o: OpId| ops.iter().position(|&x| x == o);
            for j in 0..ops.len() {
                let c2 = ops[j];
                if !is_compare(ssa, c2) {
                    continue;
                }
                let Some(f2) = flags_of(ssa, c2) else { continue };
                // 往前找一样的比较；中间有调用 / region 一类的写标志 op 就停
                let Some(i) = (0..j).rev().take_while(|&k| !writes_flags(ssa, ops[k]) || is_compare(ssa, ops[k])).find(|&k| is_compare(ssa, ops[k]) && same_compare(ssa, ops[k], c2)) else { continue };
                if (i + 1..j).all(|k| !writes_flags(ssa, ops[k])) {
                    continue; // 相邻的由 merge_flags 合并
                }
                let c1 = ops[i];
                let Some(f1) = flags_of(ssa, c1) else { continue };
                let readers: Vec<OpId> = ssa.value(f2).uses().iter().map(|u| u.op).collect();
                let Some(rp) = readers.iter().map(|&r| pos(r)).collect::<Option<Vec<usize>>>() else { continue };
                let Some(&last) = rp.iter().max() else { continue };
                // 读者里有终结符（`b.cond`）：后面挪不进去
                if last + 1 >= ops.len() {
                    continue;
                }
                // `c1` 的读者都在中间第一个写标志的 op 之前
                let first_w = (i + 1..j).find(|&k| writes_flags(ssa, ops[k])).unwrap_or(j);
                if ssa.value(f1).uses().iter().any(|u| pos(u.op).is_none_or(|p| p > first_w)) {
                    continue;
                }
                // 要挪的：中间写标志的 op、它们的标志读者、块内 `last` 之前用到这些结果的 op（闭包）
                let mut mv: Vec<bool> = vec![false; ops.len()];
                for k in i + 1..j {
                    if writes_flags(ssa, ops[k]) {
                        mv[k] = true;
                    }
                }
                let mut changed = true;
                while changed {
                    changed = false;
                    for k in i + 1..=last {
                        if mv[k] || k == j {
                            continue;
                        }
                        let uses_moved = ssa.op(ops[k]).operands().iter().any(|&v| ssa.value(v).defining_op().and_then(pos).is_some_and(|d| mv[d]));
                        if uses_moved {
                            mv[k] = true;
                            changed = true;
                        }
                    }
                }
                // 挪的 op 都是有结果的纯运算（不读写内存、不是调用 / 跳转），里面没有 `c2` 和它的读者
                let ok = (i + 1..=last).filter(|&k| mv[k]).all(|k| {
                    let op = ssa.op(ops[k]);
                    let n = op.name();
                    !op.results().is_empty() && op.regions().is_empty() && !is_call(n) && !n.starts_with("aarch64.ld") && !n.starts_with("aarch64.st") && !n.starts_with("aarch64.ca") && !n.starts_with("aarch64.sw") && !readers.contains(&ops[k])
                });
                if !ok {
                    continue;
                }
                let mut after = ops[last];
                for k in i + 1..=last {
                    if mv[k] {
                        ssa.op_mut(ops[k]).move_to(mlirformat::At::After(after));
                        after = ops[k];
                    }
                }
                ssa.value_mut(f2).replace_all_uses(f1);
                ssa.op_mut(c2).erase();
                continue 'again;
            }
            break;
        }
    }
}

/// `c = cset cond`（`csinc c, zr, zr, !cond`）只给同一块里一条 `add r, x, c`（不移位）用：合成 `cinc r, x, cond`
/// （`csinc r, x, x, !cond`，同 LLVM；按比较推进下标，如快排的分区）。新的放在 `cset` 处（标志在那里一定有效），要求
/// `x` 在那之前已经有了；否则放在 `add` 处，要求两者之间没有写标志的 op
/// `c = cset`（`csinc c, zr, zr, k`：k 成立时 0）给 `cbz` / `cbnz` 用：改成 `b.cond`（`cbz` 取 k，`cbnz` 取 !k），
/// 同 LLVM 的 `cmp; b.hs`。只在比较与分支同块、中间不写标志时（直接读原标志）；`cset` 没人用了就删。分支前重算比较
/// 不划算（`cset; cbz` 换成 `cmp; b.cond` 一样多，比较的操作数还要活得更久；展开的循环里同一个 `cset` 给八处入口
/// 用时反而每处多一条）
#[inline(never)]
fn cset_branch(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64::{BCond, Cbnz, Cbz, Cond, Csinc};
    let zr = |ssa: &SsaCfg<'_>, v: ValueId| Gpr::try_from(ssa.value(v).ty()).is_ok_and(|g| g.num == Some(31));
    for b in ssa.region(region).blocks().to_vec() {
        let Some(t) = ssa.block(b).ops().last() else { continue };
        // `attrs`：可丢弃属性（分支权重）原样带到新分支
        let (rt, dest, dest_args, fall, fall_args, attrs, on_zero) = if let Some(c) = ssa.op(t).get::<Cbz>() {
            (c.rt, c.dest, c.dest_args, c.fall, c.fall_args, c.attrs, true)
        } else if let Some(c) = ssa.op(t).get::<Cbnz>() {
            (c.rt, c.dest, c.dest_args, c.fall, c.fall_args, c.attrs, false)
        } else {
            continue;
        };
        let Some(s) = ssa.value(rt).defining::<Csinc>() else { continue };
        if !zr(ssa, s.rn) || !zr(ssa, s.rm) || s.rd.num.is_some() {
            continue;
        }
        let Some(cmp) = ssa.value(s.flags).defining_op() else { continue };
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        let flags = match ops.iter().position(|&o| o == cmp) {
            Some(i) if ops[i + 1..ops.len() - 1].iter().all(|&o| !writes_flags(ssa, o)) => s.flags,
            _ => continue,
        };
        let cond = if on_zero { s.cond.0 } else { s.cond.0 ^ 1 };
        dialects.create_op(ssa, &BCond { flags, cond: Cond(cond), dest, dest_args, fall, fall_args, attrs }, mlirformat::At::Before(t));
        ssa.op_mut(t).erase();
        if !ssa.value(rt).has_uses()
            && let Some(d) = ssa.value(rt).defining_op()
        {
            ssa.op_mut(d).erase();
        }
    }
}

/// `r = cset cc`（`csinc r, zr, zr, !cc`）之后同一块里又 `cmp r, #0`（`subs zr, r, #0` / `subs zr, r, zr`），中间没有写标志的
/// op，比较的标志只给同块里看 eq / ne 的条件选择、条件跳转用：它们改用 `cset` 读的那份标志（ne → cc，eq → !cc），比较删掉；
/// `r` 没人用了 `cset` 也删。b64 internal_decode 分块循环开头的 `cmp x7, #0; cset x6, ne; cmp x6, xzr; csel … ne` ×4、ryu
/// format64 入口的 `cset; cmp x0, xzr; csel`（同 LLVM 直接用原来的标志）
#[inline(never)]
fn cset_retest(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64::{BCond, Cond, Csel, Csinc, Csinv, Csneg, SubsImm, SubsShift};
    let zr = |ssa: &SsaCfg<'_>, v: ValueId| Gpr::try_from(ssa.value(v).ty()).is_ok_and(|g| g.num == Some(31));
    for b in ssa.region(region).blocks().to_vec() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for (j, &c) in ops.iter().enumerate() {
            if !ssa.op(c).exists() {
                continue;
            }
            let (r, rd) = if let Some(x) = ssa.op(c).get::<SubsImm>() {
                if x.imm12 != 0 || x.lsl12 {
                    continue;
                }
                (x.rn, x.rd)
            } else if let Some(x) = ssa.op(c).get::<SubsShift>() {
                if !zr(ssa, x.rm) || x.amount != 0 {
                    continue;
                }
                (x.rn, x.rd)
            } else {
                continue;
            };
            if rd.num != Some(31) || ssa.value(ssa.op(c).result(0)).has_uses() {
                continue;
            }
            let Some(s) = ssa.value(r).defining::<Csinc>() else { continue };
            if !zr(ssa, s.rn) || !zr(ssa, s.rm) || s.rd.num.is_some() {
                continue;
            }
            let Some(d) = ssa.value(r).defining_op() else { continue };
            let Some(i) = ops[..j].iter().position(|&x| x == d) else { continue };
            if ops[i + 1..j].iter().any(|&x| writes_flags(ssa, x)) {
                continue;
            }
            let flags = ssa.op(c).result(1);
            let users: Vec<OpId> = ssa.value(flags).uses().iter().map(|u| u.op).collect();
            let cond_of = |o: OpId| -> Option<u8> {
                let op = ssa.op(o);
                op.get::<BCond>().map(|x| x.cond.0)
                    .or_else(|| op.get::<Csel>().map(|x| x.cond.0))
                    .or_else(|| op.get::<Csinc>().map(|x| x.cond.0))
                    .or_else(|| op.get::<Csinv>().map(|x| x.cond.0))
                    .or_else(|| op.get::<Csneg>().map(|x| x.cond.0))
            };
            if users.is_empty() || !users.iter().all(|&u| ssa.op(u).parent_block() == Some(b) && cond_of(u).is_some_and(|k| k <= 1)) {
                continue;
            }
            let f = s.flags;
            // r != 0 ⇔ cc（= !s.cond）
            let map = |k: u8| Cond(if k == 1 { s.cond.0 ^ 1 } else { s.cond.0 });
            for u in users {
                let op = ssa.op(u);
                let n = if let Some(x) = op.get::<BCond>() {
                    let cond = map(x.cond.0);
                    dialects.create_op(ssa, &BCond { flags: f, cond, ..x }, mlirformat::At::Before(u))
                } else if let Some(x) = op.get::<Csel>() {
                    let cond = map(x.cond.0);
                    dialects.create_op(ssa, &Csel { flags: f, cond, ..x }, mlirformat::At::Before(u))
                } else if let Some(x) = op.get::<Csinc>() {
                    let cond = map(x.cond.0);
                    dialects.create_op(ssa, &Csinc { flags: f, cond, ..x }, mlirformat::At::Before(u))
                } else if let Some(x) = op.get::<Csinv>() {
                    let cond = map(x.cond.0);
                    dialects.create_op(ssa, &Csinv { flags: f, cond, ..x }, mlirformat::At::Before(u))
                } else if let Some(x) = op.get::<Csneg>() {
                    let cond = map(x.cond.0);
                    dialects.create_op(ssa, &Csneg { flags: f, cond, ..x }, mlirformat::At::Before(u))
                } else {
                    continue;
                };
                let olds: Vec<ValueId> = ssa.op(u).results().to_vec();
                let news: Vec<ValueId> = ssa.op(n).results().to_vec();
                for (x, y) in olds.into_iter().zip(news) {
                    ssa.value_mut(x).replace_all_uses(y);
                }
                ssa.op_mut(u).erase();
            }
            ssa.op_mut(c).erase();
            if !ssa.value(r).has_uses() {
                ssa.op_mut(d).erase();
            }
        }
    }
}

/// `csel r, x, y, c` 其中 `y = x + 1`（`add y, x, #1`，只给这里用）：`csinc r, x, x, c`（成立取 x，否则 x + 1）；
/// 反过来 `x = y + 1` 时 `csinc r, y, y, !c`（同 LLVM 的 `cinc`，fcmp 里 `if x > m {..} else { s += 1 }`）
#[inline(never)]
fn csel_inc_to_csinc(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64::{Cond, Csel, Csinc};
    // `v` 是只给 `user` 用的 `add v, base, #1`：base
    let inc = |ssa: &SsaCfg<'_>, v: ValueId, user: OpId| -> Option<ValueId> {
        let a = ssa.value(v).defining::<AddImm>()?;
        let [u] = ssa.value(v).uses() else { return None };
        (u.op == user && a.imm == Lo12::Imm(1) && !a.lsl12 && a.rd.num.is_none()).then_some(a.rn)
    };
    for b in ssa.region(region).blocks().to_vec() {
        for o in ssa.block(b).ops().collect::<Vec<_>>() {
            if !ssa.op(o).exists() {
                continue;
            }
            let Some(s) = ssa.op(o).get::<Csel>() else { continue };
            if s.rd.num.is_some() {
                continue;
            }
            let (x, cond, add) = if inc(ssa, s.rm, o) == Some(s.rn) {
                (s.rn, s.cond.0, s.rm)
            } else if inc(ssa, s.rn, o) == Some(s.rm) {
                (s.rm, s.cond.0 ^ 1, s.rn)
            } else {
                continue;
            };
            let n = dialects.create_op(ssa, &Csinc { rn: x, rm: x, flags: s.flags, rd: s.rd, cond: Cond(cond), ..Default::default() }, mlirformat::At::Before(o));
            let (old, new) = (ssa.op(o).result(0), ssa.op(n).result(0));
            ssa.value_mut(old).replace_all_uses(new);
            ssa.op_mut(o).erase();
            if let Some(d) = ssa.value(add).defining_op()
                && !ssa.value(add).has_uses()
            {
                ssa.op_mut(d).erase();
            }
        }
    }
}

#[inline(never)]
fn cset_add_to_cinc(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64::{AddShift, Csinc};
    let zr = |ssa: &SsaCfg<'_>, v: ValueId| Gpr::try_from(ssa.value(v).ty()).is_ok_and(|g| g.num == Some(31));
    for b in ssa.region(region).blocks().to_vec() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        let pos = |o: OpId| ops.iter().position(|&x| x == o);
        for (i, &c) in ops.iter().enumerate() {
            if !ssa.op(c).exists() {
                continue;
            }
            let Some(s) = ssa.op(c).get::<Csinc>() else { continue };
            if !zr(ssa, s.rn) || !zr(ssa, s.rm) || s.rd.num.is_some() {
                continue;
            }
            let v = ssa.op(c).result(0);
            let [u] = ssa.value(v).uses() else { continue };
            let a = u.op;
            let Some(add) = ssa.op(a).get::<AddShift>() else { continue };
            if add.amount != 0 || add.rd.num.is_some() || add.rd.wide != s.rd.wide {
                continue;
            }
            let x = if add.rm == v && add.rn != v { add.rn } else if add.rn == v && add.shift == 0 && add.rm != v { add.rm } else { continue };
            if zr(ssa, x) {
                continue;
            }
            let Some(j) = pos(a) else { continue };
            // 放的位置：`x` 定义在 `cset` 之前（或块外）就放 `cset` 处；否则 `add` 处，中间不能写标志
            let x_before = ssa.value(x).defining_op().and_then(pos).is_none_or(|d| d < i);
            let at = if x_before {
                c
            } else if (i + 1..j).all(|k| !writes_flags(ssa, ops[k])) {
                a
            } else {
                continue;
            };
            let n = dialects.create_op(ssa, &Csinc { rn: x, rm: x, flags: s.flags, rd: add.rd, cond: s.cond, ..Default::default() }, mlirformat::At::Before(at));
            let r = ssa.op(n).result(0);
            let old = ssa.op(a).result(0);
            ssa.value_mut(old).replace_all_uses(r);
            ssa.op_mut(a).erase();
            ssa.op_mut(c).erase();
        }
    }
}

/// 同一块里相邻两次一样的比较（中间没有别的写标志的 op）：后面的结果都换成前面的、删掉后面的
#[inline(never)]
fn merge_flags(ssa: &mut SsaCfg<'_>, region: RegionId) {
    for b in ssa.region(region).blocks().to_vec() {
        let mut last: Option<OpId> = None;
        for o in ssa.block(b).ops().collect::<Vec<_>>() {
            if !ssa.op(o).exists() || !writes_flags(ssa, o) {
                continue;
            }
            // 写标志但不是比较（调用等）：之前的标志作废，它自己也不参与合并
            if !is_compare(ssa, o) {
                last = None;
                continue;
            }
            if let Some(p) = last
                && same_compare(ssa, p, o)
            {
                let (old, new): (Vec<ValueId>, Vec<ValueId>) = (ssa.op(o).results().to_vec(), ssa.op(p).results().to_vec());
                for (r, n) in old.into_iter().zip(new) {
                    ssa.value_mut(r).replace_all_uses(n);
                }
                ssa.op_mut(o).erase();
                continue;
            }
            last = Some(o);
        }
    }
}

/// 删掉没人用的常量链 `o`（链上前一个值跟着删）
fn erase_const_chain(ssa: &mut SsaCfg<'_>, o: OpId, table: &BitsTable) {
    let inputs = ssa.op(o).operands().to_vec();
    ssa.op_mut(o).erase();
    for x in inputs {
        if !ssa.value(x).has_uses()
            && let Some(d) = ssa.value(x).defining_op()
            && table.constant(ssa, d).is_some()
        {
            erase_const_chain(ssa, d, table);
        }
    }
}

/// 同一块里同值、同类型的常量物化合成一份：链的最后一条（结果给常量链以外的 op 用）按值查，后面的改用前面的
#[inline(never)]
fn merge_consts(ssa: &mut SsaCfg<'_>, region: RegionId, table: &BitsTable) {
    for b in ssa.region(region).blocks().to_vec() {
        let mut seen: Vec<(u64, ValueId)> = Vec::new();
        for o in ssa.block(b).ops().collect::<Vec<_>>() {
            if !ssa.op(o).exists() || ssa.op(o).results().len() != 1 {
                continue;
            }
            let Some(v) = table.constant(ssa, o) else { continue };
            let r = ssa.op(o).result(0);
            // 链中间的（只给链上下一条用）不算
            if ssa.value(r).uses().iter().all(|u| table.constant(ssa, u.op).is_some()) {
                continue;
            }
            match seen.iter().find(|&&(k, x)| k == v && replaceable(ssa, r, x)) {
                Some(&(_, x)) => {
                    ssa.value_mut(r).replace_all_uses(x);
                    erase_const_chain(ssa, o, table);
                }
                None => seen.push((v, r)),
            }
        }
    }
}

/// `cset c1; cset c2; and a, c1, c2; cbz a`（两个条件都成立才不跳）改成 `cmp1; ccmp <cmp2 的操作数>, #nzcv, ¬k1; b.k2`（同 LLVM
/// 的 and-of-compares → ccmp 链）。`csinc r, xzr, xzr, k` 的值是 ¬k；ccmp 在 ¬k1 成立时做第二个比较，否则把标志设成让 k2 成立的
/// 值，所以最后 k2 成立当且仅当原来 `a == 0`。只认：两个 cset、and、cmp2 的标志都只有这一个使用者；cmp2 是结果不用的 `subs`
/// 立即数（大于 31 的先 movz 进寄存器）或不移位的寄存器形式；cmp1 到 cbz 之间除 cmp2 外没有写标志的 op。`MLIRUNO_EXP_CCMP`
#[inline(never)]
fn ccmp_chain(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64::{AndShift, BCond, Cbnz, Cbz, CcmpImm, CcmpReg, Cond, Csinc, Movz, SubsImm, SubsShift};
    let zr = |ssa: &SsaCfg<'_>, v: ValueId| Gpr::try_from(ssa.value(v).ty()).is_ok_and(|g| g.num == Some(31));
    let single = |ssa: &SsaCfg<'_>, v: ValueId| ssa.value(v).uses().len() == 1;
    // 让条件 k 成立的 nzcv
    let make_true = |k: u8| -> u32 {
        match k {
            0 => 0b0100,  // eq: Z
            2 => 0b0010,  // hs: C
            4 => 0b1000,  // mi: N
            6 => 0b0001,  // vs: V
            8 => 0b0010,  // hi: C && !Z
            11 => 0b1000, // lt: N != V
            13 => 0b0100, // le: Z || N != V
            _ => 0b0000,  // ne / lo / pl / vc / ls / ge / gt：全 0 时成立
        }
    };
    for b in ssa.region(region).blocks().to_vec() {
        let Some(t) = ssa.block(b).ops().last() else { continue };
        let (rt, dest, dest_args, fall, fall_args, attrs, on_zero) = if let Some(c) = ssa.op(t).get::<Cbz>() {
            (c.rt, c.dest, c.dest_args, c.fall, c.fall_args, c.attrs, true)
        } else if let Some(c) = ssa.op(t).get::<Cbnz>() {
            (c.rt, c.dest, c.dest_args, c.fall, c.fall_args, c.attrs, false)
        } else {
            continue;
        };
        let Some(a) = ssa.value(rt).defining::<AndShift>() else { continue };
        if a.amount != 0 || !single(ssa, rt) {
            continue;
        }
        let (Some(c1), Some(c2)) = (ssa.value(a.rn).defining::<Csinc>(), ssa.value(a.rm).defining::<Csinc>()) else { continue };
        if !single(ssa, a.rn) || !single(ssa, a.rm) || !zr(ssa, c1.rn) || !zr(ssa, c1.rm) || !zr(ssa, c2.rn) || !zr(ssa, c2.rm) {
            continue;
        }
        let (Some(cmp1), Some(cmp2)) = (ssa.value(c1.flags).defining_op(), ssa.value(c2.flags).defining_op()) else { continue };
        if cmp1 == cmp2 || !single(ssa, c2.flags) {
            continue;
        }
        // cmp2：结果不用的 subs 立即数 / 不移位寄存器
        enum Rhs {
            Imm(u32),
            Reg(ValueId),
        }
        let (rn, rhs, wide) = if let Some(c) = ssa.op(cmp2).get::<SubsImm>() {
            if c.lsl12 || ssa.value(ssa.op(cmp2).result(0)).has_uses() {
                continue;
            }
            (c.rn, Rhs::Imm(u32::from(c.imm12)), c.rd.wide)
        } else if let Some(c) = ssa.op(cmp2).get::<SubsShift>() {
            if c.amount != 0 || ssa.value(ssa.op(cmp2).result(0)).has_uses() {
                continue;
            }
            (c.rn, Rhs::Reg(c.rm), c.rd.wide)
        } else {
            continue;
        };
        // cmp1 到 cbz 之间除 cmp2 外不写标志（cmp1、cmp2 都得在本块）
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        let (Some(i1), Some(_)) = (ops.iter().position(|&o| o == cmp1), ops.iter().position(|&o| o == cmp2)) else { continue };
        if ops[i1 + 1..ops.len() - 1].iter().any(|&o| o != cmp2 && writes_flags(ssa, o)) {
            continue;
        }
        let (k1, k2) = (c1.cond.0, c2.cond.0);
        let nzcv = mlirformat::UImm(make_true(k2));
        let cond = Cond(k1 ^ 1);
        let ccmp = match rhs {
            Rhs::Imm(k) if k < 32 => dialects.create_op(ssa, &CcmpImm { wide, rn, imm5: mlirformat::UImm(k), flags: c1.flags, nzcv, cond, ..Default::default() }, mlirformat::At::Before(t)),
            Rhs::Imm(k) => {
                let m = dialects.create_op(ssa, &Movz { rd: Gpr { wide, num: None }, imm16: k as u16, hw: 0 }, mlirformat::At::Before(t));
                let rm = ssa.op(m).result(0);
                dialects.create_op(ssa, &CcmpReg { wide, rn, rm, flags: c1.flags, nzcv, cond, ..Default::default() }, mlirformat::At::Before(t))
            }
            Rhs::Reg(rm) => dialects.create_op(ssa, &CcmpReg { wide, rn, rm, flags: c1.flags, nzcv, cond, ..Default::default() }, mlirformat::At::Before(t)),
        };
        let flags = ssa.op(ccmp).result(0);
        // cbz：a == 0 时跳 ⇔ k2 成立；cbnz 反过来
        let bc = if on_zero { k2 } else { k2 ^ 1 };
        dialects.create_op(ssa, &BCond { flags, cond: Cond(bc), dest, dest_args, fall, fall_args, attrs }, mlirformat::At::Before(t));
        let (and_op, c1_op, c2_op) = (ssa.value(rt).defining_op(), ssa.value(a.rn).defining_op(), ssa.value(a.rm).defining_op());
        ssa.op_mut(t).erase();
        for o in [and_op, c1_op, c2_op].into_iter().flatten() {
            ssa.op_mut(o).erase();
        }
        if !ssa.value(ssa.op(cmp2).result(1)).has_uses() {
            ssa.op_mut(cmp2).erase();
        }
    }
}

/// [`ccmp_chain`] 的多叶子版：`cbz` / `cbnz` 的条件是若干个 `cset` 的与树（`and` 节点都只给上一层用，最多 4 个叶子）。
/// 叶子分两种：本块里只给这棵树用的 `cset`、它的比较也在本块且结果不用（`subs` 立即数 / 不移位寄存器）——照搬比较；其余的
/// `cset`（在别的块，或还有别的使用者，如 deflate compress_inner 复用前一圈的 `cset lo`）——它本身是 0 / 1，测它是否为 0。
/// 第一个本块叶子的比较当链头（没有就先 `cmp v, #0`），其余依次 `ccmp`：前面都成立才做这次比较，否则把标志设成让本叶子
/// 不成立；最后的条件成立当且仅当与树为 0（同 [`ccmp_chain`] 的推法，逐级归纳）。链头到 `cbz` 之间除树里的比较外不写标志
/// 装常数 `k`（< 65536）的寄存器，给 `before` 处用。`before` 在循环里时放到循环的前置块末尾（同值的 `movz` 已在那里就用它），
/// 不然每圈重装（rand 外环的 `mov x8, #562; ccmp w11, w8`；同 LLVM 的 MachineLICM 把常数提出循环）：循环取所在块的强连通分量
/// （最外一层），它只从一个头块进、头块在环外只有一个前驱时，那个前驱就是前置块（支配整个循环）。
/// 不在循环里、分量里有调用（常数要跨调用活着）或找不到前置块时放在 `before` 前
fn const_reg(ssa: &mut SsaCfg<'_>, dialects: &mlirformat::Dialects, k: u32, wide: bool, before: OpId) -> ValueId {
    use mlircontext::BlockId;
    use mlirformat::dialects::aarch64::Movz;
    let succs = |ssa: &SsaCfg<'_>, b: BlockId| -> Vec<BlockId> { ssa.block(b).last_op().map(|t| ssa.op(t).successors().to_vec()).unwrap_or_default() };
    let preds = |ssa: &SsaCfg<'_>, b: BlockId| -> Vec<BlockId> { ssa.block(b).preds().iter().filter_map(|u| ssa.op(u.op).parent_block()).collect() };
    // 从 b 沿 `next` 走得到的块
    let walk = |ssa: &SsaCfg<'_>, b: BlockId, next: &dyn Fn(&SsaCfg<'_>, BlockId) -> Vec<BlockId>| -> Vec<BlockId> {
        let mut seen: Vec<BlockId> = Vec::new();
        let mut stack = next(ssa, b);
        while let Some(x) = stack.pop() {
            if !seen.contains(&x) {
                seen.push(x);
                stack.extend(next(ssa, x));
            }
        }
        seen
    };
    let preheader = (|| {
        let b = ssa.op(before).parent_block()?;
        let fwd = walk(ssa, b, &succs);
        if !fwd.contains(&b) {
            return None;
        }
        let back = walk(ssa, b, &preds);
        let scc: Vec<BlockId> = fwd.into_iter().filter(|x| back.contains(x)).collect();
        if scc.iter().any(|&x| ssa.block(x).ops().any(|o| is_call(ssa.op(o).name()))) {
            return None;
        }
        // 有环外前驱的块（入口）只能有一个，它在环外的前驱也只能有一个
        let outside = |x: BlockId| -> Vec<BlockId> { preds(ssa, x).into_iter().filter(|p| !scc.contains(p)).collect() };
        let heads: Vec<BlockId> = scc.iter().copied().filter(|&x| !outside(x).is_empty()).collect();
        let [h] = heads[..] else { return None };
        let [p] = outside(h)[..] else { return None };
        Some(p)
    })();
    let at = match preheader {
        Some(p) => {
            for o in ssa.block(p).ops().collect::<Vec<_>>() {
                if let Some(m) = ssa.op(o).get::<Movz>()
                    && u32::from(m.imm16) == k && m.hw == 0 && m.rd.wide == wide && m.rd.num.is_none()
                {
                    return ssa.op(o).result(0);
                }
            }
            ssa.block(p).last_op().unwrap_or(before)
        }
        None => before,
    };
    let m = dialects.create_op(ssa, &Movz { rd: Gpr { wide, num: None }, imm16: k as u16, hw: 0 }, mlirformat::At::Before(at));
    ssa.op(m).result(0)
}

#[inline(never)]
fn ccmp_tree(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64::{AndShift, BCond, Cbnz, Cbz, CcmpImm, CcmpReg, Cond, Csinc, Movz, SubsImm, SubsShift};
    let zr = |ssa: &SsaCfg<'_>, v: ValueId| Gpr::try_from(ssa.value(v).ty()).is_ok_and(|g| g.num == Some(31));
    let single = |ssa: &SsaCfg<'_>, v: ValueId| ssa.value(v).uses().len() == 1;
    // 让条件 k 成立的 nzcv（同 ccmp_chain）
    let make_true = |k: u8| -> u32 {
        match k {
            0 => 0b0100,
            2 => 0b0010,
            4 => 0b1000,
            6 => 0b0001,
            8 => 0b0010,
            11 => 0b1000,
            13 => 0b0100,
            _ => 0b0000,
        }
    };
    #[derive(Clone, Copy)]
    enum Rhs {
        Imm(u32),
        Reg(ValueId),
    }
    // 叶子：（比较的左边，右边，宽，k：csinc 的条件码，即"叶子为 0"的条件；本块比较的 op）
    struct Leaf {
        rn: ValueId,
        rhs: Rhs,
        wide: bool,
        k: u8,
        cmp: Option<OpId>,
    }
    for b in ssa.region(region).blocks().to_vec() {
        let Some(t) = ssa.block(b).ops().last() else { continue };
        let (rt, dest, dest_args, fall, fall_args, attrs, on_zero) = if let Some(c) = ssa.op(t).get::<Cbz>() {
            (c.rt, c.dest, c.dest_args, c.fall, c.fall_args, c.attrs, true)
        } else if let Some(c) = ssa.op(t).get::<Cbnz>() {
            (c.rt, c.dest, c.dest_args, c.fall, c.fall_args, c.attrs, false)
        } else {
            continue;
        };
        if ssa.value(rt).defining::<AndShift>().is_none() || !single(ssa, rt) {
            continue;
        }
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        let pos = |o: OpId| ops.iter().position(|&x| x == o);
        // 收集与树：节点（要删的 and）与叶子值
        let (mut nodes, mut leaves_v, mut stack, mut bad) = (Vec::new(), Vec::new(), vec![rt], false);
        while let Some(v) = stack.pop() {
            let and = ssa.value(v).defining::<AndShift>().filter(|a| a.amount == 0 && (v == rt || single(ssa, v)));
            if let Some(a) = and {
                nodes.push(v);
                stack.push(a.rn);
                stack.push(a.rm);
            } else if ssa.value(v).defining::<Csinc>().is_some_and(|c| zr(ssa, c.rn) && zr(ssa, c.rm)) {
                leaves_v.push(v);
            } else {
                bad = true;
            }
        }
        if bad || leaves_v.len() < 2 || leaves_v.len() > 4 {
            continue;
        }
        // 叶子分类
        let mut leaves: Vec<Leaf> = Vec::new();
        for &v in &leaves_v {
            let c = ssa.value(v).defining::<Csinc>().unwrap_or_default();
            let local = ssa.value(v).defining_op().and_then(pos).is_some() && single(ssa, v);
            let cmp = ssa.value(c.flags).defining_op().filter(|&o| local && pos(o).is_some() && single(ssa, c.flags) && !ssa.value(ssa.op(o).result(0)).has_uses());
            let shape = cmp.and_then(|o| {
                if let Some(x) = ssa.op(o).get::<SubsImm>() {
                    (!x.lsl12).then_some((x.rn, Rhs::Imm(u32::from(x.imm12)), x.rd.wide))
                } else if let Some(x) = ssa.op(o).get::<SubsShift>() {
                    (x.amount == 0).then_some((x.rn, Rhs::Reg(x.rm), x.rd.wide))
                } else {
                    None
                }
            });
            match (cmp, shape) {
                (Some(o), Some((rn, rhs, wide))) => leaves.push(Leaf { rn, rhs, wide, k: c.cond.0, cmp: Some(o) }),
                // 当作 0 / 1 的值：叶子为 0 ⇔ eq
                _ => leaves.push(Leaf { rn: v, rhs: Rhs::Imm(0), wide: c.rd.wide, k: 0, cmp: None }),
            }
        }
        // 本块叶子按比较的位置排在前面，其余在后
        leaves.sort_by_key(|l| l.cmp.and_then(pos).unwrap_or(usize::MAX));
        // 划算才改：每个本块叶子省一个 cset（比较换成 ccmp，条数不变），and 都换成 ccmp；没有本块叶子时多一条 `cmp v, #0`，
        // 立即数大于 31 的每个多一条 movz。净变化 = 1 + movz − 2 × 本块叶子数（regex 里只有别处叶子的树反而变长）
        let local = leaves.iter().filter(|l| l.cmp.is_some()).count();
        let movz = leaves[1..].iter().filter(|l| matches!(l.rhs, Rhs::Imm(k) if k >= 32)).count();
        if 2 * local <= 1 + movz {
            continue;
        }
        let chain_cmps: Vec<OpId> = leaves.iter().filter_map(|l| l.cmp).collect();
        // 链头：第一个本块比较；到 cbz 之间除树里的比较外不写标志
        let head = leaves[0].cmp;
        if let Some(h) = head {
            let Some(ih) = pos(h) else { continue };
            if ops[ih + 1..ops.len() - 1].iter().any(|&o| !chain_cmps.contains(&o) && writes_flags(ssa, o)) {
                continue;
            }
        }
        // 叶子的值（不是本块叶子的那些）在 cbz 处可用：在本块之前定义，或在本块里——都支配终结符
        let mut flags = match head {
            Some(h) => ssa.op(h).result(1),
            None => {
                let n = dialects.create_op(ssa, &SubsImm { rn: leaves[0].rn, rd: Gpr { wide: leaves[0].wide, num: Some(31) }, imm12: 0, lsl12: false }, mlirformat::At::Before(t));
                ssa.op(n).result(1)
            }
        };
        let mut prev_k = leaves[0].k;
        for l in &leaves[1..] {
            let nzcv = mlirformat::UImm(make_true(l.k));
            let cond = Cond(prev_k ^ 1);
            let (rn, wide) = (l.rn, l.wide);
            let n = match l.rhs {
                Rhs::Imm(k) if k < 32 => dialects.create_op(ssa, &CcmpImm { wide, rn, imm5: mlirformat::UImm(k), flags, nzcv, cond, ..Default::default() }, mlirformat::At::Before(t)),
                Rhs::Imm(k) => {
                    let rm = const_reg(ssa, dialects, k, wide, t);
                    dialects.create_op(ssa, &CcmpReg { wide, rn, rm, flags, nzcv, cond, ..Default::default() }, mlirformat::At::Before(t))
                }
                Rhs::Reg(rm) => dialects.create_op(ssa, &CcmpReg { wide, rn, rm, flags, nzcv, cond, ..Default::default() }, mlirformat::At::Before(t)),
            };
            flags = ssa.op(n).result(0);
            prev_k = l.k;
        }
        // cbz：与树 == 0 时跳 ⇔ 最后的 k 成立；cbnz 反过来
        let bc = if on_zero { prev_k } else { prev_k ^ 1 };
        dialects.create_op(ssa, &BCond { flags, cond: Cond(bc), dest, dest_args, fall, fall_args, attrs }, mlirformat::At::Before(t));
        ssa.op_mut(t).erase();
        // 删与树的节点、只给树用的本块 cset 和它们的比较（链头的比较若还有别的使用者就留着）
        for v in nodes {
            if let Some(o) = ssa.value(v).defining_op() {
                ssa.op_mut(o).erase();
            }
        }
        for &v in &leaves_v {
            if !ssa.value(v).has_uses()
                && let Some(o) = ssa.value(v).defining_op()
            {
                ssa.op_mut(o).erase();
            }
        }
        for o in chain_cmps {
            if ssa.op(o).exists() && !ssa.value(ssa.op(o).result(1)).has_uses() {
                ssa.op_mut(o).erase();
            }
        }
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
        ds.add(dialect!(Func));
        ds.add(mlirformat::dialects::aarch64::Aarch64::default());
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(Aarch64ExtElim::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 同一块里两次一样的 `cmp` 合成一次；两次一样的 `bl`（实参是同一个值的两份拷贝）都要留着（siphasher 的
    /// `d_rounds` 连调两次，c0b36b891 把第二次当成比较删了）
    #[test]
    fn merges_compares_not_calls() {
        let src = r#"module {
  func.func @t(%arg0: !aarch64.x<0>, %arg1: !aarch64.x<1>, %arg2: !aarch64.x<30>) {
    %0 = aarch64.add_imm %arg0, 0 : !aarch64.x<0> -> !aarch64.x
    %1 = aarch64.add_imm %arg1, 0 : !aarch64.x<1> -> !aarch64.x
    %2:2 = aarch64.subs_shift %0, %1 [shift = 0, amount = 0] : !aarch64.x, !aarch64.x -> !aarch64.x<31>, !aarch64.nzcv
    %3 = aarch64.csel %0, %1, %2#1[cond = 3] : !aarch64.x, !aarch64.x, !aarch64.nzcv -> !aarch64.x
    %4:2 = aarch64.subs_shift %0, %1 [shift = 0, amount = 0] : !aarch64.x, !aarch64.x -> !aarch64.x<31>, !aarch64.nzcv
    %5 = aarch64.csel %1, %0, %4#1[cond = 3] : !aarch64.x, !aarch64.x, !aarch64.nzcv -> !aarch64.x
    %6 = aarch64.add_imm %3, 0 : !aarch64.x -> !aarch64.x<0>
    %7 = aarch64.bl @g implicit(%6) : !aarch64.x<0> -> !aarch64.x<30>
    %8 = aarch64.add_imm %3, 0 : !aarch64.x -> !aarch64.x<0>
    %9 = aarch64.bl @g implicit(%8) : !aarch64.x<0> -> !aarch64.x<30>
    %10 = aarch64.add_imm %5, 0 : !aarch64.x -> !aarch64.x<0>
    aarch64.ret %arg2 implicit(%10) : !aarch64.x<30>, !aarch64.x<0>
  }
}
"#;
        let out = run(src);
        assert_eq!(out.matches("aarch64.bl").count(), 2, "{out}");
        assert_eq!(out.matches("aarch64.subs_shift").count(), 1, "{out}");
    }
}
