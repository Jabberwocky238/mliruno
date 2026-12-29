//! `LlvmToRiscv`：llvm 方言 → riscv 方言（RV64GC，LP64D）的选指令，对应 LLVM 的 SelectionDAG 选指令到
//! `RISCVISelDAGToDAG` 为止：结果是虚拟寄存器（`!riscv.x` / `!riscv.f`）上的 riscv op，不做寄存器分配、栈帧。
//!
//! 做法（须跑在模块上）：
//! 1. 每个函数体（任务拆分同 [`Split`]，按函数并行）：
//!    - 入口块参数按调用约定换成物理寄存器（整数 / 指针依次 `a0`–`a7`，浮点 `fa0`–`fa7`），块开头拷到虚拟寄存器；
//!      其余块的参数换成虚拟寄存器类型。还没转换的使用者经 `builtin.unrealized_conversion_cast` 拿回 llvm 类型。
//!    - 对函数体里的 op 逐个试规则（[`RuleTable`]，外部可加）；常量最后做：能折成立即数的用完就没人用了，删掉，
//!      其余的再 `li`。`x0`、`ra` 用到时作入口块的物理寄存器参数（live-in）。
//!    - 入口块里常量大小的 `llvm.alloca` 先放进帧里（`sp_in - 偏移`，见 [`mem::frame_objects`]）。
//!    - 还剩 llvm op 就报错。
//! 2. 函数头：有函数体的 `llvm.func` 换成 `func.func`（签名 = 入口块参数类型，没有结果：返回值走 `a0` / `fa0`）；
//!    没有函数体的声明删掉（调用按符号名）。`llvm.mlir.global` 等留着。
//! 3. [`ReconcileUnrealizedCasts`] 消掉成对的转换；再删掉结果没人用、也没有副作用的 riscv 指令（折进立即数 /
//!    访存偏移后剩下的 `li`、`addi`）。
//!
//! 值的约定、各类 op 的规则见各文件：`int.rs`（整数）、`mem.rs`（访存、地址）、`ctrl.rs`（控制流、调用约定）、
//! `float.rs`（浮点）；`emit.rs` 是生成指令的小工具，`layout.rs` 是类型布局。

mod arith;
mod abi;
mod agg;
mod ctrl;
mod emit;
mod float;
mod int;
mod mem;
mod soft;
mod atomic;
mod intr;
mod isel;
mod overflow;
mod wide;

use crate::passes::RvXlen;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId};
use mlirformat::dialects::builtin::UnrealizedConversionCast;
use mlirformat::dialects::llvm;
use mlirformat::dialects::memref::GlobalOp;
use mlirformat::{ABI, AbiCall, AbiLoc};
use mlirformat::dialects::riscv::{self, FloatAbi, Fpr, Gpr, Hi20, Lo12, RiscvPsabi};
use mlircontext::{At, StaticSingleAssignment};
use mlirformat::Cursor;

pub use self::arith::ArithToRiscv;
pub(super) use self::emit::{Class};
pub(super) use self::emit::wide;
use self::float::F64_POOL;

// 与源方言无关的选指令部件，`arith_to_riscv` 共用
pub(super) use self::ctrl::{Narrow, call_op, ret};
pub(super) use self::wide::{
    Bit, Shift, add as wide_add, bitwise as wide_bitwise, constant as wide_constant, divide as wide_divide, extend as wide_extend, fp_to_int as wide_fp_to_int, icmp as wide_icmp,
    int_to_fp as wide_int_to_fp, mul as wide_mul, select as wide_select, shift as wide_shift, sub as wide_sub, truncate as wide_truncate,
};
pub(super) use self::emit::{Emit, fits12};
pub(super) use self::mem::frame_object;
pub(super) use self::float::{MinMax, fcmp, fmin_max};
pub(super) use self::int::{Bin, int_op, min_max_value};
use super::instruction_select::{InstructionSelect, SelectTarget};
use super::llvm_lower::{NarrowExt, leaves};
use crate::layout::LlvmTy as Ty;
use super::{Build, Split};
use crate::{Behaviors, PassCx, PassError, Rewriter, RuleTable};

/// llvm → riscv 选指令（XLEN 是类型参数 `X`：[`riscv::Rv64`] / [`riscv::Rv32`]；公共遍历见 [`InstructionSelect`]）
pub type LlvmToRiscv<X = riscv::Rv64> = InstructionSelect<RiscvSelect<X>>;

/// riscv 选指令的目标差异
pub struct RiscvSelect<X> {
    cc: RiscvPsabi<X>,
    fpu: soft::Fpu,
}

impl Default for InstructionSelect<RiscvSelect<riscv::Rv64>> {
    fn default() -> Self {
        Self::new()
    }
}

impl InstructionSelect<RiscvSelect<riscv::Rv64>> {
    /// RV64GC，LP64D
    pub fn new() -> Self {
        Self::rv64()
    }

    /// RV64GC，LP64D
    pub fn rv64() -> Self {
        Self::rv64_with(FloatAbi::Double)
    }

    /// RV64GC，浮点调用约定 `float`（lp64 / lp64f / lp64d）
    pub fn rv64_with(float: FloatAbi) -> Self {
        Self::with_conv(RiscvPsabi::new(float))
    }
}

impl InstructionSelect<RiscvSelect<riscv::Rv32>> {
    /// RV32IMAFDC，ilp32d（指针 32 位，`i64` 放在一对寄存器里）
    pub fn rv32() -> Self {
        Self::rv32_with(FloatAbi::Double)
    }

    /// RV32IMAFDC，浮点调用约定 `float`（ilp32 / ilp32f / ilp32d）
    pub fn rv32_with(float: FloatAbi) -> Self {
        Self::with_conv(RiscvPsabi::new(float))
    }
}

/// arith / index 的整数二元运算、arith 的浮点走公共的 Select（给 `arith_to_riscv` 登记；目标的内部类型不外露）
pub(super) fn register_arith_int<X: RvXlen>(rules: &mut RuleTable, cc: RiscvPsabi<X>) {
    crate::behaviors::register_arith(rules, isel::RiscvTarget::<X>::new(cc.float()));
    crate::behaviors::register_arith_float(rules, isel::RiscvTarget::<X>::new(cc.float()));
    crate::behaviors::register_cf(rules, isel::RiscvTarget::<X>::new(cc.float()));
}

impl<X: RvXlen> InstructionSelect<RiscvSelect<X>> {
    fn with_conv(cc: RiscvPsabi<X>) -> Self {
        let mut rules = RuleTable::new();
        // llvm 的整数运算、比较、扩展截断、常量：公共的 Select（`isel.rs`）
        crate::behaviors::register_int(&mut rules, isel::RiscvTarget::<X>::new(cc.float()));
        crate::behaviors::register_float(&mut rules, isel::RiscvTarget::<X>::new(cc.float()));
        // 两倍寄存器宽的取数 / 存数：公共的 Select（`isel.rs` 的 load64 / store64 把 `addi` 来的地址折进偏移）
        crate::behaviors::register_mem(&mut rules, isel::RiscvTarget::<X>::new(cc.float()));
        int::register::<X>(&mut rules);
        overflow::register(&mut rules, cc);
        intr::register(&mut rules, cc);
        crate::behaviors::register_atomic(&mut rules, isel::RiscvTarget::<X>::new(cc.float()));
        mem::register::<X>(&mut rules);
        ctrl::register(&mut rules, cc);
        agg::register::<X>(&mut rules);
        float::register::<X>(&mut rules);
        soft::register(&mut rules, cc);
        Self::with_rules(RiscvSelect { cc, fpu: FloatAbi::Double }, rules)
    }

    /// 硬件的浮点（`-march` 的 F / D）：`Soft` 没有、`Single` 只有 F、`Double`（缺省）都有。硬件没有的浮点类型走软件浮点
    /// （见 `soft.rs`）；调用约定的浮点（`*_with` 给的）不能比它宽
    pub fn fpu(mut self, fpu: FloatAbi) -> Self {
        self.target_mut().fpu = fpu;
        self
    }
}

impl<X: RvXlen> SelectTarget for RiscvSelect<X> {
    fn vector_bits() -> u32 {
        <isel::RiscvTarget<X> as crate::behaviors::ISelTarget>::VECTOR_BITS
    }

    fn vector_op(op: crate::VecOp, lane: u32, float: bool) -> bool {
        <isel::RiscvTarget<X> as crate::behaviors::ISelTarget>::vector_op(op, lane, float)
    }

    fn name(&self) -> &str {
        "convert-llvm-to-riscv"
    }

    /// 常量最后；`llvm.resume` 也最后（要落地块已转换，取它的异常指针）
    fn round(&self, ssa: &StaticSingleAssignment<'_>, o: OpId) -> u8 {
        if ssa.op(o).is::<llvm::ConstantOp>() || ssa.op(o).is::<llvm::ResumeOp>() { 2 } else { 0 }
    }

    fn prologue(&self, pass: &str, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, f: OpId, behaviors: &Behaviors) -> Result<bool, PassError> {
        // 声明（没有函数体）
        if ssa.region(ssa.op(f).region(0)).blocks().is_empty() {
            return Ok(false);
        }
        super::llvm_lower::prepare(ssa, ssa.op(f).region(0));
        let xlen = X::BITS;
        soft::retype(ssa, f, self.fpu);
        let hidden = block_args(pass, cx, ssa, f, self.cc)?;
        let sig = llvm_sig_of::<X>(ssa, f);
        // 帧对象（入口块里常量大小的 alloca）先放好，见 [`mem::frame_objects`]；结果降级时的各返回、`va_start`
        // 要知道函数的签名，不走规则
        {
            let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), behaviors);
            mem::frame_objects::<X>(&mut rw, f);
            if let Some(h) = hidden
                && !ctrl::demoted_returns::<X>(&mut rw, f, h)
            {
                return Err(PassError::new(pass, "返回的聚合不是 `insertvalue` 拼出来的"));
            }
            if let Some(sig) = sig.as_ref().filter(|s| s.2) {
                let mut fixed: Vec<Vec<Class>> = hidden.iter().map(|_| alloc::vec![Class::X(xlen)]).collect();
                // 聚合参数按叶子算（见 `agg.rs`）
                for (_, t, _) in sig.1.iter().flat_map(leaves) {
                    fixed.push(abi::ty_parts::<X>(&t).ok_or_else(|| PassError::new(pass, "参数放不进寄存器"))?);
                }
                ctrl::va_starts(&mut rw, f, self.cc, &fixed);
            }
        }
        Ok(true)
    }

    /// 整个模块一起做时，函数头之前补上常量池
    fn before_header(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, f: OpId) {
        const_pool(cx, ssa, f);
    }

    fn removable(&self, name: &str) -> bool {
        removable(name)
    }
}

/// 函数 `f` 的块参数（寄存器宽 `xlen`）：入口块的按调用约定换成物理寄存器（见 [`entry_args`]），其余的换成虚拟
/// 寄存器类型（还没转换的使用者经 `builtin.unrealized_conversion_cast` 拿回原类型）。两倍 XLEN 宽的整数参数换成
/// 低半，高半作新参数依次添在最后（跳转传参同样排，见 `ctrl.rs` 的 `pass_args`），块开头合回原类型。
/// 结果降级成隐藏指针（见 `abi.rs`）时返回那个指针（虚拟寄存器里的拷贝）
pub(super) fn block_args<X: RvXlen>(pass: &str, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, f: OpId, cc: RiscvPsabi<X>) -> Result<Option<ValueId>, PassError> {
    let region = ssa.op(f).region(0);
    let blocks = ssa.region(region).blocks().to_vec();
    let Some((&entry, rest)) = blocks.split_first() else { return Ok(None) };
    let sig = llvm_sig_of::<X>(ssa, f);
    // 各参数由调用方做了的扩展（聚合参数按叶子摊开，没有）
    let attrs = ssa.op(f).get::<llvm::LLVMFuncOp>().and_then(|f| f.arg_attrs);
    let mut ext = Vec::new();
    for (i, &a) in ssa.block(entry).args().iter().enumerate() {
        match agg::leaves_of::<X>(ssa.value(a).ty()) {
            Some(leaves) => ext.resize(ext.len() + leaves.len(), NarrowExt::None),
            None => ext.push(NarrowExt::of(attrs.as_ref(), i)),
        }
    }
    let mut b = Build::new(ssa, cx.dialects());
    if agg::flatten_entry::<X>(&mut b, entry).is_none() {
        return Err(PassError::new(pass, "聚合参数拆不开"));
    }
    let hidden = entry_args(pass, cx, &mut b, entry, cc, sig.as_ref(), &ext)?;
    for &blk in rest {
        for a in b.ssa.block(blk).args().to_vec() {
            let ty = b.ty(a);
            if let Some(c) = Class::of_xlen::<X>(&ty) {
                b.retype_arg(a, c.virt());
                continue;
            }
            if wide::<X>(&ty).is_none() {
                return Err(PassError::new(pass, alloc::format!("块参数的类型 `{ty}` 放不进寄存器")));
            }
            let g: Ty = Gpr::default().into();
            let h_ty = b.ssa.cfg().interners().legacy_ty(&g);
            b.ssa.value_mut(a).set_ty(h_ty);
            let h_ty = b.ssa.cfg().interners().legacy_ty(&g);
            let hi = b.ssa.block_mut(blk).add_arg(h_ty, None);
            let h_outputs = alloc::vec![b.ssa.cfg().interners().legacy_ty(&ty)];
            let back = b.value(&UnrealizedConversionCast { inputs: alloc::vec![a, hi], outputs: h_outputs, ..Default::default() }, At::Start(blk));
            let cast = b.ssa.value(back).defining_op().expect("刚建的转换");
            b.ssa.value_mut(a).replace_uses_if(back, |u| u.op != cast);
        }
    }
    Ok(hidden)
}

/// 函数 `f` 用到的常量池（[`F64_POOL`]）里还没有的全局量，补在 `f` 之前：`memref.global "private" constant`，
/// 初值为小端的十六进制块
pub(super) fn const_pool(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, f: OpId) {
    let Some(parent) = ssa.op(f).parent_block() else { return };
    let mut have: Vec<String> = ssa.block(parent).ops().filter_map(|o| ssa.op(o).get::<GlobalOp>().map(|g| g.sym_name)).collect();
    let mut want = Vec::new();
    for o in Split::ops_within(ssa, f, &[]) {
        let Some(a) = ssa.op(o).get::<riscv::Auipc>() else { continue };
        let Hi20::Symbol(s) = a.imm else { continue };
        if s.name.starts_with(F64_POOL) && !have.iter().any(|h| **h == *s.name) {
            have.push(String::from(&*s.name));
            want.push(String::from(&*s.name));
        }
    }
    let mut b = Build::new(ssa, cx.dialects());
    for name in want {
        let Ok(bits) = u64::from_str_radix(&name[F64_POOL.len()..], 16) else { continue };
        let hex: String = bits.to_le_bytes().iter().map(|x| alloc::format!("{x:02X}")).collect();
        b.op(
            &GlobalOp {
                sym_name: name,
                sym_visibility: Some(String::from("private")),
                type_: Cursor::fixed_type("memref<1xf64>"),
                initial_value: Some(AttrData::Builtin { name: "dense".into(), body: alloc::format!("<\"0x{hex}\">").into(), ty: None }),
                constant: true,
                alignment: Some(Attribute::of_int(8, Ty::I64)),
                ..Default::default()
            },
            At::Before(f),
        );
    }
}

/// 有副作用的 riscv op（结果没人用也不能删）：调用、原子、`lr` / `sc`
fn has_effects(name: &str) -> bool {
    let n = name.trim_start_matches("riscv.");
    matches!(n, "call" | "jal" | "jalr" | "invoke" | "landing_pad" | "ecall" | "ebreak") || n.starts_with("amo") || n.starts_with("lr_") || n.starts_with("sc_") || n.starts_with("csr")
}

/// 结果没人用就能删的 riscv op（没有副作用的）
pub(super) fn removable(name: &str) -> bool {
    name.starts_with("riscv.") && !has_effects(name)
}

/// llvm 函数的签名（见 [`abi::llvm_sig`]）：（结果，各固定参数，是否变参）
type Sig = (Option<Ty>, Vec<Ty>, bool);

/// 函数 `f` 是 `llvm.func` 时它的签名
pub(super) fn llvm_sig_of<X: RvXlen>(ssa: &StaticSingleAssignment<'_>, f: OpId) -> Option<Sig> {
    let fo = ssa.op(f).get::<llvm::LLVMFuncOp>()?;
    let AttrData::Type(TypeData::Extended(t)) = &fo.function_type else { return None };
    abi::llvm_sig::<X>(t.body.as_deref()?)
}

/// 聚合类型（结构体、数组）
pub(super) const fn is_aggregate(t: &Ty) -> bool {
    matches!(t, Ty::Struct { .. } | Ty::Array(..))
}

/// 入口块参数按调用约定（[`ABI::args`]）换成物理寄存器，块开头拷到虚拟寄存器（再转回原类型给还没转换的
/// 使用者）；放在栈上的从进入时的 `sp` 起读出。两倍 XLEN 宽的整数占两个位置（低半、高半）、RV32 按整数传的
/// `f64` 也占两个：第一个位置在寄存器里时用原参数，其余在寄存器里的各添一个参数。整个在栈上的参数删掉。
/// 比 XLEN 窄的整数除非调用方保证（`ext`）已符号扩展，都重新符号扩展（`i1` 取最低位）：LLVM 编的调用方不保证高位
fn entry_args<X: RvXlen>(pass: &str, cx: PassCx<'_>, b: &mut Build<'_, '_>, entry: mlircontext::BlockId, cc: RiscvPsabi<X>, sig: Option<&Sig>, ext: &[NarrowExt]) -> Result<Option<ValueId>, PassError> {
    let xlen = X::BITS;
    let args = b.ssa.block(entry).args().to_vec();
    let mut classes = Vec::with_capacity(args.len() + 1);
    // 结果放不进返回寄存器：调用方给的地址是隐藏的第一个参数（见 `abi.rs`）
    let demoted = sig.is_some_and(|s| s.0.as_ref().is_some_and(|t| is_aggregate(t) && !abi::ret_fits(cc, t)));
    if demoted {
        classes.push(alloc::vec![Class::X(xlen)]);
    }
    for &a in &args {
        let ty = b.ty(a);
        let Some(cs) = Class::parts::<X>(&ty) else {
            return Err(PassError::new(pass, alloc::format!("参数类型 `{ty}` 放不进寄存器")));
        };
        classes.push(cs);
    }
    let Some(mut locs) = cc.args(&abi::abi_classes(&classes), AbiCall::default()).map(|a| a.locs) else {
        return Err(PassError::new(pass, "参数放不下"));
    };
    let first = b.ssa.block(entry).first_op();
    let at = move || match first {
        Some(o) => At::Before(o),
        None => At::End(entry),
    };
    let mut sp = None;
    let sp_arg = |b: &mut Build<'_, '_>, sp: &mut Option<ValueId>| {
        *sp.get_or_insert_with(|| {
            let sp_ty: Ty = Gpr::x(2).into();
            let h_ty = b.ssa.cfg().interners().legacy_ty(&sp_ty);
            b.ssa.block_mut(entry).add_arg(h_ty, None)
        })
    };
    // 隐藏的结果地址：`a0`，拷进虚拟寄存器
    let hidden = if demoted {
        let h_ty = b.ssa.cfg().interners().legacy_ty(&Type::from(Gpr::x(10)));
        let a0 = b.ssa.block_mut(entry).add_arg(h_ty, None);
        locs.remove(0);
        Some(b.value(&riscv::Addi { rs1: a0, imm: Lo12::Imm(0), ..Default::default() }, at()))
    } else {
        None
    };
    // 变参函数：没被固定参数用掉的 `a<k>`–`a7` 存到帧的最顶上（紧挨着栈上传进来的实参），先于其余帧对象
    if sig.is_some_and(|s| s.2) {
        let regs = RiscvPsabi::<X>::GPR_ARGS;
        let k = abi::va_first_reg(cc, &classes).unwrap_or(regs);
        if k < regs {
            let step = i64::from(xlen / 8);
            let s = sp_arg(b, &mut sp);
            let base = b.value(&riscv::Addi { rs1: s, imm: Lo12::Imm(-i64::from(regs - k) * step), ..Default::default() }, at());
            for j in k..regs {
                let h_ty = b.ssa.cfg().interners().legacy_ty(&Type::from(Gpr::x(cc.gpr_arg(j))));
                let r = b.ssa.block_mut(entry).add_arg(h_ty, None);
                let offset = Lo12::Imm(i64::from(j - k) * step);
                b.op(&X::store_word(r, base, offset), at());
            }
        }
    }
    let classes = if demoted { &classes[1..] } else { &classes[..] };
    let mut gone = Vec::new();
    // 读出来的各部分（还要拼的 RV32 `f64` 之后经 Emit 拼）
    let mut pending = Vec::new();
    for (i, ((&a, cs), ls)) in args.iter().zip(classes).zip(&locs).enumerate() {
        let old = b.ty(a);
        let pair_f64 = cs.len() == 1 && ls.len() == 2;
        let mut vals = Vec::with_capacity(ls.len());
        let mut copies = Vec::with_capacity(ls.len());
        for (p, &l) in ls.iter().enumerate() {
            let c = if pair_f64 { Class::X(xlen) } else { cs[p] };
            // 这一部分所在的参数：第一部分用原参数，其余的在寄存器里时添新参数
            let reg_arg = |b: &mut Build<'_, '_>, ty: Ty| {
                if p == 0 {
                    let h_ty = b.ssa.cfg().interners().legacy_ty(&ty);
                    b.ssa.value_mut(a).set_ty(h_ty);
                    a
                } else {
                    let h_ty = b.ssa.cfg().interners().legacy_ty(&ty);
                    b.ssa.block_mut(entry).add_arg(h_ty, None)
                }
            };
            // 读参数寄存器的那条 op（缺省是结果的定义者）
            let mut reads = None;
            let v: ValueId = match l {
                // 浮点按位放在整数寄存器里
                AbiLoc::Gpr(r) if matches!(c, Class::F32 | Class::F64) => {
                    let x = reg_arg(b, Gpr::x(r).into());
                    if c == Class::F64 {
                        b.value(&riscv::FmvDX { rs1: x, rd: Fpr::default(), ..Default::default() }, at())
                    } else {
                        b.value(&riscv::FmvWX { rs1: x, rd: Fpr::default(), ..Default::default() }, at())
                    }
                }
                AbiLoc::Gpr(r) => {
                    let x = reg_arg(b, Gpr::x(r).into());
                    match (c, ext[i]) {
                        (Class::X(1), NarrowExt::None | NarrowExt::Sign) => b.value(&riscv::Andi { rs1: x, imm: Lo12::Imm(1), ..Default::default() }, at()),
                        (Class::X(32), NarrowExt::None | NarrowExt::Zero) if xlen > 32 => b.value(&riscv::Addiw { rs1: x, imm: Lo12::Imm(0), ..Default::default() }, at()),
                        (Class::X(w @ 2..32), NarrowExt::None | NarrowExt::Zero) => {
                            let sh = (xlen - w) as u8;
                            let t = b.value(&X::slli(x, Gpr::default(), sh), at());
                            reads = b.ssa.value(t).defining_op();
                            b.value(&X::srai(t, Gpr::default(), sh), at())
                        }
                        _ => b.value(&riscv::Addi { rs1: x, imm: Lo12::Imm(0), ..Default::default() }, at()),
                    }
                }
                // 半精度：取出 NaN-boxing 的低 16 位，符号扩展
                AbiLoc::Fpr(r) if c == Class::H => {
                    let x = reg_arg(b, Fpr::f(r).into());
                    let bits = b.value(&riscv::FmvXW { rs1: x, ..Default::default() }, at());
                    reads = b.ssa.value(bits).defining_op();
                    let sh = (xlen - 16) as u8;
                    let t = b.value(&X::slli(bits, Gpr::default(), sh), at());
                    b.value(&X::srai(t, Gpr::default(), sh), at())
                }
                AbiLoc::Fpr(r) => {
                    let x = reg_arg(b, Fpr::f(r).into());
                    if c == Class::F64 {
                        b.value(&riscv::FsgnjD { rs1: x, rs2: x, ..Default::default() }, at())
                    } else {
                        b.value(&riscv::FsgnjS { rs1: x, rs2: x, ..Default::default() }, at())
                    }
                }
                AbiLoc::Stack(off) => {
                    if p == 0 {
                        gone.push(i);
                    }
                    let sp = sp_arg(b, &mut sp);
                    let offset = Lo12::Imm(off);
                    let rd = Gpr::default();
                    match c {
                        Class::X(w) if w > 32 => b.value(&riscv::Ld { rs1: sp, rd, offset, ..Default::default() }, at()),
                        Class::X(w) if w > 16 => b.value(&riscv::Lw { rs1: sp, rd, offset, ..Default::default() }, at()),
                        Class::X(w) if w > 8 => b.value(&riscv::Lh { rs1: sp, rd, offset, ..Default::default() }, at()),
                        Class::H => b.value(&riscv::Lh { rs1: sp, rd, offset, ..Default::default() }, at()),
                        Class::X(1) => {
                            let x = b.value(&riscv::Lbu { rs1: sp, rd, offset, ..Default::default() }, at());
                            if ext[i] == NarrowExt::Zero { x } else { b.value(&riscv::Andi { rs1: x, imm: Lo12::Imm(1), ..Default::default() }, at()) }
                        }
                        Class::X(_) => b.value(&riscv::Lb { rs1: sp, rd, offset, ..Default::default() }, at()),
                        Class::F32 => b.value(&riscv::Flw { rs1: sp, offset, ..Default::default() }, at()),
                        Class::F64 => b.value(&riscv::Fld { rs1: sp, offset, ..Default::default() }, at()),
                    }
                }
            };
            if !matches!(l, AbiLoc::Stack(_)) {
                copies.push(reads.or_else(|| b.ssa.value(v).defining_op()).expect("刚建的拷贝"));
            }
            vals.push(v);
        }
        if pair_f64 {
            pending.push((a, old, vals, copies));
            continue;
        }
        let h_outputs = alloc::vec![b.ssa.cfg().interners().legacy_ty(&old)];
        let back = b.value(&UnrealizedConversionCast { inputs: vals, outputs: h_outputs, ..Default::default() }, at());
        let cast = b.ssa.value(back).defining_op().expect("刚建的转换");
        b.ssa.value_mut(a).replace_uses_if(back, |u| u.op != cast && !copies.contains(&u.op));
    }
    // RV32 按整数传的 f64：一对整数经栈上的临时槽拼回
    let behaviors = Behaviors::upstream();
    for (a, old, vals, copies) in pending {
        let Some(anchor) = first else { break };
        let f = {
            let mut rw = Rewriter::new(b.ssa, cx.ctx(), cx.dialects(), &behaviors);
            let mut e = Emit::<X>::new(&mut rw, anchor);
            abi::pair_to_f64(&mut e, vals[0], vals[1])
        };
        let fop = b.ssa.value(f).defining_op().expect("刚建的取数");
        let h_outputs = alloc::vec![b.ssa.cfg().interners().legacy_ty(&old)];
        let back = b.value(&UnrealizedConversionCast { inputs: alloc::vec![f], outputs: h_outputs, ..Default::default() }, At::After(fop));
        let cast = b.ssa.value(back).defining_op().expect("刚建的转换");
        b.ssa.value_mut(a).replace_uses_if(back, |u| u.op != cast && !copies.contains(&u.op));
    }
    for &i in gone.iter().rev() {
        b.ssa.block_mut(entry).erase_arg(i);
    }
    Ok(hidden)
}

#[cfg(test)]
mod test_lower;
