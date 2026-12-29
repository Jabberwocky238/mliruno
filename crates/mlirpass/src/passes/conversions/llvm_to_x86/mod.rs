//! `LlvmToX86`：llvm 方言 → x86 方言（x86-64，SysV）的选指令，同 [`LlvmToAarch64`](super::LlvmToAarch64) 的做法：
//! 结果是虚拟寄存器（`!x86.r64` / `!x86.xmm`）上的 x86 op，不做寄存器分配、栈帧（见 `x86-regalloc`）。
//!
//! 做法（须跑在模块上）：
//! 1. 每个函数体（任务拆分同 [`Split`]，按函数并行）：
//!    - 入口块参数按调用约定换成物理寄存器（见 `ctrl.rs`），块开头拷到虚拟寄存器；其余块的参数换成虚拟寄存器类型。
//!      还没转换的使用者经 `builtin.unrealized_conversion_cast` 拿回 llvm 类型。
//!    - 对函数体里的 op 逐个试规则（[`RuleTable`]，外部可加）；常量最后做：用完就没人用了的删掉。
//!      进入时的 `rsp` 用到时作入口块的物理寄存器参数（live-in）。
//!    - 入口块里常量大小的 `llvm.alloca` 先放进帧里（`rsp_in - 偏移`，见 [`mem::frame_objects`]）。
//!    - 还剩 llvm op 就报错。
//! 2. 函数头：有函数体的 `llvm.func` 换成 `func.func`，声明删掉。
//! 3. `ReconcileUnrealizedCasts` 消掉成对的转换；再删掉结果没人用、也没有副作用的 x86 指令。
//!
//! 值的约定、各类 op 的规则见各文件：`int.rs`（整数）、`mem.rs`（访存、地址）、`ctrl.rs`（控制流、调用约定）、
//! `float.rs`（浮点）、`isel.rs`（公共选指令规则 `conversions/isel/` 要的基本指令，`i128` 拆分在那里）、`intr.rs`（内建函数）、`atomic.rs`（原子读改写）、`vec.rs`（128 位向量）；`emit.rs` 是生成指令的小工具。

mod asm;
mod atomic;
mod ctrl;
mod emit;
mod float;
mod intr;
mod rotate;
mod tls;
mod mem;
mod vec;
mod isel;
pub(crate) use isel::X86;


use mlirformat::Reg;
use mlirformat::{Printer, Shaped};
use mlircontext::{OpId, Ty, TypeData, AttrData};
use mlirformat::dialects::builtin::UnrealizedConversionCast;
use mlirformat::dialects::llvm;
use mlircontext::{At, StaticSingleAssignment};

use self::emit::{Class, XV};
use super::Build;
use super::instruction_select::{InstructionSelect, SelectTarget};
use crate::{Behaviors, PassCx, PassError, Rewriter, RuleTable};

/// llvm → x86-64 选指令（公共遍历见 [`InstructionSelect`]）
pub type LlvmToX86 = InstructionSelect<X86Select>;

/// x86-64（SysV）选指令的目标差异
pub struct X86Select;

impl Default for InstructionSelect<X86Select> {
    fn default() -> Self {
        Self::new()
    }
}

impl InstructionSelect<X86Select> {
    /// 按 SysV x86-64（Linux 等）
    pub fn new() -> Self {
        let mut rules = RuleTable::new();
        crate::behaviors::register_int(&mut rules, isel::X86);
        ctrl::register(&mut rules);
        crate::behaviors::register_float(&mut rules, isel::X86);
        crate::behaviors::register_intr(&mut rules, isel::X86);
        crate::behaviors::register_overflow(&mut rules, isel::X86);
        crate::behaviors::register_mem(&mut rules, isel::X86);
        intr::register(&mut rules);
        crate::behaviors::register_rotate(&mut rules, isel::X86);
        crate::behaviors::register_atomic(&mut rules, isel::X86);
        vec::register(&mut rules);
        asm::register(&mut rules);
        tls::register(&mut rules);
        Self::with_rules(X86Select, rules)
    }
}

impl SelectTarget for X86Select {
    fn vector_bits() -> u32 {
        <isel::X86 as crate::behaviors::ISelTarget>::VECTOR_BITS
    }

    fn vector_op(op: crate::VecOp, lane: u32, float: bool) -> bool {
        <isel::X86 as crate::behaviors::ISelTarget>::vector_op(op, lane, float)
    }

    fn name(&self) -> &str {
        "convert-llvm-to-x86"
    }

    fn prologue(&self, pass: &str, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, f: OpId, behaviors: &Behaviors) -> Result<bool, PassError> {
        let ctx = cx.ctx();
        let region = ssa.op(f).regions()[0];
        super::overflow_idiom::recognize(ssa, cx.dialects(), region, true);
        super::llvm_lower::prepare(ssa, region);
        // 没有单条指令的 atomicrmw 先展开成 cmpxchg 循环（新块的参数随下面一起换成寄存器类型）
        atomic::expand_rmw(&mut Build::new(ssa, cx.dialects()), region);
        let blocks = ssa.region(region).blocks().to_vec();
        let Some((&entry, rest)) = blocks.split_first() else { return Ok(false) };
        let mut b = Build::new(ssa, cx.dialects());
        ctrl::entry_args(pass, &mut b, entry)?;
        for &blk in rest {
            for a in b.ssa.block(blk).args().to_vec() {
                let ty = b.ty(a);
                if let Some(c) = Class::of(ctx, ty) {
                    b.retype_arg(a, c.virt(ctx));
                    continue;
                }
                if !emit::is_wide(ctx, ty) {
                    return Err(PassError::new(pass, alloc::format!("块参数的类型 `{ty}` 放不进寄存器", ty = Printer::type_text(ctx, ty))));
                }
                // `i128`：低半用原参数，高半添在后面，拼回给还没转换的使用者
                let g: Ty = XV.into();
                let h_ty = g;
                b.ssa.value_mut(a).set_ty(h_ty);
                let h_ty = g;
                let hi = b.ssa.block_mut(blk).add_arg(h_ty, None);
                let h_outputs = alloc::vec![ty];
                let back = b.value(&UnrealizedConversionCast { inputs: alloc::vec![a, hi], outputs: h_outputs, ..Default::default() }, At::Start(blk));
                let cast = b.ssa.value(back).defining_op().expect("刚建的转换");
                b.ssa.value_mut(a).replace_uses_if(back, |u| u.op != cast);
            }
        }
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), behaviors);
        mem::frame_objects(&mut rw, f);
        Ok(true)
    }

    /// 先做常量以外的 op，常量最后（见模块文档）；标量的铺满（循环向量化这样铺移位量等）放在两者之间，
    /// 使用者能按立即数选（向量移位的 `psrlq $3`），之后没人用了就删掉。
    /// 铺满倒着做：`shufflevector` 没人用就删，它删了 `insertelement` 也没人用；还要用的铺满转换时下标、元素常量都还在
    fn round(&self, ssa: &StaticSingleAssignment<'_>, o: OpId) -> u8 {
        // `llvm.resume` 也最后：要落地块已转换（取它的异常指针）
        // 零向量同常量：使用者（`icmp slt x, 0`）要认得出它
        if ssa.op(o).is::<llvm::ConstantOp>() || ssa.op(o).is::<llvm::ResumeOp>() || zero_vector(ssa, o) {
            2
        } else if splat_like(ssa, o) || sign_mask(ssa, o) {
            1
        } else {
            0
        }
    }

    fn join(&self, ssa: &mut StaticSingleAssignment<'_>, root: OpId) {
        join_widths(ssa, root);
    }

    fn removable(&self, name: &str) -> bool {
        name.starts_with("x86.") && !has_effects(name)
    }
}

/// 虚拟通用寄存器的成对转换 `!x86.r32`（或 r8 / r16 / r64）→ llvm 值 → 另一宽度的虚拟通用寄存器：同一个寄存器，读的位宽由
/// 读它的指令定（窄整数高位不定义，见 `emit.rs`；`setcc` 的 8 位结果本来就这样按 64 位读），直接接上；余下的交给
/// `ReconcileUnrealizedCasts`（同 aarch64 的虚拟 w → x）
fn join_widths(ssa: &mut StaticSingleAssignment<'_>, root: OpId) {
    let ctx = &ssa.ctx().clone();
    let virt = |t: Ty| mlirformat::dialects::x86::Gpr::from_type(ctx, t).is_ok_and(|g| g.num.is_none());
    for o in super::Split::ops_within(ssa, root, &[]) {
        let Some(c) = ssa.op(o).get::<UnrealizedConversionCast>() else { continue };
        let ([x], [out]) = (&c.inputs[..], ssa.op(o).results()) else { continue };
        let (x, out) = (*x, *out);
        let Some(first) = ssa.value(x).defining::<UnrealizedConversionCast>() else { continue };
        let [src] = first.inputs[..] else { continue };
        let (a, b) = (ssa.value(src).ty(), ssa.value(out).ty());
        if a != b && virt(a) && virt(b) {
            ssa.value_mut(out).replace_all_uses(src);
        }
    }
}

/// 常量，或标量铺满各道：`insertelement(poison / undef / zero, 标量, 0)` 与以它为源、掩码全 0 的 `shufflevector`
fn splat_like(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let ctx = ssa.ctx();
    let op = ssa.op(o);
    if op.is::<llvm::ConstantOp>() {
        return true;
    }
    let seed = |v: mlircontext::ValueId| -> bool {
        let Some(i) = ssa.value(v).defining::<llvm::InsertElementOp>() else { return false };
        let base = ssa.value(i.vector);
        (base.defining::<llvm::PoisonOp>().is_some() || base.defining::<llvm::UndefOp>().is_some() || base.defining::<llvm::ZeroOp>().is_some())
            && ssa.value(i.position).defining::<llvm::ConstantOp>().is_some_and(|c| (matches!(ctx.attr_data(c.value), AttrData::Int { .. }) && ctx.attr_data(c.value).as_i64() == Some(0)))
    };
    if op.is::<llvm::InsertElementOp>() {
        return seed(op.results()[0]);
    }
    op.get::<llvm::ShuffleVectorOp>().is_some_and(|s| {
        seed(s.v1) && matches!(ctx.attr_data(s.mask), AttrData::DenseArray { values, .. } if values.iter().all(|&m| m == 0))
    })
}

/// 零向量 `llvm.mlir.zero : vector<..>`
fn zero_vector(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let ctx = ssa.ctx();
    ssa.op(o).is::<llvm::ZeroOp>() && Shaped::of(ssa.value(ssa.op(o).results()[0]).ty(), ctx).is_some()
}

/// 取各道符号位的比较 `icmp slt x, 0`，结果有 `bitcast` 成整数的使用者（movemask）：放到使用者之后转换，使用者直接从 `x` 取
/// 符号位（`vec.rs` 的 `mask_bits`），比较没别人用就删了
fn sign_mask(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let Some(c) = ssa.op(o).get::<llvm::ICmpOp>() else { return false };
    c.predicate == llvm::ICmpPredicate::Slt
        && ssa.value(c.rhs).defining_op().is_some_and(|z| zero_vector(ssa, z))
        && ssa.value(ssa.op(o).results()[0]).uses().iter().any(|u| ssa.op(u.op).is::<llvm::BitcastOp>())
}

/// 有副作用的 x86 op（结果没人用也不能删）：调用、原子读改写、系统指令
fn has_effects(name: &str) -> bool {
    let n = name.trim_start_matches("x86.");
    n.starts_with("call") || n == "invoke" || n == "landing_pad" || n.starts_with("cmpxchg") || n.starts_with("xadd") || n.starts_with("xchg") || matches!(n, "syscall" | "int3" | "ud2" | "mfence" | "lfence" | "sfence" | "hlt")
}
