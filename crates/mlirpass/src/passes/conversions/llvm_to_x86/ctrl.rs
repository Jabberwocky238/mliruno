//! 控制流的选指令规则：`br`、`cond_br`、`switch`、`return`、`call`、`unreachable`、`trap`，以及入口块参数。不是 pass。
//!
//! - 跳到布局上的下一块用 `x86.fallthrough`（不出指令），否则 `jmp`。
//! - `cond_br`：条件是同块里只给它用的 `icmp` / `fcmp` 时合成 `cmp` + `jcc`，否则 `test c, c` + `jne`。
//!   条件跳转的落空目标必须是下一块：不是时条件取反（条件码最低位取反）、两个目标对调；都不是时拆出一块 `jmp` 到假目标。
//! - `switch`：逐个分支值 `cmp` + `je`，每次比较后拆出一块接着比，最后跳到缺省目标。
//! - 调用约定（SysV x86-64）：整数 / 指针实参依次放 `rdi` `rsi` `rdx` `rcx` `r8` `r9`，浮点放 `xmm0`–`xmm7`，用完的依次放栈上
//!   （每个 8 字节，从调用时的 `rsp` 起；进入被调函数时在 `rsp_in + 8` 起，`rsp_in` 处是返回地址）；`i128` 占两个相继的整数寄存器
//!   （放不下时整个上栈，按 16 字节对齐）。返回值在 `rax` / `rdx`、`xmm0` / `xmm1`（聚合按叶子）。`llvm.sret` 的地址就是第一个整数实参。
//!   窄整数的实参与返回值高位不定，收到时按值的约定扩展。变参调用在 `al` 里放用到的向量寄存器个数。
//!   放进物理寄存器的拷贝作调用 / 返回指令的隐式读，返回值寄存器作调用的隐式写（同 LLVM MIR）。聚合实参不做（规则不匹配）。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, BlockId, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::{ABI, AbiCall, AbiClass, AbiLoc, Const, Printer};
use mlirformat::dialects::builtin::UnrealizedConversionCast;
use mlirformat::dialects::llvm;
use mlirformat::dialects::x86::{self, Gpr, PcRel, Size, Symbol, SysV64, Vreg};
use mlircontext::At;
use mlirformat::Reg;

use crate::behaviors::ISel as _;
use crate::passes::conversions::Cast;
use crate::passes::conversions::llvm_lower::{NarrowExt, leaf_value, leaves, var_fixed};
use crate::layout::LlvmTy;
use super::emit::{Class, Emit, RSP, VV, XV, at, phys, xmm};
use crate::passes::conversions::Build;
use crate::{PassError, Rewriter, Rule, RuleTable};

/// 各值的各部分换成调用约定的分类
fn abi_classes(vals: &[Vec<Class>]) -> Vec<Vec<AbiClass>> {
    vals.iter().map(|cs| cs.iter().map(|&c| c.abi()).collect()).collect()
}

/// 各实参（`vals[i]` 是第 i 个实参的各部分，见 [`Class::parts`]）的位置（[`SysV64`]）
fn assign_args(vals: &[Vec<Class>]) -> Vec<Vec<AbiLoc>> {
    SysV64.args(&abi_classes(vals), AbiCall::default()).expect("SysV x86-64 的实参总放得下").locs
}

/// 返回值 / 结果寄存器（类型，[`SysV64`]）
fn ret_regs(ctx: &Context, cs: &[Class]) -> Option<Vec<Ty>> {
    let vals: Vec<Vec<AbiClass>> = cs.iter().map(|&c| alloc::vec![c.abi()]).collect();
    let locs = SysV64.rets(&vals)?;
    Some(locs.iter().map(|l| match l[..] {
        [AbiLoc::Gpr(n)] => phys(n).into(),
        [AbiLoc::Fpr(n)] => xmm(n).ty(ctx),
        _ => unreachable!("x86-64 的返回值只放寄存器"),
    }).collect())
}

/// 把值 `x` 拷到物理寄存器（类型 `r`）
fn copy_to(ctx: &Context, e: &mut Emit<'_, '_, '_>, x: ValueId, r: Ty) -> ValueId {
    match Gpr::from_type(ctx, r) {
        Ok(g) => e.mv_to(x, g),
        Err(_) => e.fmv_to(x, Vreg::from_type(ctx, r).expect("返回值寄存器是 gpr 或 xmm")),
    }
}

/// 聚合的一个叶子：（位置，占的寄存器）
type LeafParts = (Vec<i64>, Vec<Class>);

/// 聚合类型的各叶子：（位置，占的寄存器）；有放不进寄存器的叶子时为 `None`
fn leaf_parts(ctx: &Context, t: Ty) -> Option<Vec<LeafParts>> {
    let class = |t: LlvmTy| match t {
        LlvmTy::Int(w) if w <= 64 => Some(alloc::vec![Class::X(w)]),
        LlvmTy::Int(128) => Some(alloc::vec![Class::X(64), Class::X(64)]),
        LlvmTy::Ptr => Some(alloc::vec![Class::X(64)]),
        LlvmTy::F32 => Some(alloc::vec![Class::F32]),
        LlvmTy::F64 => Some(alloc::vec![Class::F64]),
        _ => None,
    };
    leaves(&LlvmTy::of(ctx, t)?).into_iter().map(|(at, t, _)| Some((at, class(t)?))).collect()
}

/// 返回值 `v` 的各部分：（类，值）。聚合按叶子拆，没填过的叶子（undef）值为 `None`；聚合不是 `insertvalue` 拼出来的为 `None`
fn ret_parts(ctx: &Context, e: &mut Emit<'_, '_, '_>, v: ValueId) -> Option<Vec<(Class, Option<ValueId>)>> {
    let ty = e.rw.ty_of(v);
    let fields = match Class::parts(ctx, ty) {
        Some(cs) => alloc::vec![(cs, Some(v))],
        None => leaf_parts(ctx, ty)?.into_iter().map(|(at, cs)| Some((cs, leaf_value(e.rw.ssa(), v, &at)?))).collect::<Option<Vec<_>>>()?,
    };
    let mut out = Vec::with_capacity(fields.len());
    for (cs, x) in fields {
        match x {
            Some(x) => {
                let xs = e.parts(ctx, x)?;
                if xs.len() != cs.len() {
                    return None;
                }
                out.extend(cs.into_iter().zip(xs.into_iter().map(Some)));
            }
            None => out.extend(cs.into_iter().map(|c| (c, None))),
        }
    }
    Some(out)
}

/// llvm.return：返回值拷到 `rax` / `xmm0`（聚合按叶子），`ret`（隐式读返回值）
struct Return;

impl<'a> Rule<'a> for Return {
    type Root = llvm::ReturnOp;

    fn rewrite(&self, r: &llvm::ReturnOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let mut e = Emit::new(rw, op);
        let mut implicit = Vec::new();
        match r.arg[..] {
            [] => {}
            [v] => {
                let Some(parts) = ret_parts(ctx, &mut e, v) else { return false };
                let (cs, mut xs): (Vec<Class>, Vec<Option<ValueId>>) = parts.into_iter().unzip();
                let Some(regs) = ret_regs(ctx, &cs) else { return false };
                let ext = NarrowExt::of_return(e.rw.ssa(), op);
                if let Some(Some(x)) = xs.first_mut() {
                    *x = ext32(&mut e, *x, &cs, ext);
                }
                // 没填过的部分不管：那个寄存器里是什么都行
                for (x, r) in xs.into_iter().zip(regs) {
                    if let Some(x) = x {
                        implicit.push(copy_to(ctx, &mut e, x, r));
                    }
                }
            }
            _ => return false,
        }
        e.op(&x86::Ret { implicit_uses: implicit, ..Default::default() });
        e.rw.erase(op);
        true
    }
}

/// 窄整数（类 `cs`）按 `ext` 扩展到 32 位（`i1` 本来就是 0 / 1）
fn ext32(e: &mut Emit<'_, '_, '_>, x: ValueId, cs: &[Class], ext: NarrowExt) -> ValueId {
    match (cs, ext) {
        ([Class::X(w @ 2..32)], NarrowExt::Zero) => e.w32().zext(x, *w),
        ([Class::X(w @ 1..32)], NarrowExt::Sign) => e.sext(x, *w),
        _ => x,
    }
}

/// 实参 `xs`（类 `classes`）按属性 `ext` 扩展到 32 位
fn extend_args(e: &mut Emit<'_, '_, '_>, xs: &mut [Vec<ValueId>], classes: &[Vec<Class>], ext: &[NarrowExt]) {
    for ((x, cs), &k) in xs.iter_mut().zip(classes).zip(ext) {
        x[0] = ext32(e, x[0], cs, k);
    }
}

/// 按 SysV 调用 `target`（符号名，或函数指针的值）：实参 `args` 放进参数寄存器 / 栈，`call`，
/// 返回值（类 `rets`）拷回虚拟寄存器。`fixed`：变参调用的固定参数个数。实参类型不认识时为 `None`（什么也没生成）
pub(super) fn emit_call(ctx: &Context, e: &mut Emit<'_, '_, '_>, target: Result<String, ValueId>, args: &[ValueId], ext: &[NarrowExt], fixed: Option<usize>, rets: &[Class]) -> Option<Vec<ValueId>> {
    let ret_regs = ret_regs(ctx, rets)?;
    let mut classes = Vec::with_capacity(args.len());
    for &v in args {
        classes.push(Class::parts(ctx, e.rw.ssa().value(v).ty())?);
    }
    let mut xs: Vec<Vec<ValueId>> = args.iter().map(|&v| e.parts(ctx, v)).collect::<Option<_>>()?;
    extend_args(e, &mut xs, &classes, ext);
    let callee = match target {
        Ok(name) => Ok(name),
        Err(f) => Err(e.get(f)?),
    };
    emit_call_regs(ctx, e, callee, &xs, &classes, fixed, rets, ret_regs)
}

/// 同 [`emit_call`]，实参已在虚拟寄存器里（`xs[i]` 是第 i 个实参的各部分，类 `classes[i]`），函数指针也是
fn emit_call_regs(ctx: &Context, e: &mut Emit<'_, '_, '_>, callee: Result<String, ValueId>, xs: &[Vec<ValueId>], classes: &[Vec<Class>], fixed: Option<usize>, rets: &[Class], ret_regs: Vec<Ty>) -> Option<Vec<ValueId>> {
    let (implicit_uses, cur_sp) = call_args(ctx, e, callee.is_err(), xs, classes, fixed);
    // 结果类型存驻留句柄（T45 S3b）
    let implicit_defs: Vec<mlirformat::LlvmTy> = ret_regs.iter().map(|t| t).collect();
    let call = match callee {
        Ok(name) => e.op(&x86::Call { target: PcRel::Symbol(Symbol { name, addend: 0 }), implicit_uses, implicit_defs, ..Default::default() }),
        Err(f) => e.op(&x86::CallR64 { src1: f, rsp: cur_sp.expect("间接调用备了 rsp"), implicit_uses, implicit_defs, ..Default::default() }),
    };
    Some(call_results(e, call, rets))
}

/// 实参就位（栈上的先存，再拷进参数寄存器，拷贝紧挨着调用；变参调用另给 `al` = 向量寄存器个数）：返回隐式读与调用时的 rsp
/// （经寄存器调用、或有栈上实参时有）
fn call_args(ctx: &Context, e: &mut Emit<'_, '_, '_>, indirect: bool, xs: &[Vec<ValueId>], classes: &[Vec<Class>], fixed: Option<usize>) -> (Vec<ValueId>, Option<ValueId>) {
    let locs = assign_args(classes);
    let vector_regs = locs.iter().flatten().filter(|l| matches!(l, AbiLoc::Fpr(_))).count() as i64;
    let xs: Vec<ValueId> = xs.concat();
    let classes: Vec<Class> = classes.concat();
    let locs: Vec<AbiLoc> = locs.concat();
    // 调用时的 rsp：`mov rsp, rsp_in` 标出（寄存器分配时换成序言之后的 rsp）；栈上的实参先存，再拷进参数寄存器（拷贝紧挨着调用）
    let need_sp = indirect || locs.iter().any(|l| matches!(l, AbiLoc::Stack(_)));
    let cur_sp = need_sp.then(|| {
        let sp_in = e.sp(ctx);
        e.mv_to(sp_in, phys(RSP))
    });
    let mut regs: Vec<(ValueId, Ty)> = Vec::with_capacity(xs.len());
    for ((&x, &c), &l) in xs.iter().zip(&classes).zip(&locs) {
        match l {
            AbiLoc::Stack(off) => {
                let base = cur_sp;
                match c {
                    Class::F32 => e.op(&x86::MovssMr { src1: x, base, index: None, addr: at(off), ..Default::default() }),
                    Class::F64 => e.op(&x86::MovsdMr { src1: x, base, index: None, addr: at(off), ..Default::default() }),
                    Class::V { .. } => e.op(&x86::MovdquMr { src1: x, base, index: None, addr: at(off), ..Default::default() }),
                    Class::X(_) => e.op(&x86::MovMr { base, addr: at(off), src: x, size: Size::Q, ..Default::default() }),
                };
            }
            AbiLoc::Gpr(n) => regs.push((x, phys(n).into())),
            AbiLoc::Fpr(n) => regs.push((x, xmm(n).ty(ctx))),
        }
    }
    let mut implicit_uses: Vec<ValueId> = regs.iter().map(|(x, r)| copy_to(ctx, e, *x, *r)).collect();
    if fixed.is_some() {
        implicit_uses.push(e.li_to(vector_regs, 0));
    }
    (implicit_uses, cur_sp)
}

/// 调用 `call` 的结果（依次是返回值寄存器，类 `rets`）拷回虚拟寄存器，窄整数按约定扩展（SysV 不保证高位）
fn call_results(e: &mut Emit<'_, '_, '_>, call: OpId, rets: &[Class]) -> Vec<ValueId> {
    let mut vals = Vec::with_capacity(rets.len());
    for (i, &c) in rets.iter().enumerate() {
        let phys = e.rw.ssa().op(call).results()[i];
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
    /// 结果的各叶子（标量是一个，位置为空）
    leaves: Vec<LeafParts>,
    /// 结果是聚合（只被取叶子的 `extractvalue` 用）
    is_agg: bool,
    /// 各实参由调用方做的扩展
    ext: Vec<NarrowExt>,
}

impl CallShape {
    /// 结果：一个标量 / `i128`，或这些组成的聚合（只被取叶子的 `extractvalue` 用）；变参调用的固定参数个数取自 `var_callee_type`
    fn of(rw: &Rewriter<'_, '_>, op: OpId, result: &[Ty], callee: &Option<Attr>, callee_operands: &[ValueId], var_callee_type: &Option<Attr>, arg_attrs: Option<Attr>) -> Option<Self> {
        let ctx = rw.ctx();
        if result.len() > 1 {
            return None;
        }
        let fixed = match var_callee_type.map(|x| ctx.attr_data(x)) {
            None => None,
            Some(AttrData::Type(TypeData::Extended(t))) => Some(var_fixed(t.body.as_deref().unwrap_or(""))?),
            Some(_) => return None,
        };
        let leaves: Vec<LeafParts> = match result.first() {
            None => Vec::new(),
            Some(t) => match Class::parts(ctx, *t) {
                Some(cs) => alloc::vec![(Vec::new(), cs)],
                None => leaf_parts(ctx, *t)?,
            },
        };
        let is_agg = result.first().is_some_and(|t| Class::parts(ctx, *t).is_none());
        if is_agg {
            let res = rw.ssa().op(op).results()[0];
            let leaf = |u: OpId| rw.ssa().op(u).get::<llvm::ExtractValueOp>().and_then(|x| Const::ints_of(ctx, x.position)).is_some_and(|p| leaves.iter().any(|(at, _)| *at == p));
            if !rw.ssa().value(res).uses().iter().all(|u| leaf(u.op)) {
                return None;
            }
        }
        let (target, args) = match callee.map(|x| ctx.attr_data(x)) {
            Some(AttrData::SymbolRef(path)) => (Ok(String::from(ctx.sym_str(*path.last()?))), callee_operands.to_vec()),
            Some(_) => return None,
            None => {
                let (&f, rest) = callee_operands.split_first()?;
                (Err(f), rest.to_vec())
            }
        };
        let ext = NarrowExt::all(ctx, arg_attrs, args.len());
        Some(Self { target, args, fixed, leaves, is_agg, ext })
    }

    fn rets(&self) -> Vec<Class> {
        self.leaves.iter().flat_map(|(_, cs)| cs).copied().collect()
    }

    /// 用拷回虚拟寄存器的结果 `vals` 替换 `op` 的结果（聚合时替换各 `extractvalue`），删掉 `op`
    fn replace(&self, rw: &mut Rewriter<'_, '_>, op: OpId, vals: &[ValueId]) {
        let ctx = rw.ctx();
        let mut parts = Vec::with_capacity(self.leaves.len());
        let mut pos = 0;
        for (_, g) in &self.leaves {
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
        } else if !self.is_agg {
            put(rw, op, &parts[0]);
        } else {
            let res = rw.ssa().op(op).results()[0];
            let users: Vec<OpId> = rw.ssa().value(res).uses().iter().map(|u| u.op).collect();
            for u in users {
                let Some(x) = rw.ssa().op(u).get::<llvm::ExtractValueOp>() else { continue };
                let Some(p) = Const::ints_of(ctx, x.position).and_then(|p| self.leaves.iter().position(|(at, _)| *at == p)) else { continue };
                put(rw, u, &parts[p]);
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
        let ctx = rw.ctx();
        // 保证的尾调用还没做：报错，不退成普通调用
        if r.is_musttail() || !r.op_bundle_operands.is_empty() {
            return false;
        }
        let results: Vec<Ty> = r.result.iter().map(|&t| t.clone()).collect();
        let Some(shape) = CallShape::of(rw, op, &results, &r.callee, &r.callee_operands, &r.var_callee_type, r.arg_attrs) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(vals) = emit_call(ctx, &mut e, shape.target.clone(), &shape.args, &shape.ext, shape.fixed, &shape.rets()) else { return false };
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
        let ctx = rw.ctx();
        if !r.op_bundle_operands.is_empty() {
            return false;
        }
        let results: Vec<Ty> = r.result.iter().map(|&t| t.clone()).collect();
        let Some(shape) = CallShape::of(rw, op, &results, &r.callee, &r.callee_operands, &r.var_callee_type, r.arg_attrs) else { return false };
        let rets = shape.rets();
        let Some(mut implicit_defs) = ret_regs(ctx, &rets) else { return false };
        // rax / rdx 不是返回值时也作隐式写（排在返回值之后），落地块从这里取
        for n in [0, 2] {
            let t: Ty = phys(n).into();
            if !implicit_defs.contains(&t) {
                implicit_defs.push(t);
            }
        }
        let eh = |defs: &[Ty], n: u8| {
            let t: Ty = phys(n).into();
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
            let Some(c) = Class::parts(ctx, e.rw.ssa().value(v).ty()) else { return false };
            classes.push(c);
        }
        let Some(mut xs) = shape.args.iter().map(|&v| e.parts(ctx, v)).collect::<Option<Vec<_>>>() else { return false };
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
        let (implicit_uses, rsp) = call_args(ctx, &mut e, rn.is_some(), &xs, &classes, shape.fixed);
        let callee = shape.target.clone().unwrap_or_default();
        let implicit_defs: Vec<mlirformat::LlvmTy> = implicit_defs.iter().map(|t| t).collect();
        let call = e.op(&x86::Invoke { callee, rn, rsp: rn.and(rsp), implicit_uses, implicit_defs, dest: r.normal_dest, dest_args, unwind: r.unwind_dest, unwind_args });
        let (ptr, sel) = (e.rw.ssa().op(call).results()[ptr_at], e.rw.ssa().op(call).results()[sel_at]);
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
    let ctx = rw.ctx();
    let mut e = Emit::new(rw, lp);
    e.op(pad);
    let parts = [e.mv_to(ptr, XV), e.mv_to(sel, XV)];
    let res = e.rw.ssa().op(lp).results()[0];
    let users: Vec<OpId> = e.rw.ssa().value(res).uses().iter().map(|u| u.op).collect();
    for u in users {
        let Some(x) = e.rw.ssa().op(u).get::<llvm::ExtractValueOp>() else { continue };
        let Some(i) = Const::ints_of(ctx, x.position).and_then(|p| p.first().copied()) else { continue };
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
        let ctx = rw.ctx();
        let mut e = Emit::new(rw, op);
        let Some(ptr) = field0(&mut e, r.value) else { return false };
        let Some(defs) = ret_regs(ctx, &[]) else { return false };
        if emit_call_regs(ctx, &mut e, Ok(String::from("_Unwind_Resume")), &[alloc::vec![ptr]], &[alloc::vec![Class::X(64)]], None, &[], defs).is_none() {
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
    let ctx = &b.ssa.ctx().clone();
    let args = b.ssa.block(entry).args().to_vec();
    let mut classes = Vec::with_capacity(args.len());
    for &a in &args {
        let ty = b.ty(a);
        match Class::parts(ctx, ty) {
            Some(cs) => classes.push(cs),
            None => return Err(PassError::new(pass, alloc::format!("参数类型 `{ty}` 放不进寄存器", ty = Printer::type_text(ctx, ty)))),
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
                AbiLoc::Gpr(_) | AbiLoc::Fpr(_) => {
                    let phys_ty: Ty = match l {
                        AbiLoc::Gpr(n) => phys(n).into(),
                        AbiLoc::Fpr(n) => xmm(n).ty(ctx),
                        AbiLoc::Stack(_) => unreachable!("寄存器"),
                    };
                    let x = if p == 0 {
                        let h_ty = phys_ty;
                        b.ssa.value_mut(a).set_ty(h_ty);
                        a
                    } else {
                        let h_ty = phys_ty;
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
                AbiLoc::Stack(off) => {
                    if p == 0 {
                        gone.push(i);
                    }
                    let sp = *sp.get_or_insert_with(|| { let h_ty = phys(RSP).ty(ctx); b.ssa.block_mut(entry).add_arg(h_ty, None) });
                    let (base, index, addr) = (Some(sp), None, at(off + 8));
                    match c {
                        // `i1` 取最低位（同寄存器里的）：调用方不保证其余各位
                        Class::X(1) => {
                            let x = b.value(&x86::MovzxRm { base, index, addr, msize: 1, width: x86::OpWidth::W32, dst: Gpr { size: Size::D, num: None }, ..Default::default() }, pos());
                            b.value(&x86::AndRi { src1: x, imm: 1, dst: XV, ..Default::default() }, pos())
                        }
                        Class::X(8) => b.value(&x86::MovzxRm { base, index, addr, msize: 1, width: x86::OpWidth::W32, dst: Gpr { size: Size::D, num: None }, ..Default::default() }, pos()),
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
        let h_outputs = alloc::vec![old];
        let back = b.value(&UnrealizedConversionCast { inputs: vals, outputs: h_outputs, ..Default::default() }, pos());
        let cast = b.ssa.value(back).defining_op().expect("刚建的转换");
        b.ssa.value_mut(a).replace_uses_if(back, |u| u.op != cast && !copies.contains(&u.op));
    }
    for &i in gone.iter().rev() {
        b.ssa.block_mut(entry).erase_arg(i);
    }
    Ok(())
}
