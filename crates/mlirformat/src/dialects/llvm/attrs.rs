//! llvm 方言的属性；参数、写法，取值的名字、数值与次序同上游 ODS。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, Context, Ty};

use crate::{ApInt, Cursor, Location, ParseError, Printer, Shaped, mlir};

/// 上游 `CConv`：`#llvm.cconv<ccc>`
#[mlir::attr(
    "llvm.cconv",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum CConv {
    ccc,
    fastcc = 8,
    coldcc,
    cc_10,
    cc_11,
    anyregcc = 13,
    preserve_mostcc,
    preserve_allcc,
    swiftcc,
    cxx_fast_tlscc,
    tailcc,
    cfguard_checkcc,
    swifttailcc,
    x86_stdcallcc = 64,
    x86_fastcallcc,
    arm_apcscc,
    arm_aapcscc,
    arm_aapcs_vfpcc,
    msp430_intrcc,
    x86_thiscallcc,
    ptx_kernelcc,
    ptx_devicecc,
    spir_funccc = 75,
    spir_kernelcc,
    intel_ocl_bicc,
    x86_64_sysvcc,
    win64cc,
    x86_vectorcallcc,
    hhvmcc,
    hhvm_ccc,
    x86_intrcc,
    avr_intrcc,
    avr_builtincc = 86,
    amdgpu_vscc,
    amdgpu_gscc,
    amdgpu_cscc = 90,
    amdgpu_kernelcc,
    x86_regcallcc,
    amdgpu_hscc,
    msp430_builtincc,
    amdgpu_lscc,
    amdgpu_escc,
    aarch64_vectorcallcc,
    aarch64_sve_vectorcallcc,
    wasm_emscripten_invokecc,
    amdgpu_gfxcc,
    m68k_intrcc,
}

/// 上游 `FramePointerKind`：`#llvm.framePointerKind<none>`
#[mlir::attr(
    "llvm.framePointerKind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum FramePointerKind {
    none,
    #[case = "non-leaf"]
    non_leaf,
    all,
    reserved,
    #[case = "non-leaf-no-reserve"]
    non_leaf_no_reserve,
}

/// 上游 `TailCallKind`：`#llvm.tailcallkind<none>`
#[mlir::attr(
    "llvm.tailcallkind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TailCallKind {
    none,
    notail = 3,
    musttail = 2,
    tail = 1,
}

/// 上游 `UWTableKind`：`#llvm.uwtableKind<none>`
#[mlir::attr(
    "llvm.uwtableKind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum UWTableKind {
    none,
    sync,
    #[case = "async"]
    async_,
}

/// 上游 `FastmathFlags`：`#llvm.fastmath<nnan>`
#[mlir::attr(
    "llvm.fastmath",
    format = "`<` $value `>`",
    bits = ", "
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum FastmathFlags {
    none = 0,
    nnan = 1,
    ninf = 2,
    nsz = 4,
    arcp = 8,
    contract = 16,
    afn = 32,
    reassoc = 64,
    fast = 127,
}

/// 上游 `IntegerOverflowFlags`：`#llvm.overflow<nsw>`
#[mlir::attr(
    "llvm.overflow",
    format = "`<` $value `>`",
    bits = ", "
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum IntegerOverflowFlags {
    none = 0,
    nsw = 1,
    nuw = 2,
}

/// 函数对各类内存的访问
#[mlir::attr(
    "llvm.memory_effects",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct MemoryEffects {
    pub other: ModRefInfo,
    pub argMem: ModRefInfo,
    pub inaccessibleMem: ModRefInfo,
    pub errnoMem: ModRefInfo,
    pub targetMem0: ModRefInfo,
    pub targetMem1: ModRefInfo,
}

/// 读、写
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum ModRefInfo {
    none,
    read,
    write,
    readwrite,
}

/// 函数的执行次数，与它的来历
#[mlir::attr(
    "llvm.function_entry_count",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct FunctionEntryCount {
    pub entry_count: u64,
    #[param(default)]
    pub count_type: ProfileCountType,
    #[param(default)]
    pub imports: Vec<u64>,
}

/// 执行次数的来历
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum ProfileCountType {
    real,
    synthetic,
}

/// 可伸缩向量的 `vscale` 的范围
#[mlir::attr(
    "llvm.vscale_range",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct VScaleRange {
    pub minRange: Attr,
    pub maxRange: Attr,
}

/// 目标特性
#[mlir::attr(
    "llvm.target_features",
    format = "`<` `[` ($features^)? `]` `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct TargetFeatures {
    /// `+sse`、`-avx` ..
    pub features: Vec<String>,
}

/// 非规格化数的处理
#[mlir::attr(
    "llvm.denormal_fpenv",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct DenormalFPEnv {
    pub default_output_mode: DenormalModeKind,
    pub default_input_mode: DenormalModeKind,
    pub float_output_mode: DenormalModeKind,
    pub float_input_mode: DenormalModeKind,
}

/// 非规格化数怎么处理
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum DenormalModeKind {
    ieee,
    preservesign,
    positivezero,
    dynamic,
    invalid = -1,
}

/// OpenCL 的 `vec_type_hint`
#[mlir::attr(
    "llvm.vec_type_hint",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct VecTypeHint {
    pub hint: Ty,
    #[param(default)]
    pub is_signed: bool,
}

/// 指针可解引用的字节数
#[mlir::attr(
    "llvm.dereferenceable",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct Dereferenceable {
    pub bytes: u64,
    #[param(default)]
    pub mayBeNull: bool,
}

/// 块标签的编号
#[mlir::attr(
    "llvm.blocktag",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct BlockTagAttr {
    pub id: u32,
}

/// 块的地址：函数与其中的块标签
#[mlir::attr(
    "llvm.blockaddress",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct BlockAddressAttr {
    pub function: Attr,
    pub tag: BlockTagAttr,
}

/// 别名分析的作用域
#[mlir::attr(
    "llvm.alias_scope",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct AliasScope {
    pub id: Attr,
    pub domain: AliasScopeDomain,
    pub description: Option<String>,
}

/// 别名分析作用域所属的域
#[mlir::attr(
    "llvm.alias_scope_domain",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct AliasScopeDomain {
    pub id: Attr,
    pub description: Option<String>,
}

/// 访存组，循环标注的 `parallelAccesses` 引用它
#[mlir::attr(
    "llvm.access_group",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct AccessGroup {
    pub id: Attr,
}

/// 整数的取值范围 `[lower, upper)`：`#llvm.constant_range<i32, 0, 32>`
#[mlir::attr(
    "llvm.constant_range",
    format = custom
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct ConstantRange {
    /// 两端的类型
    pub ty: Ty,
    pub lower: ApInt,
    pub upper: ApInt,
}

impl ConstantRange {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let ty = p.ty()?;
        let Some((w, _)) = Shaped::int_width_of(ty, p.ctx()) else { return p.err("expected integer type") };
        let mut bound = || -> Result<ApInt, ParseError> {
            p.expect(",")?;
            p.ws();
            let neg = p.eat("-");
            let v: i128 = p.number()?;
            Ok(ApInt::new(w, if neg { -v } else { v }))
        };
        let x = Self { ty, lower: bound()?, upper: bound()? };
        p.expect(">")?;
        Ok(x)
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{}, {}, {}>", Printer::type_text(ctx, self.ty), self.lower.signed(), self.upper.signed()));
    }
}

impl Default for ConstantRange {
    fn default() -> Self {
        Self { ty: Ty::I1, lower: ApInt::zero(1), upper: ApInt::zero(1) }
    }
}

/// 循环标注（`llvm.loop` 元数据）
#[mlir::attr(
    "llvm.loop_annotation",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopAnnotation {
    pub disableNonforced: Option<bool>,
    pub vectorize: Option<LoopVectorize>,
    pub interleave: Option<LoopInterleave>,
    pub unroll: Option<LoopUnroll>,
    pub unrollAndJam: Option<LoopUnrollAndJam>,
    pub licm: Option<LoopLICM>,
    pub distribute: Option<LoopDistribute>,
    pub pipeline: Option<LoopPipeline>,
    pub peeled: Option<LoopPeeled>,
    pub unswitch: Option<LoopUnswitch>,
    pub mustProgress: Option<bool>,
    pub isVectorized: Option<bool>,
    pub startLoc: Option<Location>,
    pub endLoc: Option<Location>,
    #[param(default)]
    pub parallelAccesses: Vec<AccessGroup>,
}

/// 循环向量化
#[mlir::attr(
    "llvm.loop_vectorize",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopVectorize {
    pub disable: Option<bool>,
    pub predicateEnable: Option<bool>,
    pub scalableEnable: Option<bool>,
    pub width: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupVectorized: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupEpilogue: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupAll: Option<Attr>,
}

/// 循环交错
#[mlir::attr(
    "llvm.loop_interleave",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopInterleave {
    pub count: Attr,
}

/// 循环展开
#[mlir::attr(
    "llvm.loop_unroll",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopUnroll {
    pub disable: Option<bool>,
    pub count: Option<Attr>,
    pub runtimeDisable: Option<bool>,
    pub full: Option<bool>,
    #[param(of = LoopAnnotation)]
    pub followupUnrolled: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupRemainder: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupAll: Option<Attr>,
}

/// 外层循环展开后合并内层
#[mlir::attr(
    "llvm.loop_unroll_and_jam",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopUnrollAndJam {
    pub disable: Option<bool>,
    pub count: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupOuter: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupInner: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupRemainderOuter: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupRemainderInner: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupAll: Option<Attr>,
}

/// 循环不变量外提
#[mlir::attr(
    "llvm.loop_licm",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopLICM {
    pub disable: Option<bool>,
    pub versioningDisable: Option<bool>,
}

/// 循环拆分
#[mlir::attr(
    "llvm.loop_distribute",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopDistribute {
    pub disable: Option<bool>,
    #[param(of = LoopAnnotation)]
    pub followupCoincident: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupSequential: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupFallback: Option<Attr>,
    #[param(of = LoopAnnotation)]
    pub followupAll: Option<Attr>,
}

/// 循环流水
#[mlir::attr(
    "llvm.loop_pipeline",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopPipeline {
    pub disable: Option<bool>,
    pub initiationinterval: Option<Attr>,
}

/// 循环剥离
#[mlir::attr(
    "llvm.loop_peeled",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopPeeled {
    pub count: Option<Attr>,
}

/// 条件外提
#[mlir::attr(
    "llvm.loop_unswitch",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopUnswitch {
    pub partialDisable: Option<bool>,
}

/// 源文件：`#llvm.di_file<"a.c" in "/tmp">`
#[mlir::attr(
    "llvm.di_file",
    format = "`<` $name `in` $directory `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct DIFile {
    pub name: String,
    pub directory: String,
}

/// 局部变量
#[mlir::attr(
    "llvm.di_local_variable",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct DILocalVariable {
    pub scope: Attr,
    pub name: Option<String>,
    pub file: Option<DIFile>,
    #[param(default)]
    pub line: u32,
    #[param(default)]
    pub arg: u32,
    #[param(default)]
    pub alignInBits: u32,
    #[name = "type"]
    pub ty: Option<Attr>,
    #[param(default, word)]
    pub flags: DIFlags,
}

/// 调试信息条目的标志；只作参数，不单独写成属性
#[mlir::attr(
    "llvm.di_flags",
    format = "$value",
    bits = "|"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DIFlags {
    Zero = 0,
    Bit0 = 1,
    Bit1 = 2,
    Private = 1,
    Protected = 2,
    Public = 3,
    FwdDecl = 4,
    AppleBlock = 8,
    ReservedBit4 = 16,
    Virtual = 32,
    Artificial = 64,
    Explicit = 128,
    Prototyped = 256,
    ObjcClassComplete = 512,
    ObjectPointer = 1024,
    Vector = 2048,
    StaticMember = 4096,
    LValueReference = 8192,
    RValueReference = 16384,
    ExportSymbols = 32768,
    SingleInheritance = 65536,
    MultipleInheritance = 65536,
    VirtualInheritance = 65536,
    IntroducedVirtual = 262144,
    BitField = 524288,
    NoReturn = 1048576,
    TypePassByValue = 4194304,
    TypePassByReference = 8388608,
    EnumClass = 16777216,
    Thunk = 33554432,
    NonTrivial = 67108864,
    BigEndian = 134217728,
    LittleEndian = 268435456,
    AllCallsDescribed = 536870912,
}

/// 标号
#[mlir::attr(
    "llvm.di_label",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct DILabel {
    pub scope: Attr,
    pub name: Option<String>,
    pub file: Option<DIFile>,
    #[param(default)]
    pub line: u32,
}

/// DWARF 表达式：`#llvm.di_expression<[DW_OP_plus_uconst(8), DW_OP_deref]>`
#[mlir::attr(
    "llvm.di_expression",
    format = custom
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct DIExpression {
    pub operations: Vec<String>,
}

impl DIExpression {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let mut operations = Vec::new();
        if p.eat("[") {
            loop {
                let mut op = String::from(p.ident()?);
                if p.eat("(") {
                    let mut args = Vec::new();
                    loop {
                        p.ws();
                        args.push(if p.peek().is_some_and(|c| c.is_ascii_digit()) { format!("{}", p.number::<u64>()?) } else { String::from(p.ident()?) });
                        if !p.eat(",") {
                            break;
                        }
                    }
                    p.expect(")")?;
                    op.push_str(&format!("({})", args.join(", ")));
                }
                operations.push(op);
                if !p.eat(",") {
                    break;
                }
            }
            p.expect("]")?;
        }
        p.expect(">")?;
        Ok(Self { operations })
    }

    fn print(&self, _: &Context, out: &mut String) {
        if self.operations.is_empty() {
            out.push_str("<>");
        } else {
            out.push_str(&format!("<[{}]>", self.operations.join(", ")));
        }
    }
}

/// 模块标志合并时的行为（上游 `ModFlagBehavior`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum ModFlagBehavior {
    error = 1,
    warning,
    require,
    #[case = "override"]
    override_,
    append,
    append_unique,
    max,
    min,
}

/// 一项模块标志：`#llvm.mlir.module_flag<max, "PIE Level", 2 : i32>`
#[mlir::attr(
    "llvm.mlir.module_flag",
    format = "`<` $behavior `,` $key `,` $value `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModuleFlag {
    pub behavior: ModFlagBehavior,
    pub key: String,
    pub value: Attr,
}

/// `#llvm.zero`：全零的值
#[mlir::attr("llvm.zero")]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ZeroAttr;
