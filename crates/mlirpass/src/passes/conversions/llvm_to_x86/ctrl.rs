//! 控制流的选指令规则：`br`、`cond_br`、`switch`、`return`、`call`、`unreachable`、`trap`，以及入口块参数。不是 pass。
//!
//! - 跳到布局上的下一块用 `x86.fallthrough`（不出指令），否则 `jmp`。
//! - `cond_br`：条件是同块里只给它用的 `icmp` / `fcmp` 时合成 `cmp` + `jcc`，否则 `test c, c` + `jne`。
//!   条件跳转的落空目标必须是下一块：不是时条件取反（条件码最低位取反）、两个目标对调；都不是时拆出一块 `jmp` 到假目标。
//! - `switch`：逐个分支值 `cmp` + `je`，每次比较后拆出一块接着比，最后跳到缺省目标。
//! - 调用约定（SysV x86-64）：整数 / 指针实参依次放 `rdi` `rsi` `rdx` `rcx` `r8` `r9`，浮点放 `xmm0`–`xmm7`，用完的依次放栈上
//!   （每个 8 字节，从调用时的 `rsp` 起；进入被调函数时在 `rsp_in + 8` 起，`rsp_in` 处是返回地址）；`i128` 占两个相继的整数寄存器
//!   （放不下时整个上栈，按 16 字节对齐）。返回值在 `rax` / `rdx`、`xmm0` / `xmm1`（结构体按字段）。`llvm.sret` 的地址就是第一个整数实参。
//!   窄整数的实参与返回值高位不定，收到时按值的约定扩展。变参调用在 `al` 里放用到的向量寄存器个数。
//!   放进物理寄存器的拷贝作调用 / 返回指令的隐式读，返回值寄存器作调用的隐式写（同 LLVM MIR）。聚合实参不做（规则不匹配）。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, BlockId, OpId, Type, ValueId};
use mlirformat::dialects::builtin::UnrealizedConversionCast;
use mlirformat::dialects::llvm;
use mlirformat::dialects::x86::{self, Gpr, PcRel, Size, Symbol, Vreg};
use mlirformat::{At, Reg};

use super::super::isel::Isel as _;
use super::super::Cast;
use super::super::llvm_lower::{Ty, case_values, case_values_wide, normalize, struct_fields, var_fixed};
use super::emit::{CC_E, CC_NE, Class, Emit, RSP, VV, XV, at, imm32, phys, xmm};
use super::float::fcmp_cond;
use super::super::isel::{fused_into_branch, icmp};
use super::super::Build;
use crate::{PassError, Rewriter, Rule, RuleTable};

/// 整数参数寄存器：rdi rsi rdx rcx r8 r9
const ARG_X: [u8; 6] = [7, 6, 2, 1, 8, 9];
/// 浮点参数寄存器个数（xmm0–xmm7）
const ARG_F: u8 = 8;
/// 整数 / 浮点返回值寄存器：rax rdx rcx r8、xmm0–xmm3（同 LLVM 的 `RetCC_X86Common`：超出 SysV 的两个，
/// 只在直接返回多个值时用到，如 `{i128, i128}`）
const RET_X: [u8; 4] = [0, 2, 1, 8];
const RET_F: [u8; 4] = [0, 1, 2, 3];

/// 一个实参放在哪
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ArgLoc {
    /// 通用寄存器（编号）
    X(u8),
    /// xmm
    F(u8),
    /// 栈上：调用时 `rsp` 起的字节偏移（每个 8 字节）
    Stack(i64),
}

/// 各实参（`vals[i]` 是第 i 个实参的各部分，见 [`Class::parts`]）的位置
pub(super) fn assign_args(vals: &[Vec<Class>]) -> Vec<Vec<ArgLoc>> {
    let (mut xi, mut fi, mut stack) = (0usize, 0u8, 0i64);
    let mut out = Vec::with_capacity(vals.len());
    for cs in vals {
        let ls = match cs[..] {
            [Class::X(_), Class::X(_)] => {
                if xi + 2 <= ARG_X.len() {
                    xi += 2;
                    alloc::vec![ArgLoc::X(ARG_X[xi - 2]), ArgLoc::X(ARG_X[xi - 1])]
                } else {
                    stack = (stack + 15) / 16 * 16 + 16;
                    alloc::vec![ArgLoc::Stack(stack - 16), ArgLoc::Stack(stack - 8)]
                }
            }
            _ => cs
                .iter()
                .map(|&c| match c {
                    Class::X(_) if xi < ARG_X.len() => {
                        xi += 1;
                        ArgLoc::X(ARG_X[xi - 1])
                    }
                    Class::F32 | Class::F64 | Class::V { .. } if fi < ARG_F => {
                        fi += 1;
                        ArgLoc::F(fi - 1)
                    }
                    // 向量上栈：16 字节、按 16 字节对齐
                    Class::V { .. } => {
                        stack = (stack + 15) / 16 * 16 + 16;
                        ArgLoc::Stack(stack - 16)
                    }
                    _ => {
                        stack += 8;
                        ArgLoc::Stack(stack - 8)
                    }
                })
                .collect(),
        };
        out.push(ls);
    }
    out
}

/// 返回值 / 结果寄存器（类型）：整数依次 `rax` `rdx` `rcx` `r8`，浮点依次 `xmm0`–`xmm3`
fn ret_regs(cs: &[Class]) -> Option<Vec<Type<'static>>> {
    let (mut xi, mut fi) = (0usize, 0usize);
    cs.iter()
        .map(|&c| match c {
            Class::X(_) if xi < RET_X.len() => {
                xi += 1;
                Some(phys(RET_X[xi - 1]).into())
            }
            Class::F32 | Class::F64 | Class::V { .. } if fi < RET_F.len() => {
                fi += 1;
                Some(xmm(RET_F[fi - 1]).to_type())
            }
            _ => None,
        })
        .collect()
}

/// 把值 `x` 拷到物理寄存器（类型 `r`）
fn copy_to(e: &mut Emit<'_, '_, '_>, x: ValueId, r: &Type<'_>) -> ValueId {
    match Gpr::try_from(r) {
        Ok(g) => e.mv_to(x, g),
        Err(_) => e.fmv_to(x, Vreg::from_type(r).expect("返回值寄存器是 gpr 或 xmm")),
    }
}

/// 块 `b` 在布局上的下一块
fn next_block(rw: &Rewriter<'_, '_>, b: BlockId) -> Option<BlockId> {
    let ssa = rw.ssa();
    let r = ssa.block(b).parent()?;
    let blocks = ssa.region(r).blocks();
    let i = blocks.iter().position(|&x| x == b)?;
    blocks.get(i + 1).copied()
}

/// 传给后继块的值换成寄存器里的值（`i128` 是两个，后继块的参数同样拆开）
fn pass_args(e: &mut Emit<'_, '_, '_>, vs: &[ValueId]) -> Option<Vec<ValueId>> {
    // 与块参数的展开次序一致（见 `mod.rs`）：各值的第一部分依次在前，`i128` 的高半依次添在最后
    let mut out = Vec::with_capacity(vs.len());
    let mut his = Vec::new();
    for &v in vs {
        for (i, x) in e.parts(v)?.into_iter().enumerate() {
            // 块参数是虚拟寄存器：物理寄存器先拷出来
            let x = match (Gpr::try_from(e.rw.ssa().value(x).ty()), Vreg::from_type(e.rw.ssa().value(x).ty())) {
                (Ok(g), _) if g.num.is_some() || g.size != Size::Q => e.mv_to(x, XV),
                (_, Ok(r)) if r.num.is_some() => e.fmv_to(x, VV),
                _ => x,
            };
            if i == 0 { out.push(x) } else { his.push(x) }
        }
    }
    out.extend(his);
    Some(out)
}

/// 在 `at` 处无条件跳到 `dest`：是 `from` 的下一块时落空，否则 `jmp`
fn jump(rw: &mut Rewriter<'_, '_>, from: BlockId, dest: BlockId, dest_args: Vec<ValueId>, at: At) {
    if next_block(rw, from) == Some(dest) {
        rw.create_at(&x86::Fallthrough { dest, dest_args, ..Default::default() }, at);
    } else {
        rw.create_at(&x86::JmpRel32 { dest, dest_args, ..Default::default() }, at);
    }
}

/// 在块末尾 `at` 处按标志 `flags` 的条件 `cond`（`negate` 时取反）跳到 `dest`，否则落空到 `fall`
fn cond_jump(rw: &mut Rewriter<'_, '_>, flags: ValueId, cond: u8, negate: bool, dest: (BlockId, Vec<ValueId>), fall: (BlockId, Vec<ValueId>), at: At) {
    let ((dest, dest_args), (fall, fall_args)) = (dest, fall);
    let cond = if negate { cond ^ 1 } else { cond };
    rw.create_at(&x86::JccRel32 { flags, cond, dest, dest_args, fall, fall_args, ..Default::default() }, at);
}

/// 条件跳转：在块 `from` 末尾按标志与条件码跳到 `t`，否则到 `f`；`op` 是被替换的终结 op（之后删掉）
fn branch(rw: &mut Rewriter<'_, '_>, op: OpId, from: BlockId, flags: ValueId, cond: u8, t: (BlockId, Vec<ValueId>), f: (BlockId, Vec<ValueId>)) {
    let next = next_block(rw, from);
    if next == Some(f.0) {
        cond_jump(rw, flags, cond, false, t, f, At::Before(op));
    } else if next == Some(t.0) {
        cond_jump(rw, flags, cond, true, f, t, At::Before(op));
    } else {
        let cont = rw.split_block(op);
        cond_jump(rw, flags, cond, false, t, (cont, Vec::new()), At::End(from));
        rw.create(&x86::JmpRel32 { dest: f.0, dest_args: f.1, ..Default::default() }, op);
    }
    rw.erase(op);
}

/// llvm.br
struct Br;

impl<'a> Rule<'a> for Br {
    type Root = llvm::BrOp;

    fn rewrite(&self, r: &llvm::BrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(from) = rw.ssa().op(op).parent_block() else { return false };
        let mut e = Emit::new(rw, op);
        let Some(args) = pass_args(&mut e, &r.dest_operands) else { return false };
        jump(e.rw, from, r.dest, args, At::Before(op));
        e.rw.erase(op);
        true
    }
}

/// llvm.cond_br
struct CondBr;

impl<'a> Rule<'a> for CondBr {
    type Root = llvm::CondBrOp;

    fn rewrite(&self, r: &llvm::CondBrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(from) = rw.ssa().op(op).parent_block() else { return false };
        let cmp = rw.ssa().value(r.condition).defining_op().filter(|&d| fused_into_branch(rw, d) == Some(op));
        let ic = cmp.and_then(|d| rw.ssa().op(d).get::<llvm::ICmpOp>());
        // 浮点比较里要两个条件的（`oeq`、`une`…）不合成
        let fc = cmp.and_then(|d| rw.ssa().op(d).get::<llvm::FCmpOp>()).and_then(|c| match fcmp_cond(c.predicate) {
            Some((cond, None, swap)) => Some((c, cond, swap)),
            _ => None,
        });
        let mut e = Emit::new(rw, op);
        let (flags, cond, fused) = if let Some(c) = ic {
            let Some((flags, cond)) = icmp(&mut e, &c) else { return false };
            (flags, cond, true)
        } else if let Some((c, cond, swap)) = fc {
            let Some(flags) = super::float::fcmp(&mut e, &c, swap) else { return false };
            (flags, cond, true)
        } else {
            let Some(c) = e.get(r.condition) else { return false };
            (e.test(c), CC_NE, false)
        };
        let dead = if fused { cmp } else { None };
        // 块参数的拷贝不改标志（`mov`），可以放在比较之后
        let (Some(ta), Some(fa)) = (pass_args(&mut e, &r.true_dest_operands), pass_args(&mut e, &r.false_dest_operands)) else { return false };
        branch(e.rw, op, from, flags, cond, (r.true_dest, ta), (r.false_dest, fa));
        if let Some(d) = dead {
            rw.erase(d);
        }
        true
    }
}

/// llvm.switch：逐个比较
struct Switch;

impl<'a> Rule<'a> for Switch {
    type Root = llvm::SwitchOp;

    fn rewrite(&self, r: &llvm::SwitchOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().value(r.value).ty();
        let wide = super::emit::is_wide(ty);
        let Some(w) = (if wide { Some(128) } else { Class::of(ty).and_then(Class::width) }) else { return false };
        let Some(ks) = (if wide { case_values_wide(&r.case_values) } else { case_values(&r.case_values).map(|v| v.into_iter().map(i128::from).collect()) }) else {
            return false;
        };
        let sizes = r.case_operand_segments.dense_values().unwrap_or_default();
        if ks.len() != r.case_destinations.len() {
            return false;
        }
        let Some(mut from) = rw.ssa().op(op).parent_block() else { return false };
        let mut e = Emit::new(rw, op);
        // `i128`：各分支在原块里先算出 (lo ^ klo) | (hi ^ khi)，比较块里只与 0 比
        let (v, halves) = if wide {
            let Some(p) = e.pair(r.value) else { return false };
            (p.0, Some(p))
        } else {
            let Some(v) = e.get(r.value) else { return false };
            (v, None)
        };
        // 先在原块里备好各分支的比较值（放不进立即数的）与块参数
        let mut cases = Vec::with_capacity(ks.len());
        let mut pos = 0usize;
        for (i, (&k, &d)) in ks.iter().zip(&r.case_destinations).enumerate() {
            let n = sizes.get(i).copied().unwrap_or(0) as usize;
            let Some(args) = r.case_operands.get(pos..pos + n).and_then(|vs| pass_args(&mut e, vs)) else { return false };
            pos += n;
            let (lhs, rhs) = match halves {
                Some((lo, hi)) => {
                    let half = |e: &mut Emit<'_, '_, '_>, v, k: i64| {
                        if k == 0 {
                            v
                        } else {
                            let c = e.li(k);
                            e.xor(v, c)
                        }
                    };
                    let x = half(&mut e, lo, k as i64);
                    let y = half(&mut e, hi, (k >> 64) as i64);
                    (e.or(x, y), Err(0))
                }
                None => {
                    let k = normalize(k as i64, w);
                    (v, if imm32(k) { Err(k) } else { Ok(e.li(k)) })
                }
            };
            cases.push((lhs, rhs, d, args));
        }
        let Some(default_args) = pass_args(&mut e, &r.default_operands) else { return false };
        for (v, rhs, d, args) in cases {
            let cont = e.rw.split_block(op);
            let end = At::End(from);
            let cmp = match rhs {
                Ok(k) => e.rw.create_at(&x86::CmpRr { dst: v, src: k, size: Size::Q, ..Default::default() }, end),
                Err(k) => e.rw.create_at(&x86::CmpRi { dst: v, imm: k, size: Size::Q, ..Default::default() }, end),
            };
            let flags = e.rw.ssa().op(cmp).result(0);
            cond_jump(e.rw, flags, CC_E, false, (d, args), (cont, Vec::new()), end);
            from = cont;
        }
        jump(e.rw, from, r.default_destination, default_args, At::Before(op));
        e.rw.erase(op);
        true
    }
}

/// 结构体类型的各字段占的寄存器（只认字段都是标量或 `i128` 的结构体）；不是结构体或放不下为 `None`
fn struct_parts(t: &Type<'_>) -> Option<Vec<Vec<Class>>> {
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

/// llvm.return：返回值拷到 `rax` / `xmm0`（结构体按字段），`ret`（隐式读返回值）
struct Return;

impl<'a> Rule<'a> for Return {
    type Root = llvm::ReturnOp;

    fn rewrite(&self, r: &llvm::ReturnOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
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
                if xs.len() != regs.len() {
                    return false;
                }
                for (x, r) in xs.into_iter().zip(&regs) {
                    implicit.push(copy_to(&mut e, x, r));
                }
            }
            _ => return false,
        }
        e.op(&x86::Ret { implicit_uses: implicit, ..Default::default() });
        e.rw.erase(op);
        true
    }
}

/// 按 SysV 调用 `target`（符号名，或函数指针的值）：实参 `args` 放进参数寄存器 / 栈，`call`，
/// 返回值（类 `rets`）拷回虚拟寄存器。`fixed`：变参调用的固定参数个数。实参类型不认识时为 `None`（什么也没生成）
pub(super) fn emit_call(e: &mut Emit<'_, '_, '_>, target: Result<String, ValueId>, args: &[ValueId], fixed: Option<usize>, rets: &[Class]) -> Option<Vec<ValueId>> {
    let ret_regs = ret_regs(rets)?;
    let mut classes = Vec::with_capacity(args.len());
    for &v in args {
        classes.push(Class::parts(e.rw.ssa().value(v).ty())?);
    }
    let xs: Vec<Vec<ValueId>> = args.iter().map(|&v| e.parts(v)).collect::<Option<_>>()?;
    let callee = match target {
        Ok(name) => Ok(name),
        Err(f) => Err(e.get(f)?),
    };
    emit_call_regs(e, callee, &xs, &classes, fixed, rets, ret_regs)
}

/// 同 [`emit_call`]，实参已在虚拟寄存器里（`xs[i]` 是第 i 个实参的各部分，类 `classes[i]`），函数指针也是
fn emit_call_regs(e: &mut Emit<'_, '_, '_>, callee: Result<String, ValueId>, xs: &[Vec<ValueId>], classes: &[Vec<Class>], fixed: Option<usize>, rets: &[Class], ret_regs: Vec<Type<'static>>) -> Option<Vec<ValueId>> {
    let locs = assign_args(classes);
    let vector_regs = locs.iter().flatten().filter(|l| matches!(l, ArgLoc::F(_))).count() as i64;
    let xs: Vec<ValueId> = xs.concat();
    let classes: Vec<Class> = classes.concat();
    let locs: Vec<ArgLoc> = locs.concat();
    // 调用时的 rsp：`mov rsp, rsp_in` 标出（寄存器分配时换成序言之后的 rsp）；栈上的实参先存，再拷进参数寄存器（拷贝紧挨着调用）
    let need_sp = callee.is_err() || locs.iter().any(|l| matches!(l, ArgLoc::Stack(_)));
    let cur_sp = need_sp.then(|| {
        let sp_in = e.sp();
        e.mv_to(sp_in, phys(RSP))
    });
    let mut regs: Vec<(ValueId, Type<'static>)> = Vec::with_capacity(xs.len());
    for ((&x, &c), &l) in xs.iter().zip(&classes).zip(&locs) {
        match l {
            ArgLoc::Stack(off) => {
                let base = cur_sp;
                match c {
                    Class::F32 => e.op(&x86::MovssMr { src1: x, base, index: None, addr: at(off), ..Default::default() }),
                    Class::F64 => e.op(&x86::MovsdMr { src1: x, base, index: None, addr: at(off), ..Default::default() }),
                    Class::V { .. } => e.op(&x86::MovdquMr { src1: x, base, index: None, addr: at(off), ..Default::default() }),
                    Class::X(_) => e.op(&x86::MovMr { base, addr: at(off), src: x, size: Size::Q, ..Default::default() }),
                };
            }
            ArgLoc::X(n) => regs.push((x, phys(n).into())),
            ArgLoc::F(n) => regs.push((x, xmm(n).to_type())),
        }
    }
    let mut implicit_uses: Vec<ValueId> = regs.iter().map(|(x, r)| copy_to(e, *x, r)).collect();
    if fixed.is_some() {
        implicit_uses.push(e.li_to(vector_regs, 0));
    }
    let implicit_defs = ret_regs;
    let call = match callee {
        Ok(name) => e.op(&x86::Call { target: PcRel::Symbol(Symbol { name, addend: 0 }), implicit_uses, implicit_defs, ..Default::default() }),
        Err(f) => e.op(&x86::CallR64 { src1: f, rsp: cur_sp.expect("间接调用备了 rsp"), implicit_uses, implicit_defs, ..Default::default() }),
    };
    // 结果：依次是返回值寄存器；拷回虚拟寄存器，窄整数按约定扩展（SysV 不保证高位）
    let mut vals = Vec::with_capacity(rets.len());
    for (i, &c) in rets.iter().enumerate() {
        let phys = e.rw.ssa().op(call).result(i);
        vals.push(match c {
            Class::X(1) => e.and_imm(phys, 1),
            Class::X(w) if w < 64 => e.sext(phys, w),
            Class::X(_) => e.mv_to(phys, XV),
            Class::F32 | Class::F64 | Class::V { .. } => e.fmv_to(phys, VV),
        });
    }
    Some(vals)
}

/// llvm.call
struct Call;

impl<'a> Rule<'a> for Call {
    type Root = llvm::CallOp;

    fn rewrite(&self, r: &llvm::CallOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !r.op_bundle_operands.is_empty() || r.result.len() > 1 {
            return false;
        }
        let fixed = match &r.var_callee_type {
            None => None,
            Some(Attribute::Type(Type::Extended(t))) => match var_fixed(t.body.as_deref().unwrap_or("")) {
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
        let Some(vals) = emit_call(&mut e, target, args, fixed, &rets) else { return false };
        let mut parts = Vec::with_capacity(groups.len());
        let mut pos = 0;
        for g in &groups {
            parts.push(vals[pos..pos + g.len()].to_vec());
            pos += g.len();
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

/// llvm.unreachable：`ud2`，块到此结束
struct Unreachable;

impl<'a> Rule<'a> for Unreachable {
    type Root = llvm::UnreachableOp;

    fn rewrite(&self, _: &llvm::UnreachableOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        rw.create(&x86::Ud2::default(), op);
        rw.erase(op);
        true
    }
}

/// llvm.intr.trap：`ud2`
struct Trap;

impl<'a> Rule<'a> for Trap {
    type Root = llvm::Trap;

    fn rewrite(&self, _: &llvm::Trap, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        rw.create(&x86::Ud2::default(), op);
        rw.erase(op);
        true
    }
}

/// 登记本文件的规则
pub(super) fn register(t: &mut RuleTable) {
    t.add(Br).add(CondBr).add(Switch).add(Return).add(Call).add(Unreachable).add(Trap);
}

/// 入口块参数按调用约定换成物理寄存器，块开头拷到虚拟寄存器（再转回 llvm 类型给还没转换的使用者）；`i128` 的高半添一个参数；
/// 放在栈上的从 `rsp_in + 8 + 偏移` 读出，参数删掉
pub(super) fn entry_args(pass: &str, b: &mut Build<'_, '_>, entry: BlockId) -> Result<(), PassError> {
    let args = b.ssa.block(entry).args().to_vec();
    let mut classes = Vec::with_capacity(args.len());
    for &a in &args {
        let ty = b.ty(a);
        match Class::parts(&ty) {
            Some(cs) => classes.push(cs),
            None => return Err(PassError::new(pass, alloc::format!("参数类型 `{ty}` 放不进寄存器"))),
        }
    }
    let locs = assign_args(&classes);
    let first = b.ssa.block(entry).first_op();
    let pos = move || match first {
        Some(o) => At::Before(o),
        None => At::End(entry),
    };
    let mut sp = None;
    let mut gone = Vec::new();
    for (i, ((&a, cs), ls)) in args.iter().zip(&classes).zip(&locs).enumerate() {
        let old = b.ty(a);
        let mut vals = Vec::with_capacity(ls.len());
        let mut copies = Vec::with_capacity(ls.len());
        for (p, (&c, &l)) in cs.iter().zip(ls).enumerate() {
            let v = match l {
                ArgLoc::X(_) | ArgLoc::F(_) => {
                    let phys_ty: Type<'static> = match l {
                        ArgLoc::X(n) => phys(n).into(),
                        ArgLoc::F(n) => xmm(n).to_type(),
                        ArgLoc::Stack(_) => unreachable!("寄存器"),
                    };
                    let x = if p == 0 {
                        b.ssa.value_mut(a).set_ty(phys_ty);
                        a
                    } else {
                        b.ssa.block_mut(entry).add_arg(phys_ty, None)
                    };
                    let v = if c.xmm() {
                        b.value(&x86::MovapsRr { src1: x, dst: VV, ..Default::default() }, pos())
                    } else {
                        b.value(&x86::MovRr { src: x, rd: XV, ..Default::default() }, pos())
                    };
                    copies.push(b.ssa.value(v).defining_op().expect("刚建的拷贝"));
                    // 窄整数的高位不定：按约定扩展
                    match c {
                        Class::X(1) => b.value(&x86::AndRi { dst: v, imm: 1, rd: XV, ..Default::default() }, pos()),
                        Class::X(w) if w < 64 => {
                            let s = i64::from(64 - w);
                            let l = b.value(&x86::ShlRi { src1: v, imm: s, dst: XV, ..Default::default() }, pos());
                            b.value(&x86::SarRi { src1: l, imm: s, dst: XV, ..Default::default() }, pos())
                        }
                        _ => v,
                    }
                }
                ArgLoc::Stack(off) => {
                    if p == 0 {
                        gone.push(i);
                    }
                    let sp = *sp.get_or_insert_with(|| b.ssa.block_mut(entry).add_arg(phys(RSP).into(), None));
                    let (base, index, addr) = (Some(sp), None, at(off + 8));
                    match c {
                        Class::X(1 | 8) => b.value(&x86::MovsxRm64 { base, index, addr, msize: 1, dst: XV, ..Default::default() }, pos()),
                        Class::X(16) => b.value(&x86::MovsxRm64 { base, index, addr, msize: 2, dst: XV, ..Default::default() }, pos()),
                        Class::X(32) => b.value(&x86::MovsxdRm { base, index, addr, dst: XV, ..Default::default() }, pos()),
                        Class::X(_) => b.value(&x86::MovRm { base, addr, rd: XV, ..Default::default() }, pos()),
                        Class::F32 => b.value(&x86::MovssRm { base, index, addr, dst: VV, ..Default::default() }, pos()),
                        Class::F64 => b.value(&x86::MovsdRm { base, index, addr, dst: VV, ..Default::default() }, pos()),
                        Class::V { .. } => b.value(&x86::MovdquRm { base, index, addr, dst: VV, ..Default::default() }, pos()),
                    }
                }
            };
            vals.push(v);
        }
        let back = b.value(&UnrealizedConversionCast { inputs: vals, outputs: alloc::vec![old], ..Default::default() }, pos());
        let cast = b.ssa.value(back).defining_op().expect("刚建的转换");
        b.ssa.value_mut(a).replace_uses_if(back, |u| u.op != cast && !copies.contains(&u.op));
    }
    for &i in gone.iter().rev() {
        b.ssa.block_mut(entry).erase_arg(i);
    }
    Ok(())
}
