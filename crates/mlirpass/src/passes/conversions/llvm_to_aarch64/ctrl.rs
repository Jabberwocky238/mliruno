//! 控制流的选指令规则：`br`、`cond_br`、`switch`、`return`、`call`、`unreachable`。不是 pass。
//!
//! - 跳到布局上的下一块用 `aarch64.fallthrough`（不出指令），否则 `b`。
//! - `cond_br`：条件是同块里只给它用的 `icmp` / `fcmp` 时合成 `cmp` / `fcmp` + `b.cond`，否则 `cbnz c`。
//!   条件跳转的落空目标必须是下一块：假目标不是下一块而真目标是时把条件取反（条件码最低位取反即逻辑非）、两个目标对调；
//!   都不是时从 `cond_br` 处拆出一块，里面 `b` 到假目标。
//! - `switch`：逐个分支值 `cmp` + `b.eq`，每次比较后拆出一块接着比，最后跳到缺省目标。
//! - 调用约定（AAPCS64）：整数 / 指针实参依次放 `x0`–`x7`，浮点放 `v0`–`v7`（`s` / `d`），用完的依次放栈上
//!   （每个 8 字节）；返回值在 `x0` / `v0`（聚合按叶子依次放 `x0`、`x1`…与 `v0`、`v1`…）。窄整数的实参与返回值
//!   高位不定（与 RISC-V 不同），收到时按值的约定扩展；带 `llvm.zeroext` / `llvm.signext` 的由产生它的一方扩展到
//!   32 位（同 LLVM：它编的另一方当成已扩展的来用）。`i128` 占一对从偶数编号起的 `x`；带 `llvm.sret` 的首个实参
//!   （放结果的地址）在 `x8`。放进物理寄存器的拷贝作
//!   调用 / 返回指令的隐式读，返回值寄存器作调用的隐式写（同 LLVM MIR）。聚合不做（规则不匹配）。
//! - Apple arm64（[`DarwinArm64`]）与 AAPCS64 的不同：栈上的实参按自身大小对齐、紧挨着放（不是每个 8 字节）；
//!   变参一律放栈上（每个 8 字节，`i128` 16 字节）。`x18` 保留不分配两边都一样（见寄存器分配）。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, ValueId, Ty, Context};
use mlirformat::{ABI, AbiCall, AbiClass, AbiLoc, Const};
use mlirformat::dialects::aarch64::{self, Aapcs64, DataKind, DataReg, Fpr, Gpr, Lo12, PcRel, Symbol};
use mlirformat::dialects::llvm;

use crate::behaviors::ISel as _;
use crate::passes::conversions::Cast;
use crate::passes::conversions::llvm_lower::{NarrowExt, has_attr, leaf_value, leaves, var_fixed};
use crate::layout::LlvmTy;
use super::emit::{Class, Emit, R31, XV};
use crate::{Rewriter, Rule, RuleTable};

/// 返回地址寄存器
const LR: u8 = 30;

/// 各值的各部分换成调用约定的分类
fn abi_classes(vals: &[Vec<Class>]) -> Vec<Vec<AbiClass>> {
    vals.iter().map(|cs| cs.iter().map(|&c| c.abi()).collect()).collect()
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
    /// 各实参由调用方做的扩展（缺的当没有）
    ext: Vec<NarrowExt>,
}

impl<A: ABI> Conv<A> {
    /// 按参数属性 `attrs`（`arg_attrs`，`n` 个实参）定 `sret` 与各实参的扩展
    pub(super) fn of_attrs(ctx: &Context, attrs: Option<Attr>, n: usize) -> Self {
        Self {
            abi: core::marker::PhantomData,
            sret: has_attr(ctx, attrs, 0, "llvm.sret"),
            fixed: None,
            ext: NarrowExt::all(ctx, attrs, n),
        }
    }

    /// 各实参（`vals[i]` 是第 i 个实参的各部分，见 [`Class::parts`]）的位置（[`ABI::args`]）
    pub(super) fn assign(&self, vals: &[Vec<Class>]) -> Vec<Vec<AbiLoc>> {
        A::default().args(&abi_classes(vals), AbiCall { fixed: self.fixed, sret: self.sret }).expect("aarch64 的实参总放得下").locs
    }
}

/// 类 `c` 的物理寄存器 `n`
pub(super) fn reg(c: Class, n: u8) -> DataReg {
    match c.fp_reg() {
        None => DataReg::Gpr(Gpr::x(n)),
        Some(size) => DataReg::Fpr(Fpr { size, num: Some(n) }),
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

/// 返回值 / 结果寄存器（[`ABI::rets`]）
fn ret_regs<A: ABI>(cs: &[Class]) -> Option<Vec<DataReg>> {
    let vals: Vec<Vec<AbiClass>> = cs.iter().map(|&c| alloc::vec![c.abi()]).collect();
    let locs = A::default().rets(&vals)?;
    Some(cs.iter().zip(locs).map(|(&c, l)| match l[..] {
        [AbiLoc::Gpr(n) | AbiLoc::Fpr(n)] => reg(c, n),
        _ => unreachable!("aarch64 的返回值只放寄存器"),
    }).collect())
}

/// 把值 `x` 拷到物理寄存器 `r`
fn copy_to(ctx: &Context, e: &mut Emit<'_, '_, '_>, x: ValueId, r: DataReg) -> ValueId {
    match r {
        DataReg::Gpr(g) => e.mv_to(ctx, x, g),
        DataReg::Fpr(f) => e.fmv_to(x, f),
    }
}

/// llvm.return：返回值拷到 `x0` / `v0`（聚合按叶子），`ret`（隐式读返回值）
struct Return<A>(core::marker::PhantomData<fn() -> A>);

impl<'a, A: ABI + 'static> Rule<'a> for Return<A> {
    type Root = llvm::ReturnOp;

    fn rewrite(&self, r: &llvm::ReturnOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ext = NarrowExt::of_return(rw.ssa(), op);
        let mut e = Emit::new(rw, op);
        let mut implicit = Vec::new();
        match r.arg[..] {
            [] => {}
            [v] => {
                let Some(parts) = ret_parts(ctx, &mut e, v) else { return false };
                let (cs, mut xs): (Vec<Class>, Vec<Option<ValueId>>) = parts.into_iter().unzip();
                let Some(regs) = ret_regs::<A>(&cs) else { return false };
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
        let lr = e.live_in(ctx, Gpr::x(LR));
        e.op(&aarch64::Ret { rn: lr, implicit, ..Default::default() });
        e.rw.erase(op);
        true
    }
}

/// llvm.call：实参拷到参数寄存器（多的存到栈上），`bl sym` / `blr rs`，返回值从 `x0` / `v0` 拷出
/// 按 AAPCS64 调用 `target`（符号名，或函数指针的值）：实参 `args` 放进参数寄存器 / 栈，`bl` / `blr`，
/// 返回值（类 `rets`）拷回虚拟寄存器。实参类型不认识时为 `None`（什么也没生成）
pub(super) fn emit_call<A: ABI + 'static>(ctx: &Context, e: &mut Emit<'_, '_, '_>, target: Result<String, ValueId>, args: &[ValueId], conv: &Conv<A>, rets: &[Class]) -> Option<Vec<ValueId>> {
    ret_regs::<A>(rets)?;
    let mut classes = Vec::with_capacity(args.len());
    for &v in args {
        classes.push(Class::parts(ctx, e.rw.ssa().value(v).ty())?);
    }
    let xs: Vec<Vec<ValueId>> = args.iter().map(|&v| e.parts(ctx, v)).collect::<Option<_>>()?;
    let callee = match target {
        Ok(name) => Ok(name),
        Err(f) => Err(e.get(f)?),
    };
    emit_call_regs(ctx, e, callee, &xs, &classes, conv, rets)
}

/// 同 [`emit_call`]，实参已在虚拟寄存器里（`xs[i]` 是第 i 个实参的各部分，类 `classes[i]`），函数指针也是
pub(super) fn emit_call_regs<A: ABI + 'static>(ctx: &Context, e: &mut Emit<'_, '_, '_>, callee: Result<String, ValueId>, xs: &[Vec<ValueId>], classes: &[Vec<Class>], conv: &Conv<A>, rets: &[Class]) -> Option<Vec<ValueId>> {
    let implicit_defs = ret_regs::<A>(rets)?;
    let implicit_uses = call_args(ctx, e, xs, classes, conv);
    let call = match callee {
        Ok(name) => e.op(&aarch64::Bl { callee: PcRel::Symbol(Symbol { name, addend: 0 }), implicit_uses, implicit_defs, ..Default::default() }),
        Err(rn) => e.op(&aarch64::Blr { rn, implicit_uses, implicit_defs, ..Default::default() }),
    };
    Some(call_results(ctx, e, call, rets))
}

/// 实参就位（栈上的先存，再拷进参数寄存器，拷贝紧挨着调用）；返回调用的隐式读
fn call_args<A: ABI + 'static>(ctx: &Context, e: &mut Emit<'_, '_, '_>, xs: &[Vec<ValueId>], classes: &[Vec<Class>], conv: &Conv<A>) -> Vec<ValueId> {
    let locs = conv.assign(classes);
    let mut xs: Vec<Vec<ValueId>> = xs.to_vec();
    for ((x, cs), &ext) in xs.iter_mut().zip(classes).zip(&conv.ext) {
        x[0] = ext32(e, x[0], cs, ext);
    }
    let xs: Vec<ValueId> = xs.concat();
    let classes: Vec<Class> = classes.concat();
    let locs: Vec<AbiLoc> = locs.concat();
    // 栈上的实参先存（`add sp, sp, #0` 标出"调用时的 sp"，寄存器分配时换成序言之后的 sp），
    // 再拷进参数寄存器（拷贝紧挨着调用）
    let mut regs = Vec::with_capacity(xs.len());
    let mut cur_sp = None;
    for ((&x, &c), &l) in xs.iter().zip(&classes).zip(&locs) {
        match l {
            AbiLoc::Stack(off) => {
                let sp = match cur_sp {
                    Some(sp) => sp,
                    None => {
                        let sp_in = e.sp(ctx);
                        let sp = e.v(&aarch64::AddImm { rn: sp_in, rd: Gpr::x(R31), imm: Lo12::Imm(0), lsl12: false, ..Default::default() });
                        cur_sp = Some(sp);
                        sp
                    }
                };
                // 按值的大小存（AAPCS64 每个占 8 字节，被调方按大小读；Apple arm64 紧挨着放）
                let (rn, offset, unscaled) = (sp, Lo12::Imm(off), false);
                match c {
                    Class::X(w) if w <= 8 => e.op(&aarch64::Strb { data: x, rn, offset, unscaled, ..Default::default() }),
                    Class::X(w) if w <= 16 => e.op(&aarch64::Strh { data: x, rn, offset, unscaled, ..Default::default() }),
                    Class::X(w) if w <= 32 => e.op(&aarch64::Str { data: x, kind: DataKind::W, rn, offset, unscaled, ..Default::default() }),
                    Class::X(_) => e.op(&aarch64::Str { data: x, kind: DataKind::X, rn, offset, unscaled, ..Default::default() }),
                    Class::F32 | Class::F64 | Class::V { .. } => e.op(&aarch64::Str { data: x, kind: DataKind::Fp(c.fp_reg().expect("浮点")), rn, offset, unscaled, ..Default::default() }),
                };
            }
            AbiLoc::Gpr(n) => regs.push((x, DataReg::Gpr(Gpr::x(n)))),
            AbiLoc::Fpr(n) => regs.push((x, reg(c, n))),
        }
    }
    regs.into_iter().map(|(x, r)| copy_to(ctx, e, x, r)).collect()
}

/// 调用 `call` 的结果（x30，然后依次是隐式写的返回值寄存器，类 `rets`）拷回虚拟寄存器
fn call_results(ctx: &Context, e: &mut Emit<'_, '_, '_>, call: OpId, rets: &[Class]) -> Vec<ValueId> {
    let mut vals = Vec::with_capacity(rets.len());
    for (i, &c) in rets.iter().enumerate() {
        let phys = e.rw.ssa().op(call).results()[1 + i];
        // AAPCS64 不保证窄整数返回值的高位：按约定扩展（`i1` 取最低位），同时也就拷进了虚拟寄存器
        vals.push(match c {
            Class::X(1) => e.and_imm(phys, 1),
            Class::X(_) => e.mv_to(ctx, phys, XV),
            Class::F32 | Class::F64 | Class::V { .. } => e.fmv_to(phys, Fpr { size: c.fp_reg().expect("浮点"), num: None }),
        });
    }
    vals
}

/// 窄整数实参 / 返回值（类 `cs` 只有一个整数时）按 `ext` 扩展到 32 位（`i1` 本来就是 0 / 1）
fn ext32(e: &mut Emit<'_, '_, '_>, x: ValueId, cs: &[Class], ext: NarrowExt) -> ValueId {
    match (cs, ext) {
        ([Class::X(w @ 2..32)], NarrowExt::Zero) => e.and_imm(x, (1u64 << w) - 1),
        ([Class::X(w @ 1..32)], NarrowExt::Sign) => e.v(&aarch64::Sbfm { rn: x, rd: Gpr { wide: false, num: None }, immr: 0, imms: (*w - 1) as u8, ..Default::default() }),
        _ => x,
    }
}

/// 保证的尾调用（`llvm.call musttail` 与紧跟的 `llvm.return`）：实参就位后直接跳走（`b sym` / `br x16`），两个 op 一起换掉
/// （同 LLVM 的 `TCRETURN`）。分配器把跳转当返回，在它前面拆栈帧；返回值由被调函数留在寄存器里，这里不碰。
/// 实参要放到栈上的不做：那块在调用者的帧里，不一定够大。做不到时返回 `false`（选指令报错），不退成普通调用
fn must_tail<A: ABI + 'static>(r: &llvm::CallOp, op: OpId, rw: &mut Rewriter<'_, '_>) -> bool {
    let ctx = rw.ctx();
    let Some(ret) = rw.ssa().op(op).next() else { return false };
    let Some(back) = rw.ssa().op(ret).get::<llvm::ReturnOp>() else { return false };
    if r.var_callee_type.is_some() || back.arg != rw.ssa().op(op).results() {
        return false;
    }
    let (name, args) = match r.callee.map(|x| ctx.attr_data(x)) {
        Some(AttrData::SymbolRef(path)) => match path.last() {
            Some(n) => (Some(String::from(ctx.sym_str(*n))), &r.callee_operands[..]),
            None => return false,
        },
        Some(_) => return false,
        None => (None, r.callee_operands.get(1..).unwrap_or(&[])),
    };
    let Some(classes) = args.iter().map(|&v| Class::parts(ctx, rw.ssa().value(v).ty())).collect::<Option<Vec<_>>>() else { return false };
    let conv = Conv::<A>::of_attrs(ctx, r.arg_attrs, args.len());
    if conv.assign(&classes).iter().flatten().any(|l| matches!(l, AbiLoc::Stack(_))) {
        return false;
    }
    let mut e = Emit::new(rw, op);
    let Some(xs) = args.iter().map(|&v| e.parts(ctx, v)).collect::<Option<Vec<_>>>() else { return false };
    let target = match name {
        Some(_) => None,
        None => match e.get(r.callee_operands[0]) {
            Some(f) => Some(f),
            None => return false,
        },
    };
    let mut implicit_uses = alloc::vec![e.live_in(ctx, Gpr::x(LR))];
    implicit_uses.extend(call_args(ctx, &mut e, &xs, &classes, &conv));
    match (name, target) {
        (Some(name), _) => {
            e.op(&aarch64::TailB { callee: PcRel::Symbol(Symbol { name, addend: 0 }), implicit_uses, ..Default::default() });
        }
        (None, Some(f)) => {
            // 尾声不恢复 x16：拆完栈帧地址还在
            let rn = e.mv_to(ctx, f, Gpr::x(16));
            e.op(&aarch64::TailBr { rn, implicit_uses, ..Default::default() });
        }
        (None, None) => return false,
    }
    e.rw.erase(ret);
    e.rw.erase(op);
    true
}

struct Call<A>(core::marker::PhantomData<fn() -> A>);

/// 一次调用的样子（`llvm.call` / `llvm.invoke` 共用）
struct CallShape<A> {
    target: Result<String, ValueId>,
    args: Vec<ValueId>,
    conv: Conv<A>,
    /// 结果的各叶子（标量是一个，位置为空）
    leaves: Vec<LeafParts>,
    /// 结果是聚合（只被取叶子的 `extractvalue` 用）
    is_agg: bool,
}

impl<A: ABI + 'static> CallShape<A> {
    /// 结果：一个标量 / `i128`，或这些组成的聚合（只被取叶子的 `extractvalue` 用）；变参调用的固定参数个数取自 `var_callee_type`
    #[allow(clippy::too_many_arguments)]
    fn of(
        rw: &Rewriter<'_, '_>,
        op: OpId,
        result: &[Ty],
        callee: &Option<Attr>,
        callee_operands: &[ValueId],
        var_callee_type: &Option<Attr>,
        arg_attrs: Option<Attr>,
    ) -> Option<Self> {
        let ctx = rw.ctx();
        if result.len() > 1 {
            return None;
        }
        let fixed = match var_callee_type.map(|x| ctx.attr_data(x)) {
            None => None,
            Some(AttrData::Type(t)) => Some(var_fixed(ctx, *t)?),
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
        let conv = Conv { fixed, ..Conv::of_attrs(ctx, arg_attrs, args.len()) };
        Some(Self { target, args, conv, leaves, is_agg })
    }

    /// 结果寄存器的类
    fn rets(&self) -> Vec<Class> {
        self.leaves.iter().flat_map(|(_, cs)| cs).copied().collect()
    }

    /// 用拷回虚拟寄存器的结果 `vals` 替换 `op` 的结果（聚合时替换各 `extractvalue`），删掉 `op`
    fn replace(&self, rw: &mut Rewriter<'_, '_>, op: OpId, vals: &[ValueId]) {
        let ctx = rw.ctx();
        let mut parts = Vec::with_capacity(self.leaves.len());
        let mut at = 0;
        for (_, g) in &self.leaves {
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
        } else if !self.is_agg {
            put(rw, op, &parts[0]);
        } else {
            // 每个 `extractvalue` 换成它取的叶子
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

impl<'a, A: ABI + 'static> Rule<'a> for Call<A> {
    type Root = llvm::CallOp;

    fn rewrite(&self, r: &llvm::CallOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if !r.op_bundle_operands.is_empty() {
            return false;
        }
        if r.is_musttail() {
            return must_tail::<A>(r, op, rw);
        }
        let results: Vec<Ty> = r.result.to_vec();
        let Some(shape) = CallShape::<A>::of(rw, op, &results, &r.callee, &r.callee_operands, &r.var_callee_type, r.arg_attrs) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(vals) = emit_call(ctx, &mut e, shape.target.clone(), &shape.args, &shape.conv, &shape.rets()) else { return false };
        shape.replace(e.rw, op, &vals);
        true
    }
}

/// llvm.invoke：`aarch64.invoke`（调用并终结本块：正常返回落到 `normal_dest`，须是下一块，见 `layout_blocks`；
/// 展开到 `unwind_dest`）；结果在正常去向的开头拷回虚拟寄存器。隐式写总含 x0 / x1：展开到落地块时那里是异常指针 /
/// 选择子，落地块开头的 `llvm.landingpad` 也在这里转换（见 [`landing_pad`]）
struct Invoke<A>(core::marker::PhantomData<fn() -> A>);

impl<'a, A: ABI + 'static> Rule<'a> for Invoke<A> {
    type Root = llvm::InvokeOp;

    fn rewrite(&self, r: &llvm::InvokeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if !r.op_bundle_operands.is_empty() {
            return false;
        }
        let results: Vec<Ty> = r.result.to_vec();
        let Some(shape) = CallShape::<A>::of(rw, op, &results, &r.callee, &r.callee_operands, &r.var_callee_type, r.arg_attrs) else { return false };
        let rets = shape.rets();
        let Some(mut implicit_defs) = ret_regs::<A>(&rets) else { return false };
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
        // 落地块只认"那一条" invoke：前面的 pass 不许让两条 invoke 共用一个落地块
        let Some(lp) = rw.ssa().block(r.unwind_dest).ops().find(|&o| rw.ssa().op(o).is::<llvm::LandingpadOp>()) else { return false };
        // 落地块的标记要的信息先取好：之后就改 IR 了，失败不能留半截
        let Some(pad) = pad_marker(rw, lp) else { return false };
        let mut e = Emit::new(rw, op);
        let mut classes = Vec::with_capacity(shape.args.len());
        for &v in &shape.args {
            let Some(c) = Class::parts(ctx, e.rw.ssa().value(v).ty()) else { return false };
            classes.push(c);
        }
        let Some(xs) = shape.args.iter().map(|&v| e.parts(ctx, v)).collect::<Option<Vec<_>>>() else { return false };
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
        let implicit_uses = call_args(ctx, &mut e, &xs, &classes, &shape.conv);
        let callee = match &shape.target {
            Ok(name) => Symbol { name: name.as_str().into(), addend: 0 },
            Err(_) => Symbol::default(),
        };
        let call = e.op(&aarch64::Invoke { callee, rn, implicit_uses, implicit_defs, dest: r.normal_dest, dest_args, unwind: r.unwind_dest, unwind_args, ..Default::default() });
        let (ptr, sel) = (e.rw.ssa().op(call).results()[ptr_at], e.rw.ssa().op(call).results()[sel_at]);
        let mut e = Emit::new(e.rw, first);
        let vals = call_results(ctx, &mut e, call, &rets);
        shape.replace(e.rw, op, &vals);
        landing_pad(e.rw, lp, &pad, ptr, sel);
        true
    }
}

/// llvm.landingpad（落地块的第一个 op，`lp`）：`aarch64.landing_pad` 标记落地点，记下函数的 personality 与是否捕获一切
/// （`catch null`）；异常指针 / 选择子是 invoke 的隐式写 x0 / x1（`ptr` / `sel`），拷回虚拟寄存器。结果的 `extractvalue`
/// 换成对应字段，其余使用者（`resume` 等）经转换取回两个字段
fn landing_pad(rw: &mut Rewriter<'_, '_>, lp: OpId, pad: &aarch64::LandingPad, ptr: ValueId, sel: ValueId) {
    let ctx = rw.ctx();
    let mut e = Emit::new(rw, lp);
    e.op(pad);
    let parts = [e.mv_to(ctx, ptr, XV), e.mv_to(ctx, sel, XV)];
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

/// 落地块 `lp`（`llvm.landingpad`）的标记：所在 `llvm.func` 的 personality、是否捕获一切；没有 personality 时为 `None`
fn pad_marker(rw: &Rewriter<'_, '_>, lp: OpId) -> Option<aarch64::LandingPad> {
    let (personality, catch_all) = crate::behaviors::landing_info(rw.ssa(), lp)?;
    Some(aarch64::LandingPad { personality: Symbol { name: personality, addend: 0 }, catch_all, ..Default::default() })
}

/// llvm.resume：`bl _Unwind_Resume(异常指针)`，不返回（`brk #1` 结束本块）。异常指针是落地块的第 0 个字段
/// （落地块的结果，或 `insertvalue` 拼回的结构体）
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
        if emit_call_regs(ctx, &mut e, Ok(String::from("_Unwind_Resume")), &[alloc::vec![ptr]], &[alloc::vec![Class::X(64)]], &Conv::<Aapcs64>::default(), &[]).is_none() {
            return false;
        }
        e.rw.create(&aarch64::Brk { imm: 1, ..Default::default() }, op);
        e.rw.erase(op);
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

/// 登记本文件的规则，按调用约定 `A`（见 [`ABI`]）
pub(super) fn register<A: ABI + 'static>(t: &mut RuleTable) {
    crate::behaviors::register_ctrl(t, super::isel::Aarch64);
    t.add(Return::<A>(core::marker::PhantomData)).add(Call::<A>(core::marker::PhantomData)).add(Invoke::<A>(core::marker::PhantomData)).add(Resume).add(Unreachable).add(Trap);
}
