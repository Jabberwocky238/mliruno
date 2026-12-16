//! 选指令行为 `Select`（SPEC 12.17.4-1′，用户 2026-12-14 定）：选指令是机器方言上的变换，按源 op 实现一次、对目标泛型。
//!
//! - [`Select`]：源 op（`llvm.add`、以后 `arith.addi` …）实现 `select`，拿目标的发射器（[`Isel`] 的实现）发指令；
//!   与目标无关的展开（整数运算的约定、比较与分支 / 选择的融合 …）都写在这里一次；
//! - [`Isel`] / [`FIsel`]：目标的机器原语（取值、常量、整数 / 浮点运算、比较与条件码、条件选择、访存、调用），
//!   实现放在各目标目录（`llvm_to_x86` / `llvm_to_aarch64` 的 `Emit`）；[`IselTarget`] 是目标的标记类型；
//! - [`SelectRule`]：把实现了 `Select` 的 op 登进规则表（静态的类型列表，见各 `register`）。
//!
//! 标志位约定：读标志的 [`Isel::select`] / [`Isel::setcc`] 紧跟在产生它的 [`Isel::cmp`] / [`Isel::test`] 之后，
//! 中间只放不改标志的 op（x86 的移位、`xor` 清零都改标志），公共的展开按这个次序写。

mod asm;
mod cmp;
mod ctrl;
mod float;
mod mem;
mod int;
mod intr;
mod rotate;
mod wide;

use core::marker::PhantomData;

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, BlockId, OpId, Type, ValueId};
use mlirformat::At;
use mlirformat::dialects::llvm::{AtomicOrdering, FCmpPredicate, ICmpPredicate};

use crate::{Rewriter, Rule};

pub(crate) use asm::{AsmReg, AsmTemplate};
pub(crate) use ctrl::{field0_source, landing_info, register as register_ctrl, register_cf};
pub(crate) use mem::{register_atomic, register_mem};
pub(crate) use ctrl::WEIGHTS;
pub(crate) use ctrl::three_way_part;

pub(crate) use float::{fcmp_flags, fcmp_single, register as register_float, register_arith_float, FpWidth};
pub(crate) use intr::{register as register_intr, swap_bits};
pub(crate) use rotate::register as register_rotate;
pub(crate) use int::{fused_into_branch, icmp, register as register_int, register_arith, saturating_cast, saturating_inner, splat_scalar, flag_users, cond_flags, erase_if_dead, chain_root, emit_chain, erase_chain, not_of};

/// 源 op 的选指令：在 `op` 之前用目标的发射器 `t` 发指令并替换 `op`；这个目标不支持时返回 `false`（不改 IR）
pub(crate) trait Select<'a> {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, t: &mut E) -> bool
    where
        'a: 's;
}

/// 把源 op `O` 的 [`Select`] 登成目标 `T` 的一条规则
/// 选指令的试验开关（MLIRUNO_EXP_*，验证中，默认都关）：建 pass 时读一次（[`IselExp::read`]），存进目标值与发射器，
/// 选指令时不再逐 op 读环境变量。都是 aarch64 的试验：riscv / x86 用 [`Isel::exp`] 的缺省（全关）
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct IselExp {
    pub(crate) brbit: bool,
    pub(crate) cbz: bool,
    pub(crate) tbzbit: bool,
    pub(crate) swzx: bool,
    pub(crate) swbit: bool,
    pub(crate) sw3way: bool,
    pub(crate) smcpy: bool,
    pub(crate) ldrs: bool,
    pub(crate) cmplsl: bool,
    pub(crate) boolimm: bool,
    pub(crate) zxsub: bool,
    pub(crate) eqzx: bool,
    pub(crate) negzr: bool,
    pub(crate) brsplit: bool,
    pub(crate) sharedpad: bool,
    pub(crate) fabsbits: bool,
    pub(crate) shamt: bool,
    pub(crate) rorblk: bool,
    pub(crate) argimm: bool,
    pub(crate) bicand2: bool,
    pub(crate) bfxil: bool,
    pub(crate) selconst: bool,
    pub(crate) tbl2: bool,
    pub(crate) frameoff: bool,
    pub(crate) fselfuse: bool,
    pub(crate) ubfx64: bool,
    pub(crate) li2: bool,
    /// MLIRUNO_EXP_JTFREE：跳转表下标不固定 x16（见 aarch64 emit.rs 的 `jump_table`）
    pub(crate) jtfree: bool,
    /// MLIRUNO_EXP_GEPMADD：aarch64 GEP 下标的非 2 的幂比例用 `madd`（见 emit.rs 的 `gep_index`）
    pub(crate) gepmadd: bool,
}

impl IselExp {
    pub(crate) fn read() -> Self {
        let on = |n: &str| std::env::var_os(n).is_some();
        Self {
            brbit: on("MLIRUNO_EXP_BRBIT"),
            cbz: on("MLIRUNO_EXP_CBZ"),
            tbzbit: on("MLIRUNO_EXP_TBZBIT"),
            swzx: on("MLIRUNO_EXP_SWZX"),
            swbit: on("MLIRUNO_EXP_SWBIT"),
            sw3way: on("MLIRUNO_EXP_SW3WAY"),
            smcpy: on("MLIRUNO_EXP_SMCPY"),
            ldrs: on("MLIRUNO_EXP_LDRS"),
            cmplsl: on("MLIRUNO_EXP_CMPLSL"),
            boolimm: on("MLIRUNO_EXP_BOOLIMM"),
            zxsub: on("MLIRUNO_EXP_ZXSUB"),
            eqzx: on("MLIRUNO_EXP_EQZX"),
            negzr: on("MLIRUNO_EXP_NEGZR"),
            brsplit: on("MLIRUNO_EXP_BRSPLIT"),
            sharedpad: on("MLIRUNO_EXP_SHAREDPAD"),
            fabsbits: on("MLIRUNO_EXP_FABSBITS"),
            shamt: on("MLIRUNO_EXP_SHAMT"),
            rorblk: on("MLIRUNO_EXP_RORBLK"),
            argimm: on("MLIRUNO_EXP_ARGIMM"),
            bicand2: on("MLIRUNO_EXP_BICAND2"),
            bfxil: on("MLIRUNO_EXP_BFXIL"),
            selconst: on("MLIRUNO_EXP_SELCONST"),
            tbl2: on("MLIRUNO_EXP_TBL2"),
            frameoff: on("MLIRUNO_EXP_FRAMEOFF"),
            fselfuse: on("MLIRUNO_EXP_FSELFUSE"),
            ubfx64: on("MLIRUNO_EXP_UBFX64"),
            li2: on("MLIRUNO_EXP_LI2"),
            jtfree: on("MLIRUNO_EXP_JTFREE"),
            gepmadd: on("MLIRUNO_EXP_GEPMADD"),
        }
    }
}

/// 整数原语的形式（选指令各目标共用的类型标记）：[`Full`]（目标的自然宽度）或 [`Word`]（32 位视图：aarch64 的 W 寄存器，
/// RV64 的 `*w`，结果符号扩展），由 [`Isel::w32`] 借出。目标自己的差异（结果寄存器、零寄存器等）挂在目标的 trait 上
pub(crate) trait IntForm {
    /// 32 位视图
    const W32: bool;
}

/// 自然宽度的整数原语
pub(crate) struct Full;

impl IntForm for Full {
    const W32: bool = false;
}

/// 32 位视图的整数原语
pub(crate) struct Word;

impl IntForm for Word {
    const W32: bool = true;
}

pub(crate) struct SelectRule<T, O> {
    /// 目标（带着目标的运行时配置，如 riscv 的浮点约定）
    target: T,
    _o: PhantomData<fn() -> O>,
}

impl<T, O> SelectRule<T, O> {
    pub(crate) const fn new(target: T) -> Self {
        Self { target, _o: PhantomData }
    }
}

impl<'a, T: IselTarget, O: Select<'a> + mlircontext::Op<'a>> Rule<'a> for SelectRule<T, O> {
    type Root = O;

    fn rewrite(&self, r: &O, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = self.target.emit(rw, op);
        r.select(op, &mut e)
    }
}

/// 调库函数时结果放在哪类寄存器
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ret {
    /// 64 位通用寄存器
    X64,
    F32,
    F64,
}

/// `llvm.intr.vector.reduce.*` 的种类（整数；浮点归约由循环向量化在收尾时按道有序展开，不问目标）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReduceKind {
    Add,
    Mul,
    And,
    Or,
    Xor,
    SMax,
    SMin,
    UMax,
    UMin,
}

/// 循环向量化问目标"这个道宽的整向量（[`IselTarget::VECTOR_BITS`] 位）运算选得出来、且值得做吗"的 op（SPEC 12.20）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VecOp {
    /// 整向量读 / 写（寻址形式不限）
    Load,
    Store,
    /// 标量铺满各道
    Splat,
    Add,
    Sub,
    Mul,
    And,
    Or,
    Xor,
    /// 移位量是各道相同的常量
    Shl,
    LShr,
    AShr,
    /// 移位量是各道不同的变量
    ShlVar,
    LShrVar,
    AShrVar,
    SMax,
    SMin,
    UMax,
    UMin,
    /// 任意谓词的比较（结果是 `i1` 向量）
    ICmp,
    FCmp,
    /// 按 `i1` 向量选
    Select,
    /// 道宽 `lane` 的短向量（道数同整向量）零 / 符号扩展到更宽的道，`trunc` 反过来（`lane` 是窄的一边）
    ZExt,
    SExt,
    Trunc,
    /// 常量掩码的 `shufflevector`
    Shuffle,
    /// 两边都是从道宽 `lane` 零（`signed` 为假）/ 符号扩展到两倍宽的乘法（aarch64 umull / smull，加上累加的 add 即 umlal / smlal）：
    /// 结果道宽是 `2 · lane`，目标没有那么宽的向量乘法时也能做
    MulWide { signed: bool },
    FAdd,
    FSub,
    FMul,
    FDiv,
    FNeg,
    Reduce(ReduceKind),
    /// 常量下标：标量放进向量的某一道（`insertelement`）/ 取出一道（`extractelement`）
    Insert,
    Extract,
    /// 整数道（宽 `from`）转浮点；`lane` 填结果的浮点道宽，`from` 可与它不同（u32 → f64 先加宽）
    IToF { signed: bool, from: u32 },
    /// 浮点转整数道（宽 `to`）；`lane` 填源的浮点道宽
    FToI { signed: bool, to: u32 },
    /// f32 ⇄ f64；`lane` 填窄的一边
    FPExt,
    FPTrunc,
    /// 各道字节倒序（`llvm.intr.bswap`）
    ByteSwap,
    /// 整向量取低半成短向量（结果不满一个寄存器的 `shufflevector`），再 `zext` / `sext` 加宽
    LowHalf,
    /// 各道的符号位压成整数（`bitcast <n x i1>` 成 `i<n>`，即 movemask）
    MaskBits,
}

/// 选指令的目标：标记类型
pub(crate) trait IselTarget: Copy + Send + Sync + 'static {
    /// 向量寄存器的位宽；0 是不做向量（循环向量化不动）
    const VECTOR_BITS: u32;
    /// 向量寄存器个数（循环向量化按它收交错次数；aarch64 v0–v31）
    const VECTOR_REGS: u32 = 32;

    /// 道宽 `lane` 位（`float` 是浮点道）的 [`VecOp`] 有没有（选得出来、且不比标量慢）
    fn vector_op(op: VecOp, lane: u32, float: bool) -> bool;

    /// 发射器：在某个 op 之前生成目标指令
    type E<'r, 's, 'a>: Isel<'s, 'a>
    where
        's: 'r,
        'a: 's;

    /// 在 `at` 之前生成指令的发射器
    fn emit<'r, 's, 'a>(&self, rw: &'r mut Rewriter<'s, 'a>, at: OpId) -> Self::E<'r, 's, 'a>
    where
        's: 'r,
        'a: 's;


}

/// 比 XLEN 窄的整数在寄存器里高位的约定：目标差异写在各自的实现里
pub trait HighBits {
    /// 2..=32 位整数的值高位不定义（同 LLVM，SPEC 12.20.1）：32 位及更窄的运算用 32 位形式（[`Isel::w32`]），
    /// 真要 64 位（比较更窄的值、有符号除、扩展）时才显式扩展；否则是"按符号扩展存放"的约定
    const ANYEXT: bool;
    /// 有 32 位形式、且结果自带符号扩展（riscv RV64 的 `addw` / `mulw` / `sllw` / `divw` …，读源的低 32 位）：
    /// `i32` 的运算用它（[`Isel::w32`]），不用补扩展、无符号的也不用先零扩展
    const W32_SEXT: bool;

    /// `w` 位的值高位不定义（2..=32 位）
    fn anyext(w: u32) -> bool {
        Self::ANYEXT && w > 1 && w <= 32
    }

    /// `w` 位的运算用自带符号扩展的 32 位形式
    fn w32_sext(w: u32) -> bool {
        Self::W32_SEXT && w == 32
    }
}

/// 高位不定义（aarch64，同 LLVM）
pub struct AnyExt;

impl HighBits for AnyExt {
    const ANYEXT: bool = true;
    const W32_SEXT: bool = false;
}

/// 按符号扩展存放（x86、RV32）
pub struct SignExt;

impl HighBits for SignExt {
    const ANYEXT: bool = false;
    const W32_SEXT: bool = false;
}

/// 按符号扩展存放，`i32` 用自带符号扩展的 `*w` 形式（RV64）
pub struct SignExtW;

impl HighBits for SignExtW {
    const ANYEXT: bool = false;
    const W32_SEXT: bool = true;
}

/// 发射器：目标的基本指令（浮点的在 [`FIsel`]）
pub(crate) trait Isel<'s, 'a>: FIsel<'s, 'a> {
    /// 通用寄存器的位宽（riscv 的 RV32 为 32）：比它窄的整数按约定扩展，两倍宽的拆成一对（见 `wide.rs`）
    const XLEN: u32 = 64;
    /// 比 XLEN 窄的整数在寄存器里高位的约定（[`AnyExt`] / [`SignExt`] / [`SignExtW`]）
    type HighBits: HighBits;
    /// 浮点转 32 / 64 位整数的指令本身就是 Rust `as` 的语义（越界饱和、NaN 为 0；aarch64 的 fcvtzs / fcvtzu）：
    /// 后端为 `as` 生成的比较 + 选择夹紧链可以直接用转换的结果（见 int.rs 的 `saturating_cast`）
    const SATURATING_FCVT: bool = false;
    /// 整数转浮点能直接读 32 位源（aarch64 的 `ucvtf` / `scvtf` 读 W）：`uitofp i32` 不用先零扩展
    const CVTF_W32: bool = false;
    /// 相等 / 不等 / 无符号小于 的条件码
    const EQ: u8;
    const NE: u8;
    /// 试验开关（[`IselExp`]）
    fn exp(&self) -> IselExp {
        IselExp::default()
    }
    const LO: u8;

    fn rw(&mut self) -> &mut Rewriter<'s, 'a>;
    /// 只读的 IR（`rw` 要可变借用；查常量、类型用这个）
    fn ir(&self) -> &mlirformat::SsaCfg<'a>;
    /// 用 `with`（寄存器里的值）替换 `op` 的结果（还没转换的使用者经类型转换取回）
    fn replace(&mut self, op: OpId, with: &[ValueId]);
    /// 用 `parts`（一个 `i128` 结果的低半、高半，或调库函数的结果）替换 `op` 的结果
    fn replace_many(&mut self, op: OpId, parts: &[ValueId]);
    /// 在 `at` 处无条件跳到 `dest`；`fall` 时 `dest` 是布局上的下一块（落空）
    fn jump(&mut self, dest: Dest, fall: bool, at: At);
    /// 在块末尾 `at` 处按 `test`（`negate` 时取反）跳到 `dest`，否则落空到 `fall`
    fn cond_jump(&mut self, test: Test<Self::Flags>, negate: bool, dest: Dest, fall: Dest, at: At);
    /// 有跳转表分派（[`Isel::jump_table`]）：稠密的 `switch` 查表跳，不按值二分
    const JUMP_TABLE: bool = false;
    /// 在 `at` 处按下标 `index`（已零扩展、已和表长比过）跳到 `targets[index]`（各项不带块参数）
    /// 已转换的值 `v` 已知落在 `[0, 返回值]` 里（低位掩码的 `and`、零扩展等）；不知道为 `None`
    fn known_max(&self, _v: ValueId) -> Option<u64> {
        None
    }
    fn jump_table(&mut self, _index: ValueId, _targets: Vec<BlockId>, _at: At) {
        unreachable!("JUMP_TABLE 为 false 时不查表")
    }
    /// 在 `at` 处比较 `v` 与 `rhs`（寄存器或放得进立即数的常量），返回标志
    fn cmp_at(&mut self, v: ValueId, rhs: Result<ValueId, i64>, at: At) -> Self::Flags;

    /// 物理寄存器里的值拷进虚拟寄存器（块参数要虚拟寄存器）；已是虚拟寄存器的原样
    fn to_virt(&mut self, x: ValueId) -> ValueId;
    /// 条件跳转要放到别处（拆块后原块的末尾）之前，把还要在被转换的 op 前出指令的比较先算好；缺省原样
    fn settle(&mut self, test: Test<Self::Flags>) -> Test<Self::Flags> {
        test
    }
    /// `cond_br` 按寄存器 `c` 非零跳转的条件
    fn branch_test(&mut self, c: ValueId) -> Test<Self::Flags> {
        Test::Flags(self.test(c), Self::NE)
    }

    /// 放在通用寄存器里的整数 / 指针的位宽；其余为 `None`
    fn width_of(t: &Type<'_>) -> Option<u32>;
    /// 值 `v` 的 [`Isel::width_of`]
    fn value_width(&self, v: ValueId) -> Option<u32> {
        Self::width_of(self.ir().value(v).ty())
    }
    /// 放得进加减 / 比较的立即数
    fn imm_arith(k: i64) -> bool;
    /// 放得进与 / 或 / 异或的立即数
    fn imm_logic(k: i64) -> bool;

    /// 值 `v` 在寄存器里的样子（还没转换的值经类型转换取回）
    fn get(&mut self, v: ValueId) -> Option<ValueId>;
    /// `i128` 值的（低半，高半）
    fn pair(&mut self, v: ValueId) -> Option<(ValueId, ValueId)>;
    /// `v` 是整数常量时的值
    fn const_wide(&self, v: ValueId) -> Option<i128>;
    /// `v` 是整数常量（`llvm.mlir.constant`）时按其位宽规范化后的值：先按 64 位读（负数、超出 i64 的无符号写法都按
    /// 2^64 回绕），再按 [`Isel::width_of`] 的位宽规范化；还认别的常量 op 的目标覆盖它（riscv）
    fn const_int(&self, v: ValueId) -> Option<i64> {
        let c = self.ir().value(v).defining::<mlirformat::dialects::llvm::ConstantOp>()?;
        let w = Self::width_of(self.ir().interners().legacy_type(c.res))?;
        let raw = c.value.int_at(&Type::int(64))?.signed() as i64;
        Some(crate::passes::normalize(raw, w))
    }
    /// llvm 类型的布局（指针宽由目标定：aarch64 / x86 64 位，riscv 是 XLEN）
    fn layout_ty(t: &Type<'_>) -> Option<crate::passes::LlvmTy>;
    /// getelementptr 的一个动态下标：`acc + v·scale`（`v` 还没转换；`scale` 非 0）
    fn gep_index(&mut self, acc: ValueId, v: ValueId, scale: i64) -> Option<ValueId>;
    /// `v` 是 `x - d`（`d` 为正的立即数）时的（x，d）；目标没有时 `None`
    fn minus_imm(&self, _v: ValueId) -> Option<(ValueId, i64)> {
        None
    }
    /// `v` 已经是从不多于 `w` 位零扩展来的（如零扩展的取数），`zext` 不用再扩展
    fn zero_extended(&mut self, _: ValueId, _: u32) -> bool {
        false
    }
    /// 32 位比较 `a` 与 `b` 的低 `w` 位零扩展（`a` 已零扩展；aarch64 的 `cmp w, w, uxtb|uxth`）；目标没有时 `None`
    fn cmp_zext(&mut self, _a: ValueId, _b: ValueId, _w: u32) -> Option<Self::Flags> {
        None
    }

    /// 目标有 `w` 位（8 / 16）的比较指令时直接比低 `w` 位，两边都不用先扩展（x86 的 `cmp r8, r8`）；`Err` 是按 `w` 位符号
    /// 规范过的常量。没有、或这个常量不合适时 `None`（什么也没生成）
    fn cmp_narrow(&mut self, _a: ValueId, _b: Result<ValueId, i64>, _w: u32) -> Option<Self::Flags> {
        None
    }

    /// `v` 已经是从不多于 `w` 位符号扩展到 64 位来的（如符号扩展的取数），`sext` 不用再扩展
    fn sign_extended(&mut self, _: ValueId, _: u32) -> bool {
        false
    }

    fn li(&mut self, k: i64) -> ValueId;

    /// 0（aarch64 是零寄存器，x86 是 `xor`，会改标志）
    fn zero(&mut self) -> ValueId;
    fn add(&mut self, a: ValueId, b: ValueId) -> ValueId;
    fn add_imm(&mut self, a: ValueId, k: i64) -> ValueId;
    fn sub(&mut self, a: ValueId, b: ValueId) -> ValueId;
    fn and(&mut self, a: ValueId, b: ValueId) -> ValueId;
    fn and_imm(&mut self, a: ValueId, k: u64) -> ValueId;
    fn or_imm(&mut self, a: ValueId, k: i64) -> ValueId;
    fn xor_imm(&mut self, a: ValueId, k: i64) -> ValueId;
    fn or(&mut self, a: ValueId, b: ValueId) -> ValueId;
    fn xor(&mut self, a: ValueId, b: ValueId) -> ValueId;
    /// 按位取反
    fn not(&mut self, a: ValueId) -> ValueId;
    fn neg(&mut self, a: ValueId) -> ValueId;
    /// 64 位乘的低 64 位
    fn mul(&mut self, a: ValueId, b: ValueId) -> ValueId;
    /// 64 位无符号乘的高 64 位
    fn mulhu(&mut self, a: ValueId, b: ValueId) -> ValueId;
    /// 64 位有符号乘的高 64 位（aarch64 `smulh`、x86 `imul r64`）；没有时为 `None`（两倍宽乘法照通用的做）
    fn mulhs(&mut self, _a: ValueId, _b: ValueId) -> Option<ValueId> {
        None
    }
    /// `hi` 是 `lo` 的符号位铺满（`lo` 算术右移 XLEN - 1 位，即整数符号扩展成两倍寄存器宽时的高半）
    fn sign_of(&self, _hi: ValueId, _lo: ValueId) -> bool {
        false
    }
    /// `a * b + c`（低 64 位）
    fn mul_add(&mut self, a: ValueId, b: ValueId, c: ValueId) -> ValueId;
    /// 32 位视图：经它出的整数原语（加减乘、按位、移位、除余、比较、条件选择、常量）用 32 位形式
    /// （aarch64 的 W 寄存器，写入清高 32 位；riscv RV64 的 `*w`）。没有 32 位形式的目标借出同样的发射器
    type W32<'e>: Isel<'s, 'a, Flags = Self::Flags>
    where
        Self: 'e;
    /// 借出 [`Isel::W32`] 视图
    fn w32(&mut self) -> Self::W32<'_>;
    /// 目标有 32 × 32 → 64 位无符号乘（aarch64 `umull`）：两边都是 `i32` 零扩展的 `i64` 乘法用 [`Isel::mul_u32`]
    const MUL_U32: bool = false;
    /// 目标有按一位跳转（aarch64 `tbz` / `tbnz`）：只给条件跳转用的单个位测试出 [`Test::Bit`]
    const BIT_TEST: bool = false;
    /// 目标有零寄存器、`sub` 的 Rn 是它时就是取负（aarch64 `neg`），[`Isel::zero`] 不改标志：`0 - y` 直接 [`Isel::sub`]
    const ZERO_REG_SUB: bool = false;
    /// 比较的立即数还能是"12 位左移 12"（aarch64 `cmp x, #k, lsl #12`）：这种常量也交给 [`Isel::cmp_imm`]
    const CMP_LSL12: bool = false;
    /// 已转换的值 `x` 只取决于另一个值的某一位、且非零当且仅当那一位为 1（与 2 的幂、逻辑右移到只剩最高位）：（那个值，位）
    fn single_bit(&self, _x: ValueId) -> Option<(ValueId, u8)> {
        None
    }
    /// 目标有条件比较（aarch64 `ccmp`）：条件是比较的与 / 或时连成一串，见 [`Isel::ccmp`]
    const CCMP: bool = false;
    /// 条件比较：前面的标志 `flags` 满足条件码 `pcond` 时按 `a` 与 `b`（常量或寄存器，`wide` 时 64 位）比较，否则标志取成
    /// 让条件码 `cond` 为 `want` 的值
    fn ccmp(&mut self, _a: ValueId, _b: Result<i64, ValueId>, _wide: bool, _flags: Self::Flags, _pcond: u8, _cond: u8, _want: bool) -> Option<Self::Flags> {
        None
    }
    /// 已转换的寄存器值 `x` 是 32 位零扩展来的（aarch64 `ubfm x, #0, #31`、`ldr w` 一类）时，`umull` 能直接读的源；
    /// 见 [`Isel::mul_u32`]
    fn u32_src(&self, _x: ValueId) -> Option<ValueId> {
        None
    }
    /// `a`、`b` 各取低 32 位的无符号 64 位积
    fn mul_u32(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let a = self.zext(a, 32);
        let b = self.zext(b, 32);
        self.mul(a, b)
    }
    /// `c - a * b`（低 64 位）
    fn mul_sub(&mut self, a: ValueId, b: ValueId, c: ValueId) -> ValueId {
        let m = self.mul(a, b);
        self.sub(c, m)
    }
    /// 64 位除法（`signed` 有符号），`rem` 取余数否则取商
    fn divrem(&mut self, signed: bool, rem: bool, a: ValueId, b: ValueId) -> ValueId;
    /// 乘常量 `c`（结果的低位对即可，扩展由调用方补）拆成移位加减；拆不划算为 `None`，走 `mul`
    fn mul_imm(&mut self, _a: ValueId, _c: i64) -> Option<ValueId> {
        None
    }
    /// 常量移位（0..64）
    fn shl(&mut self, a: ValueId, n: u8) -> ValueId;
    fn lshr(&mut self, a: ValueId, n: u8) -> ValueId;
    fn ashr(&mut self, a: ValueId, n: u8) -> ValueId;
    /// 变量移位（移位量只看低 6 位）
    fn shl_var(&mut self, a: ValueId, s: ValueId) -> ValueId;
    fn lshr_var(&mut self, a: ValueId, s: ValueId) -> ValueId;
    fn ashr_var(&mut self, a: ValueId, s: ValueId) -> ValueId;
    /// 低 `w` 位符号 / 零扩展到 64 位
    fn sext(&mut self, a: ValueId, w: u32) -> ValueId;
    fn zext(&mut self, a: ValueId, w: u32) -> ValueId;
    /// 64 位前导零 / 尾随零个数（0 时为 64）
    fn clz(&mut self, a: ValueId) -> ValueId;
    fn ctz(&mut self, a: ValueId) -> ValueId;
    /// 已知不为 0 的 `a` 的尾随零个数（x86 省掉为 0 时的修正）
    fn ctz_nonzero(&mut self, a: ValueId) -> ValueId {
        self.ctz(a)
    }
    /// 漏斗移位里目标有专门指令的情形；没有时为 `None`（见 `rotate.rs`）
    fn funnel(&mut self, _f: &Funnel) -> Option<ValueId> {
        None
    }
    /// `a == 0` 这类只看 N / Z 的比较（V 为 0）：`a` 是本块里同宽的 `and #imm` 时出 `ands`、给出它的标志（aarch64）；
    /// 没有时为 `None`。`ands` 的 C 是 0、`cmp #0` 的是 1，无符号比较不能用（调用方只给 eq / ne / 有符号的）
    fn ands_zero(&mut self, _a: ValueId, _w: u32) -> Option<Self::Flags> {
        None
    }
    /// `a + b`（`sub` 时 `a - b`）同时给出标志（aarch64 `adds` / `subs`）：进位 / 借位用 `Uge` / `Ult` 读（无符号的
    /// 加溢出为 `Uge`，减借位为 `Ult`）；目标没有时为 `None`（调用方另算比较）
    fn add_flags(&mut self, _a: ValueId, _b: ValueId, _sub: bool) -> Option<(ValueId, Self::Flags)> {
        None
    }
    /// 零扩展到 64 位的 `a` 里 1 的个数；目标没有对应指令时为 `None`（公共层用 SWAR 展开）
    fn popcount(&mut self, _a: ValueId) -> Option<ValueId> {
        None
    }
    /// 按字节（`bytes`）/ 按位翻转；目标没有对应指令时为 `None`
    fn reverse(&mut self, a: ValueId, bytes: bool) -> Option<ValueId>;

    /// 两倍寄存器宽的加（`sub` 为减）：`a`、`b` 是（低半，高半；高半已知为 0 时 `None`），给出（低半，高半）。目标有
    /// 带进位的加减时用它（aarch64 `adds` + `adc`、`subs` + `sbc`，同 LLVM 的 `UADDO` / `ADDCARRY`）；缺省 `None`，
    /// 调用方用比较求进位
    fn add_carry(&mut self, _a: (ValueId, Option<ValueId>), _b: (ValueId, Option<ValueId>), _sub: bool) -> Option<(ValueId, ValueId)> {
        None
    }

    /// 比较 `a`、`b`，结果是标志
    fn cmp(&mut self, a: ValueId, b: ValueId) -> Self::Flags;
    fn cmp_imm(&mut self, a: ValueId, k: i64) -> Self::Flags;
    /// 与 0 比较
    fn test(&mut self, a: ValueId) -> Self::Flags;
    /// 条件成立为 1，否则 0
    fn setcc(&mut self, flags: Self::Flags, cc: u8) -> ValueId;
    /// 条件成立取 `t`，否则 `f`
    fn select(&mut self, flags: Self::Flags, cc: u8, t: ValueId, f: ValueId) -> ValueId;
    /// 64 位整数比较谓词的条件码
    fn cc(p: ICmpPredicate) -> u8;
    /// 整数比较谓词（操作数 `w` 位）的条件码
    fn int_cond(p: ICmpPredicate, w: u32) -> u8 {
        Self::cc(if w == 1 { p.bool_unsigned() } else { p })
    }

    /// 读写的种类（目标自己的分类：整数宽 / 浮点 / 向量）与地址（目标的寻址方式），见 `mem.rs` 的公共读写
    type MemKind: Copy;
    type Addr;
    /// llvm 类型 `t` 的读（`load`）/ 写的种类；`None` 是公共读写不做（聚合、掩码、放不进寄存器的，留给目标自己的规则）
    fn mem_kind(t: &Type<'_>, load: bool) -> Option<Self::MemKind>;
    /// 一个寄存器宽的整数（64 位目标 8 字节，RV32 4 字节）
    fn word_kind() -> Self::MemKind;
    /// `bytes`（1 / 2 / 4）字节的零扩展整数、16 字节的向量；目标没有时 `None`（小复制退回调库函数）
    fn narrow_kind(_bytes: u8) -> Option<Self::MemKind> {
        None
    }
    /// `op`（llvm.load）的结果只给符号扩展用：取数直接符号扩展（aarch64 `ldrs*`）
    fn load_sext_only(&self, _op: OpId) -> bool {
        false
    }
    /// 指针 `p`（已转换）处读写 `k` 的地址（能折的基址加法折进寻址方式）；`addr_imm` 是 `p + off`
    fn addr(&mut self, p: ValueId, k: Self::MemKind) -> Self::Addr;
    fn addr_imm(&mut self, p: ValueId, off: i32) -> Self::Addr;
    /// 读 `k`（`sext` 见 [`Isel::load_sext_only`]）/ 写 `v`
    fn load(&mut self, k: Self::MemKind, a: &Self::Addr, sext: bool) -> ValueId;
    fn store(&mut self, k: Self::MemKind, a: &Self::Addr, v: ValueId);
    /// 全局符号 `name` 的地址（aarch64 `adrp` + `add :lo12:`、riscv `lla`、x86 `lea [rip + sym]`）
    fn symbol_addr(&mut self, name: &str) -> ValueId;
    /// `op`（llvm.mlir.addressof）留给目标自己的规则（aarch64：只给 `threadlocal.address` 用的线程局部量，走 TLS 序列）
    fn addr_of_skip(&self, _op: OpId) -> bool {
        false
    }
    /// 原子屏障（`llvm.fence`，非单线程作用域）
    fn atomic_fence(&mut self, o: AtomicOrdering);
    /// 目标做得了的 `atomicrmw` 运算
    fn rmw_supported(bin: mlirformat::dialects::llvm::AtomicBinOp) -> bool;
    /// `atomicrmw` / `cmpxchg` 整条（目标原语；`cmpxchg` 的结果由目标交付，aarch64 / x86 用 [`Isel::deliver_cmpxchg`]）
    fn atomic_rmw(&mut self, op: OpId, r: &mlirformat::dialects::llvm::AtomicRMWOp) -> bool;
    fn cmpxchg(&mut self, op: OpId, r: &mlirformat::dialects::llvm::AtomicCmpXchgOp) -> bool;
    /// `cmpxchg` 的结果只给 `extractvalue` 用时，这些使用者
    fn cmpxchg_users(&self, op: OpId) -> Option<Vec<OpId>> {
        let ssa = self.ir();
        let users: Vec<OpId> = ssa.value(ssa.op(op).result(0)).uses().iter().map(|u| u.op).collect();
        users.iter().all(|&u| ssa.op(u).is::<mlirformat::dialects::llvm::ExtractValueOp>()).then_some(users)
    }
    /// 把 `cmpxchg` 的 `extractvalue` 使用者换成旧值（第 0 项）/ 成功位（第 1 项）（`cmpxchg` 本身由调用方删）
    fn deliver_cmpxchg(&mut self, users: Vec<OpId>, old: ValueId, ok: ValueId) {
        for u in users {
            let Some(x) = self.ir().op(u).get::<mlirformat::dialects::llvm::ExtractValueOp>() else { continue };
            let v = match x.position.ints().and_then(|p| p.first().copied()) {
                Some(0) => old,
                Some(1) => ok,
                _ => continue,
            };
            self.replace(u, &[v]);
        }
    }
    /// 原子序 `o`（作用域 `scope`）的读（`load`）/ 写之前（`after` 为假）/ 之后要的屏障
    fn mem_fence(&mut self, o: Option<AtomicOrdering>, scope: Option<&Attribute<'_>>, load: bool, after: bool);

    /// 调库函数 `name`，结果放在 `rets` 类的寄存器里
    fn libcall(&mut self, name: String, args: &[ValueId], rets: &[Ret]) -> Option<Vec<ValueId>>;
}

/// 寄存器宽 `E::XLEN` 两倍的整数（64 位目标的 `i128`、RV32 的 `i64`）：拆成一对放（见 `wide.rs`）
pub(crate) fn wide_of<'s, 'a: 's, E: Isel<'s, 'a>>(t: &Type<'_>) -> bool {
    matches!(t, Type::Integer { width, .. } if *width == 2 * E::XLEN)
}

/// 浮点二元运算
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FBin {
    Add,
    Sub,
    Mul,
    Div,
}

/// `fcmp` 之后取值的条件：条件码、第二个条件码（与第一个相与 / 相或，见 `and`）、是否对调两个操作数
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FCond {
    pub cc: u8,
    pub second: Option<u8>,
    pub swap: bool,
    /// 两个条件相与（否则相或）
    pub and: bool,
}

/// 发射器的浮点基本指令；`fw` 是浮点道宽（[`FpWidth`]）
pub(crate) trait FIsel<'s, 'a> {
    /// 比较的结果：有标志寄存器的目标（x86、aarch64）是标志值；没有的（riscv）是还没定成指令的比较，
    /// 等 [`Isel::setcc`] / [`Isel::select`] / [`Isel::cond_jump`] 用时再按条件选指令
    type Flags: Copy;
    /// `fcmp` 谓词的条件；`false` / `true` 为 `None`
    fn fcond(p: FCmpPredicate) -> Option<FCond>;
    fn fbin(&mut self, k: FBin, fw: FpWidth, a: ValueId, b: ValueId) -> ValueId;
    fn fneg(&mut self, fw: FpWidth, a: ValueId) -> ValueId;
    /// 位 `bits` 放进浮点寄存器（`f32` 用低 32 位）
    fn fbits(&mut self, fw: FpWidth, bits: i64) -> ValueId;
    /// 比较 `a`、`b`，结果是标志
    fn fcmp(&mut self, fw: FpWidth, a: ValueId, b: ValueId) -> Self::Flags;
    /// 条件 `c`（0 / 1）成立取 `t`，否则 `f`
    fn fselect(&mut self, fw: FpWidth, c: ValueId, t: ValueId, f: ValueId) -> ValueId;
    /// 标志按条件 `cc` 成立取 `t`，否则 `f`（aarch64 `fcsel`）；目标没有时为 `None`（调用方先把条件算成 0 / 1）
    fn fselect_flags(&mut self, _fw: FpWidth, _flags: Self::Flags, _cc: u8, _t: ValueId, _f: ValueId) -> Option<ValueId> {
        None
    }
    /// 整数转浮点；`a` 是已按约定扩展到 64 位的 `w` 位整数
    fn int_to_fp(&mut self, fw: FpWidth, signed: bool, w: u32, a: ValueId) -> ValueId;
    /// 浮点转 `w` 位整数（向零舍入），结果 64 位，低 `w` 位有效
    fn fp_to_int(&mut self, fw: FpWidth, signed: bool, w: u32, a: ValueId) -> ValueId;
    /// 精度转换到 `to`（`f32` → `f64` 或反之）
    fn fp_convert(&mut self, to: FpWidth, a: ValueId) -> ValueId;
    /// 浮点寄存器的位搬到通用寄存器（`f32` 为低 32 位）
    fn fp_to_gp(&mut self, fw: FpWidth, a: ValueId) -> ValueId;
    /// 通用寄存器的位搬到浮点寄存器
    fn gp_to_fp(&mut self, fw: FpWidth, a: ValueId) -> ValueId;
}

/// 条件跳转的条件：标志 + 条件码，或寄存器非零
#[derive(Clone, Copy)]
pub(crate) enum Test<F> {
    Flags(F, u8),
    Nonzero(ValueId),
    /// 值的第 `k` 位为 1（只在 [`Isel::BIT_TEST`] 为真的目标上出现：aarch64 `tbnz` / 取反 `tbz`）
    Bit(ValueId, u8),
}

/// 跳转目标与块参数
pub(crate) type Dest = (BlockId, Vec<ValueId>);

/// 交给 [`Isel::funnel`] 的一次漏斗移位
pub(crate) struct Funnel {
    /// 位宽（8 / 16 / 32 / 64）
    pub w: u32,
    /// `fshl`（否则 `fshr`）
    pub left: bool,
    /// 两个操作数相同（循环移位）
    pub same: bool,
    /// 窄结果不必补符号扩展
    pub loose: bool,
    pub x: ValueId,
    pub y: ValueId,
    /// 取模后的常量位移（不为 0）；可变位移为 `None`，位移量在 `n`
    pub k: Option<u32>,
    pub n: ValueId,
}

