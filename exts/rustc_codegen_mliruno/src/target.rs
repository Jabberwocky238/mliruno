//! 目标机：按 rustc 的 `--target` 与 `-Ctarget-feature` 选方言、选指令与寄存器分配，把一个 CGU 的 llvm 方言 IR
//! 下降成机器指令并写成 ELF 目标文件。
//!
//! 流水线：llvm-sroa → mem2reg → instcombine（规范化 + llvm 整数与分支规则）→ inline（被调者不超过 `INLINE_LIMIT` 个 op，或只剩一处调用的内部函数）→ llvm-sroa → mem2reg → instcombine → gvn（冗余读、分支条件传播）→ instcombine → llvm-tailcallelim（自递归尾调用改循环）→ instcombine → llvm-indvars（按归纳变量范围折比较）→ instcombine → llvm-loop-unroll（常量次数的循环完全展开）→ instcombine → llvm-sroa → mem2reg → instcombine → gvn → instcombine → llvm-licm（循环不变量外提）→ CSE → 选指令（`convert-llvm-to-riscv` / `convert-llvm-to-aarch64` / `convert-llvm-to-x86`）→ 寄存器分配
//! （riscv / aarch64 先 `riscv-sched` / `aarch64-sched` 指令调度；再 `riscv-regalloc` / `aarch64-regalloc` / `x86-regalloc`）。各优化级别用同一条流水线：`-Copt-level` 由 rustc 在 MIR 上起作用。

use std::path::Path;

use rustc_session::Session;
use rustc_target::spec::Arch;

use mliruno::context::Context;

use crate::build::ModuleIr;
use mliruno::format::dialects::aarch64::Aarch64 as Aarch64Isa;
use mliruno::format::dialects::builtin::BuiltinDialect;
use mliruno::format::dialects::func::FuncDialect;
use mliruno::format::dialects::llvm::LlvmDialect;
use mliruno::format::dialects::riscv::{Riscv as RiscvIsa, Rv32, Rv64, Xlen};
use mliruno::format::dialects::x86::{Bits64, X86 as X86Isa};
use mliruno::format::{Dialects, SsaCfg};
use mliruno::moremath::ThreadMulti;
use mliruno::pass::{P32, P64, PtrWidth, Aarch64ExtElim, X86ExtElim, Aarch64PostRa, Aarch64RegAlloc, CommonSubexpressionElimination, GlobalValueNumbering, Inline, InstCombine, LlvmToAarch64, LlvmToRiscv, LlvmToX86, Aarch64Sched, RiscvSched, IndVarSimplify, ConstraintElimination, ConstantCopyElim, DivByConstant, FloatConstantPool, PoolTarget, RematerializeConstants, StackColoring, LoopHoist, LoopRotate, LoopUnroll, LoopUnswitch, RangeCheckSplit, Reassociate, FunctionAttrs, JumpThreading, Mem2Reg, PassCx, PassManager, ScalarReplacementOfAggregates, RiscvFloatAbi, RiscvRegAlloc, TailCallElim, X86RegAlloc};
use mliruno::target::{Aarch64, ElfObject, ElfWriter, Module, ObjectBuilder, OsFile, Riscv, Target, X86_64};

/// 内联的被调者 op 数上限（只剩一处调用的内部函数不受限；`#[inline]` 放宽一倍、`#[inline(always)]` 不受限，见内联 pass）
const INLINE_LIMIT: usize = 150;

/// Linux 上 x18 可分配（[`Aarch64RegAlloc::use_x18`]）；验证完再打开
const USE_X18: bool = false;

/// 目标机
pub(crate) enum Machine {
    /// `x18`：x18 可分配（Linux；Darwin / Windows / Android 上是保留的平台寄存器）
    Aarch64 { x18: bool },
    /// x86-64（SysV）
    X86_64,
    /// `abi`：浮点调用约定（`lp64d` 等）；`ext`：启用的扩展
    Riscv64 { ext: RiscvExt, abi: RiscvFloatAbi },
    Riscv32 { ext: RiscvExt, abi: RiscvFloatAbi },
}

/// 与注册有关的 RISC-V 扩展（扩展启用 = 注册它的 op）
#[derive(Default)]
pub(crate) struct RiscvExt {
    c: bool,
    f: bool,
    d: bool,
    q: bool,
    zba: bool,
    zbb: bool,
    zbs: bool,
    zicond: bool,
    zfh: bool,
    zfa: bool,
}

impl RiscvExt {
    /// 目标描述里的特性加上 `-Ctarget-feature`（`+x` 打开、`-x` 关掉，后写的为准）
    fn new(sess: &Session) -> Self {
        let mut e = RiscvExt::default();
        let explicit = sess.opts.cg.target_feature.clone();
        for f in sess.target.features.split(',').chain(explicit.split(',')) {
            let (on, name) = match (f.strip_prefix('+'), f.strip_prefix('-')) {
                (Some(n), _) => (true, n),
                (_, Some(n)) => (false, n),
                _ => continue,
            };
            match name {
                "c" => e.c = on,
                "f" => e.f = on,
                "d" => e.d = on,
                "q" => e.q = on,
                "zba" => e.zba = on,
                "zbb" => e.zbb = on,
                "zbs" => e.zbs = on,
                "b" => {
                    e.zba = on;
                    e.zbb = on;
                    e.zbs = on;
                }
                "zicond" => e.zicond = on,
                "zfh" => e.zfh = on,
                "zfa" => e.zfa = on,
                _ => {}
            }
        }
        e
    }

    /// 硬件浮点：有 D 为 `Double`、只有 F 为 `Single`、都没有为 `Soft`
    fn fpu(&self) -> RiscvFloatAbi {
        match (self.f, self.d) {
            (_, true) => RiscvFloatAbi::Double,
            (true, false) => RiscvFloatAbi::Single,
            _ => RiscvFloatAbi::Soft,
        }
    }

    /// 按扩展注册的 riscv 方言
    fn dialect<X: Xlen>(&self) -> RiscvIsa<X> {
        let mut rv = RiscvIsa::<X>::default();
        if self.c {
            rv.register_c();
        }
        if self.zba {
            rv.register_zba();
        }
        if self.zbb {
            rv.register_zbb();
        }
        if self.zbs {
            rv.register_zbs();
        }
        if self.zicond {
            rv.register_zicond();
        }
        if self.zfh {
            rv.register_zfh();
        }
        if self.q {
            rv.register_q();
        }
        if self.zfa {
            rv.register_zfa();
            if self.zfh {
                rv.register_zfa_h();
            }
            if self.q {
                rv.register_zfa_q();
            }
        }
        rv
    }

    /// ELF 头的标志：压缩指令与浮点调用约定
    fn elf_flags(&self, abi: RiscvFloatAbi) -> u32 {
        let rvc = if self.c { Riscv::RVC } else { 0 };
        rvc | match abi {
            RiscvFloatAbi::Double => Riscv::FLOAT_ABI_DOUBLE,
            RiscvFloatAbi::Single => Riscv::FLOAT_ABI_SINGLE,
            RiscvFloatAbi::Soft => 0,
        }
    }
}

impl Machine {
    /// rustc 会话里的目标；没有选指令的架构报错
    /// 后端能否处理展开（`llvm.invoke` / `llvm.landingpad` / `llvm.resume` 的选指令，`.eh_frame` / `.gcc_except_table`）。
    /// 不能时前端不生成这些 op（同 `-Cpanic=abort`），catch_unwind 恒返回 0（SPEC 12.22）。
    /// aarch64 / x86-64 / riscv 已实现，验收前先由环境变量 `MLIRUNO_UNWIND=1` 打开（缺省关，产物逐字节不变）
    pub(crate) fn unwinds(&self) -> bool {
        std::env::var_os("MLIRUNO_UNWIND").is_some_and(|v| v == "1")
    }

    pub(crate) fn new(sess: &Session) -> Result<Self, String> {
        let abi = || match sess.target.llvm_abiname.desc() {
            "lp64d" | "ilp32d" => Ok(RiscvFloatAbi::Double),
            "lp64f" | "ilp32f" => Ok(RiscvFloatAbi::Single),
            "lp64" | "ilp32" | "" => Ok(RiscvFloatAbi::Soft),
            a => Err(format!("不支持 RISC-V 调用约定 `{a}`")),
        };
        Ok(match sess.target.arch {
            Arch::AArch64 => Machine::Aarch64 { x18: sess.target.os == rustc_target::spec::Os::Linux },
            Arch::X86_64 => Machine::X86_64,
            Arch::RiscV64 => Machine::Riscv64 { ext: RiscvExt::new(sess), abi: abi()? },
            Arch::RiscV32 => Machine::Riscv32 { ext: RiscvExt::new(sess), abi: abi()? },
            ref a => return Err(format!("目标架构 `{}` 还没有选指令（现有 riscv32、riscv64、aarch64、x86_64）", a.desc())),
        })
    }

    /// 读写 IR 用的方言：机器指令方言 + func，以及后端产出的 builtin、llvm。整个后端建一次、各 CGU 共用
    /// （x86 的方言要解析五千多个 op 的编码串，不能每个 CGU 都建）
    pub(crate) fn dialects(&self) -> Dialects {
        let mut d = Dialects::new();
        match self {
            Machine::Aarch64 { .. } => d.add(Aarch64Isa::default()),
            Machine::X86_64 => d.add(X86Isa::<Bits64>::default()),
            Machine::Riscv64 { ext, .. } => d.add(ext.dialect::<Rv64>()),
            Machine::Riscv32 { ext, .. } => d.add(ext.dialect::<Rv32>()),
        }
        d.add(FuncDialect::all());
        d.add(BuiltinDialect::all());
        d.add(LlvmDialect::all());
        d
    }

    /// llvm 方言 → 机器指令；指针宽度按目标实例化（RV32 为 [`P32`]，其余 [`P64`]）
    /// `optimize`：`-Copt-level` 不是 0；是 0 时走 [`Self::passes_debug`]
    fn passes(&self, optimize: bool) -> PassManager {
        match (self, optimize) {
            (Machine::Riscv32 { .. }, true) => self.passes_for::<P32>(),
            (Machine::Riscv32 { .. }, false) => self.passes_debug::<P32>(),
            (_, true) => self.passes_for::<P64>(),
            (_, false) => self.passes_debug::<P64>(),
        }
    }

    /// 浮点常量池（模块层，同 ConstantCopyElim 一组）：目标不能便宜生成的浮点常量放进每函数一个的池（同 LLVM 的 ConstantPool）
    fn pool(&self) -> Option<PoolTarget> {
        match self {
            Machine::Aarch64 { .. } => Some(PoolTarget::Aarch64),
            Machine::X86_64 => Some(PoolTarget::X86),
            Machine::Riscv64 { .. } | Machine::Riscv32 { .. } => None,
        }
    }

    /// `-Copt-level=0` 的短流水线（同 LLVM -O0 只跑 AlwaysInliner 与降级必需的）：dev 编译时间原来跑整条 release 流水线，
    /// 单 crate 比 LLVM 慢 sha2 27×、kern 19×、regex_lite 8.6×（统筹 2026-12-16，按 pass 计时：instcombine、mem2reg、
    /// constraint-elim、inline、gvn、loop-unroll 占大头）。
    /// 留：只内联 alwaysinline（`#[inline(always)]`、NEON 内建不展开就不对）；SROA / mem2reg / instcombine 各一次（与 release 开头
    /// 那一轮相同：栈上的聚合拆开、局部量进寄存器，后面的分配与选指令输入小得多，比整个留在栈上更快）；浮点常量池（选指令要它）；
    /// 选指令、扩展消除、寄存器分配、分配后处理。
    /// 不跑：常规内联、去虚化、函数属性、跳转穿透、switch 查表、GVN、尾调用、归纳变量、约束消除、循环展开 / 向量化 / unswitch /
    /// LICM / 旋转、重结合、SLP、除常量、CSE、常量重算、栈着色、调度——都是优化，选指令不依赖它们（lifetime 标记由选指令自己删，
    /// noalias.scope.decl 由 llvm_lower 的 prepare 删）
    fn passes_debug<P: PtrWidth>(&self) -> PassManager {
        let pm = PassManager::new().add(Inline::new().canonicalize(false).always_only(true)).add(ScalarReplacementOfAggregates::<P>::new()).add(Mem2Reg::new()).add(InstCombine::new());
        let pm = match self.pool() {
            Some(t) => pm.add(FloatConstantPool::new(t)),
            None => pm,
        };
        match self {
            Machine::Aarch64 { x18 } => pm.add(LlvmToAarch64::new()).add(Aarch64ExtElim::new()).add(Aarch64RegAlloc::new().unwind_tables(self.unwinds()).use_x18(USE_X18 && *x18)).add(Aarch64PostRa::new()),
            Machine::X86_64 => pm.add(LlvmToX86::new()).add(X86ExtElim::new()).add(X86RegAlloc::new().unwind_tables(self.unwinds())),
            Machine::Riscv64 { ext, abi } => pm.add(LlvmToRiscv::rv64_with(*abi).fpu(ext.fpu())).add(RiscvRegAlloc::<Rv64>::new().unwind_tables(self.unwinds())),
            Machine::Riscv32 { ext, abi } => pm.add(LlvmToRiscv::rv32_with(*abi).fpu(ext.fpu())).add(RiscvRegAlloc::<Rv32>::new().unwind_tables(self.unwinds())),
        }
    }

    fn passes_for<P: PtrWidth>(&self) -> PassManager {
        let pool = self.pool();
        let pm = PassManager::new().add(ScalarReplacementOfAggregates::<P>::new()).add(Mem2Reg::new()).add(InstCombine::new()).add(Inline::new().canonicalize(false).callee_limit(Some(INLINE_LIMIT))).add(ConstantCopyElim::new())
            // 第一轮内联把 always_inline 的小函数（NEON 内建、迭代器适配器）展进来之后先清一遍：被调者的栈槽（NEON 值按 i128
            // 拷贝的槽、Option 临时量）拆掉提升，第二轮按清理后的大小判（xxh3 的 accumulate_512_neon 200 → ~110 行、hex 的 next）
            .add(ScalarReplacementOfAggregates::<P>::new()).add(Mem2Reg::new()).add(InstCombine::new());
        // 清理之后再去虚化一次（验证中：MLIRUNO_EXP_DEVIRT）：第一轮内联展开的常量条件、只收常量与自身的块参数在清理里才折掉，
        // 之后被调者才是 addressof（xxh64 收尾的 get_unaligned_chunk 函数指针）
        let pm = if std::env::var_os("MLIRUNO_EXP_DEVIRT").is_some() { pm.add(ConstantCopyElim::new()) } else { pm };
        // ConstantCopyElim 去虚化出的直接调用（`&dyn FnMut` 闭包）再内联一轮
        let pm = pm.add(Inline::new().canonicalize(false).callee_limit(Some(INLINE_LIMIT)));
        // 内联之后推出模块内函数哪些指针参数不被捕获（同 LLVM FunctionAttrs）：只传给这些参数的栈对象，别的调用改不到，
        // GVN 才敢把 hex encode 里 String 的 len 留在寄存器里跨过 next 的调用
        let pm = pm.add(FunctionAttrs::new());
        // 前驱传进合流块的常量定下合流块末尾分支的去向时直接走过去（同 LLVM JumpThreading）：Option / Result 的 `?` 链合流后
        // 按判别值再判一次（hex::decode 每个字符）
        let pm = pm.add(JumpThreading::new()).add(InstCombine::new());
        let pm = match pool {
            Some(t) => pm.add(FloatConstantPool::new(t)),
            None => pm,
        };
        let pm = pm.add(mliruno::pass::SwitchToTable::new()).add(ScalarReplacementOfAggregates::<P>::new()).add(Mem2Reg::new()).add(InstCombine::new());
        // 试验中（MLIRUNO_EXP_CLOAD，默认关）：小 memcpy 变成读写以后，常量全局量常量偏移处的读折成常量（serde_json 写 `"` / `null`）
        let pm = if std::env::var_os("MLIRUNO_EXP_CLOAD").is_some() { pm.add(ConstantCopyElim::loads_only()) } else { pm };
        // 试验中（MLIRUNO_EXP_JT2）：SROA / mem2reg 把栈上的枚举拆成块参数以后再穿透一次（同 LLVM 跑两遍 JumpThreading）：
        // HashMap::entry 的 RustcEntry 合流后按判别值再分 Occupied / Vacant，前一次穿透时它还在栈上
        // 试验中（MLIRUNO_EXP_FA2）：再推一次指针参数不被捕获——前一次（内联之后）闭包环境还在栈上，参数存进去算捕获，
        // SROA 拆掉以后只剩读：hashbrown reserve_rehash 的 hasher 指针（kern::map 传 &map.hasher，map 因此算逃逸）
        let pm = if std::env::var_os("MLIRUNO_EXP_FA2").is_some() { pm.add(FunctionAttrs::new()) } else { pm };
        let pm = if std::env::var_os("MLIRUNO_EXP_JT2").is_some() { pm.add(JumpThreading::new()).add(InstCombine::new()) } else { pm };
        // 试验中（MLIRUNO_EXP_EARLYCSE，默认关）：两次 GVN 之前各合并一遍纯运算的重复（同 LLVM 前面反复跑的 EarlyCSE）。GVN 只管读与
        // 分支条件，条件传播按值认：同一个 `ptrtoint` 有两份拷贝时，前一次判空定下的结果传不到后一次（serde_json
        // BTreeMap::insert 的查找循环每圈多判一次空，重复要到最后的 cse 才清，那时分支已经没人折了）
        let early_cse = std::env::var_os("MLIRUNO_EXP_EARLYCSE").is_some();
        let pm = if early_cse { pm.add(CommonSubexpressionElimination::new()) } else { pm };
        let pm = pm.add(GlobalValueNumbering::<P>::new()).add(TailCallElim::new()).add(IndVarSimplify::new()).add(ConstraintElimination::new())
            // 消不掉的越界检查（for i in 0..len - 3 { d[i] * d[i + 3] }）：按检查成立的迭代分出不检查的主循环，向量化认得它
            .add(RangeCheckSplit::new())
            // 折掉的越界检查（恒真的 cond_br）先清掉、块合并，读合并（LoadCombine）才能把同块里逐字节的读合成宽读，
            // 再交给循环向量化（同 LLVM：ConstraintElimination 之后的 instcombine / simplifycfg 在循环向量化之前）
            .add(InstCombine::new())
            // 先只完全展开（同 LLVM 函数化简管线里 LoopFullUnrollPass 在循环向量化之前）：外层次数是常量的循环展开后，
            // 内层的步长 / 次数才成常量，接着 SROA 把只剩常量下标的栈数组拆掉（stride_load 的 for st in [1, 3, 7, 64]：
            // 原来向量化时步长还是变量，步长 1 的内层没向量化）
            // 拆数组的清理只对真展开过循环的函数跑（没展开的跳过，省编译时间；展开时每展开一个循环已跑过 instcombine）
            .add(LoopUnroll::new().full_only().then(Box::new(ScalarReplacementOfAggregates::<P>::new())).then(Box::new(Mem2Reg::new())).then(Box::new(InstCombine::new())));
        // 循环向量化（边界检查先消掉，再展开之前；同 LLVM）：按目标选向量宽度，riscv 不加
        let pm = match self {
            Machine::Aarch64 { .. } => pm.add(mliruno::pass::LoopVectorize::aarch64()),
            Machine::X86_64 => pm.add(mliruno::pass::LoopVectorize::x86()),
            _ => pm,
        };
        // 循环不变的分支提到循环前（同 LLVM SimpleLoopUnswitch 在 LICM 之前）：hashbrown get 的空表判断拆出去后，读种子成了必经、LICM 才提得出
        let pm = pm.add(LoopUnroll::new()).add(InstCombine::new()).add(ScalarReplacementOfAggregates::<P>::new()).add(Mem2Reg::new()).add(InstCombine::new());
        // 循环优化之后重排结合运算（同 LLVM Reassociate；sha1 每轮 rotl(a) 靠后加，a 的依赖链短一次加）
        let pm = pm.add(Reassociate::new()).add(InstCombine::new());
        let pm = pm.add(LoopUnswitch::new()).add(LoopHoist::<P>::new());
        let pm = if early_cse { pm.add(CommonSubexpressionElimination::new()) } else { pm };
        let pm = pm.add(GlobalValueNumbering::<P>::new());
        // 基本块内 SLP（展开、SROA、GVN 之后：同一行的地址已合并成同一个基址；同 LLVM 在循环 pass 之后）
        let pm = match self {
            Machine::Aarch64 { .. } => pm.add(mliruno::pass::SlpVectorize::aarch64()),
            Machine::X86_64 => pm.add(mliruno::pass::SlpVectorize::x86()),
            _ => pm,
        };
        // SLP 拼出的向量（insertelement 链）操作数是循环不变量时提出循环（同 LLVM：SLP 之后还有 LICM）——matmul4 的 a 在
        // 初始化循环完全展开后成了 16 个标量，SLP 每圈逐道拼 a 的行；提出去后只拼一次
        let pm = pm.add(LoopHoist::<P>::new());
        // 循环转成先判断一次、回边上判断（同 LLVM LoopRotate：每圈少一次跳转）。放在循环 pass（向量化、展开、LICM）之后，
        // 它们认的都是"头里判断"的形状；入口那次判断多半是常量，随后的 instcombine 折掉
        // 转完再提一次：回边上判断的循环里，判断所在的块每次进循环都一定执行，那里的读地址证不出一定能访问也能提
        // （sort 分区循环每圈重读的 pivot、bidirectional_merge 每圈重读的上界；同 LLVM 在 LoopRotate 之后跑 LICM）
        let pm = pm.add(LoopRotate::new()).add(InstCombine::new()).add(LoopHoist::<P>::new());
        // 旋转给头里算出、体里用到的值添块参数，同一个计数又成了几个参数（i、i + 1、i + d）：再合并一次
        let pm = pm.add(IndVarSimplify::new().merge_only());
        // 循环外对归纳变量旧值的用处改用新值（LSR 的一小块，放在最后一次 instcombine 之后：它会把 gep(gep p[8])[-8] 折回 p）
        let pm = pm.add(DivByConstant::new()).add(CommonSubexpressionElimination::new()).add(LoopRotate::new().exit_uses_only()).add(RematerializeConstants::new()).add(StackColoring::<P>::new());
        match self {
            Machine::Aarch64 { x18 } => pm.add(LlvmToAarch64::new()).add(Aarch64ExtElim::new()).add(CommonSubexpressionElimination::new()).add(LoopHoist::<P>::new()).add(Aarch64Sched::new()).add(Aarch64RegAlloc::new().unwind_tables(self.unwinds()).use_x18(USE_X18 && *x18)).add(Aarch64PostRa::new()),
            Machine::X86_64 => pm.add(LlvmToX86::new()).add(X86ExtElim::new()).add(CommonSubexpressionElimination::new()).add(LoopHoist::<P>::new()).add(X86RegAlloc::new().unwind_tables(self.unwinds())),
            Machine::Riscv64 { ext, abi } => pm.add(LlvmToRiscv::rv64_with(*abi).fpu(ext.fpu())).add(RiscvSched::new()).add(RiscvRegAlloc::<Rv64>::new().unwind_tables(self.unwinds())),
            Machine::Riscv32 { ext, abi } => pm.add(LlvmToRiscv::rv32_with(*abi).fpu(ext.fpu())).add(RiscvSched::new()).add(RiscvRegAlloc::<Rv32>::new().unwind_tables(self.unwinds())),
        }
    }

    /// 按架构写 ELF 的写出器
    fn writer(&self) -> ElfWriter {
        match self {
            Machine::Aarch64 { .. } => ElfWriter::new(Aarch64::new().into()),
            Machine::X86_64 => ElfWriter::new(X86_64.into()),
            Machine::Riscv64 { ext, abi } => ElfWriter::new(Riscv::rv64(ext.elf_flags(*abi)).into()),
            Machine::Riscv32 { ext, abi } => ElfWriter::new(Riscv::rv32(ext.elf_flags(*abi)).into()),
        }
    }

    /// 跑管线。查错用：环境变量 `MLIRUNO_DUMP_DIR=<目录>` 设了时逐个 pass 跑，每个 pass 之后把模块写成
    /// `<目录>/<CGU>.<序号>-<pass 名>.mlir`（序号从 00 起；`00-input` 是进管线前）；另设 `MLIRUNO_DUMP_FILTER=<子串>`
    /// 时只写含这个子串（如函数名）的模块；`MLIRUNO_DUMP_PASSES=<序号,..>` 时只写这几步（大模块逐步全打很慢）。`MLIRUNO_SKIP_PASS=<a,b,..>` 跳过这些 pass（二分查错用）：一项是 pass 名
    /// （`llvm-sroa`，跳过它的每一次）或带序号的 `<序号>-<pass 名>`（`19-llvm-sroa`，序号同 dump 的文件名，只跳这一次）。
    /// 都没设时整条管线一起跑（按函数的 pass 成组并行）
    fn run_passes(&self, dialects: &Dialects, ctx: &Context, ssa: &mut SsaCfg<'_>, path: &Path, exec: &ThreadMulti, optimize: bool) -> Result<(), mliruno::pass::PassError> {
        let cx = PassCx::new(ctx, dialects);
        let dir = std::env::var_os("MLIRUNO_DUMP_DIR").map(std::path::PathBuf::from);
        let skip: Vec<String> = std::env::var("MLIRUNO_SKIP_PASS").map(|s| s.split(',').map(|x| String::from(x.trim())).filter(|x| !x.is_empty()).collect()).unwrap_or_default();
        if dir.is_none() && skip.is_empty() {
            return self.passes(optimize).run(cx, ssa, exec);
        }
        let filter = std::env::var("MLIRUNO_DUMP_FILTER").ok();
        let only: Option<Vec<usize>> = std::env::var("MLIRUNO_DUMP_PASSES").ok().map(|s| s.split(',').filter_map(|x| x.trim().parse().ok()).collect());
        let cgu = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        if let Some(d) = &dir {
            let _ = std::fs::create_dir_all(d);
        }
        let dump = |ssa: &SsaCfg<'_>, n: usize, name: &str| {
            let Some(d) = &dir else { return };
            if only.as_ref().is_some_and(|o| !o.contains(&n)) {
                return;
            }
            // 先按符号过滤再打印（大模块整个打印很慢，过滤不中时不必打）
            if filter.as_deref().is_some_and(|f| !mentions(ssa, f)) {
                return;
            }
            let text = dialects.print(ctx, ssa, false, exec);
            let _ = std::fs::write(d.join(format!("{cgu}.{n:02}-{name}.mlir")), text);
        };
        dump(ssa, 0, "input");
        for (i, (name, pm)) in self.passes(optimize).split().into_iter().enumerate() {
            let numbered = format!("{:02}-{name}", i + 1);
            if skip.iter().any(|x| *x == name || *x == numbered) {
                continue;
            }
            let r = pm.run(cx, ssa, exec);
            dump(ssa, i + 1, &name);
            r?;
        }
        Ok(())
    }

    /// 一个 CGU 直接建好的模块（R39，不再经文本）下降后写成 ELF 目标文件 `path`（`ElfObject` + `OsFile`）
    /// `own_sections`：每个函数、每个全局量各自成节（rustc 的 `function_sections`），链接时 `--gc-sections` 才删得掉没用到的；
    /// `optimize`：`-Copt-level` 不是 0（是 0 时走短流水线，见 [`Self::passes_debug`]）
    /// `dialects`：[`Self::dialects`]，整个后端共用一份
    pub(crate) fn object(&self, dialects: &Dialects, m: ModuleIr<'_>, path: &Path, exec: &ThreadMulti, own_sections: bool, optimize: bool) -> Result<(), String> {
        let ModuleIr { mut ctx, mut ssa, module, .. } = m;
        // 建模块时 op 没记注册编号（宿主 `create` 的）：按本目标的方言表登记 trait、补上编号，pass 才查得到 trait
        dialects.declare_traits(&mut ctx);
        dialects.stamp_kinds(&mut ssa, module);
        self.run_passes(dialects, &ctx, &mut ssa, path, exec, optimize).map_err(|e| {
            // 出错那一刻的 IR（各 pass 已做到的地方）写到目标文件旁的 `.failed.mlir`，查错时静态读
            let failed = path.with_extension("failed.mlir");
            let dumped = match std::fs::write(&failed, dialects.print(&ctx, &ssa, false, exec)) {
                Ok(()) => format!("；出错时的 IR 已写到 {}", failed.display()),
                Err(_) => String::new(),
            };
            // 出错的 op 所在的函数（沿父 op 找带 `sym_name` 的）
            let mut at = e.op();
            while let Some(o) = at {
                if let Some(mliruno::context::Attribute::Str { lit, .. }) = ssa.op(o).data().prop_or_attr(ssa.interners(), "sym_name") {
                    return format!("{e}（在函数 `{lit}` 里{dumped}）");
                }
                at = ssa.op(o).parent_op();
            }
            format!("{e}（{}）", dumped.trim_start_matches('；'))
        })?;
        // 函数与全局量在顶层的 `builtin.module` 里
        let top = ssa.top();
        let module = ssa.block(top).ops().find(|&o| ssa.op(o).name() == "builtin.module").ok_or("IR 里没有 builtin.module")?;
        let body = *ssa.op(module).regions().first().and_then(|&r| ssa.region(r).blocks().first()).ok_or("builtin.module 没有函数体")?;
        // 试验中：MLIRUNO_EXP_LOOPALIGN=16 / 32 / 64（字节）最内层环头用 nop 对齐（同 LLVM prefLoopAlignment）；不设不对齐
        let loop_align = std::env::var("MLIRUNO_EXP_LOOPALIGN").ok().and_then(|v| v.parse::<u64>().ok()).filter(|n| n.is_power_of_two()).unwrap_or(0);
        let builder = ObjectBuilder::new().function_sections(own_sections).loop_align(loop_align);
        let target = ElfObject::new(self.writer(), &builder, Module::new(dialects, &ctx, &ssa, body));
        let mut out = OsFile::create(path).map_err(|e| format!("写 {} 失败: {e}", path.display()))?;
        target.emit(&mut out, exec).map_err(|e| e.to_string())
    }
}

/// 模块里有符号（函数名、符号引用、字符串属性）含子串 `f`：`MLIRUNO_DUMP_FILTER` 用，打印前判断
fn mentions(ssa: &SsaCfg<'_>, f: &str) -> bool {
    use mliruno::context::Attribute;
    fn hit(a: &Attribute<'_>, f: &str) -> bool {
        match a {
            Attribute::SymbolRef(p) => p.iter().any(|s| s.contains(f)),
            Attribute::Str { lit, .. } => lit.contains(f),
            Attribute::Array(xs) => xs.iter().any(|x| hit(x, f)),
            Attribute::Dict(ds) => ds.iter().any(|d| d.value.as_ref().is_some_and(|v| hit(v, f))),
            _ => false,
        }
    }
    ssa.block(ssa.top()).ops().any(|top| {
        ssa.op(top).preorder().any(|o| {
            let d = ssa.op(o).data();
            d.props().iter().chain(d.attrs()).any(|a| a.value.as_ref().is_some_and(|v| hit(v, f)))
        })
    })
}
