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

use crate::behaviors::Isel as _;
use super::super::Cast;
use super::super::llvm_lower::{Ty, struct_fields, var_fixed};
use super::emit::{Class, Emit, RSP, VV, XV, at, phys, xmm};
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
                let f = e.rw.ssa().op(op).parent_op();
                let attrs = f.and_then(|f| e.rw.ssa().op(f).get::<llvm::LLVMFuncOp>()).and_then(|f| f.res_attrs);
                let k = ext_attrs(attrs.as_ref(), 1)[0];
                xs[0] = ext32(&mut e, xs[0], &cs, k);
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

/// 第 `i` 个参数（或结果）的属性字典里有 `name`
fn has_attr(attrs: Option<&Attribute<'_>>, i: usize, name: &str) -> bool {
    let Some(Attribute::Array(dicts)) = attrs else { return false };
    matches!(dicts.get(i), Some(Attribute::Dict(d)) if d.iter().any(|a| a.name == name))
}

/// 各参数的（`llvm.zeroext`，`llvm.signext`）
fn ext_attrs(attrs: Option<&Attribute<'_>>, n: usize) -> Vec<(bool, bool)> {
    (0..n).map(|i| (has_attr(attrs, i, "llvm.zeroext"), has_attr(attrs, i, "llvm.signext"))).collect()
}

/// 带 `llvm.zeroext` / `llvm.signext` 的窄整数（类 `cs`）扩展到 32 位
fn ext32(e: &mut Emit<'_, '_, '_>, x: ValueId, cs: &[Class], (zext, sext): (bool, bool)) -> ValueId {
    match (cs, zext, sext) {
        ([Class::X(w @ 1..32)], true, _) => e.w32().zext(x, *w),
        ([Class::X(w @ 2..32)], _, true) => e.sext(x, *w),
        _ => x,
    }
}

/// 实参 `xs`（类 `classes`）按属性 `ext` 扩展到 32 位
fn extend_args(e: &mut Emit<'_, '_, '_>, xs: &mut [Vec<ValueId>], classes: &[Vec<Class>], ext: &[(bool, bool)]) {
    for ((x, cs), &k) in xs.iter_mut().zip(classes).zip(ext) {
        x[0] = ext32(e, x[0], cs, k);
    }
}

/// 按 SysV 调用 `target`（符号名，或函数指针的值）：实参 `args` 放进参数寄存器 / 栈，`call`，
/// 返回值（类 `rets`）拷回虚拟寄存器。`fixed`：变参调用的固定参数个数。实参类型不认识时为 `None`（什么也没生成）
pub(super) fn emit_call(e: &mut Emit<'_, '_, '_>, target: Result<String, ValueId>, args: &[ValueId], ext: &[(bool, bool)], fixed: Option<usize>, rets: &[Class]) -> Option<Vec<ValueId>> {
    let ret_regs = ret_regs(rets)?;
    let mut classes = Vec::with_capacity(args.len());
    for &v in args {
        classes.push(Class::parts(e.rw.ssa().value(v).ty())?);
    }
    let mut xs: Vec<Vec<ValueId>> = args.iter().map(|&v| e.parts(v)).collect::<Option<_>>()?;
    extend_args(e, &mut xs, &classes, ext);
    let callee = match target {
        Ok(name) => Ok(name),
        Err(f) => Err(e.get(f)?),
    };
    emit_call_regs(e, callee, &xs, &classes, fixed, rets, ret_regs)
}

/// 同 [`emit_call`]，实参已在虚拟寄存器里（`xs[i]` 是第 i 个实参的各部分，类 `classes[i]`），函数指针也是
fn emit_call_regs(e: &mut Emit<'_, '_, '_>, callee: Result<String, ValueId>, xs: &[Vec<ValueId>], classes: &[Vec<Class>], fixed: Option<usize>, rets: &[Class], ret_regs: Vec<Type<'static>>) -> Option<Vec<ValueId>> {
    let (implicit_uses, cur_sp) = call_args(e, callee.is_err(), xs, classes, fixed);
    // 结果类型存驻留句柄（T45 S3b）
    let implicit_defs: Vec<mlircontext::Ty> = ret_regs.iter().map(|t| e.rw.ssa().interners().legacy_ty(t)).collect();
    let call = match callee {
        Ok(name) => e.op(&x86::Call { target: PcRel::Symbol(Symbol { name, addend: 0 }), implicit_uses, implicit_defs, ..Default::default() }),
        Err(f) => e.op(&x86::CallR64 { src1: f, rsp: cur_sp.expect("间接调用备了 rsp"), implicit_uses, implicit_defs, ..Default::default() }),
    };
    Some(call_results(e, call, rets))
}

/// 实参就位（栈上的先存，再拷进参数寄存器，拷贝紧挨着调用；变参调用另给 `al` = 向量寄存器个数）：返回隐式读与调用时的 rsp
/// （经寄存器调用、或有栈上实参时有）
fn call_args(e: &mut Emit<'_, '_, '_>, indirect: bool, xs: &[Vec<ValueId>], classes: &[Vec<Class>], fixed: Option<usize>) -> (Vec<ValueId>, Option<ValueId>) {
    let locs = assign_args(classes);
    let vector_regs = locs.iter().flatten().filter(|l| matches!(l, ArgLoc::F(_))).count() as i64;
    let xs: Vec<ValueId> = xs.concat();
    let classes: Vec<Class> = classes.concat();
    let locs: Vec<ArgLoc> = locs.concat();
    // 调用时的 rsp：`mov rsp, rsp_in` 标出（寄存器分配时换成序言之后的 rsp）；栈上的实参先存，再拷进参数寄存器（拷贝紧挨着调用）
    let need_sp = indirect || locs.iter().any(|l| matches!(l, ArgLoc::Stack(_)));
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
    (implicit_uses, cur_sp)
}

/// 调用 `call` 的结果（依次是返回值寄存器，类 `rets`）拷回虚拟寄存器，窄整数按约定扩展（SysV 不保证高位）
fn call_results(e: &mut Emit<'_, '_, '_>, call: OpId, rets: &[Class]) -> Vec<ValueId> {
    let mut vals = Vec::with_capacity(rets.len());
    for (i, &c) in rets.iter().enumerate() {
        let phys = e.rw.ssa().op(call).result(i);
        vals.push(match c {
            Class::X(1) => e.and_imm(phys, 1),
            Class::X(_) => e.mv_to(phys, XV),
            Class::F32 | Class::F64 | Class::V { .. } => e.fmv_to(phys, VV),
        });
    }
    vals
}

/// 一次调用的样子（`llvm.call` / `llvm.invoke` 共用）
struct CallShape {
    target: Result<String, ValueId>,
    args: Vec<ValueId>,
    /// 变参调用的固定参数个数
    fixed: Option<usize>,
    /// 各结果值占的寄存器分组
    groups: Vec<Vec<Class>>,
    /// 结果是结构体（只被 `extractvalue` 用）
    is_struct: bool,
    /// 各实参的（`llvm.zeroext`，`llvm.signext`）
    ext: Vec<(bool, bool)>,
}

impl CallShape {
    /// 结果：一个标量 / `i128`，或这些组成的结构体（只被 `extractvalue` 用）；变参调用的固定参数个数取自 `var_callee_type`
    fn of(rw: &Rewriter<'_, '_>, op: OpId, result: &[Type<'_>], callee: &Option<Attribute<'_>>, callee_operands: &[ValueId], var_callee_type: &Option<Attribute<'_>>, arg_attrs: Option<&Attribute<'_>>) -> Option<Self> {
        if result.len() > 1 {
            return None;
        }
        let fixed = match var_callee_type {
            None => None,
            Some(Attribute::Type(Type::Extended(t))) => Some(var_fixed(t.body.as_deref().unwrap_or(""))?),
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
        let ext = ext_attrs(arg_attrs, args.len());
        Some(Self { target, args, fixed, groups, is_struct, ext })
    }

    fn rets(&self) -> Vec<Class> {
        self.groups.concat()
    }

    /// 用拷回虚拟寄存器的结果 `vals` 替换 `op` 的结果（结构体时替换各 `extractvalue`），删掉 `op`
    fn replace(&self, rw: &mut Rewriter<'_, '_>, op: OpId, vals: &[ValueId]) {
        let mut parts = Vec::with_capacity(self.groups.len());
        let mut pos = 0;
        for g in &self.groups {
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
        if vals.is_empty() {
            rw.erase(op);
        } else if !self.is_struct {
            put(rw, op, &parts[0]);
        } else {
            let res = rw.ssa().op(op).result(0);
            let users: Vec<OpId> = rw.ssa().value(res).uses().iter().map(|u| u.op).collect();
            for u in users {
                let Some(x) = rw.ssa().op(u).get::<llvm::ExtractValueOp>() else { continue };
                let Some(i) = x.position.ints().and_then(|p| p.first().copied()) else { continue };
                let Some(p) = parts.get(i as usize) else { continue };
                put(rw, u, p);
            }
            rw.erase(op);
        }
    }
}

/// llvm.call
struct Call;

impl<'a> Rule<'a> for Call {
    type Root = llvm::CallOp;

    fn rewrite(&self, r: &llvm::CallOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !r.op_bundle_operands.is_empty() {
            return false;
        }
        let results: Vec<mlircontext::Type<'static>> = r.result.iter().map(|&t| rw.ssa().interners().legacy_type(t).clone()).collect();
        let Some(shape) = CallShape::of(rw, op, &results, &r.callee, &r.callee_operands, &r.var_callee_type, r.arg_attrs.as_ref()) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(vals) = emit_call(&mut e, shape.target.clone(), &shape.args, &shape.ext, shape.fixed, &shape.rets()) else { return false };
        shape.replace(e.rw, op, &vals);
        true
    }
}

/// llvm.invoke：`x86.invoke`（调用并终结本块：正常返回落到 `normal_dest`，须是下一块，见 `layout_blocks`；展开到
/// `unwind_dest`）；结果在正常去向的开头拷回。隐式写总含 rax / rdx：展开到落地块时那里是异常指针 / 选择子，落地块里的
/// `llvm.landingpad` 也在这里转换（见 [`landing_pad`]）
struct Invoke;

impl<'a> Rule<'a> for Invoke {
    type Root = llvm::InvokeOp;

    fn rewrite(&self, r: &llvm::InvokeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !r.op_bundle_operands.is_empty() {
            return false;
        }
        let results: Vec<mlircontext::Type<'static>> = r.result.iter().map(|&t| rw.ssa().interners().legacy_type(t).clone()).collect();
        let Some(shape) = CallShape::of(rw, op, &results, &r.callee, &r.callee_operands, &r.var_callee_type, r.arg_attrs.as_ref()) else { return false };
        let rets = shape.rets();
        let Some(mut implicit_defs) = ret_regs(&rets) else { return false };
        // rax / rdx 不是返回值时也作隐式写（排在返回值之后），落地块从这里取
        for n in [0, 2] {
            let t: Type<'static> = phys(n).into();
            if !implicit_defs.contains(&t) {
                implicit_defs.push(t);
            }
        }
        let eh = |defs: &[Type<'static>], n: u8| {
            let t: Type<'static> = phys(n).into();
            defs.iter().position(|d| *d == t).expect("刚加上")
        };
        let (ptr_at, sel_at) = (eh(&implicit_defs, 0), eh(&implicit_defs, 2));
        let Some(first) = rw.ssa().block(r.normal_dest).first_op() else { return false };
        // 落地块里的 `llvm.landingpad`（前面可能有重算的常量）；标记要的信息先取好，之后就改 IR 了
        let Some(lp) = rw.ssa().block(r.unwind_dest).ops().find(|&o| rw.ssa().op(o).is::<llvm::LandingpadOp>()) else { return false };
        let Some(pad) = pad_marker(rw, lp) else { return false };
        let mut e = Emit::new(rw, op);
        let mut classes = Vec::with_capacity(shape.args.len());
        for &v in &shape.args {
            let Some(c) = Class::parts(e.rw.ssa().value(v).ty()) else { return false };
            classes.push(c);
        }
        let Some(mut xs) = shape.args.iter().map(|&v| e.parts(v)).collect::<Option<Vec<_>>>() else { return false };
        extend_args(&mut e, &mut xs, &classes, &shape.ext);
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
        let (implicit_uses, rsp) = call_args(&mut e, rn.is_some(), &xs, &classes, shape.fixed);
        let callee = shape.target.clone().unwrap_or_default();
        let implicit_defs: Vec<mlircontext::Ty> = implicit_defs.iter().map(|t| e.rw.ssa().interners().legacy_ty(t)).collect();
        let call = e.op(&x86::Invoke { callee, rn, rsp: rn.and(rsp), implicit_uses, implicit_defs, dest: r.normal_dest, dest_args, unwind: r.unwind_dest, unwind_args });
        let (ptr, sel) = (e.rw.ssa().op(call).result(ptr_at), e.rw.ssa().op(call).result(sel_at));
        let mut e = Emit::new(e.rw, first);
        let vals = call_results(&mut e, call, &rets);
        shape.replace(e.rw, op, &vals);
        landing_pad(e.rw, lp, &pad, ptr, sel);
        true
    }
}

/// llvm.landingpad（`lp`）：`x86.landing_pad` 标记落地点；异常指针 / 选择子是 invoke 的隐式写 rax / rdx（`ptr` / `sel`），
/// 拷回虚拟寄存器。结果的 `extractvalue` 换成对应字段，其余使用者（`resume` 等）经转换取回两个字段
fn landing_pad(rw: &mut Rewriter<'_, '_>, lp: OpId, pad: &x86::LandingPad, ptr: ValueId, sel: ValueId) {
    let mut e = Emit::new(rw, lp);
    e.op(pad);
    let parts = [e.mv_to(ptr, XV), e.mv_to(sel, XV)];
    let res = e.rw.ssa().op(lp).result(0);
    let users: Vec<OpId> = e.rw.ssa().value(res).uses().iter().map(|u| u.op).collect();
    for u in users {
        let Some(x) = e.rw.ssa().op(u).get::<llvm::ExtractValueOp>() else { continue };
        let Some(i) = x.position.ints().and_then(|p| p.first().copied()) else { continue };
        let Some(&p) = parts.get(i as usize) else { continue };
        Cast::replace(e.rw, u, &[p]);
    }
    Cast::replace_many(e.rw, lp, &parts);
}

/// 落地块 `lp` 的标记：所在 `llvm.func` 的 personality、是否捕获一切；没有 personality 时为 `None`
fn pad_marker(rw: &Rewriter<'_, '_>, lp: OpId) -> Option<x86::LandingPad> {
    let (personality, catch_all) = crate::behaviors::landing_info(rw.ssa(), lp)?;
    Some(x86::LandingPad { personality, catch_all })
}

/// llvm.resume：`call _Unwind_Resume(异常指针)`，不返回（`ud2` 结束本块）。异常指针是落地块的第 0 个字段
struct Resume;

/// 结构体 `v` 的第 0 个字段（转换后的值）
fn field0(e: &mut Emit<'_, '_, '_>, v: ValueId) -> Option<ValueId> {
    match crate::behaviors::field0_source(e.rw.ssa(), v)? {
        Ok(p) => Some(p),
        Err(x) => e.get(x),
    }
}

impl<'a> Rule<'a> for Resume {
    type Root = llvm::ResumeOp;

    fn rewrite(&self, r: &llvm::ResumeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, op);
        let Some(ptr) = field0(&mut e, r.value) else { return false };
        let Some(defs) = ret_regs(&[]) else { return false };
        if emit_call_regs(&mut e, Ok(String::from("_Unwind_Resume")), &[alloc::vec![ptr]], &[alloc::vec![Class::X(64)]], None, &[], defs).is_none() {
            return false;
        }
        e.rw.create(&x86::Ud2::default(), op);
        e.rw.erase(op);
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
    crate::behaviors::register_ctrl(t, super::isel::X86);
    t.add(Return).add(Call).add(Invoke).add(Resume).add(Unreachable).add(Trap);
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
                        let h_ty = b.ssa.interners().legacy_ty(&phys_ty);
                        b.ssa.value_mut(a).set_ty(h_ty);
                        a
                    } else {
                        let h_ty = b.ssa.interners().legacy_ty(&phys_ty);
                        b.ssa.block_mut(entry).add_arg(h_ty, None)
                    };
                    let v = if c.xmm() {
                        b.value(&x86::MovapsRr { src1: x, dst: VV, ..Default::default() }, pos())
                    } else {
                        b.value(&x86::MovRr { src: x, rd: XV, ..Default::default() }, pos())
                    };
                    copies.push(b.ssa.value(v).defining_op().expect("刚建的拷贝"));
                    // 窄整数的高位不定：按约定扩展
                    match c {
                        Class::X(1) => b.value(&x86::AndRi { src1: v, imm: 1, dst: XV, ..Default::default() }, pos()),
                        _ => v,
                    }
                }
                ArgLoc::Stack(off) => {
                    if p == 0 {
                        gone.push(i);
                    }
                    let sp = *sp.get_or_insert_with(|| { let h_ty = b.ssa.interners().legacy_ty(&mlircontext::Type::from(phys(RSP))); b.ssa.block_mut(entry).add_arg(h_ty, None) });
                    let (base, index, addr) = (Some(sp), None, at(off + 8));
                    match c {
                        Class::X(1 | 8) => b.value(&x86::MovzxRm { base, index, addr, msize: 1, width: x86::OpWidth::W32, dst: Gpr { size: Size::D, num: None }, ..Default::default() }, pos()),
                        Class::X(16) => b.value(&x86::MovzxRm { base, index, addr, msize: 2, width: x86::OpWidth::W32, dst: Gpr { size: Size::D, num: None }, ..Default::default() }, pos()),
                        Class::X(32) => b.value(&x86::MovRm { base, addr, rd: Gpr { size: Size::D, num: None }, ..Default::default() }, pos()),
                        Class::X(_) => b.value(&x86::MovRm { base, addr, rd: XV, ..Default::default() }, pos()),
                        Class::F32 => b.value(&x86::MovssRm { base, index, addr, dst: VV, ..Default::default() }, pos()),
                        Class::F64 => b.value(&x86::MovsdRm { base, index, addr, dst: VV, ..Default::default() }, pos()),
                        Class::V { .. } => b.value(&x86::MovdquRm { base, index, addr, dst: VV, ..Default::default() }, pos()),
                    }
                }
            };
            vals.push(v);
        }
        let h_outputs = alloc::vec![b.ssa.interners().legacy_ty(&old)];
        let back = b.value(&UnrealizedConversionCast { inputs: vals, outputs: h_outputs, ..Default::default() }, pos());
        let cast = b.ssa.value(back).defining_op().expect("刚建的转换");
        b.ssa.value_mut(a).replace_uses_if(back, |u| u.op != cast && !copies.contains(&u.op));
    }
    for &i in gone.iter().rev() {
        b.ssa.block_mut(entry).erase_arg(i);
    }
    Ok(())
}
