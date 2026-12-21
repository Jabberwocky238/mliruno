//! 块内控制流 `llvm.br`、`llvm.cond_br`、`llvm.switch`（逐个比较 / 二分）的 [`Select`]。
//!
//! - 跳到布局上的下一块时落空（[`ISel::jump`] 的 `fall`），条件跳转的一边是下一块时取反条件落空到它，
//!   两边都不是时拆块：条件跳到真分支、否则落空到拆出的块，那里再无条件跳到假分支；
//! - `cond_br` 的条件只被它用一次的 `icmp` / 只要一个条件码的 `fcmp` 合进分支，否则按寄存器非零跳
//!   （[`ISel::branch_test`]：x86 `test` + `jne`，aarch64 `cbnz`）；
//! - 传给后继块的值换成寄存器里的值（[`pass_args`]）；`switch` 的各分支先在原块里备好比较值与块参数，
//!   再逐个拆块比较（`i128` 先算 `(lo ^ klo) | (hi ^ khi)` 再与 0 比）。

use alloc::vec::Vec;

use mlircontext::{BlockId, OpId, ValueId};
use mlirformat::At;
use mlirformat::dialects::cf;
use mlirformat::dialects::llvm::{self, ICmpPredicate};

use super::cmp::int_compare;
use super::{HighBits, Dest, ISel, value_width, ISelTarget, Select, SelectRule, Test, chain_root, split_root, emit_chain, erase_chain, erase_if_dead, fcmp_flags, fcmp_single, flag_users, fused_into_branch, icmp, not_of, wide_of};
use crate::passes::{case_values, case_values_wide, normalize};
use crate::{Rewriter, RuleTable};

/// 块 `b` 在布局上的下一块（选指令各目标共用）
pub(crate) fn next_block(rw: &Rewriter<'_, '_>, b: BlockId) -> Option<BlockId> {
    let ssa = rw.ssa();
    let r = ssa.block(b).parent()?;
    ssa.region(r).blocks().get(ssa.block(b).index() + 1).copied()
}

/// 传给后继块的值换成寄存器里的值：与块参数的展开次序一致（见各目标的 `mod.rs`），各值的第一部分依次在前，
/// `i128` 的高半依次添在最后；物理寄存器先拷进虚拟寄存器（[`ISel::to_virt`]）
fn pass_args<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, vs: &[ValueId]) -> Option<Vec<ValueId>> {
    let mut out = Vec::with_capacity(vs.len());
    let mut his = Vec::new();
    for &v in vs {
        if wide_of::<E>(e.rw().ssa().value(v).ty()) {
            let (lo, hi) = e.pair(v)?;
            out.push(e.to_virt(lo));
            his.push(e.to_virt(hi));
        } else {
            let x = e.get(v)?;
            out.push(e.to_virt(x));
        }
    }
    out.extend(his);
    Some(out)
}

/// 在 `at` 处无条件跳到 `dest`：是 `from` 的下一块时落空
fn jump<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, from: BlockId, dest: Dest, at: At) {
    let fall = next_block(e.rw(), from) == Some(dest.0);
    e.jump(dest, fall, at);
}

/// 条件跳转：在块 `from` 末尾按 `test` 跳到 `t`，否则到 `f`；`op` 是被替换的终结 op（之后删掉）
/// `weights`：llvm `cond_br` 的（真去向，假去向）权重，按机器条件跳转的后继次序（跳转目标，落空目标）挂成可丢弃属性
/// [`WEIGHTS`]，给机器层的块频率（`BlockFreq`）用
fn branch<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, from: BlockId, test: Test<E::Flags>, t: Dest, f: Dest, weights: Option<(i64, i64)>) {
    let next = next_block(e.rw(), from);
    // 条件跳转所在的块与（跳转目标，落空目标）的权重
    let (at, w) = if next == Some(f.0) {
        e.cond_jump(test, false, t, f, At::Before(op));
        (from, weights)
    } else if next == Some(t.0) {
        e.cond_jump(test, true, f, t, At::Before(op));
        (from, weights.map(|(a, b)| (b, a)))
    } else {
        // 拆块会把 `op` 挪进新块：要在 `op` 前算的比较先算好（riscv 的浮点比较，见 [`ISel::settle`]）
        let test = e.settle(test);
        let cont = e.rw().split_block(op);
        e.cond_jump(test, false, t, (cont, Vec::new()), At::End(from));
        e.jump(f, false, At::Before(op));
        (from, weights)
    };
    if let Some((a, b)) = w
        && let Some(j) = e.rw().ssa().block(at).ops().filter(|&o| o != op).last()
    {
        e.rw().set_attr(j, WEIGHTS, mlircontext::Attribute::dense_array(32, &[a, b]));
    }
    e.rw().erase(op);
}

/// 机器条件跳转上的分支权重属性（各后继依次）
pub(crate) const WEIGHTS: &str = "weights";

impl<'a> Select<'a> for llvm::BrOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let Some(from) = e.rw().ssa().op(op).parent_block() else { return false };
        let Some(args) = pass_args(e, &r.dest_operands) else { return false };
        jump(e, from, (r.dest, args), At::Before(op));
        e.rw().erase(op);
        true
    }
}

impl<'a> Select<'a> for llvm::CondBrOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let Some(from) = e.rw().ssa().op(op).parent_block() else { return false };
        // 照 LLVM 拆成两次跳转（[`split_root`]）：或——先判 x，成立直接去真去向，否则进新块判 y；与——x 不成立直接去假去向。
        // 直接出机器码（同 [`branch`] 的拆块写法）：x 的比较在原块里、拆块之前出，y 的比较拆块之后在新块里（原 op 之前）出。
        // 不能新建 `llvm.cond_br` 再选：选指令进行到一半新建的 op 不进工作表（a1b5c65cb 留在 llvm 层），当场递归选时插入点
        // 还指着已删的原 op（cea4f7957 编译器 panic）
        if let Some((and, x, y)) = split_root::<E>(e.rw(), r.condition) {
            let logic = e.rw().ssa().value(r.condition).defining_op();
            let (Some(dx), Some(dy)) = (e.rw().ssa().value(x).defining_op(), e.rw().ssa().value(y).defining_op()) else { return false };
            let (Some(cx), Some(cy)) = (int_compare(e.rw().ssa(), dx), int_compare(e.rw().ssa(), dy)) else { return false };
            let (Some(ta), Some(fa)) = (pass_args(e, &r.true_dest_operands), pass_args(e, &r.false_dest_operands)) else { return false };
            let Some((fx, condx)) = icmp(e, &cx) else { return false };
            let testx = e.settle(Test::Flags(fx, condx));
            let cont = e.rw().split_block(op);
            if and {
                e.cond_jump(testx, true, (r.false_dest, fa.clone()), (cont, Vec::new()), At::End(from));
            } else {
                e.cond_jump(testx, false, (r.true_dest, ta.clone()), (cont, Vec::new()), At::End(from));
            }
            let Some((fy, condy)) = icmp(e, &cy) else { return false };
            let weights = r.branch_weights.as_ref().and_then(|a| a.ints()).and_then(|v| (v.len() == 2).then(|| (v[0], v[1])));
            branch(e, op, cont, Test::Flags(fy, condy), (r.true_dest, ta), (r.false_dest, fa), weights);
            if let Some(d) = logic {
                erase_if_dead(e, d);
            }
            erase_if_dead(e, dx);
            erase_if_dead(e, dy);
            return true;
        }
        let cmp = e.rw().ssa().value(r.condition).defining_op().filter(|&d| fused_into_branch::<E>(e.rw(), d) == Some(op) || flag_users::<E>(e.rw(), d, false));
        let ic = cmp.and_then(|d| int_compare(e.rw().ssa(), d));
        // 浮点比较里要两个条件的不合成
        let fc = cmp
            .and_then(|d| e.rw().ssa().op(d).get::<llvm::FCmpOp>())
            .and_then(|c| fcmp_single::<E>(c.predicate).map(|(cond, swap)| (c, cond, swap)));
        // 条件是比较的与 / 或（[`chain_root`]）：`cmp` + `ccmp` 链
        let chain = chain_root::<E>(e.rw(), r.condition);
        // 试验开关（验证中，默认关）：条件是 i1 值本身（不是合进跳转的比较，如循环里的标志）：按第 0 位跳（i1 只有第 0 位
        // 有定义），条件是取反 `xor c, true` 时剥掉、两个去向对调（同 LLVM 的 `tbz w, #0`；json next_entry_seed 里
        // `and; mov #1; eor; cbz` → 一条）
        // `tbz` 只能跳 ±32KB（`b.cond` 是 ±1MB），没有分支放宽：只在不大的函数里用（llvm op 不过 3000 个，机器码远不到
        // 8192 条）。数到上限就停，大函数里每个跳转不会都数一遍
        let near = |rw: &crate::Rewriter<'_, '_>| {
            const SMALL: usize = 3000;
            let ssa = rw.ssa();
            ssa.op(op).ancestors().find(|&o| ssa.op(o).is::<llvm::LLVMFuncOp>() || ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).is_some_and(|f| ssa.op(f).preorder().take(SMALL + 1).count() <= SMALL)
        };
        let i1bit = if E::FEATURES.bit_test && !chain && ic.is_none() && fc.is_none() && e.exp().brbit && near(e.rw()) {
            match not_of(e.rw(), r.condition) {
                Some(c) => Some((c, true, e.rw().ssa().value(r.condition).defining_op())),
                None => Some((r.condition, false, None)),
            }
        } else {
            None
        };
        // 试验开关（验证中，默认关）：合进跳转的 `icmp eq / ne x, 0`：`cbz` / `cbnz x`（`eq` 时两个去向对调），不先 `cmp #0`
        // （json format_escaped_str 每字节的 `ldrb; cmp w, #0; b.eq` → `cbz`）。窄整数要已知零扩展（高位不定时不能整个判零）
        let zero_test = if !chain && e.exp().cbz {
            ic.as_ref().and_then(|c| {
                let eq = match c.predicate {
                    ICmpPredicate::Eq => true,
                    ICmpPredicate::Ne => false,
                    _ => return None,
                };
                let x = if e.const_int(c.rhs) == Some(0) {
                    c.lhs
                } else if e.const_int(c.lhs) == Some(0) {
                    c.rhs
                } else {
                    return None;
                };
                let w = value_width(e, x)?;
                let v = e.get(x)?;
                (w == 32 || w == 64 || (w < 32 && e.zero_extended(v, w))).then_some((v, eq))
            })
        } else {
            None
        };
        // 试验开关（验证中，默认关，MLIRUNO_EXP_TBZBIT）：合进跳转的单个位测试直接 `tbz` / `tbnz`：`icmp eq / ne (and x, 2^k), 0`
        // 测第 k 位，`icmp slt x, 0` / `icmp sgt x, -1` 测符号位（窄整数测它自己宽度的最高位，与高位怎么扩展无关）。
        // hashbrown reserve_rehash 的控制字节 `ldrb; and #0x80; sxtb; cmp #0; b.ne` → `ldrb; tbnz w, #7`。给出（值，位，位为 1 时走真去向）
        let bit_test = if E::FEATURES.bit_test && !chain && zero_test.is_none() && e.exp().tbzbit && near(e.rw()) {
            ic.as_ref().and_then(|c| {
                let w = value_width(e, c.lhs)?;
                match c.predicate {
                    ICmpPredicate::Eq | ICmpPredicate::Ne => {
                        let (x, z) = if e.const_int(c.rhs) == Some(0) { (c.lhs, true) } else { (c.rhs, e.const_int(c.lhs) == Some(0)) };
                        if !z {
                            return None;
                        }
                        let a = e.rw().ssa().value(x).defining::<llvm::AndOp>()?;
                        let (y, m) = match (e.const_int(a.rhs), e.const_int(a.lhs)) {
                            (Some(m), _) => (a.lhs, m),
                            (_, Some(m)) => (a.rhs, m),
                            _ => return None,
                        };
                        // 常量按宽度截断看（i8 的 -128 即 0x80）
                        let m = if w < 64 { (m as u64) & ((1u64 << w) - 1) } else { m as u64 };
                        if !m.is_power_of_two() {
                            return None;
                        }
                        Some((e.get(y)?, m.trailing_zeros() as u8, c.predicate == ICmpPredicate::Ne, Some(x)))
                    }
                    ICmpPredicate::Slt if e.const_int(c.rhs) == Some(0) => Some((e.get(c.lhs)?, (w - 1) as u8, true, None)),
                    ICmpPredicate::Sgt if e.const_int(c.rhs) == Some(-1) => Some((e.get(c.lhs)?, (w - 1) as u8, false, None)),
                    _ => None,
                }
            })
        } else {
            None
        };
        let test = if let Some((v, _)) = zero_test {
            Test::Nonzero(v)
        } else if let Some((v, bit, _, _)) = bit_test {
            Test::Bit(v, bit)
        } else if let Some((c, _, _)) = i1bit {
            let Some(v) = e.get(c) else { return false };
            // 值是规范化 i1 的 `and x, #1`（如参数、块参数）：直接测 `x` 的第 0 位，`and` 没人用了收尾删掉。它的使用者只有
            // 转回 llvm 类型的 cast（给还没转换的使用者备着）时也算
            let ssa = e.rw().ssa();
            let only_casts = ssa.value(v).uses().iter().all(|u| ssa.op(u.op).is::<mlirformat::dialects::builtin::UnrealizedConversionCast>());
            match e.single_bit(v) {
                Some((x, 0)) if only_casts => Test::Bit(x, 0),
                _ => Test::Bit(v, 0),
            }
        } else if chain {
            let Some((flags, cond)) = emit_chain(e, r.condition) else { return false };
            Test::Flags(flags, cond)
        } else if let Some(c) = ic {
            let Some((flags, cond)) = icmp(e, &c) else { return false };
            Test::Flags(flags, cond)
        } else if let Some((c, cond, swap)) = fc {
            let Some(flags) = fcmp_flags(e, &c, swap) else { return false };
            Test::Flags(flags, cond)
        } else {
            let Some(c) = e.get(r.condition) else { return false };
            e.branch_test(c)
        };
        // 条件链的节点由 [`erase_chain`] 删
        let dead = if (matches!(test, Test::Flags(..) | Test::Bit(..)) || zero_test.is_some() || bit_test.is_some()) && !chain { cmp } else { None };
        // 块参数的拷贝不改标志，可以放在比较之后
        let (Some(ta), Some(fa)) = (pass_args(e, &r.true_dest_operands), pass_args(e, &r.false_dest_operands)) else { return false };
        let weights = r.branch_weights.as_ref().and_then(|a| a.ints()).and_then(|v| (v.len() == 2).then(|| (v[0], v[1])));
        if i1bit.is_some_and(|(_, neg, _)| neg) || zero_test.is_some_and(|(_, eq)| eq) || bit_test.is_some_and(|(_, _, set_true, _)| !set_true) {
            branch(e, op, from, test, (r.false_dest, fa), (r.true_dest, ta), weights.map(|(x, y)| (y, x)));
        } else {
            branch(e, op, from, test, (r.true_dest, ta), (r.false_dest, fa), weights);
        }
        if chain {
            erase_chain(e, r.condition);
        }
        // 剥掉的取反没人用了就删
        if let Some((_, _, Some(x))) = i1bit {
            erase_if_dead(e, x);
        }
        // 合成进跳转的比较没人用了才删（还有使用者时留给它自己的规则）
        if let Some(d) = dead
            && let ssa = e.rw().ssa()
            && !ssa.op(d).results().iter().any(|&v| ssa.value(v).has_uses())
        {
            e.rw().erase(d);
        }
        // 位测试合进跳转后 `and` 没人用了就删
        if let Some((_, _, _, Some(x))) = bit_test
            && let Some(d) = e.rw().ssa().value(x).defining_op()
        {
            erase_if_dead(e, d);
        }
        true
    }
}

impl<'a> Select<'a> for llvm::SwitchOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let ty = e.rw().ssa().value(r.value).ty();
        let wide = wide_of::<E>(ty);
        let Some(w) = (if wide { Some(2 * E::XLEN) } else { E::width_of(ty) }) else { return false };
        let Some(ks) = (if wide { case_values_wide(&r.case_values) } else { case_values(&r.case_values).map(|v| v.into_iter().map(i128::from).collect()) }) else {
            return false;
        };
        let sizes = r.case_operand_segments.ints().unwrap_or_default();
        if ks.len() != r.case_destinations.len() {
            return false;
        }
        let Some(mut from) = e.rw().ssa().op(op).parent_block() else { return false };
        let sw3 = e.exp().sw3way;
        if !wide && let Some(t) = three_way_switch(e.rw().ssa(), op, sw3) {
            return switch_three_way(e, op, from, r, t, &ks, w, &sizes);
        }
        // 试验开关（验证中，默认关）：比较值已经零扩展（json parse_whitespace 的 `match b { b' ' | b'\n' | … }`）
        let mut zx = false;
        let (v, halves) = if wide {
            let Some(p) = e.pair(r.value) else { return false };
            (p.0, Some(p))
        } else {
            let Some(v) = e.get(r.value) else { return false };
            // 二分用有符号比较：窄值显式按位宽符号扩展一次（取数、zext 等来的可能是零扩展的，不依赖约定）；已经零扩展的
            // 窄值（`ldrb` 读的字节）不扩展，case 常量按无符号截断（[`zx`]）
            // 只在按无符号截断不让 case 值更散时（`-4..=1` 这类有符号枚举值截断后成了 `252..=255, 0, 1`，查不了表）
            let span = |f: &dyn Fn(i64) -> i64| {
                let ks: Vec<i64> = ks.iter().map(|&k| f(k as i64)).collect();
                ks.iter().max().copied().unwrap_or(0) - ks.iter().min().copied().unwrap_or(0)
            };
            let mask = (1i64 << w.min(62)) - 1;
            let tighter = w < 32 && span(&|k| k & mask) <= span(&|k| normalize(k, w));
            zx = tighter && e.exp().swzx && e.zero_extended(v, w);
            let v = if (ks.len() > BISECT_MIN || E::HighBits::ANYEXT) && w < E::XLEN && !zx { e.sext(v, w) } else { v };
            (v, None)
        };
        // case 常量规范化：零扩展的比较值按无符号截断（两边都非负，二分的有符号比较同样对）；否则按位宽符号扩展
        let norm = |k: i64| if zx { k & ((1i64 << w) - 1) } else { normalize(k, w) };
        // 先在原块里备好各分支的比较值（放不进立即数的）与块参数
        let mut cases = Vec::with_capacity(ks.len());
        let mut pos = 0usize;
        for (i, (&k, &d)) in ks.iter().zip(&r.case_destinations).enumerate() {
            let n = usize::try_from(sizes.get(i).copied().unwrap_or(0)).unwrap_or(0);
            let Some(args) = r.case_operands.get(pos..pos + n).and_then(|vs| pass_args(e, vs)) else { return false };
            pos += n;
            let key = if halves.is_some() { 0 } else { norm(k as i64) };
            let (lhs, rhs) = match halves {
                Some((lo, hi)) => {
                    let mut half = |v, k: i64| {
                        if k == 0 {
                            v
                        } else {
                            let c = e.li(k);
                            e.xor(v, c)
                        }
                    };
                    let x = half(lo, k as i64);
                    let y = half(hi, (k >> E::XLEN) as i64);
                    (e.or(x, y), Err(0))
                }
                None => {
                    let k = norm(k as i64);
                    (v, if E::imm_arith(k) { Err(k) } else { Ok(e.li(k)) })
                }
            };
            cases.push((lhs, rhs, d, args, key));
        }
        let Some(default_args) = pass_args(e, &r.default_operands) else { return false };
        let eq = E::EQ;
        // 区间比较只在比较值已按位宽规范（符号扩展过，或本来就是整宽）时
        let extended = ks.len() > BISECT_MIN || E::HighBits::ANYEXT || w >= E::XLEN;
        // 试验开关（验证中，默认关）：所有 case 去同一处、值在 64 位之内时按位测试（同 LLVM SwitchLowering 的 bit test）
        if !wide && extended && e.exp().swbit && let Some((base, top, mask)) = bit_cluster::<E>(&cases) {
            switch_bits(e, op, from, v, cases, (r.default_destination, default_args), base, top, mask);
            return true;
        }
        if !wide && extended && let Some(rs) = clusters(&cases) {
            ranges(e, op, from, v, cases, rs, (r.default_destination, default_args));
            return true;
        }
        if let Some(br_table) = E::JUMP_TABLE && !wide && let Some((lo, span)) = dense(&cases) {
            table(e, br_table, op, from, v, cases, (r.default_destination, default_args), lo, span);
            return true;
        }
        // 正好 3 个 case（值已按位宽规范）也先切一刀：{最小} | {其余两个}（同 LLVM 的 `cmp #a; b.le`）：落在 default 那一侧的
        // 值（如 regex epsilon_closure 按状态种类分派里的非 ε 状态）少比两次
        if !wide && (cases.len() > BISECT_MIN || (cases.len() == 3 && extended)) {
            bisect(e, op, from, cases, (r.default_destination, default_args));
            return true;
        }
        for (v, rhs, d, args, _) in cases {
            let cont = e.rw().split_block(op);
            let end = At::End(from);
            let flags = e.cmp_at(v, rhs, end);
            e.cond_jump(Test::Flags(flags, eq), false, (d, args), (cont, Vec::new()), end);
            from = cont;
        }
        jump(e, from, (r.default_destination, default_args), At::Before(op));
        e.rw().erase(op);
        true
    }
}

/// 三路比较值 `zext (icmp sgt x, c) - zext (icmp slt x, c)`（Rust `Ord::cmp` 物化出的 `Ordering`；`ugt` / `ult` 为无符号），
/// 两个 zext、两个比较都只给它用：（x，c，有符号）
fn three_way(ssa: &mlirformat::SsaCfg<'_>, v: ValueId) -> Option<(ValueId, ValueId, bool)> {
    let s = ssa.value(v).defining::<llvm::SubOp>()?;
    let side = |v: ValueId| -> Option<llvm::ICmpOp> {
        let z = ssa.value(v).defining::<llvm::ZExtOp>()?;
        (ssa.value(v).uses().len() == 1 && ssa.value(z.arg).uses().len() == 1).then_some(())?;
        ssa.value(z.arg).defining::<llvm::ICmpOp>()
    };
    let (g, l) = (side(s.lhs)?, side(s.rhs)?);
    if (g.lhs, g.rhs) != (l.lhs, l.rhs) {
        return None;
    }
    match (g.predicate, l.predicate) {
        (ICmpPredicate::Sgt, ICmpPredicate::Slt) => Some((g.lhs, g.rhs, true)),
        (ICmpPredicate::Ugt, ICmpPredicate::Ult) => Some((g.lhs, g.rhs, false)),
        _ => None,
    }
}

/// 试验开关（验证中，默认关，MLIRUNO_EXP_SW3WAY）：`switch` 的值是只给它用的三路比较（[`three_way`]）、case 都在 `{-1, 0, 1}` 里
/// （json BTreeMap insert 按键比较后 `match ord { Less => .., Equal => .., Greater => .. }`）：（x，c，有符号）。不物化
/// `Ordering`，直接 `cmp x, c` 按 `lt` / `eq` / `gt` 跳（`cset; cset; sub; sxtb; cmn; b.eq; cmp; b.eq` → `cmp; b.lt; cmp; b.eq`）
fn three_way_switch(ssa: &mlirformat::SsaCfg<'_>, op: OpId, on: bool) -> Option<(ValueId, ValueId, bool)> {
    if !on {
        return None;
    }
    let s = ssa.op(op).get::<llvm::SwitchOp>()?;
    if ssa.value(s.value).uses().len() != 1 {
        return None;
    }
    let w = ssa.value(s.value).ty().int_width()?.0;
    let ks = case_values(&s.case_values)?;
    ks.iter().all(|&k| (-1..=1).contains(&normalize(k, w))).then_some(())?;
    three_way(ssa, s.value)
}

/// 三路比较 op（sub、两个 zext、两个比较）的使用者是 [`three_way_switch`] 认得的 `switch`：放第 1 轮，`switch` 先认出整条
pub(crate) fn three_way_part(ssa: &mlirformat::SsaCfg<'_>, o: OpId, on: bool) -> bool {
    let only_user = |v: ValueId| {
        let u = ssa.value(v).uses();
        (u.len() == 1).then(|| u[0].op)
    };
    let mut cur = o;
    for _ in 0..3 {
        let op = ssa.op(cur);
        if op.is::<llvm::SwitchOp>() {
            return cur != o && three_way_switch(ssa, cur, on).is_some();
        }
        if !(op.is::<llvm::SubOp>() || op.is::<llvm::ZExtOp>() || op.is::<llvm::ICmpOp>()) {
            return false;
        }
        let Some(&r) = op.results().first() else { return false };
        let Some(n) = only_user(r) else { return false };
        cur = n;
    }
    ssa.op(cur).is::<llvm::SwitchOp>() && three_way_switch(ssa, cur, on).is_some()
}

/// [`three_way_switch`] 认出的 `switch`：每个 case 一次 `cmp x, c` + 条件跳（-1 → 小于、0 → 相等、1 → 大于），都不中走 default；
/// 三路比较的 sub / zext / icmp 没人用了删掉
#[allow(clippy::too_many_arguments)]
fn switch_three_way<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, mut from: BlockId, r: &llvm::SwitchOp, (x, c, signed): (ValueId, ValueId, bool), ks: &[i128], w: u32, sizes: &[i64]) -> bool {
    let Some(xv) = e.get(x) else { return false };
    let rhs = match e.const_int(c) {
        Some(k) if E::imm_arith(k) => Err(k),
        _ => match e.get(c) {
            Some(v) => Ok(v),
            None => return false,
        },
    };
    let mut cases = Vec::with_capacity(ks.len());
    let mut pos = 0usize;
    for (i, (&k, &d)) in ks.iter().zip(&r.case_destinations).enumerate() {
        let n = usize::try_from(sizes.get(i).copied().unwrap_or(0)).unwrap_or(0);
        let Some(args) = r.case_operands.get(pos..pos + n).and_then(|vs| pass_args(e, vs)) else { return false };
        pos += n;
        let cond = match normalize(k as i64, w) {
            -1 => E::cc(if signed { ICmpPredicate::Slt } else { ICmpPredicate::Ult }),
            0 => E::EQ,
            _ => E::cc(if signed { ICmpPredicate::Sgt } else { ICmpPredicate::Ugt }),
        };
        cases.push((cond, d, args));
    }
    let Some(default_args) = pass_args(e, &r.default_operands) else { return false };
    let sub = e.rw().ssa().value(r.value).defining_op();
    for (cond, d, args) in cases {
        let cont = e.rw().split_block(op);
        let end = At::End(from);
        let flags = e.cmp_at(xv, rhs, end);
        e.cond_jump(Test::Flags(flags, cond), false, (d, args), (cont, Vec::new()), end);
        from = cont;
    }
    jump(e, from, (r.default_destination, default_args), At::Before(op));
    e.rw().erase(op);
    if let Some(s) = sub {
        let parts: Vec<OpId> = {
            let ssa = e.rw().ssa();
            let zs: Vec<OpId> = ssa.op(s).operands().iter().filter_map(|&v| ssa.value(v).defining_op()).collect();
            let cs: Vec<OpId> = zs.iter().flat_map(|&z| ssa.op(z).operands().to_vec()).filter_map(|v| ssa.value(v).defining_op()).collect();
            core::iter::once(s).chain(zs).chain(cs).collect()
        };
        for p in parts {
            erase_if_dead(e, p);
        }
    }
    true
}

/// case 多于这么多个时按二分比较（同 LLVM 的 `SwitchLowering`：先按值二分，剩下不多于这么多个的逐个比较）
const BISECT_MIN: usize = 3;

/// 跳转表至少这么多个 case（同 LLVM `-min-jump-table-entries` 的缺省 4）
const TABLE_MIN: usize = 4;
/// 跳转表至多这么多项
const TABLE_MAX: i128 = 4096;
/// 跳转表的密度下限（case 数 / 表长，百分比；同 LLVM 非 optsize 的 40%）
const TABLE_DENSITY: i128 = 40;

/// 去向（连同实参）相同、值连续的 case 合成区间（同 LLVM `SwitchLowering` 的 range cluster）：合并后至多
/// [`BISECT_MIN`] 段、且确实有合并时，按段的长度从长到短给出（下标为 `cases` 里该段第一个 case，段的值 `[a, b]`）
fn clusters(cases: &[Case]) -> Option<Vec<(usize, i64, i64)>> {
    let mut order: Vec<usize> = (0..cases.len()).collect();
    order.sort_by_key(|&i| cases[i].4);
    let mut rs: Vec<(usize, i64, i64)> = Vec::new();
    for i in order {
        let c = &cases[i];
        match rs.last_mut() {
            Some((j, _, b)) if c.4 == b.wrapping_add(1) && cases[*j].2 == c.2 && cases[*j].3 == c.3 => *b = c.4,
            _ => rs.push((i, c.4, c.4)),
        }
    }
    if rs.len() >= cases.len() || rs.len() > BISECT_MIN {
        return None;
    }
    rs.sort_by_key(|&(_, a, b)| core::cmp::Reverse(i128::from(b) - i128::from(a)));
    Some(rs)
}

/// 按段逐个比较：单个值照常比相等；区间 `[a, b]` 用 `v - a` 无符号不大于 `b - a`（同 LLVM `sub; cmp; b.ls`）；都不中走 default
/// 位测试的条件：至少 3 个 case、都去同一处（同样的实参）、最大最小值差不到 `xlen`：（减去的下界，下标上界，位掩码）。
/// 值都在 `0..xlen` 里时下界取 0，省掉减法（同 LLVM）
fn bit_cluster<'s, 'a: 's, E: ISel<'s, 'a>>(cases: &[Case]) -> Option<(i64, i64, u64)> {
    let xlen = E::XLEN;
    let first = cases.first()?;
    if cases.len() < 3 || cases.iter().any(|c| c.2 != first.2 || c.3 != first.3) {
        return None;
    }
    let lo = cases.iter().map(|c| c.4).min()?;
    let hi = cases.iter().map(|c| c.4).max()?;
    let n = i128::from(xlen);
    let base = if lo >= 0 && i128::from(hi) < n {
        0
    } else if i128::from(hi) - i128::from(lo) < n {
        lo
    } else {
        return None;
    };
    let mask = cases.iter().fold(0u64, |m, c| m | 1u64 << (c.4 - base) as u32);
    Some((base, hi - base, mask))
}

/// 按位测试：`idx = v - base`，无符号大于 `top` 走 default；否则看掩码的第 `idx` 位，是 1 去 case 的去向（同 LLVM 的
/// `cmp; b.hi; lsr; tst; b.ne`）。不在范围里的值大多比一次就出去（json 跳空白时非空白字符一条比较一条跳转）
#[allow(clippy::too_many_arguments)]
fn switch_bits<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, from: BlockId, v: ValueId, cases: Vec<Case>, default: Dest, base: i64, top: i64, mask: u64) {
    let (_, _, d, args, _) = cases[0].clone();
    let idx = if base == 0 {
        v
    } else if E::imm_arith(base.wrapping_neg()) {
        e.add_imm(v, base.wrapping_neg())
    } else {
        let k = e.li(base);
        e.sub(v, k)
    };
    let rhs = if E::imm_arith(top) { Err(top) } else { Ok(e.li(top)) };
    let body = e.rw().split_block(op);
    let end = At::End(from);
    let flags = e.cmp_at(idx, rhs, end);
    e.cond_jump(Test::Flags(flags, E::cc(ICmpPredicate::Ugt)), false, default.clone(), (body, Vec::new()), end);
    // 下面这些插在 op 之前（op 已在 `body` 里）
    let m = e.li(mask as i64);
    let t = e.lshr_var(m, idx);
    let bit = e.and_imm(t, 1);
    let test = e.branch_test(bit);
    e.cond_jump(test, false, (d, args), default, At::Before(op));
    e.rw().erase(op);
}

fn ranges<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, mut from: BlockId, v: ValueId, cases: Vec<Case>, rs: Vec<(usize, i64, i64)>, default: Dest) {
    for (i, a, b) in rs {
        let (lhs, rhs, d, args, _) = cases[i].clone();
        // 减出下标先在本块里算好（插在 op 之前，拆块之后 op 就不在本块了）
        let (lhs, rhs, cc) = if a == b {
            (lhs, rhs, E::EQ)
        } else {
            let idx = if E::imm_arith(a.wrapping_neg()) {
                e.add_imm(v, a.wrapping_neg())
            } else {
                let k = e.li(a);
                e.sub(v, k)
            };
            let n = b.wrapping_sub(a);
            (idx, if E::imm_arith(n) { Err(n) } else { Ok(e.li(n)) }, E::cc(ICmpPredicate::Ule))
        };
        let cont = e.rw().split_block(op);
        let end = At::End(from);
        let flags = e.cmp_at(lhs, rhs, end);
        let test = Test::Flags(flags, cc);
        e.cond_jump(test, false, (d, args), (cont, Vec::new()), end);
        from = cont;
    }
    jump(e, from, default, At::Before(op));
    e.rw().erase(op);
}

/// case 值稠密到能查表：（最小值，表长）
fn dense(cases: &[Case]) -> Option<(i64, i64)> {
    if cases.len() < TABLE_MIN {
        return None;
    }
    let lo = cases.iter().map(|c| c.4).min()?;
    let hi = cases.iter().map(|c| c.4).max()?;
    let span = i128::from(hi) - i128::from(lo) + 1;
    (span <= TABLE_MAX && cases.len() as i128 * 100 >= span * TABLE_DENSITY).then_some((lo, span as i64))
}

/// switch 查表（同 LLVM 的跳转表）：`idx = v - lo`，无符号大于 `span - 1` 走 default，否则按 `idx` 查表；表里没有 case 的项是 default。
/// 表项不带实参：带块参数的去向（同一去向同一组实参共用一个）经一个只有一条跳转的跳板块传参（同 LLVM 拆开表的临界边放 phi 拷贝）
#[allow(clippy::too_many_arguments)]
fn table<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, br_table: fn(&mut E, ValueId, Vec<BlockId>, At), op: OpId, from: BlockId, v: ValueId, cases: Vec<Case>, default: Dest, lo: i64, span: i64) {
    let idx = if lo == 0 {
        v
    } else if E::imm_arith(lo.wrapping_neg()) {
        e.add_imm(v, lo.wrapping_neg())
    } else {
        let k = e.li(lo);
        e.sub(v, k)
    };
    let last = span - 1;
    let rhs = if E::imm_arith(last) { Err(last) } else { Ok(e.li(last)) };
    // 表体紧跟在比较之后（落空），跳板块再往后
    let body = e.rw().split_block(op);
    let mut pads: Vec<(Dest, BlockId)> = Vec::new();
    let mut pad = |e: &mut E, d: Dest| -> BlockId {
        if d.1.is_empty() {
            return d.0;
        }
        if let Some(&(_, b)) = pads.iter().find(|(x, _)| *x == d) {
            return b;
        }
        let b = e.rw().split_block(op);
        pads.push((d, b));
        b
    };
    // 条件已知在 `[0, m]` 里（`b & 15` 一类）：表补到覆盖整段（多出的项去 default，至多补到原长的两倍），就不用查范围，
    // 直接落进表体（同 LLVM 按已知位省掉界检查）
    let full = if lo <= 0 {
        e.known_max(v).map(|m| i128::from(m) - i128::from(lo) + 1).filter(|&n| n <= 2 * i128::from(span) && n <= TABLE_MAX)
    } else {
        None
    };
    let len = full.map_or(span as usize, |n| (n as usize).max(span as usize));
    let holes = cases.len() < len;
    let hole = if holes { pad(e, default.clone()) } else { default.0 };
    let mut targets = alloc::vec![hole; len];
    for c in cases {
        targets[(c.4 - lo) as usize] = pad(e, (c.2, c.3));
    }
    let end = At::End(from);
    let covered = full.is_some();
    if covered {
        jump(e, from, (body, Vec::new()), end);
    } else {
        let flags = e.cmp_at(idx, rhs, end);
        e.cond_jump(Test::Flags(flags, E::cc(ICmpPredicate::Ugt)), false, default, (body, Vec::new()), end);
    }
    br_table(e, idx, targets, At::End(body));
    for (d, b) in pads {
        e.jump(d, false, At::End(b));
    }
    e.rw().erase(op);
}

/// 二分比较的一步（按块的布局次序排好）
enum Step {
    /// 与第 `case` 个 case 的值比较：小于时落空到下一块（左半），不小于时跳到第 `right` 步的块（右半）
    Pivot { case: usize, right: usize },
    /// 与第 `case` 个 case 的值比较相等则跳到它的去向，否则落空到下一块
    Case(usize),
    /// 跳到 default
    Default,
}

/// `cases[lo..hi]`（按值升序）的步骤按先序排进 `steps`；不多于 `leaf` 个时逐个比较
fn plan(steps: &mut Vec<Step>, lo: usize, hi: usize, leaf: usize) {
    if hi - lo <= leaf {
        steps.extend((lo..hi).map(Step::Case));
        steps.push(Step::Default);
        return;
    }
    let mid = lo + (hi - lo) / 2;
    let at = steps.len();
    steps.push(Step::Pivot { case: mid, right: 0 });
    plan(steps, lo, mid, leaf);
    let right = steps.len();
    steps[at] = Step::Pivot { case: mid, right };
    plan(steps, mid, hi, leaf);
}

/// 一个 case：（比较的值，右边：寄存器或立即数，去向，块参数，规范化后的值）
type Case = (ValueId, Result<ValueId, i64>, BlockId, Vec<ValueId>, i64);

/// switch 按 case 值二分：值已按位宽符号扩展到 64 位（见 `Switch` 规则），用有符号比较。先在 switch 处一次切出所有要用的块（布局次序同
/// [`plan`] 的先序，落空的边都连到布局上的下一块），再逐块填比较与跳转
fn bisect<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, from: BlockId, mut cases: Vec<Case>, default: Dest) {
    cases.sort_by_key(|c| c.4);
    let mut steps = Vec::new();
    let leaf = if cases.len() == 3 { 2 } else { BISECT_MIN };
    plan(&mut steps, 0, cases.len(), leaf);
    let mut blocks = alloc::vec![from];
    for _ in 1..steps.len() {
        blocks.push(e.rw().split_block(op));
    }
    e.rw().erase(op);
    let eq = E::EQ;
    let ge = E::cc(ICmpPredicate::Sge);
    for (i, s) in steps.iter().enumerate() {
        let end = At::End(blocks[i]);
        match *s {
            Step::Pivot { case, right } => {
                let (v, rhs) = (cases[case].0, cases[case].1);
                let flags = e.cmp_at(v, rhs, end);
                e.cond_jump(Test::Flags(flags, ge), false, (blocks[right], Vec::new()), (blocks[i + 1], Vec::new()), end);
            }
            Step::Case(c) => {
                let (v, rhs, d) = (cases[c].0, cases[c].1, cases[c].2);
                let args = core::mem::take(&mut cases[c].3);
                let flags = e.cmp_at(v, rhs, end);
                e.cond_jump(Test::Flags(flags, eq), false, (d, args), (blocks[i + 1], Vec::new()), end);
            }
            Step::Default => {
                let fall = blocks.get(i + 1) == Some(&default.0);
                e.jump((default.0, default.1.clone()), fall, end);
            }
        }
    }
}

/// 登记本文件的规则（目标 `T`）
/// cf.cond_br：与 llvm.cond_br 同一段选法
impl<'a> Select<'a> for cf::CondBr {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        llvm::CondBrOp {
            condition: self.condition,
            true_dest: self.true_dest,
            true_dest_operands: self.true_dest_operands.clone(),
            false_dest: self.false_dest,
            false_dest_operands: self.false_dest_operands.clone(),
            branch_weights: self.branch_weights.clone(),
            ..Default::default()
        }
        .select(op, e)
    }
}

/// cf.br：同 llvm.br
impl<'a> Select<'a> for cf::Br {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        llvm::BrOp { dest: self.dest, dest_operands: self.dest_operands.clone(), ..Default::default() }.select(op, e)
    }
}

/// cf.switch：同 llvm.switch（case 值的读法一样，见 [`case_values`]）
impl<'a> Select<'a> for cf::Switch {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        llvm::SwitchOp {
            value: self.flag,
            default_operands: self.default_operands.clone(),
            case_operands: self.case_operands.clone(),
            case_values: self.case_values.clone(),
            case_operand_segments: self.case_operand_segments.clone(),
            default_destination: self.default_destination,
            case_destinations: self.case_destinations.clone(),
            ..Default::default()
        }
        .select(op, e)
    }
}

/// cf 的控制流走公共的 Select（arith → 目标直接选）
pub(crate) fn register_cf<T: ISelTarget>(t: &mut RuleTable, target: T) {
    t.add(SelectRule::<T, cf::Br>::new(target)).add(SelectRule::<T, cf::CondBr>::new(target)).add(SelectRule::<T, cf::Switch>::new(target));
}

pub(crate) fn register<T: ISelTarget>(t: &mut RuleTable, target: T) {
    t.add(SelectRule::<T, llvm::BrOp>::new(target)).add(SelectRule::<T, llvm::CondBrOp>::new(target)).add(SelectRule::<T, llvm::SwitchOp>::new(target));
}

/// 落地块 `lp`（llvm.landingpad）所在函数的 personality 与是否 catch-all（有 catch 子句）；各目标据此建自己的落地标记
pub(crate) fn landing_info(ssa: &mlirformat::SsaCfg<'_>, lp: OpId) -> Option<(alloc::string::String, bool)> {
    let r = ssa.op(lp).get::<llvm::LandingpadOp>()?;
    let f = ssa.op(lp).ancestors().find_map(|o| ssa.op(o).get::<llvm::LLVMFuncOp>())?;
    let Some(mlircontext::Attribute::SymbolRef(path)) = &f.personality else { return None };
    Some((alloc::string::String::from(&**path.last()?), !r.operand.is_empty()))
}

/// 结构体 `v` 的第 0 个字段从哪来（看至多 8 层 `insertvalue`）：`Ok` 是已转换的值（落地块结果的类型转换的第 0 个输入），
/// `Err` 是还要取转换后值的 llvm 值（`insertvalue` 放进第 0 项的值）
pub(crate) fn field0_source(ssa: &mlirformat::SsaCfg<'_>, mut v: ValueId) -> Option<Result<ValueId, ValueId>> {
    for _ in 0..8 {
        if let Some(c) = ssa.value(v).defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>()
            && let [p, _] = c.inputs[..]
        {
            return Some(Ok(p));
        }
        let iv = ssa.value(v).defining::<llvm::InsertValueOp>()?;
        if iv.position.ints().and_then(|p| p.first().copied()) == Some(0) {
            return Some(Err(iv.value));
        }
        v = iv.container;
    }
    None
}
