//! 控制流的选指令规则：`br`、`cond_br`、`switch`、`return`、`call`、`unreachable`。不是 pass。
//!
//! - 跳到布局上的下一块用 `aarch64.fallthrough`（不出指令），否则 `b`。
//! - `cond_br`：条件是同块里只给它用的 `icmp` / `fcmp` 时合成 `cmp` / `fcmp` + `b.cond`，否则 `cbnz c`。
//!   条件跳转的落空目标必须是下一块：假目标不是下一块而真目标是时把条件取反（条件码最低位取反即逻辑非）、两个目标对调；
//!   都不是时从 `cond_br` 处拆出一块，里面 `b` 到假目标。
//! - `switch`：逐个分支值 `cmp` + `b.eq`，每次比较后拆出一块接着比，最后跳到缺省目标。
//! - 调用约定（AAPCS64）：整数 / 指针实参依次放 `x0`–`x7`，浮点放 `v0`–`v7`（`s` / `d`），用完的依次放栈上
//!   （每个 8 字节）；返回值在 `x0` / `v0`（两个标量的结构体按字段放 `x0`/`x1`、`v0`/`v1`）。窄整数的实参与返回值
//!   高位不定（与 RISC-V 不同），收到时按值的约定扩展。`i128` 占一对从偶数编号起的 `x`；带 `llvm.sret` 的首个实参
//!   （放结果的地址）在 `x8`。放进物理寄存器的拷贝作
//!   调用 / 返回指令的隐式读，返回值寄存器作调用的隐式写（同 LLVM MIR）。聚合不做（规则不匹配）。
//! - Apple arm64（[`Darwin`]）与 AAPCS64 的不同：栈上的实参按自身大小对齐、紧挨着放（不是每个 8 字节）；
//!   变参一律放栈上（每个 8 字节，`i128` 16 字节）；带 `llvm.zeroext` 的窄整数实参 / 返回值由调用方 / 被调方零扩展
//!   到 32 位（`signext` 的本来就按约定符号扩展了）。`x18` 保留不分配两边都一样（见寄存器分配）。

use crate::behaviors::IselExp;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, ValueId};
use mlirformat::dialects::aarch64::{self, DataKind, DataReg, Fpr, Gpr, Lo12, PcRel, Symbol};
use mlirformat::dialects::llvm;

use crate::behaviors::Isel as _;
use super::super::Cast;
use super::super::llvm_lower::{Ty, struct_fields, var_fixed};
use super::emit::{Class, Emit, R31, XV};
use crate::{Rewriter, Rule, RuleTable};

/// 参数 / 返回值寄存器的个数（`x0`–`x7`、`v0`–`v7`）
const ARG_REGS: u8 = 8;
/// 返回地址寄存器
const LR: u8 = 30;
/// 放结果的地址（间接返回）的寄存器
const SRET_REG: u8 = 8;

/// 参数属性 `attrs`（`arg_attrs` / `res_attrs`）里第 `i` 个带属性 `name`
/// 试验开关（验证中，默认关，MLIRUNO_EXP_BRSPLIT）：跳转条件是只给它用的 i1 `and` / `or` / `xor c, true` 时拆成一串条件跳转
/// （同 LLVM SelectionDAGBuilder 的 FindMergedConditions）：`cond_br (and a, b), T, F` → `cond_br a, N, F; N: cond_br b, T, F`，
/// `or` 对称，取反就对调两个去向；反复做到拆不动。原来的 `cond_br` 从切开处落进紧跟的新块 N（条件换成第二个操作数），
/// 第二个比较只给它用时一并挪进 N（短路时不算）。miniz find_match 的 `len >= 3 && !(len == 3 && dist >= 8192)`
/// 原来 3 个 `cset` + `and` + `eor` + `cbz`；CCMP3 只认与树，有取反的接不住
pub(super) fn split_conditions(rw: &mut Rewriter<'_, '_>, f: OpId, on: bool) {
    use mlircontext::Type;
    use mlirformat::At;
    if !on {
        return;
    }
    let Some(&region) = rw.ssa().op(f).regions().first() else { return };
    // 只由比较经 and / or 组成的条件树：选指令的 `cmp + ccmp` 链一条就接得住，拆成分支反而多（同 LLVM aarch64 的
    // shouldKeepJumpConditionsTogether）；含取反或别的 i1 值时才拆
    fn cmp_tree(ssa: &mlirformat::SsaCfg<'_>, v: ValueId, depth: u32) -> bool {
        if depth > 4 {
            return false;
        }
        if ssa.value(v).defining::<llvm::ICmpOp>().is_some() || ssa.value(v).defining::<llvm::FCmpOp>().is_some() {
            return true;
        }
        if let Some(a) = ssa.value(v).defining::<llvm::AndOp>() {
            return cmp_tree(ssa, a.lhs, depth + 1) && cmp_tree(ssa, a.rhs, depth + 1);
        }
        if let Some(o) = ssa.value(v).defining::<llvm::OrOp>() {
            return cmp_tree(ssa, o.lhs, depth + 1) && cmp_tree(ssa, o.rhs, depth + 1);
        }
        false
    }
    // 防止意外的死循环：一个函数最多拆这么多次
    for _ in 0..4096 {
        let ssa = rw.ssa();
        // （块，cond_br，条件的定义，种类：0 与、1 或、2 非，两个操作数）
        let mut todo = None;
        for &b in ssa.region(region).blocks() {
            let Some(t) = ssa.block(b).last_op() else { continue };
            let Some(br) = ssa.op(t).get::<llvm::CondBrOp>() else { continue };
            let c = br.condition;
            let v = ssa.value(c);
            let (Some(d), 1) = (v.defining_op(), v.uses().len()) else { continue };
            if ssa.op(d).parent_block() != Some(b) {
                continue;
            }
            let i1 = |x: ValueId| *ssa.value(x).ty() == Type::I1;
            if cmp_tree(ssa, c, 0) {
                continue;
            }
            if let Some(a) = ssa.op(d).get::<llvm::AndOp>()
                && i1(a.lhs) && i1(a.rhs)
            {
                todo = Some((b, t, br, d, 0u8, a.lhs, a.rhs));
            } else if let Some(o) = ssa.op(d).get::<llvm::OrOp>()
                && i1(o.lhs) && i1(o.rhs)
            {
                todo = Some((b, t, br, d, 1, o.lhs, o.rhs));
            } else if let Some(x) = ssa.op(d).get::<llvm::XOrOp>()
                && i1(x.lhs)
            {
                // `xor c, true`（任一边是常量 true）
                let is_true = |v: ValueId| ssa.value(v).defining::<llvm::ConstantOp>().is_some_and(|k| matches!(&k.value, Attribute::Bool(true)) || matches!(&k.value, Attribute::Int { lit, .. } if lit.trim() == "1" || lit.trim() == "-1" || lit.trim() == "true"));
                if is_true(x.rhs) {
                    todo = Some((b, t, br, d, 2, x.lhs, x.lhs));
                } else if is_true(x.lhs) {
                    todo = Some((b, t, br, d, 2, x.rhs, x.rhs));
                }
            }
            if todo.is_some() {
                break;
            }
        }
        let Some((b, t, br, d, kind, a, c)) = todo else { return };
        if kind == 2 {
            // 取反：对调两个去向，条件换成被取反的值
            let flipped = llvm::CondBrOp {
                condition: a,
                true_dest: br.false_dest,
                true_dest_operands: br.false_dest_operands.clone(),
                false_dest: br.true_dest,
                false_dest_operands: br.true_dest_operands.clone(),
                loop_annotation: br.loop_annotation.clone(),
                ..Default::default()
            };
            rw.create(&flipped, t);
            rw.erase(t);
            rw.erase(d);
            continue;
        }
        // 从 cond_br 切开：它落进新块 n（紧跟在 b 后），b 末尾补第一级跳转
        let n = rw.split_block(t);
        let first = if kind == 0 {
            llvm::CondBrOp { condition: a, true_dest: n, false_dest: br.false_dest, false_dest_operands: br.false_dest_operands.clone(), ..Default::default() }
        } else {
            llvm::CondBrOp { condition: a, true_dest: br.true_dest, true_dest_operands: br.true_dest_operands.clone(), false_dest: n, ..Default::default() }
        };
        rw.create_at(&first, At::End(b));
        let second = llvm::CondBrOp { condition: c, branch_weights: None, ..br.clone() };
        let t2 = rw.create(&second, t);
        rw.erase(t);
        rw.erase(d);
        // 第二个条件只给 n 的跳转用、定义在 b 里且没有副作用（比较）：挪进 n
        let ssa = rw.ssa();
        if let Some(def) = ssa.value(c).defining_op()
            && ssa.value(c).uses().len() == 1
            && ssa.op(def).parent_block() == Some(b)
            && (ssa.op(def).is::<llvm::ICmpOp>() || ssa.op(def).is::<llvm::FCmpOp>())
        {
            rw.move_before(def, t2);
        }
    }
}

pub(super) fn has_attr(attrs: Option<&Attribute<'_>>, i: usize, name: &str) -> bool {
    let Some(Attribute::Array(dicts)) = attrs else { return false };
    matches!(dicts.get(i), Some(Attribute::Dict(d)) if d.iter().any(|a| a.name == name))
}

/// aarch64 的调用约定变体：差异方法由具体类型实现（AAPCS64 [`Aapcs64`] / Apple arm64 [`Darwin`]，不同处见本文件开头）
pub(super) trait Abi: Clone + Default + 'static {
    /// 第 `i` 个实参算变参、单独排（全放栈上）；`fixed`：变参调用的固定参数个数
    fn variadic(fixed: Option<usize>, i: usize) -> bool;
    /// 不是向量的实参（类 `c`）放在栈上时占的字节数；`variadic`：它是变参
    fn stack_slot(c: Class, variadic: bool) -> i64;
    /// 返回值的窄整数由被调方扩展到 32 位：（`zeroext`，`signext`），按 `op`（`llvm.return`）所在函数的 `res_attrs`
    fn ret_ext(rw: &Rewriter<'_, '_>, op: OpId) -> (bool, bool);
    /// 实参（`xs[i]` 各部分，类 `classes[i]`）就位前由调用方做的扩展
    fn extend_args(e: &mut Emit<'_, '_, '_>, xs: &mut [Vec<ValueId>], classes: &[Vec<Class>], conv: &Conv<Self>);
}

/// AAPCS64（Linux 等）：栈上实参每个占 8 字节，变参与固定参数一样排，窄整数的高位由使用方扩展
#[derive(Clone, Default)]
pub struct Aapcs64;

impl Abi for Aapcs64 {
    fn variadic(_: Option<usize>, _: usize) -> bool {
        false
    }

    fn stack_slot(_: Class, _: bool) -> i64 {
        8
    }

    fn ret_ext(_: &Rewriter<'_, '_>, _: OpId) -> (bool, bool) {
        (false, false)
    }

    fn extend_args(_: &mut Emit<'_, '_, '_>, _: &mut [Vec<ValueId>], _: &[Vec<Class>], _: &Conv<Self>) {}
}

/// Apple arm64（macOS / iOS）
#[derive(Clone, Default)]
pub struct Darwin;

impl Abi for Darwin {
    fn variadic(fixed: Option<usize>, i: usize) -> bool {
        fixed.is_some_and(|n| i >= n)
    }

    fn stack_slot(c: Class, variadic: bool) -> i64 {
        if variadic { 8 } else { stack_size(c) }
    }

    // 带 `llvm.zeroext` / `llvm.signext` 的窄整数返回值由被调方扩展到 32 位
    fn ret_ext(rw: &Rewriter<'_, '_>, op: OpId) -> (bool, bool) {
        let f = rw.ssa().op(op).parent_op();
        let attrs = f.and_then(|f| rw.ssa().op(f).get::<llvm::LLVMFuncOp>()).and_then(|f| f.res_attrs);
        (has_attr(attrs.as_ref(), 0, "llvm.zeroext"), has_attr(attrs.as_ref(), 0, "llvm.signext"))
    }

    // 带 `llvm.zeroext` / `llvm.signext` 的窄整数扩展到 32 位
    fn extend_args(e: &mut Emit<'_, '_, '_>, xs: &mut [Vec<ValueId>], classes: &[Vec<Class>], conv: &Conv<Self>) {
        for (i, (x, cs)) in xs.iter_mut().zip(classes).enumerate() {
            let at = |v: &[bool]| v.get(i).copied().unwrap_or(false);
            x[0] = ext32(e, x[0], &cs[..], at(&conv.zext), at(&conv.sext));
        }
    }
}

/// 一次调用（或一个函数的入口）用的调用约定
#[derive(Clone, Default)]
pub(super) struct Conv<A> {
    /// 调用约定变体
    abi: core::marker::PhantomData<A>,
    /// 第一个实参是放结果的地址（`llvm.sret`），在 `x8`，不占参数寄存器
    pub(super) sret: bool,
    /// 变参调用：固定参数的个数（下标不小于它的是变参）
    pub(super) fixed: Option<usize>,
    /// 各实参是否带 `llvm.zeroext`（Apple arm64 下由调用方零扩展；缺的当没有）
    pub(super) zext: Vec<bool>,
    /// 各实参是否带 `llvm.signext`（Apple arm64 下由调用方符号扩展到 32 位；高位不定义的约定下才要指令）
    pub(super) sext: Vec<bool>,
}

impl<A: Abi> Conv<A> {
    /// 按参数属性 `attrs`（`arg_attrs`，`n` 个实参）定 `sret` / `zext`
    pub(super) fn of_attrs(attrs: Option<&Attribute<'_>>, n: usize) -> Self {
        Self {
            abi: core::marker::PhantomData,
            sret: has_attr(attrs, 0, "llvm.sret"),
            fixed: None,
            zext: (0..n).map(|i| has_attr(attrs, i, "llvm.zeroext")).collect(),
            sext: (0..n).map(|i| has_attr(attrs, i, "llvm.signext")).collect(),
        }
    }

    /// 第 `i` 个实参是变参（Apple arm64 才区别对待）
    fn variadic(&self, i: usize) -> bool {
        A::variadic(self.fixed, i)
    }
}

/// 值在栈上占的字节数（Apple arm64 按它对齐、紧挨着放）
fn stack_size(c: Class) -> i64 {
    match c {
        Class::X(w) => i64::from(w.div_ceil(8).next_power_of_two().min(8)),
        Class::F32 => 4,
        Class::F64 => 8,
        Class::V { .. } => 16,
    }
}

/// 一个实参放在哪（AAPCS64）
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ArgLoc {
    /// 整数寄存器 `x<n>`
    X(u8),
    /// 浮点寄存器 `v<n>`
    F(u8),
    /// 栈上：调用时 `sp` 起的字节偏移（每个 8 字节）
    Stack(i64),
}

/// 各实参（`vals[i]` 是第 i 个实参的各部分，见 [`Class::parts`]）的位置：整数依次 `x0`–`x7`，浮点依次 `v0`–`v7`，
/// 用完的按次序放栈上（每个 8 字节）。`i128` 占一对从偶数编号起的 `x`（放不下时整个上栈，按 16 字节对齐），同 AAPCS64。
/// `conv.sret`：第一个实参是放结果的地址，在 `x8`；Apple arm64 的不同见 [`Conv`]
pub(super) fn assign_args<A: Abi>(vals: &[Vec<Class>], conv: &Conv<A>) -> Vec<Vec<ArgLoc>> {
    let (mut xi, mut fi, mut stack) = (0u8, 0u8, 0i64);
    let mut out = Vec::with_capacity(vals.len());
    for (i, cs) in vals.iter().enumerate() {
        if conv.sret && i == 0 {
            out.push(alloc::vec![ArgLoc::X(SRET_REG)]);
            continue;
        }
        let variadic = conv.variadic(i);
        let ls = match cs[..] {
            [Class::X(_), Class::X(_)] => {
                let n = xi.next_multiple_of(2);
                if !variadic && n + 2 <= ARG_REGS {
                    xi = n + 2;
                    alloc::vec![ArgLoc::X(n), ArgLoc::X(n + 1)]
                } else {
                    if !variadic {
                        xi = ARG_REGS;
                    }
                    stack = (stack + 15) / 16 * 16 + 16;
                    alloc::vec![ArgLoc::Stack(stack - 16), ArgLoc::Stack(stack - 8)]
                }
            }
            _ => cs
                .iter()
                .map(|&c| match c {
                    Class::X(_) if !variadic && xi < ARG_REGS => {
                        xi += 1;
                        ArgLoc::X(xi - 1)
                    }
                    Class::F32 | Class::F64 | Class::V { .. } if !variadic && fi < ARG_REGS => {
                        fi += 1;
                        ArgLoc::F(fi - 1)
                    }
                    _ => {
                        // 向量（AAPCS64 的短向量）总占 16 字节、16 字节对齐
                        let size = if c.is_vec() { 16 } else { A::stack_slot(c, variadic) };
                        stack = (stack + size - 1) / size * size + size;
                        ArgLoc::Stack(stack - size)
                    }
                })
                .collect(),
        };
        out.push(ls);
    }
    out
}

/// 类 `c` 的物理寄存器 `n`
pub(super) fn reg(c: Class, n: u8) -> DataReg {
    match c.fp_reg() {
        None => DataReg::Gpr(Gpr::x(n)),
        Some(size) => DataReg::Fpr(Fpr { size, num: Some(n) }),
    }
}

/// 结构体类型的各字段占的寄存器（见 [`Class::parts`]；只认字段都是标量或 `i128` 的结构体）；不是结构体或放不下为 `None`
fn struct_parts(t: &mlircontext::Type<'_>) -> Option<Vec<Vec<Class>>> {
    let Ty::Struct { fields, .. } = Ty::of(t)? else { return None };
    fields
        .iter()
        .map(|f| match f {
            Ty::Int(w) if *w <= 64 => Some(alloc::vec![Class::X(*w)]),
            Ty::Int(128) => Some(alloc::vec![Class::X(64), Class::X(64)]),
            Ty::Ptr => Some(alloc::vec![Class::X(64)]),
            Ty::F32 => Some(alloc::vec![Class::F32]),
            Ty::F64 => Some(alloc::vec![Class::F64]),
            _ => None,
        })
        .collect()
}

/// 返回值 / 结果寄存器：整数依次 `x0`–`x7`，浮点依次 `v0`–`v7`（同 LLVM 对一等聚合返回值的做法）
fn ret_regs(cs: &[Class]) -> Option<Vec<DataReg>> {
    let (mut xi, mut fi) = (0u8, 0u8);
    cs.iter()
        .map(|&c| match c {
            Class::X(_) if xi < ARG_REGS => {
                xi += 1;
                Some(reg(c, xi - 1))
            }
            Class::F32 | Class::F64 | Class::V { .. } if fi < ARG_REGS => {
                fi += 1;
                Some(reg(c, fi - 1))
            }
            _ => None,
        })
        .collect()
}

/// 把值 `x` 拷到物理寄存器 `r`
fn copy_to(e: &mut Emit<'_, '_, '_>, x: ValueId, r: DataReg) -> ValueId {
    match r {
        DataReg::Gpr(g) => e.mv_to(x, g),
        DataReg::Fpr(f) => e.fmv_to(x, f),
    }
}

/// llvm.return：返回值拷到 `x0` / `v0`（两个标量的结构体按字段），`ret`（隐式读返回值）
struct Return<A>(core::marker::PhantomData<fn() -> A>, IselExp);

impl<'a, A: Abi> Rule<'a> for Return<A> {
    type Root = llvm::ReturnOp;

    fn rewrite(&self, r: &llvm::ReturnOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (zext, sext) = A::ret_ext(rw, op);
        let mut e = Emit::new(rw, op, self.1);
        let mut implicit = Vec::new();
        match r.arg[..] {
            [] => {}
            [v] => {
                let ty = e.rw.ssa().value(v).ty().clone();
                let (cs, fields) = match Class::parts(&ty) {
                    Some(cs) => (cs, alloc::vec![v]),
                    None => {
                        let Some(groups) = struct_parts(&ty) else { return false };
                        let Some(fields) = struct_fields(e.rw, v, groups.len()) else { return false };
                        (groups.concat(), fields)
                    }
                };
                let Some(regs) = ret_regs(&cs) else { return false };
                let mut xs = Vec::with_capacity(cs.len());
                for f in fields {
                    let Some(p) = e.parts(f) else { return false };
                    xs.extend(p);
                }
                xs[0] = ext32(&mut e, xs[0], &cs, zext, sext);
                if xs.len() != regs.len() {
                    return false;
                }
                for (x, r) in xs.into_iter().zip(regs) {
                    implicit.push(copy_to(&mut e, x, r));
                }
            }
            _ => return false,
        }
        let lr = e.live_in(Gpr::x(LR));
        e.op(&aarch64::Ret { rn: lr, implicit, ..Default::default() });
        e.rw.erase(op);
        true
    }
}

/// llvm.call：实参拷到参数寄存器（多的存到栈上），`bl sym` / `blr rs`，返回值从 `x0` / `v0` 拷出
/// 按 AAPCS64 调用 `target`（符号名，或函数指针的值）：实参 `args` 放进参数寄存器 / 栈，`bl` / `blr`，
/// 返回值（类 `rets`）拷回虚拟寄存器。实参类型不认识时为 `None`（什么也没生成）
pub(super) fn emit_call<A: Abi>(e: &mut Emit<'_, '_, '_>, target: Result<String, ValueId>, args: &[ValueId], conv: &Conv<A>, rets: &[Class]) -> Option<Vec<ValueId>> {
    ret_regs(rets)?;
    let mut classes = Vec::with_capacity(args.len());
    for &v in args {
        classes.push(Class::parts(e.rw.ssa().value(v).ty())?);
    }
    let xs: Vec<Vec<ValueId>> = args.iter().map(|&v| e.parts(v)).collect::<Option<_>>()?;
    let callee = match target {
        Ok(name) => Ok(name),
        Err(f) => Err(e.get(f)?),
    };
    emit_call_regs(e, callee, &xs, &classes, conv, rets)
}

/// 同 [`emit_call`]，实参已在虚拟寄存器里（`xs[i]` 是第 i 个实参的各部分，类 `classes[i]`），函数指针也是
pub(super) fn emit_call_regs<A: Abi>(e: &mut Emit<'_, '_, '_>, callee: Result<String, ValueId>, xs: &[Vec<ValueId>], classes: &[Vec<Class>], conv: &Conv<A>, rets: &[Class]) -> Option<Vec<ValueId>> {
    let implicit_defs = ret_regs(rets)?;
    let implicit_uses = call_args(e, xs, classes, conv);
    let call = match callee {
        Ok(name) => e.op(&aarch64::Bl { callee: PcRel::Symbol(Symbol { name: name.into(), addend: 0 }), implicit_uses, implicit_defs }),
        Err(rn) => e.op(&aarch64::Blr { rn, implicit_uses, implicit_defs }),
    };
    Some(call_results(e, call, rets))
}

/// 实参就位（栈上的先存，再拷进参数寄存器，拷贝紧挨着调用）；返回调用的隐式读
fn call_args<A: Abi>(e: &mut Emit<'_, '_, '_>, xs: &[Vec<ValueId>], classes: &[Vec<Class>], conv: &Conv<A>) -> Vec<ValueId> {
    let locs = assign_args(classes, conv);
    let mut xs: Vec<Vec<ValueId>> = xs.to_vec();
    A::extend_args(e, &mut xs, classes, conv);
    let xs: Vec<ValueId> = xs.concat();
    let classes: Vec<Class> = classes.concat();
    let locs: Vec<ArgLoc> = locs.concat();
    // 栈上的实参先存（`add sp, sp, #0` 标出"调用时的 sp"，寄存器分配时换成序言之后的 sp），
    // 再拷进参数寄存器（拷贝紧挨着调用）
    let mut regs = Vec::with_capacity(xs.len());
    let mut cur_sp = None;
    for ((&x, &c), &l) in xs.iter().zip(&classes).zip(&locs) {
        match l {
            ArgLoc::Stack(off) => {
                let sp = match cur_sp {
                    Some(sp) => sp,
                    None => {
                        let sp_in = e.sp();
                        let sp = e.v(&aarch64::AddImm { rn: sp_in, rd: Gpr::x(R31), imm: Lo12::Imm(0), lsl12: false });
                        cur_sp = Some(sp);
                        sp
                    }
                };
                // 按值的大小存（AAPCS64 每个占 8 字节，被调方按大小读；Apple arm64 紧挨着放）
                let (rn, offset, unscaled) = (sp, Lo12::Imm(off), false);
                match c {
                    Class::X(w) if w <= 8 => e.op(&aarch64::Strb { data: x, kind: DataKind::W, rn, offset, unscaled }),
                    Class::X(w) if w <= 16 => e.op(&aarch64::Strh { data: x, kind: DataKind::W, rn, offset, unscaled }),
                    Class::X(w) if w <= 32 => e.op(&aarch64::Str { data: x, kind: DataKind::W, rn, offset, unscaled }),
                    Class::X(_) => e.op(&aarch64::Str { data: x, kind: DataKind::X, rn, offset, unscaled }),
                    Class::F32 | Class::F64 | Class::V { .. } => e.op(&aarch64::Str { data: x, kind: DataKind::Fp(c.fp_reg().expect("浮点")), rn, offset, unscaled }),
                };
            }
            ArgLoc::X(n) => regs.push((x, DataReg::Gpr(Gpr::x(n)))),
            ArgLoc::F(n) => regs.push((x, reg(c, n))),
        }
    }
    regs.into_iter().map(|(x, r)| copy_to(e, x, r)).collect()
}

/// 调用 `call` 的结果（x30，然后依次是隐式写的返回值寄存器，类 `rets`）拷回虚拟寄存器
fn call_results(e: &mut Emit<'_, '_, '_>, call: OpId, rets: &[Class]) -> Vec<ValueId> {
    let mut vals = Vec::with_capacity(rets.len());
    for (i, &c) in rets.iter().enumerate() {
        let phys = e.rw.ssa().op(call).result(1 + i);
        // AAPCS64 不保证窄整数返回值的高位：按约定扩展（`i1` 取最低位），同时也就拷进了虚拟寄存器
        vals.push(match c {
            Class::X(1) => e.and_imm(phys, 1),
            Class::X(_) => e.mv_to(phys, XV),
            Class::F32 | Class::F64 | Class::V { .. } => e.fmv_to(phys, Fpr { size: c.fp_reg().expect("浮点"), num: None }),
        });
    }
    vals
}

/// Apple arm64 的窄整数实参 / 返回值（类 `cs` 只有一个 2..32 位的整数时）按 `zeroext` / `signext` 扩展到 32 位
fn ext32(e: &mut Emit<'_, '_, '_>, x: ValueId, cs: &[Class], zext: bool, sext: bool) -> ValueId {
    match (cs, zext, sext) {
        ([Class::X(w @ 2..32)], true, _) => e.and_imm(x, (1u64 << w) - 1),
        ([Class::X(w @ 2..32)], _, true) => e.v(&aarch64::Sbfm { rn: x, rd: Gpr { wide: false, num: None }, immr: 0, imms: (*w - 1) as u8 }),
        _ => x,
    }
}

struct Call<A>(core::marker::PhantomData<fn() -> A>, IselExp);

/// 一次调用的样子（`llvm.call` / `llvm.invoke` 共用）
struct CallShape<A> {
    target: Result<String, ValueId>,
    args: Vec<ValueId>,
    conv: Conv<A>,
    /// 各结果值占的寄存器分组
    groups: Vec<Vec<Class>>,
    /// 结果是结构体（只被 `extractvalue` 用）
    is_struct: bool,
}

impl<A: Abi> CallShape<A> {
    /// 结果：一个标量 / `i128`，或这些组成的结构体（只被 `extractvalue` 用）；变参调用的固定参数个数取自 `var_callee_type`
    #[allow(clippy::too_many_arguments)]
    fn of(
        rw: &Rewriter<'_, '_>,
        op: OpId,
        result: &[mlircontext::Type<'_>],
        callee: &Option<Attribute<'_>>,
        callee_operands: &[ValueId],
        var_callee_type: &Option<Attribute<'_>>,
        arg_attrs: Option<&Attribute<'_>>,
    ) -> Option<Self> {
        if result.len() > 1 {
            return None;
        }
        let fixed = match var_callee_type {
            None => None,
            Some(Attribute::Type(mlircontext::Type::Extended(t))) => Some(var_fixed(t.body.as_deref().unwrap_or(""))?),
            Some(_) => return None,
        };
        let groups: Vec<Vec<Class>> = match result.first() {
            None => Vec::new(),
            Some(t) => match Class::parts(t) {
                Some(cs) => alloc::vec![cs],
                None => struct_parts(t)?,
            },
        };
        let is_struct = result.first().is_some_and(|t| Class::parts(t).is_none());
        if is_struct {
            let res = rw.ssa().op(op).result(0);
            if !rw.ssa().value(res).uses().iter().all(|u| rw.ssa().op(u.op).is::<llvm::ExtractValueOp>()) {
                return None;
            }
        }
        let (target, args) = match callee {
            Some(Attribute::SymbolRef(path)) => (Ok(String::from(&**path.last()?)), callee_operands.to_vec()),
            Some(_) => return None,
            None => {
                let (&f, rest) = callee_operands.split_first()?;
                (Err(f), rest.to_vec())
            }
        };
        let conv = Conv { fixed, ..Conv::of_attrs(arg_attrs, args.len()) };
        Some(Self { target, args, conv, groups, is_struct })
    }

    /// 结果寄存器的类
    fn rets(&self) -> Vec<Class> {
        self.groups.concat()
    }

    /// 用拷回虚拟寄存器的结果 `vals` 替换 `op` 的结果（结构体时替换各 `extractvalue`），删掉 `op`
    fn replace(&self, rw: &mut Rewriter<'_, '_>, op: OpId, vals: &[ValueId]) {
        let mut parts = Vec::with_capacity(self.groups.len());
        let mut at = 0;
        for g in &self.groups {
            parts.push(vals[at..at + g.len()].to_vec());
            at += g.len();
        }
        let put = |rw: &mut Rewriter<'_, '_>, o: OpId, p: &[ValueId]| {
            if p.len() == 1 {
                Cast::replace(rw, o, p);
            } else {
                Cast::replace_many(rw, o, p);
            }
        };
        if vals.is_empty() {
            rw.erase(op);
        } else if !self.is_struct {
            put(rw, op, &parts[0]);
        } else {
            // 每个 `extractvalue [i]` 换成第 i 个字段
            let res = rw.ssa().op(op).result(0);
            let users: Vec<OpId> = rw.ssa().value(res).uses().iter().map(|u| u.op).collect();
            for u in users {
                let Some(x) = rw.ssa().op(u).get::<llvm::ExtractValueOp>() else { continue };
                let Some(i) = x.position.dense_values().and_then(|p| p.first().copied()) else { continue };
                let Some(p) = parts.get(i as usize) else { continue };
                put(rw, u, p);
            }
            rw.erase(op);
        }
    }
}

impl<'a, A: Abi> Rule<'a> for Call<A> {
    type Root = llvm::CallOp;

    fn rewrite(&self, r: &llvm::CallOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !r.op_bundle_operands.is_empty() {
            return false;
        }
        let Some(shape) = CallShape::<A>::of(rw, op, &r.result, &r.callee, &r.callee_operands, &r.var_callee_type, r.arg_attrs.as_ref()) else { return false };
        let mut e = Emit::new(rw, op, self.1);
        let Some(vals) = emit_call(&mut e, shape.target.clone(), &shape.args, &shape.conv, &shape.rets()) else { return false };
        shape.replace(e.rw, op, &vals);
        true
    }
}

/// llvm.invoke：`aarch64.invoke`（调用并终结本块：正常返回落到 `normal_dest`，须是下一块，见 `layout_blocks`；
/// 展开到 `unwind_dest`）；结果在正常去向的开头拷回虚拟寄存器。隐式写总含 x0 / x1：展开到落地块时那里是异常指针 /
/// 选择子，落地块开头的 `llvm.landingpad` 也在这里转换（见 [`landing_pad`]）
struct Invoke<A>(core::marker::PhantomData<fn() -> A>, IselExp);

impl<'a, A: Abi> Rule<'a> for Invoke<A> {
    type Root = llvm::InvokeOp;

    fn rewrite(&self, r: &llvm::InvokeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !r.op_bundle_operands.is_empty() {
            return false;
        }
        let Some(shape) = CallShape::<A>::of(rw, op, &r.result, &r.callee, &r.callee_operands, &r.var_callee_type, r.arg_attrs.as_ref()) else { return false };
        let rets = shape.rets();
        let Some(mut implicit_defs) = ret_regs(&rets) else { return false };
        // x0 / x1 不是返回值时也作隐式写（排在返回值之后），落地块从这里取
        for n in [0, 1] {
            let x = DataReg::Gpr(Gpr::x(n));
            if !implicit_defs.contains(&x) {
                implicit_defs.push(x);
            }
        }
        let eh = |defs: &[DataReg], n: u8| defs.iter().position(|&d| d == DataReg::Gpr(Gpr::x(n))).map(|k| k + 1).expect("刚加上");
        let (ptr_at, sel_at) = (eh(&implicit_defs, 0), eh(&implicit_defs, 1));
        let Some(first) = rw.ssa().block(r.normal_dest).first_op() else { return false };
        // 落地块里的 `llvm.landingpad`：前面可能有重算的常量（`llvm-remat-constants` 放在用处所在块的开头），展开器跳到块开头，
        // 它们照样执行；异常指针 / 选择子是 invoke 的隐式写，常量不会占 x0 / x1
        // 试验开关（验证中，默认关，MLIRUNO_EXP_SHAREDPAD）：多个 invoke 共用一个落地块（LLVM 允许，展开 / JT 复制块会造出来）。
        // 异常指针 / 选择子走块参数：每个 invoke 把自己的隐式写 x0 / x1 作展开边的实参传过去，落地块读两个块参数（SSA 自然
        // 合并；分配器在展开边上把 x0 / x1 搬进块参数，展开边拆出的中间块里也是读已写好的 x0 / x1）。落地块已由先转换的
        // invoke 转好（里面是 `aarch64.landing_pad`）时照样转换。关时照旧只认"那一条" invoke
        let shared = self.1.sharedpad;
        let lp = rw.ssa().block(r.unwind_dest).ops().find(|&o| rw.ssa().op(o).is::<llvm::LandingpadOp>());
        let converted = shared && lp.is_none() && rw.ssa().block(r.unwind_dest).ops().any(|o| rw.ssa().op(o).is::<aarch64::LandingPad>());
        if lp.is_none() && !converted {
            return false;
        }
        // 落地块的标记要的信息先取好：之后就改 IR 了，失败不能留半截
        let pad = match lp {
            Some(lp) => match pad_marker(rw, lp) {
                Some(p) => Some(p),
                None => return false,
            },
            None => None,
        };
        let mut e = Emit::new(rw, op, self.1);
        let mut classes = Vec::with_capacity(shape.args.len());
        for &v in &shape.args {
            let Some(c) = Class::parts(e.rw.ssa().value(v).ty()) else { return false };
            classes.push(c);
        }
        let Some(xs) = shape.args.iter().map(|&v| e.parts(v)).collect::<Option<Vec<_>>>() else { return false };
        let rn = match &shape.target {
            Ok(_) => None,
            Err(f) => match e.get(*f) {
                Some(x) => Some(x),
                None => return false,
            },
        };
        let (Some(dest_args), Some(unwind_args)) = (
            r.normal_dest_operands.iter().map(|&v| e.get(v)).collect::<Option<Vec<_>>>(),
            r.unwind_dest_operands.iter().map(|&v| e.get(v)).collect::<Option<Vec<_>>>(),
        ) else {
            return false;
        };
        let implicit_uses = call_args(&mut e, &xs, &classes, &shape.conv);
        let callee = match &shape.target {
            Ok(name) => PcRel::Symbol(Symbol { name: name.as_str().into(), addend: 0 }),
            Err(_) => PcRel::default(),
        };
        let call = e.op(&aarch64::Invoke { callee, rn, implicit_uses, implicit_defs, dest: r.normal_dest, dest_args, unwind: r.unwind_dest, unwind_args });
        let (ptr, sel) = (e.rw.ssa().op(call).result(ptr_at), e.rw.ssa().op(call).result(sel_at));
        let unwind_args = e.rw.ssa().op(call).get::<aarch64::Invoke>().map(|i| i.unwind_args).unwrap_or_default();
        let mut e = Emit::new(e.rw, first, self.1);
        let vals = call_results(&mut e, call, &rets);
        shape.replace(e.rw, op, &vals);
        if shared {
            // 本 invoke 的 x0 / x1 作展开边的实参（第 3 组操作数）；落地块第一次转换时加两个块参数，landing_pad 读它们
            let mut ua = unwind_args;
            ua.push(ptr);
            ua.push(sel);
            e.rw.set_operand_group(call, 3, &ua);
            if let (Some(lp), Some(pad)) = (lp, pad) {
                let g: mlircontext::Type<'static> = XV.into();
                let pa = e.rw.add_arg(r.unwind_dest, g.clone());
                let sa = e.rw.add_arg(r.unwind_dest, g);
                landing_pad(e.rw, lp, &pad, pa, sa, self.1);
            }
        } else if let (Some(lp), Some(pad)) = (lp, pad) {
            landing_pad(e.rw, lp, &pad, ptr, sel, self.1);
        }
        true
    }
}

/// llvm.landingpad（落地块的第一个 op，`lp`）：`aarch64.landing_pad` 标记落地点，记下函数的 personality 与是否捕获一切
/// （`catch null`）；异常指针 / 选择子是 invoke 的隐式写 x0 / x1（`ptr` / `sel`），拷回虚拟寄存器。结果的 `extractvalue`
/// 换成对应字段，其余使用者（`resume` 等）经转换取回两个字段
fn landing_pad(rw: &mut Rewriter<'_, '_>, lp: OpId, pad: &aarch64::LandingPad, ptr: ValueId, sel: ValueId, x: IselExp) {
    let mut e = Emit::new(rw, lp, x);
    e.op(pad);
    let parts = [e.mv_to(ptr, XV), e.mv_to(sel, XV)];
    let res = e.rw.ssa().op(lp).result(0);
    let users: Vec<OpId> = e.rw.ssa().value(res).uses().iter().map(|u| u.op).collect();
    for u in users {
        let Some(x) = e.rw.ssa().op(u).get::<llvm::ExtractValueOp>() else { continue };
        let Some(i) = x.position.dense_values().and_then(|p| p.first().copied()) else { continue };
        let Some(&p) = parts.get(i as usize) else { continue };
        Cast::replace(e.rw, u, &[p]);
    }
    Cast::replace_many(e.rw, lp, &parts);
}

/// 落地块 `lp`（`llvm.landingpad`）的标记：所在 `llvm.func` 的 personality、是否捕获一切；没有 personality 时为 `None`
fn pad_marker(rw: &Rewriter<'_, '_>, lp: OpId) -> Option<aarch64::LandingPad> {
    let ssa = rw.ssa();
    let r = ssa.op(lp).get::<llvm::LandingpadOp>()?;
    let f = ssa.op(lp).ancestors().find_map(|o| ssa.op(o).get::<llvm::LLVMFuncOp>())?;
    let Some(Attribute::SymbolRef(path)) = &f.personality else { return None };
    Some(aarch64::LandingPad { personality: String::from(&**path.last()?), catch_all: !r.operand.is_empty() })
}

/// llvm.resume：`bl _Unwind_Resume(异常指针)`，不返回（`brk #1` 结束本块）。异常指针是落地块的第 0 个字段
/// （落地块的结果，或 `insertvalue` 拼回的结构体）
struct Resume {
    x: IselExp,
}

/// 结构体 `v` 的第 0 个字段（转换后的值）
fn field0(e: &mut Emit<'_, '_, '_>, mut v: ValueId) -> Option<ValueId> {
    for _ in 0..8 {
        if let Some(c) = e.rw.ssa().value(v).defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>()
            && let [p, _] = c.inputs[..]
        {
            return Some(p);
        }
        let iv = e.rw.ssa().value(v).defining::<llvm::InsertValueOp>()?;
        if iv.position.dense_values().and_then(|p| p.first().copied()) == Some(0) {
            return e.get(iv.value);
        }
        v = iv.container;
    }
    None
}

impl<'a> Rule<'a> for Resume {
    type Root = llvm::ResumeOp;

    fn rewrite(&self, r: &llvm::ResumeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, op, self.x);
        let Some(ptr) = field0(&mut e, r.value) else { return false };
        if emit_call_regs(&mut e, Ok(String::from("_Unwind_Resume")), &[alloc::vec![ptr]], &[alloc::vec![Class::X(64)]], &Conv::<Aapcs64>::default(), &[]).is_none() {
            return false;
        }
        e.rw.create(&aarch64::Brk { imm: 1, ..Default::default() }, op);
        e.rw.erase(op);
        true
    }
}

/// llvm.unreachable：`brk #1`（同 LLVM 开 `TrapUnreachable` 时的陷入），块到此结束
struct Unreachable {
    x: IselExp,
}

impl<'a> Rule<'a> for Unreachable {
    type Root = llvm::UnreachableOp;

    fn rewrite(&self, _: &llvm::UnreachableOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        rw.create(&aarch64::Brk { imm: 1, ..Default::default() }, op);
        rw.erase(op);
        true
    }
}

/// llvm.intr.trap：`brk #1`（同 `unreachable`）；后面的指令照常转换
struct Trap {
    x: IselExp,
}

impl<'a> Rule<'a> for Trap {
    type Root = llvm::Trap;

    fn rewrite(&self, _: &llvm::Trap, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        rw.create(&aarch64::Brk { imm: 1, ..Default::default() }, op);
        rw.erase(op);
        true
    }
}

/// 登记本文件的规则，按调用约定 `A`（见 [`Abi`]）
pub(super) fn register<A: Abi>(t: &mut RuleTable, x: IselExp) {
    crate::behaviors::register_ctrl(t, super::isel::Aarch64 { x });
    t.add(Return::<A>(core::marker::PhantomData, x)).add(Call::<A>(core::marker::PhantomData, x)).add(Invoke::<A>(core::marker::PhantomData, x)).add(Resume { x }).add(Unreachable { x }).add(Trap { x });
}
