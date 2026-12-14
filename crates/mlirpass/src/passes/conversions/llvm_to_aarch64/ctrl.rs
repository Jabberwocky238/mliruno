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
//! - Apple arm64（[`Conv::darwin`]）与 AAPCS64 的不同：栈上的实参按自身大小对齐、紧挨着放（不是每个 8 字节）；
//!   变参一律放栈上（每个 8 字节，`i128` 16 字节）；带 `llvm.zeroext` 的窄整数实参 / 返回值由调用方 / 被调方零扩展
//!   到 32 位（`signext` 的本来就按约定符号扩展了）。`x18` 保留不分配两边都一样（见寄存器分配）。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, ValueId};
use mlirformat::dialects::aarch64::{self, DataKind, DataReg, Fpr, Gpr, Lo12, PcRel, Symbol};
use mlirformat::dialects::llvm;

use crate::behaviors::Isel as _;
use super::super::Cast;
use super::super::llvm_lower::{Ty, struct_fields, var_fixed};
use super::emit::{ANYEXT, Class, Emit, R31, XV};
use crate::{Rewriter, Rule, RuleTable};

/// 参数 / 返回值寄存器的个数（`x0`–`x7`、`v0`–`v7`）
const ARG_REGS: u8 = 8;
/// 返回地址寄存器
const LR: u8 = 30;
/// 放结果的地址（间接返回）的寄存器
const SRET_REG: u8 = 8;

/// 参数属性 `attrs`（`arg_attrs` / `res_attrs`）里第 `i` 个带属性 `name`
pub(super) fn has_attr(attrs: Option<&Attribute<'_>>, i: usize, name: &str) -> bool {
    let Some(Attribute::Array(dicts)) = attrs else { return false };
    matches!(dicts.get(i), Some(Attribute::Dict(d)) if d.iter().any(|a| a.name == name))
}

/// 一次调用（或一个函数的入口）用的调用约定
#[derive(Clone, Default)]
pub(super) struct Conv {
    /// Apple arm64 的变体（见本文件开头）
    pub(super) darwin: bool,
    /// 第一个实参是放结果的地址（`llvm.sret`），在 `x8`，不占参数寄存器
    pub(super) sret: bool,
    /// 变参调用：固定参数的个数（下标不小于它的是变参）
    pub(super) fixed: Option<usize>,
    /// 各实参是否带 `llvm.zeroext`（Apple arm64 下由调用方零扩展；缺的当没有）
    pub(super) zext: Vec<bool>,
    /// 各实参是否带 `llvm.signext`（Apple arm64 下由调用方符号扩展到 32 位；高位不定义的约定下才要指令）
    pub(super) sext: Vec<bool>,
}

impl Conv {
    /// 按参数属性 `attrs`（`arg_attrs`，`n` 个实参）定 `sret` / `zext`
    pub(super) fn of_attrs(darwin: bool, attrs: Option<&Attribute<'_>>, n: usize) -> Self {
        Self {
            darwin,
            sret: has_attr(attrs, 0, "llvm.sret"),
            fixed: None,
            zext: (0..n).map(|i| has_attr(attrs, i, "llvm.zeroext")).collect(),
            sext: (0..n).map(|i| has_attr(attrs, i, "llvm.signext")).collect(),
        }
    }

    /// 第 `i` 个实参是变参（Apple arm64 才区别对待）
    fn variadic(&self, i: usize) -> bool {
        self.darwin && self.fixed.is_some_and(|n| i >= n)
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
pub(super) fn assign_args(vals: &[Vec<Class>], conv: &Conv) -> Vec<Vec<ArgLoc>> {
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
                        let size = if c.is_vec() { 16 } else if conv.darwin && !variadic { stack_size(c) } else { 8 };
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
struct Return {
    darwin: bool,
}

impl<'a> Rule<'a> for Return {
    type Root = llvm::ReturnOp;

    fn rewrite(&self, r: &llvm::ReturnOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        // Apple arm64：带 `llvm.zeroext` / `llvm.signext` 的窄整数返回值由被调方扩展到 32 位
        let (zext, sext) = if self.darwin {
            let f = rw.ssa().op(op).parent_op();
            let attrs = f.and_then(|f| rw.ssa().op(f).get::<llvm::LLVMFuncOp>()).and_then(|f| f.res_attrs);
            (has_attr(attrs.as_ref(), 0, "llvm.zeroext"), has_attr(attrs.as_ref(), 0, "llvm.signext"))
        } else {
            (false, false)
        };
        let mut e = Emit::new(rw, op);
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
pub(super) fn emit_call(e: &mut Emit<'_, '_, '_>, target: Result<String, ValueId>, args: &[ValueId], conv: &Conv, rets: &[Class]) -> Option<Vec<ValueId>> {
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
pub(super) fn emit_call_regs(e: &mut Emit<'_, '_, '_>, callee: Result<String, ValueId>, xs: &[Vec<ValueId>], classes: &[Vec<Class>], conv: &Conv, rets: &[Class]) -> Option<Vec<ValueId>> {
    let ret_regs = ret_regs(rets)?;
    let locs = assign_args(classes, conv);
    let mut xs: Vec<Vec<ValueId>> = xs.to_vec();
    if conv.darwin {
        // 带 `llvm.zeroext` / `llvm.signext` 的窄整数扩展到 32 位
        for (i, (x, cs)) in xs.iter_mut().zip(classes).enumerate() {
            let at = |v: &[bool]| v.get(i).copied().unwrap_or(false);
            x[0] = ext32(e, x[0], &cs[..], at(&conv.zext), at(&conv.sext));
        }
    }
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
    let implicit_uses: Vec<ValueId> = regs.into_iter().map(|(x, r)| copy_to(e, x, r)).collect();
    let implicit_defs = ret_regs;
    let call = match callee {
        Ok(name) => e.op(&aarch64::Bl { callee: PcRel::Symbol(Symbol { name: name.into(), addend: 0 }), implicit_uses, implicit_defs }),
        Err(rn) => e.op(&aarch64::Blr { rn, implicit_uses, implicit_defs }),
    };
    // 结果：x30，然后依次是隐式写的返回值寄存器；拷回虚拟寄存器
    let mut vals = Vec::with_capacity(rets.len());
    for (i, &c) in rets.iter().enumerate() {
        let phys = e.rw.ssa().op(call).result(1 + i);
        // AAPCS64 不保证窄整数返回值的高位：按约定扩展（`i1` 取最低位），同时也就拷进了虚拟寄存器
        vals.push(match c {
            Class::X(1) => e.and_imm(phys, 1),
            Class::X(w) if w < 64 && !ANYEXT => e.sext(phys, w),
            Class::X(_) => e.mv_to(phys, XV),
            Class::F32 | Class::F64 | Class::V { .. } => e.fmv_to(phys, Fpr { size: c.fp_reg().expect("浮点"), num: None }),
        });
    }
    Some(vals)
}

/// Apple arm64 的窄整数实参 / 返回值（类 `cs` 只有一个 2..32 位的整数时）按 `zeroext` / `signext` 扩展到 32 位；
/// 旧约定下值本来就是符号扩展的，`signext` 不用指令
fn ext32(e: &mut Emit<'_, '_, '_>, x: ValueId, cs: &[Class], zext: bool, sext: bool) -> ValueId {
    match (cs, zext, sext) {
        ([Class::X(w @ 2..32)], true, _) => e.and_imm(x, (1u64 << w) - 1),
        ([Class::X(w @ 2..32)], _, true) if ANYEXT => e.v(&aarch64::Sbfm { rn: x, rd: Gpr { wide: false, num: None }, immr: 0, imms: (*w - 1) as u8 }),
        _ => x,
    }
}

struct Call {
    darwin: bool,
}

impl<'a> Rule<'a> for Call {
    type Root = llvm::CallOp;

    fn rewrite(&self, r: &llvm::CallOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !r.op_bundle_operands.is_empty() || r.result.len() > 1 {
            return false;
        }
        // 变参调用：固定参数的个数取自 `var_callee_type`
        let fixed = match &r.var_callee_type {
            None => None,
            Some(Attribute::Type(mlircontext::Type::Extended(t))) => match var_fixed(t.body.as_deref().unwrap_or("")) {
                Some(n) => Some(n),
                None => return false,
            },
            Some(_) => return false,
        };
        // 结果：一个标量 / `i128`，或这些组成的结构体（只被 `extractvalue` 用）；各值占的寄存器分组
        let groups: Vec<Vec<Class>> = match r.result.first() {
            None => Vec::new(),
            Some(t) => match Class::parts(t) {
                Some(cs) => alloc::vec![cs],
                None => match struct_parts(t) {
                    Some(gs) => gs,
                    None => return false,
                },
            },
        };
        let rets: Vec<Class> = groups.concat();
        let is_struct = r.result.first().is_some_and(|t| Class::parts(t).is_none());
        if is_struct {
            let res = rw.ssa().op(op).result(0);
            if !rw.ssa().value(res).uses().iter().all(|u| rw.ssa().op(u.op).is::<llvm::ExtractValueOp>()) {
                return false;
            }
        }
        let (target, args): (Result<String, ValueId>, &[ValueId]) = match &r.callee {
            Some(Attribute::SymbolRef(path)) => match path.last() {
                Some(name) => (Ok(String::from(&**name)), &r.callee_operands),
                None => return false,
            },
            Some(_) => return false,
            None => match r.callee_operands.split_first() {
                Some((&f, rest)) => (Err(f), rest),
                None => return false,
            },
        };
        let mut e = Emit::new(rw, op);
        let conv = Conv { fixed, ..Conv::of_attrs(self.darwin, r.arg_attrs.as_ref(), args.len()) };
        let Some(vals) = emit_call(&mut e, target, args, &conv, &rets) else { return false };
        // 按各值的部分数分组
        let mut parts = Vec::with_capacity(groups.len());
        let mut at = 0;
        for g in &groups {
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
        if rets.is_empty() {
            e.rw.erase(op);
        } else if !is_struct {
            put(e.rw, op, &parts[0]);
        } else {
            // 每个 `extractvalue [i]` 换成第 i 个字段
            let res = e.rw.ssa().op(op).result(0);
            let users: Vec<OpId> = e.rw.ssa().value(res).uses().iter().map(|u| u.op).collect();
            for u in users {
                let Some(x) = e.rw.ssa().op(u).get::<llvm::ExtractValueOp>() else { continue };
                let Some(i) = x.position.dense_values().and_then(|p| p.first().copied()) else { continue };
                let Some(p) = parts.get(i as usize) else { continue };
                put(e.rw, u, p);
            }
            e.rw.erase(op);
        }
        true
    }
}

/// llvm.unreachable：`brk #1`（同 LLVM 开 `TrapUnreachable` 时的陷入），块到此结束
struct Unreachable;

impl<'a> Rule<'a> for Unreachable {
    type Root = llvm::UnreachableOp;

    fn rewrite(&self, _: &llvm::UnreachableOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        rw.create(&aarch64::Brk { imm: 1, ..Default::default() }, op);
        rw.erase(op);
        true
    }
}

/// llvm.intr.trap：`brk #1`（同 `unreachable`）；后面的指令照常转换
struct Trap;

impl<'a> Rule<'a> for Trap {
    type Root = llvm::Trap;

    fn rewrite(&self, _: &llvm::Trap, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        rw.create(&aarch64::Brk { imm: 1, ..Default::default() }, op);
        rw.erase(op);
        true
    }
}

/// 登记本文件的规则；`darwin`：按 Apple arm64 的调用约定（见 [`Conv`]）
pub(super) fn register(t: &mut RuleTable, darwin: bool) {
    crate::behaviors::register_ctrl::<super::isel::Aarch64>(t);
    t.add(Return { darwin }).add(Call { darwin }).add(Unreachable).add(Trap);
}
