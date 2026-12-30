//! 标志位：一样的比较只做一次、减法与比较合成 `subs`、`cset` 并进分支 / `cinc` / `csinc`

use mlirformat::Reg;
use alloc::vec::Vec;

use mlirformat::dialects::aarch64 as a64;
use mlirformat::dialects::aarch64::{AddImm, Gpr, Lo12, Nzcv};
use mlircontext::StaticSingleAssignment;
use mlircontext::{OpId, RegionId, ValueId};

/// op `o` 写 NZCV：结果里有标志，或调用 / 系统调用（标志不跨它们保存）。已删的 op（各窥孔按事先收集的列表扫描，
/// 前面合并时删掉的还在列表里）不写
fn writes_flags(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let ctx = ssa.ctx();
    if !ssa.op(o).exists() {
        return false;
    }
    let op = ssa.op(o);
    op.results().iter().any(|&r| Nzcv::from_type(ctx, ssa.value(r).ty()).is_ok()) || is_call(ssa, o) || !op.regions().is_empty()
}

/// 调用 / 系统调用（标志不跨它们保存；也绝不合并：两次一样的调用不是同一个值）
fn is_call(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let op = ssa.op(o);
    op.is::<a64::Bl>() || op.is::<a64::Blr>() || op.is::<a64::Invoke>() || op.is::<a64::TailB>() || op.is::<a64::TailBr>() || op.is::<a64::Svc>() || op.is::<a64::Hvc>() || op.is::<a64::Brk>()
}

/// 能合并的只有纯比较（白名单）：只写 NZCV、没有别的结果（cmp / cmn / tst 的数值结果是零寄存器）、无副作用、不读内存。
/// `adds` / `subs` 等有数值结果的也写 NZCV，不当比较合并；调用永远不合并
fn is_compare(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let ctx = ssa.ctx();
    if !ssa.op(o).exists() {
        return false;
    }
    let op = ssa.op(o);
    let compare = op.is::<a64::SubsImm>()
        || op.is::<a64::SubsShift>()
        || op.is::<a64::SubsExt>()
        || op.is::<a64::AddsImm>()
        || op.is::<a64::AddsShift>()
        || op.is::<a64::AddsExt>()
        || op.is::<a64::AndsImm>()
        || op.is::<a64::AndsShift>()
        || op.is::<a64::Fcmp>()
        || op.is::<a64::FcmpZero>()
        || op.is::<a64::Fcmpe>()
        || op.is::<a64::FcmpeZero>()
        || op.is::<a64::CcmpImm>()
        || op.is::<a64::CcmpReg>()
        || op.is::<a64::CcmnImm>()
        || op.is::<a64::CcmnReg>();
    compare
        && op.regions().is_empty()
        && op.results().iter().all(|&r| {
            let t = ssa.value(r).ty();
            Nzcv::from_type(ctx, t).is_ok() || Gpr::from_type(ctx, t).is_ok_and(|g| g.num == Some(31))
        })
}

/// 沿寄存器拷贝（`add x, x, #0`，虚拟寄存器之间）找到原值
fn copy_root(ssa: &StaticSingleAssignment<'_>, mut v: ValueId) -> ValueId {
    let ctx = ssa.ctx();
    while let Some(a) = ssa.value(v).defining::<AddImm>()
        && a.imm == Lo12::Imm(0)
        && !a.lsl12
        && Gpr::from_type(ctx, ssa.value(a.rn).ty()).is_ok_and(|g| g.num.is_none())
    {
        v = a.rn;
    }
    v
}

/// 同一块里 `cmp a, #k`（`subs zr, a, #k`）与 `r = sub a, #k`（同宽、同一移位）：合成 `subs r, a, #k`——标志与原比较一模一样
/// （同一个减法）。比较在前、或减法的结果只在比较之后用时放在比较处；否则放在减法处，要求两者之间不写标志。bsearch 等倒数循环的
/// `sub x8, x3, #4; cmp x3, #4; b.ne`（LLVM 一条 `subs`）
#[inline(never)]
pub(super) fn sub_with_cmp(ssa: &mut StaticSingleAssignment<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64::{SubImm, SubsImm};
    for b in ssa.region(region).blocks().to_vec() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for (j, &c) in ops.iter().enumerate() {
            if !ssa.op(c).exists() {
                continue;
            }
            let Some(cmp) = ssa.op(c).get::<SubsImm>() else { continue };
            if cmp.rd.num != Some(31) || ssa.value(ssa.op(c).results()[0]).has_uses() {
                continue;
            }
            let same = |ssa: &StaticSingleAssignment<'_>, o: OpId| {
                ssa.op(o).get::<SubImm>().is_some_and(|x| x.rn == cmp.rn && x.imm12 == cmp.imm12 && x.lsl12 == cmp.lsl12 && x.rd.num.is_none() && x.rd.wide == cmp.rd.wide)
            };
            // 找同一块里同操作数、同立即数的 `sub`
            let found = ops.iter().enumerate().find_map(|(i, &o)| (o != c && ssa.op(o).exists() && same(ssa, o)).then_some((i, o)));
            let Some((i, s)) = found else { continue };
            // 减法在前：结果只在比较之后用（同块更靠后，或在别的块）时放到比较处（bsearch 的倒数计数只当回边实参用，中间
            // 隔着一串比较 / csel）；否则放在减法处，要求两者之间不写标志
            let late_uses = || {
                let sv = ssa.op(s).results()[0];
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
            let n = dialects.create_op(ssa, &SubsImm { rn: cmp.rn, rd, imm12: cmp.imm12, lsl12: cmp.lsl12, ..Default::default() }, mlircontext::At::Before(at));
            let (v, f) = (ssa.op(n).results()[0], ssa.op(n).results()[1]);
            let (sv, cf) = (ssa.op(s).results()[0], ssa.op(c).results()[1]);
            ssa.value_mut(sv).replace_all_uses(v);
            ssa.value_mut(cf).replace_all_uses(f);
            ssa.op_mut(s).erase();
            ssa.op_mut(c).erase();
        }
    }
}

/// `r = and a, #m` …… `cmp r, #0`（同块、同宽），两者之间不写标志，比较的标志只给不看 C 的条件码（eq / ne / mi / pl / ge /
/// lt / gt / le）用：`and` 换成 `ands r, a, #m`，标志直接给原比较的使用者（同 LLVM AArch64 的 optimizeCompareInstr）。
/// `ands` 的 C、V 都是 0，`cmp r, #0` 的 C 是 1、V 是 0：N、Z、V 一样，只看 C 的（hs / lo / hi / ls）不能换
#[inline(never)]
pub(super) fn and_into_cmp(ssa: &mut StaticSingleAssignment<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64::{AndImm, AndsImm, SubsImm};
    for b in ssa.region(region).blocks().to_vec() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for (j, &c) in ops.iter().enumerate() {
            if !ssa.op(c).exists() {
                continue;
            }
            let Some(cmp) = ssa.op(c).get::<SubsImm>() else { continue };
            if cmp.imm12 != 0 || cmp.lsl12 || cmp.rd.num != Some(31) || ssa.value(ssa.op(c).results()[0]).has_uses() {
                continue;
            }
            let flags = ssa.op(c).results()[1];
            let no_c = |k: u8| matches!(k, 0 | 1 | 4 | 5 | 10..=13);
            if !ssa.value(flags).has_uses() || !ssa.value(flags).uses().iter().all(|u| cond_of(ssa, u.op).is_some_and(no_c)) {
                continue;
            }
            let r = cmp.rn;
            let Some(d) = ssa.value(r).defining_op() else { continue };
            let Some(x) = ssa.op(d).get::<AndImm>() else { continue };
            let Some(i) = ops[..j].iter().position(|&o| o == d) else { continue };
            if x.rd.num.is_some() || x.rd.wide != cmp.rd.wide || ops[i + 1..j].iter().any(|&o| writes_flags(ssa, o)) {
                continue;
            }
            let n = dialects.create_op(ssa, &AndsImm { rn: x.rn, rd: x.rd, imm: x.imm, ..Default::default() }, mlircontext::At::Before(d));
            let (v, f) = (ssa.op(n).results()[0], ssa.op(n).results()[1]);
            ssa.value_mut(r).replace_all_uses(v);
            ssa.value_mut(flags).replace_all_uses(f);
            ssa.op_mut(c).erase();
            ssa.op_mut(d).erase();
        }
    }
}

/// 读标志的 op 的条件码（条件跳转、条件选择、条件比较）
fn cond_of(ssa: &StaticSingleAssignment<'_>, o: OpId) -> Option<u8> {
    let op = ssa.op(o);
    op.get::<a64::BCond>()
        .map(|x| x.cond.0)
        .or_else(|| op.get::<a64::Csel>().map(|x| x.cond.0))
        .or_else(|| op.get::<a64::Csinc>().map(|x| x.cond.0))
        .or_else(|| op.get::<a64::Csinv>().map(|x| x.cond.0))
        .or_else(|| op.get::<a64::Csneg>().map(|x| x.cond.0))
        .or_else(|| op.get::<a64::Fcsel>().map(|x| x.cond.0))
        .or_else(|| op.get::<a64::CcmpImm>().map(|x| x.cond.0))
        .or_else(|| op.get::<a64::CcmpReg>().map(|x| x.cond.0))
        .or_else(|| op.get::<a64::CcmnImm>().map(|x| x.cond.0))
        .or_else(|| op.get::<a64::CcmnReg>().map(|x| x.cond.0))
}

/// `sub r, a, #k`（或 `add`）…… `cmp r, #0`，标志只给看 Z / N 的条件码（eq / ne / mi / pl）用，`r` 在两者之间没人用：
/// 把减法挪到比较跟前合成 `subs r, a, #k`（Z、N 与 `cmp r, #0` 相同，C、V 不同所以只认这几种条件码；中间隔着调用
/// 也行，调用不读写 `r`），同 LLVM 循环计数 `adds; b.ne`
#[inline(never)]
pub(super) fn sink_sub_into_cmp(ssa: &mut StaticSingleAssignment<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    let ctx = &ssa.ctx().clone();
    use mlirformat::dialects::aarch64::{AddsImm, BCond, Csel, Csinc, SubImm, SubsImm};
    for b in ssa.region(region).blocks().to_vec() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for (j, &c) in ops.iter().enumerate() {
            if !ssa.op(c).exists() {
                continue;
            }
            let Some(cmp) = ssa.op(c).get::<SubsImm>() else { continue };
            if cmp.imm12 != 0 || cmp.lsl12 || cmp.rd.num.is_none() || ssa.value(ssa.op(c).results()[0]).has_uses() {
                continue;
            }
            let flags = ssa.op(c).results()[1];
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
            if Gpr::from_type(ctx, ssa.value(r).ty()).ok().map(|g| g.wide) != Some(cmp.rd.wide) {
                continue;
            }
            if ops[i + 1..j].iter().any(|&x| ssa.op(x).exists() && ssa.op(x).operands().contains(&r)) {
                continue;
            }
            let n = if sub {
                dialects.create_op(ssa, &SubsImm { rn: a, rd, imm12: k, lsl12: false, ..Default::default() }, mlircontext::At::Before(c))
            } else {
                dialects.create_op(ssa, &AddsImm { rn: a, rd, imm12: k, lsl12: false, ..Default::default() }, mlircontext::At::Before(c))
            };
            let (v, f) = (ssa.op(n).results()[0], ssa.op(n).results()[1]);
            ssa.value_mut(r).replace_all_uses(v);
            ssa.value_mut(flags).replace_all_uses(f);
            ssa.op_mut(c).erase();
            ssa.op_mut(d).erase();
        }
    }
}

/// 比较 `o` 与前面的 `p` 一样（同名、同属性、操作数同值），`o` 的数值结果（`cmp` 即 `subs zr, …` 丢弃的差）没人用
fn same_compare(ssa: &StaticSingleAssignment<'_>, p: OpId, o: OpId) -> bool {
    let ctx = ssa.ctx();
    ssa.op(p).name() == ssa.op(o).name()
        && ssa.op(p).operands().len() == ssa.op(o).operands().len()
        && ssa.op(p).operands().iter().zip(ssa.op(o).operands()).all(|(&x, &y)| copy_root(ssa, x) == copy_root(ssa, y))
        && ssa.op(o).regions().is_empty()
        && { let (x, y) = (ssa.op(p).data(), ssa.op(o).data()); x.same_attrs(y) && x.result_types() == y.result_types() }
        && ssa.op(o).results().iter().all(|&r| !ssa.value(r).has_uses() || Gpr::from_type(ctx, ssa.value(r).ty()).map_or(true, |g| g.num.is_none()))
}

/// `o` 写的 NZCV
fn flags_of(ssa: &StaticSingleAssignment<'_>, o: OpId) -> Option<ValueId> {
    let ctx = ssa.ctx();
    ssa.op(o).results().iter().copied().find(|&r| Nzcv::from_type(ctx, ssa.value(r).ty()).is_ok())
}

/// 同一块里两次一样的比较 `c1` …… `c2`，中间隔着别的比较组（比较和读它标志的 op）：把中间的组（连同块内排在 `c2`
/// 最后一个读者之前、用到它们结果的纯运算）挪到 `c2` 最后一个读者之后，`c2` 的读者改读 `c1` 的标志、删掉 `c2`
/// （同 LLVM 把读同一个标志的 op 排在一起；调度保持 NZCV 的先后，不会再排回去）。u128 按变量移位要测 `s & 64`、给几个
/// `csel` 用（ryu format64）
#[inline(never)]
pub(super) fn merge_flags_across(ssa: &mut StaticSingleAssignment<'_>, region: RegionId, dialects: &mlirformat::Dialects, ctx: &mlircontext::Context) {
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
                // 挪的 op 都是有结果的纯运算（访存事实为空：不读写内存、不是调用、没有易变副作用），里面没有 `c2` 和它的读者
                let ok = (i + 1..=last).filter(|&k| mv[k]).all(|k| {
                    let op = ssa.op(ops[k]);
                    !op.results().is_empty() && op.regions().is_empty() && dialects.mem_access(ctx, ssa, ops[k]).is_some_and(|a| a.is_empty()) && !readers.contains(&ops[k])
                });
                if !ok {
                    continue;
                }
                let mut after = ops[last];
                for k in i + 1..=last {
                    if mv[k] {
                        ssa.op_mut(ops[k]).move_to(mlircontext::At::After(after));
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
pub(super) fn cset_branch(ssa: &mut StaticSingleAssignment<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    let ctx = &ssa.ctx().clone();
    use mlirformat::dialects::aarch64::{BCond, Cbnz, Cbz, Cond, Csinc};
    let zr = |ssa: &StaticSingleAssignment<'_>, v: ValueId| Gpr::from_type(ctx, ssa.value(v).ty()).is_ok_and(|g| g.num == Some(31));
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
        dialects.create_op(ssa, &BCond { flags, cond: Cond(cond), dest, dest_args, fall, fall_args, attrs }, mlircontext::At::Before(t));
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
pub(super) fn cset_retest(ssa: &mut StaticSingleAssignment<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    let ctx = &ssa.ctx().clone();
    use mlirformat::dialects::aarch64::{BCond, Cond, Csel, Csinc, Csinv, Csneg, SubsImm, SubsShift};
    let zr = |ssa: &StaticSingleAssignment<'_>, v: ValueId| Gpr::from_type(ctx, ssa.value(v).ty()).is_ok_and(|g| g.num == Some(31));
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
            if rd.num != Some(31) || ssa.value(ssa.op(c).results()[0]).has_uses() {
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
            let flags = ssa.op(c).results()[1];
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
                    dialects.create_op(ssa, &BCond { flags: f, cond, ..x }, mlircontext::At::Before(u))
                } else if let Some(x) = op.get::<Csel>() {
                    let cond = map(x.cond.0);
                    dialects.create_op(ssa, &Csel { flags: f, cond, ..x }, mlircontext::At::Before(u))
                } else if let Some(x) = op.get::<Csinc>() {
                    let cond = map(x.cond.0);
                    dialects.create_op(ssa, &Csinc { flags: f, cond, ..x }, mlircontext::At::Before(u))
                } else if let Some(x) = op.get::<Csinv>() {
                    let cond = map(x.cond.0);
                    dialects.create_op(ssa, &Csinv { flags: f, cond, ..x }, mlircontext::At::Before(u))
                } else if let Some(x) = op.get::<Csneg>() {
                    let cond = map(x.cond.0);
                    dialects.create_op(ssa, &Csneg { flags: f, cond, ..x }, mlircontext::At::Before(u))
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
pub(super) fn csel_inc_to_csinc(ssa: &mut StaticSingleAssignment<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64::{Cond, Csel, Csinc};
    // `v` 是只给 `user` 用的 `add v, base, #1`：base
    let inc = |ssa: &StaticSingleAssignment<'_>, v: ValueId, user: OpId| -> Option<ValueId> {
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
            let n = dialects.create_op(ssa, &Csinc { rn: x, rm: x, flags: s.flags, rd: s.rd, cond: Cond(cond), ..Default::default() }, mlircontext::At::Before(o));
            let (old, new) = (ssa.op(o).results()[0], ssa.op(n).results()[0]);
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
pub(super) fn cset_add_to_cinc(ssa: &mut StaticSingleAssignment<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    let ctx = &ssa.ctx().clone();
    use mlirformat::dialects::aarch64::{AddShift, Csinc};
    let zr = |ssa: &StaticSingleAssignment<'_>, v: ValueId| Gpr::from_type(ctx, ssa.value(v).ty()).is_ok_and(|g| g.num == Some(31));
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
            let v = ssa.op(c).results()[0];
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
            let n = dialects.create_op(ssa, &Csinc { rn: x, rm: x, flags: s.flags, rd: add.rd, cond: s.cond, ..Default::default() }, mlircontext::At::Before(at));
            let r = ssa.op(n).results()[0];
            let old = ssa.op(a).results()[0];
            ssa.value_mut(old).replace_all_uses(r);
            ssa.op_mut(a).erase();
            ssa.op_mut(c).erase();
        }
    }
}

/// 同一块里相邻两次一样的比较（中间没有别的写标志的 op）：后面的结果都换成前面的、删掉后面的
#[inline(never)]
pub(super) fn merge_flags(ssa: &mut StaticSingleAssignment<'_>, region: RegionId) {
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

#[cfg(test)]
mod tests {
    use mlircontext::StaticSingleAssignment;
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::super::Aarch64Peephole;
    use crate::{PassCx, PassManager};

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Func));
        ds.add(mlirformat::dialects::aarch64::Aarch64::default());
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(Aarch64Peephole::new()).run((&crate::test_exec(), PassCx::new(&ctx, &ds, &crate::Behaviors::upstream(&ds))), &mut ssa).unwrap();
        ds.print((&crate::test_exec(), &ctx), &ssa, false)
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
