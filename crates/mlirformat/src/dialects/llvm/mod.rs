//! llvm 方言（自旧 mliruno 搬入，op 由 `#[mlir::op]` 生成，个别 op 手写 IRParse / IRPrint）。注册哪些 op 由使用者负责。
//!
//! 别名规则：`genMnemonicAlias` 的那批 `#llvm.*` 属性按助记符取别名。

#[allow(unused_imports)]
use mlircontext::{Attr, BlockId, Context, RegionId, StaticSingleAssignment, Sym, Ty, ValueId};

#[allow(unused_imports)]
use crate::ir::Args;
#[allow(unused_imports)]
use crate::{Cursor, IRParse, IRPrint, mlir, ParseError, Printer};

mod attrs;
pub use attrs::{AccessGroup, AliasScope, AliasScopeDomain, BlockAddressAttr, BlockTagAttr, CConv, ConstantRange, DIExpression, DIFile, DIFlags, DILabel, DILocalVariable, DenormalFPEnv, DenormalModeKind, Dereferenceable, FastmathFlags, FramePointerKind, FunctionEntryCount, IntegerOverflowFlags, LoopAnnotation, LoopDistribute, LoopInterleave, LoopLICM, LoopPeeled, LoopPipeline, LoopUnroll, LoopUnrollAndJam, LoopUnswitch, LoopVectorize, MMRATag, MemoryEffects, ModFlagBehavior, ModRefInfo, ModuleFlag, PoisonAttr, ProfileCountType, TailCallKind, TargetFeatures, UWTableKind, UndefAttr, VScaleRange, VecTypeHint, ZeroAttr};
mod types;
pub use types::{LlvmArray, LlvmByte, LlvmFunc, LlvmLabel, LlvmMetadata, LlvmPpcFp128, LlvmPtr, LlvmStruct, LlvmTarget, LlvmVoid, LlvmX86Amx};
use crate::Linkage;

#[mlir::dialect(
    "llvm",
    aliases = [
        ("#llvm.loop_vectorize<", "loop_vectorize"),
        ("#llvm.loop_interleave<", "loop_interleave"),
        ("#llvm.loop_unroll<", "loop_unroll"),
        ("#llvm.loop_unroll_and_jam<", "loop_unroll_and_jam"),
        ("#llvm.loop_licm<", "loop_licm"),
        ("#llvm.loop_distribute<", "loop_distribute"),
        ("#llvm.loop_pipeline<", "loop_pipeline"),
        ("#llvm.loop_peeled<", "loop_peeled"),
        ("#llvm.loop_unswitch<", "loop_unswitch"),
        ("#llvm.loop_annotation<", "loop_annotation"),
        ("#llvm.di_null_type", "di_null_type"),
        ("#llvm.di_basic_type<", "di_basic_type"),
        ("#llvm.di_compile_unit<", "di_compile_unit"),
        ("#llvm.di_composite_type<", "di_composite_type"),
        ("#llvm.di_derived_type<", "di_derived_type"),
        ("#llvm.di_file<", "di_file"),
        ("#llvm.di_global_variable_expression<", "di_global_variable_expression"),
        ("#llvm.di_global_variable<", "di_global_variable"),
        ("#llvm.di_lexical_block<", "di_lexical_block"),
        ("#llvm.di_lexical_block_file<", "di_lexical_block_file"),
        ("#llvm.di_local_variable<", "di_local_variable"),
        ("#llvm.di_subprogram<", "di_subprogram"),
        ("#llvm.di_module<", "di_module"),
        ("#llvm.di_namespace<", "di_namespace"),
        ("#llvm.di_imported_entity<", "di_imported_entity"),
        ("#llvm.di_common_block<", "di_common_block"),
        ("#llvm.di_subroutine_type<", "di_subroutine_type"),
        ("#llvm.di_label<", "di_label"),
        ("#llvm.di_string_type<", "di_string_type"),
        ("#llvm.alias_scope_domain<", "alias_scope_domain"),
        ("#llvm.alias_scope<", "alias_scope"),
        ("#llvm.access_group<", "access_group"),
        ("#llvm.tbaa_root<", "tbaa_root"),
        ("#llvm.tbaa_type_desc<", "tbaa_type_desc"),
        ("#llvm.tbaa_tag<", "tbaa_tag"),
        ("#llvm.mmra_tag<", "mmra_tag"),
        ("#llvm.tbaa_root", "tbaa_root")
    ],
    types(
        LlvmArray,
        LlvmByte,
        LlvmFunc,
        LlvmLabel,
        LlvmMetadata,
        LlvmPpcFp128,
        LlvmPtr,
        LlvmStruct,
        LlvmTarget,
        LlvmVoid,
        LlvmX86Amx
    ),
    attrs(
        AccessGroup,
        AliasScope,
        AliasScopeDomain,
        BlockAddressAttr,
        BlockTagAttr,
        CConv,
        ConstantRange,
        DIExpression,
        DIFile,
        DILabel,
        DILocalVariable,
        DenormalFPEnv,
        Dereferenceable,
        FastmathFlags,
        FramePointerKind,
        FunctionEntryCount,
        IntegerOverflowFlags,
        Linkage,
        LoopAnnotation,
        LoopDistribute,
        LoopInterleave,
        LoopLICM,
        LoopPeeled,
        LoopPipeline,
        LoopUnroll,
        LoopUnrollAndJam,
        LoopUnswitch,
        LoopVectorize,
        MMRATag,
        MemoryEffects,
        ModuleFlag,
        PoisonAttr,
        TailCallKind,
        TargetFeatures,
        UWTableKind,
        UndefAttr,
        VScaleRange,
        VecTypeHint,
        ZeroAttr,
    )
)]
pub struct LlvmDialect;

impl LlvmDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Llvm)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<AddOp>();
        d.register_op::<AllocaOp>();
        d.register_op::<CallOp>();
        d.register_op::<CallIntrinsicOp>();
        d.register_op::<AtomicCmpXchgOp>();
        d.register_op::<ExtractValueOp>();
        d.register_op::<FCmpOp>();
        d.register_op::<LLVMFuncOp>();
        d.register_op::<GEPOp>();
        d.register_op::<ICmpOp>();
        d.register_op::<IndirectBrOp>();
        d.register_op::<InsertValueOp>();
        d.register_op::<AssumeOp>();
        d.register_op::<DbgDeclareOp>();
        d.register_op::<DbgValueOp>();
        d.register_op::<UBSanTrap>();
        d.register_op::<InvokeOp>();
        d.register_op::<LandingpadOp>();
        d.register_op::<AliasOp>();
        d.register_op::<IFuncOp>();
        d.register_op::<MulOp>();
        d.register_op::<ShlOp>();
        d.register_op::<ShuffleVectorOp>();
        d.register_op::<SubOp>();
        d.register_op::<SwitchOp>();
        d.register_op::<TruncOp>();
        d.register_op::<AddrSpaceCastOp>();
        d.register_op::<AndOp>();
        d.register_op::<AShrOp>();
        d.register_op::<AtomicRMWOp>();
        d.register_op::<BitcastOp>();
        d.register_op::<BlockAddressOp>();
        d.register_op::<BlockTagOp>();
        d.register_op::<BrOp>();
        d.register_op::<ComdatOp>();
        d.register_op::<ComdatSelectorOp>();
        d.register_op::<CondBrOp>();
        d.register_op::<DSOLocalEquivalentOp>();
        d.register_op::<ExtractElementOp>();
        d.register_op::<FAddOp>();
        d.register_op::<FDivOp>();
        d.register_op::<FenceOp>();
        d.register_op::<FMulOp>();
        d.register_op::<FNegOp>();
        d.register_op::<FPExtOp>();
        d.register_op::<FPToSIOp>();
        d.register_op::<FPToUIOp>();
        d.register_op::<FPTruncOp>();
        d.register_op::<FreezeOp>();
        d.register_op::<FRemOp>();
        d.register_op::<FSubOp>();
        d.register_op::<InlineAsmOp>();
        d.register_op::<InsertElementOp>();
        d.register_op::<AbsOp>();
        d.register_op::<ACosOp>();
        d.register_op::<Annotation>();
        d.register_op::<ArithmeticFenceOp>();
        d.register_op::<ASinOp>();
        d.register_op::<ATanOp>();
        d.register_op::<ATan2Op>();
        d.register_op::<BitReverseOp>();
        d.register_op::<ByteSwapOp>();
        d.register_op::<FCeilOp>();
        d.register_op::<CopySignOp>();
        d.register_op::<CoroAlignOp>();
        d.register_op::<CoroBeginOp>();
        d.register_op::<CoroEndOp>();
        d.register_op::<CoroFreeOp>();
        d.register_op::<CoroIdOp>();
        d.register_op::<CoroPromiseOp>();
        d.register_op::<CoroResumeOp>();
        d.register_op::<CoroSaveOp>();
        d.register_op::<CoroSizeOp>();
        d.register_op::<CoroSuspendOp>();
        d.register_op::<CosOp>();
        d.register_op::<CoshOp>();
        d.register_op::<CountLeadingZerosOp>();
        d.register_op::<CtPopOp>();
        d.register_op::<CountTrailingZerosOp>();
        d.register_op::<DbgLabelOp>();
        d.register_op::<DebugTrap>();
        d.register_op::<EhTypeidForOp>();
        d.register_op::<ExpOp>();
        d.register_op::<Exp10Op>();
        d.register_op::<Exp2Op>();
        d.register_op::<ExpectOp>();
        d.register_op::<ExpectWithProbabilityOp>();
        d.register_op::<ConstrainedFAddIntr>();
        d.register_op::<ConstrainedFDivIntr>();
        d.register_op::<ConstrainedFMAIntr>();
        d.register_op::<ConstrainedFMulIntr>();
        d.register_op::<ConstrainedFMulAddIntr>();
        d.register_op::<ConstrainedFPExtIntr>();
        d.register_op::<ConstrainedFPTruncIntr>();
        d.register_op::<ConstrainedFRemIntr>();
        d.register_op::<ConstrainedFSubIntr>();
        d.register_op::<ConstrainedSIToFP>();
        d.register_op::<ConstrainedUIToFP>();
        d.register_op::<NoAliasScopeDeclOp>();
        d.register_op::<VPStridedLoadOp>();
        d.register_op::<VPStridedStoreOp>();
        d.register_op::<FAbsOp>();
        d.register_op::<FakeUseOp>();
        d.register_op::<FFloorOp>();
        d.register_op::<FMAOp>();
        d.register_op::<FMulAddOp>();
        d.register_op::<FractionExpOp>();
        d.register_op::<FshlOp>();
        d.register_op::<FshrOp>();
        d.register_op::<GetActiveLaneMaskOp>();
        d.register_op::<InvariantEndOp>();
        d.register_op::<InvariantStartOp>();
        d.register_op::<IsConstantOp>();
        d.register_op::<IsFPClass>();
        d.register_op::<LaunderInvariantGroupOp>();
        d.register_op::<LoadExpOp>();
        d.register_op::<LifetimeEndOp>();
        d.register_op::<LifetimeStartOp>();
        d.register_op::<LlrintOp>();
        d.register_op::<LlroundOp>();
        d.register_op::<LogOp>();
        d.register_op::<Log10Op>();
        d.register_op::<Log2Op>();
        d.register_op::<LrintOp>();
        d.register_op::<LroundOp>();
        d.register_op::<MaskedCompressStoreOp>();
        d.register_op::<MaskedExpandLoadOp>();
        d.register_op::<MaskedGatherOp>();
        d.register_op::<MaskedLoadOp>();
        d.register_op::<MaskedScatterOp>();
        d.register_op::<MaskedStoreOp>();
        d.register_op::<MatrixColumnMajorLoadOp>();
        d.register_op::<MatrixColumnMajorStoreOp>();
        d.register_op::<MatrixMultiplyOp>();
        d.register_op::<MatrixTransposeOp>();
        d.register_op::<MaximumOp>();
        d.register_op::<MaxNumOp>();
        d.register_op::<MemcpyOp>();
        d.register_op::<MemcpyInlineOp>();
        d.register_op::<MemmoveOp>();
        d.register_op::<MemsetOp>();
        d.register_op::<MemsetInlineOp>();
        d.register_op::<MinimumOp>();
        d.register_op::<MinNumOp>();
        d.register_op::<NearbyintOp>();
        d.register_op::<PowOp>();
        d.register_op::<PowIOp>();
        d.register_op::<Prefetch>();
        d.register_op::<PtrAnnotation>();
        d.register_op::<PtrMaskOp>();
        d.register_op::<RintOp>();
        d.register_op::<RoundOp>();
        d.register_op::<RoundEvenOp>();
        d.register_op::<SAddSat>();
        d.register_op::<SAddWithOverflowOp>();
        d.register_op::<SCmpOp>();
        d.register_op::<SinOp>();
        d.register_op::<SincosOp>();
        d.register_op::<SinhOp>();
        d.register_op::<SMaxOp>();
        d.register_op::<SMinOp>();
        d.register_op::<SMulWithOverflowOp>();
        d.register_op::<SqrtOp>();
        d.register_op::<SSACopyOp>();
        d.register_op::<SSHLSat>();
        d.register_op::<SSubSat>();
        d.register_op::<SSubWithOverflowOp>();
        d.register_op::<StackRestoreOp>();
        d.register_op::<StackSaveOp>();
        d.register_op::<StepVectorOp>();
        d.register_op::<StripInvariantGroupOp>();
        d.register_op::<TanOp>();
        d.register_op::<TanhOp>();
        d.register_op::<ThreadlocalAddressOp>();
        d.register_op::<Trap>();
        d.register_op::<FTruncOp>();
        d.register_op::<UAddSat>();
        d.register_op::<UAddWithOverflowOp>();
        d.register_op::<UCmpOp>();
        d.register_op::<UMaxOp>();
        d.register_op::<UMinOp>();
        d.register_op::<UMulWithOverflowOp>();
        d.register_op::<USHLSat>();
        d.register_op::<USubSat>();
        d.register_op::<USubWithOverflowOp>();
        d.register_op::<VaCopyOp>();
        d.register_op::<VaEndOp>();
        d.register_op::<VarAnnotation>();
        d.register_op::<VaStartOp>();
        d.register_op::<VectorDeinterleave2Op>();
        d.register_op::<VectorExtractOp>();
        d.register_op::<VectorInsertOp>();
        d.register_op::<VectorInterleave2Op>();
        d.register_op::<VectorReduceAddOp>();
        d.register_op::<VectorReduceAndOp>();
        d.register_op::<VectorReduceFAddOp>();
        d.register_op::<VectorReduceFMaxOp>();
        d.register_op::<VectorReduceFMaximumOp>();
        d.register_op::<VectorReduceFMinOp>();
        d.register_op::<VectorReduceFMinimumOp>();
        d.register_op::<VectorReduceFMulOp>();
        d.register_op::<VectorReduceMulOp>();
        d.register_op::<VectorReduceOrOp>();
        d.register_op::<VectorReduceSMaxOp>();
        d.register_op::<VectorReduceSMinOp>();
        d.register_op::<VectorReduceUMaxOp>();
        d.register_op::<VectorReduceUMinOp>();
        d.register_op::<VectorReduceXorOp>();
        d.register_op::<VPAddOp>();
        d.register_op::<VPAndOp>();
        d.register_op::<VPAShrOp>();
        d.register_op::<VPFAddOp>();
        d.register_op::<VPFDivOp>();
        d.register_op::<VPFmaOp>();
        d.register_op::<VPFMulOp>();
        d.register_op::<VPFMulAddOp>();
        d.register_op::<VPFNegOp>();
        d.register_op::<VPFPExtOp>();
        d.register_op::<VPFPToSIOp>();
        d.register_op::<VPFPToUIOp>();
        d.register_op::<VPFPTruncOp>();
        d.register_op::<VPFRemOp>();
        d.register_op::<VPFSubOp>();
        d.register_op::<VPIntToPtrOp>();
        d.register_op::<VPLoadOp>();
        d.register_op::<VPLShrOp>();
        d.register_op::<VPMergeMinOp>();
        d.register_op::<VPMulOp>();
        d.register_op::<VPOrOp>();
        d.register_op::<VPPtrToIntOp>();
        d.register_op::<VPReduceAddOp>();
        d.register_op::<VPReduceAndOp>();
        d.register_op::<VPReduceFAddOp>();
        d.register_op::<VPReduceFMaxOp>();
        d.register_op::<VPReduceFMinOp>();
        d.register_op::<VPReduceFMulOp>();
        d.register_op::<VPReduceMulOp>();
        d.register_op::<VPReduceOrOp>();
        d.register_op::<VPReduceSMaxOp>();
        d.register_op::<VPReduceSMinOp>();
        d.register_op::<VPReduceUMaxOp>();
        d.register_op::<VPReduceUMinOp>();
        d.register_op::<VPReduceXorOp>();
        d.register_op::<VPSDivOp>();
        d.register_op::<VPSelectMinOp>();
        d.register_op::<VPSExtOp>();
        d.register_op::<VPShlOp>();
        d.register_op::<VPSIToFPOp>();
        d.register_op::<VPSMaxOp>();
        d.register_op::<VPSMinOp>();
        d.register_op::<VPSRemOp>();
        d.register_op::<VPStoreOp>();
        d.register_op::<VPSubOp>();
        d.register_op::<VPTruncOp>();
        d.register_op::<VPUDivOp>();
        d.register_op::<VPUIToFPOp>();
        d.register_op::<VPUMaxOp>();
        d.register_op::<VPUMinOp>();
        d.register_op::<VPURemOp>();
        d.register_op::<VPXorOp>();
        d.register_op::<VPZExtOp>();
        d.register_op::<VScaleOp>();
        d.register_op::<IntToPtrOp>();
        d.register_op::<LinkerOptionsOp>();
        d.register_op::<LoadOp>();
        d.register_op::<LShrOp>();
        d.register_op::<AddressOfOp>();
        d.register_op::<ConstantOp>();
        d.register_op::<GlobalOp>();
        d.register_op::<GlobalCtorsOp>();
        d.register_op::<GlobalDtorsOp>();
        d.register_op::<MetadataAsValueOp>();
        d.register_op::<NoneTokenOp>();
        d.register_op::<PoisonOp>();
        d.register_op::<UndefOp>();
        d.register_op::<ZeroOp>();
        d.register_op::<ModuleFlagsOp>();
        d.register_op::<NamedMetadataOp>();
        d.register_op::<OrOp>();
        d.register_op::<PtrToAddrOp>();
        d.register_op::<PtrToIntOp>();
        d.register_op::<ResumeOp>();
        d.register_op::<ReturnOp>();
        d.register_op::<SDivOp>();
        d.register_op::<SelectOp>();
        d.register_op::<SExtOp>();
        d.register_op::<SIToFPOp>();
        d.register_op::<SRemOp>();
        d.register_op::<StoreOp>();
        d.register_op::<UDivOp>();
        d.register_op::<UIToFPOp>();
        d.register_op::<UnreachableOp>();
        d.register_op::<URemOp>();
        d.register_op::<VaArgOp>();
        d.register_op::<XOrOp>();
        d.register_op::<ZExtOp>();
        d
    }
}

mod common;
#[cfg(test)]
mod test_verify;
use crate::traits::{AtomicLoad, AtomicStore, Bitcast, Constant, ExtOp, ExtractValue, Gep, GlobalCtors, GlobalDtors, IFuncLinkage, LLVM_AnyNonAggregate, LLVM_LoadableType, LLVM_MetadataType, LlvmFence, MaskedGather, MaskedScatter, OperandBundles, Sincos, Token, Zero};
use crate::verifys::{BlockAddress, Func, Landingpad, LinkerOptions, ModuleFlags, PtrToAddr, Return};
mod enums;
pub use enums::*;
mod add;
pub use add::*;
mod alloca;
pub use alloca::*;
mod call;
pub use call::*;
mod call_intrinsic;
pub use call_intrinsic::*;
mod cmpxchg;
pub use cmpxchg::*;
mod extractvalue;
pub use extractvalue::*;
mod fcmp;
pub use fcmp::*;
mod func;
pub use func::*;
mod getelementptr;
pub use getelementptr::*;
mod icmp;
pub use icmp::*;
mod indirectbr;
pub use indirectbr::*;
mod insertvalue;
pub use insertvalue::*;
mod intr_assume;
pub use intr_assume::*;
mod intr_dbg_declare;
pub use intr_dbg_declare::*;
mod intr_dbg_value;
pub use intr_dbg_value::*;
mod intr_ubsantrap;
pub use intr_ubsantrap::*;
mod invoke;
pub use invoke::*;
mod landingpad;
pub use landingpad::*;
mod mlir_alias;
pub use mlir_alias::*;
mod mlir_ifunc;
pub use mlir_ifunc::*;
mod mul;
pub use mul::*;
mod shl;
pub use shl::*;
mod shufflevector;
pub use shufflevector::*;
mod sub;
pub use sub::*;
mod switch;
pub use switch::*;
mod trunc;
pub use trunc::*;
mod mlir_global;
pub use mlir_global::*;

mod addrspacecast;
mod and;
mod ashr;
mod atomicrmw;
mod bitcast;
mod blockaddress;
mod blocktag;
mod br;
mod comdat;
mod comdat_selector;
mod cond_br;
mod dso_local_equivalent;
mod extractelement;
mod fadd;
mod fdiv;
mod fence;
mod fmul;
mod fneg;
mod fpext;
mod fptosi;
mod fptoui;
mod fptrunc;
mod freeze;
mod frem;
mod fsub;
mod inline_asm;
mod insertelement;
mod intr_abs;
mod intr_acos;
mod intr_annotation;
mod intr_arithmetic_fence;
mod intr_asin;
mod intr_atan;
mod intr_atan2;
mod intr_bitreverse;
mod intr_bswap;
mod intr_ceil;
mod intr_copysign;
mod intr_coro_align;
mod intr_coro_begin;
mod intr_coro_end;
mod intr_coro_free;
mod intr_coro_id;
mod intr_coro_promise;
mod intr_coro_resume;
mod intr_coro_save;
mod intr_coro_size;
mod intr_coro_suspend;
mod intr_cos;
mod intr_cosh;
mod intr_ctlz;
mod intr_ctpop;
mod intr_cttz;
mod intr_dbg_label;
mod intr_debugtrap;
mod intr_eh_typeid_for;
mod intr_exp;
mod intr_exp10;
mod intr_exp2;
mod intr_expect;
mod intr_expect_with_probability;
mod intr_experimental_constrained_fadd;
mod intr_experimental_constrained_fdiv;
mod intr_experimental_constrained_fma;
mod intr_experimental_constrained_fmul;
mod intr_experimental_constrained_fmuladd;
mod intr_experimental_constrained_fpext;
mod intr_experimental_constrained_fptrunc;
mod intr_experimental_constrained_frem;
mod intr_experimental_constrained_fsub;
mod intr_experimental_constrained_sitofp;
mod intr_experimental_constrained_uitofp;
mod intr_experimental_noalias_scope_decl;
mod intr_experimental_vp_strided_load;
mod intr_experimental_vp_strided_store;
mod intr_fabs;
mod intr_fake_use;
mod intr_floor;
mod intr_fma;
mod intr_fmuladd;
mod intr_frexp;
mod intr_fshl;
mod intr_fshr;
mod intr_get_active_lane_mask;
mod intr_invariant_end;
mod intr_invariant_start;
mod intr_is_constant;
mod intr_is_fpclass;
mod intr_launder_invariant_group;
mod intr_ldexp;
mod intr_lifetime_end;
mod intr_lifetime_start;
mod intr_llrint;
mod intr_llround;
mod intr_log;
mod intr_log10;
mod intr_log2;
mod intr_lrint;
mod intr_lround;
mod intr_masked_compressstore;
mod intr_masked_expandload;
mod intr_masked_gather;
mod intr_masked_load;
mod intr_masked_scatter;
mod intr_masked_store;
mod intr_matrix_column_major_load;
mod intr_matrix_column_major_store;
mod intr_matrix_multiply;
mod intr_matrix_transpose;
mod intr_maximum;
mod intr_maxnum;
mod intr_memcpy;
mod intr_memcpy_inline;
mod intr_memmove;
mod intr_memset;
mod intr_memset_inline;
mod intr_minimum;
mod intr_minnum;
mod intr_nearbyint;
mod intr_pow;
mod intr_powi;
mod intr_prefetch;
mod intr_ptr_annotation;
mod intr_ptrmask;
mod intr_rint;
mod intr_round;
mod intr_roundeven;
mod intr_sadd_sat;
mod intr_sadd_with_overflow;
mod intr_scmp;
mod intr_sin;
mod intr_sincos;
mod intr_sinh;
mod intr_smax;
mod intr_smin;
mod intr_smul_with_overflow;
mod intr_sqrt;
mod intr_ssa_copy;
mod intr_sshl_sat;
mod intr_ssub_sat;
mod intr_ssub_with_overflow;
mod intr_stackrestore;
mod intr_stacksave;
mod intr_stepvector;
mod intr_strip_invariant_group;
mod intr_tan;
mod intr_tanh;
mod intr_threadlocal_address;
mod intr_trap;
mod intr_trunc;
mod intr_uadd_sat;
mod intr_uadd_with_overflow;
mod intr_ucmp;
mod intr_umax;
mod intr_umin;
mod intr_umul_with_overflow;
mod intr_ushl_sat;
mod intr_usub_sat;
mod intr_usub_with_overflow;
mod intr_vacopy;
mod intr_vaend;
mod intr_var_annotation;
mod intr_vastart;
mod intr_vector_deinterleave2;
mod intr_vector_extract;
mod intr_vector_insert;
mod intr_vector_interleave2;
mod intr_vector_reduce_add;
mod intr_vector_reduce_and;
mod intr_vector_reduce_fadd;
mod intr_vector_reduce_fmax;
mod intr_vector_reduce_fmaximum;
mod intr_vector_reduce_fmin;
mod intr_vector_reduce_fminimum;
mod intr_vector_reduce_fmul;
mod intr_vector_reduce_mul;
mod intr_vector_reduce_or;
mod intr_vector_reduce_smax;
mod intr_vector_reduce_smin;
mod intr_vector_reduce_umax;
mod intr_vector_reduce_umin;
mod intr_vector_reduce_xor;
mod intr_vp_add;
mod intr_vp_and;
mod intr_vp_ashr;
mod intr_vp_fadd;
mod intr_vp_fdiv;
mod intr_vp_fma;
mod intr_vp_fmul;
mod intr_vp_fmuladd;
mod intr_vp_fneg;
mod intr_vp_fpext;
mod intr_vp_fptosi;
mod intr_vp_fptoui;
mod intr_vp_fptrunc;
mod intr_vp_frem;
mod intr_vp_fsub;
mod intr_vp_inttoptr;
mod intr_vp_load;
mod intr_vp_lshr;
mod intr_vp_merge;
mod intr_vp_mul;
mod intr_vp_or;
mod intr_vp_ptrtoint;
mod intr_vp_reduce_add;
mod intr_vp_reduce_and;
mod intr_vp_reduce_fadd;
mod intr_vp_reduce_fmax;
mod intr_vp_reduce_fmin;
mod intr_vp_reduce_fmul;
mod intr_vp_reduce_mul;
mod intr_vp_reduce_or;
mod intr_vp_reduce_smax;
mod intr_vp_reduce_smin;
mod intr_vp_reduce_umax;
mod intr_vp_reduce_umin;
mod intr_vp_reduce_xor;
mod intr_vp_sdiv;
mod intr_vp_select;
mod intr_vp_sext;
mod intr_vp_shl;
mod intr_vp_sitofp;
mod intr_vp_smax;
mod intr_vp_smin;
mod intr_vp_srem;
mod intr_vp_store;
mod intr_vp_sub;
mod intr_vp_trunc;
mod intr_vp_udiv;
mod intr_vp_uitofp;
mod intr_vp_umax;
mod intr_vp_umin;
mod intr_vp_urem;
mod intr_vp_xor;
mod intr_vp_zext;
mod intr_vscale;
mod inttoptr;
mod linker_options;
mod load;
mod lshr;
mod mlir_addressof;
mod mlir_constant;
mod mlir_global_ctors;
mod mlir_global_dtors;
mod mlir_metadata_as_value;
mod mlir_none;
mod mlir_poison;
mod mlir_undef;
mod mlir_zero;
mod module_flags;
mod named_metadata;
mod or;
mod ptrtoaddr;
mod ptrtoint;
mod resume;
mod r#return;
mod sdiv;
mod select;
mod sext;
mod sitofp;
mod srem;
mod store;
mod udiv;
mod uitofp;
mod unreachable;
mod urem;
mod va_arg;
mod xor;
mod zext;

pub use addrspacecast::*;
pub use and::*;
pub use ashr::*;
pub use atomicrmw::*;
pub use bitcast::*;
pub use blockaddress::*;
pub use blocktag::*;
pub use br::*;
pub use comdat::*;
pub use comdat_selector::*;
pub use cond_br::*;
pub use dso_local_equivalent::*;
pub use extractelement::*;
pub use fadd::*;
pub use fdiv::*;
pub use fence::*;
pub use fmul::*;
pub use fneg::*;
pub use fpext::*;
pub use fptosi::*;
pub use fptoui::*;
pub use fptrunc::*;
pub use freeze::*;
pub use frem::*;
pub use fsub::*;
pub use inline_asm::*;
pub use insertelement::*;
pub use intr_abs::*;
pub use intr_acos::*;
pub use intr_annotation::*;
pub use intr_arithmetic_fence::*;
pub use intr_asin::*;
pub use intr_atan::*;
pub use intr_atan2::*;
pub use intr_bitreverse::*;
pub use intr_bswap::*;
pub use intr_ceil::*;
pub use intr_copysign::*;
pub use intr_coro_align::*;
pub use intr_coro_begin::*;
pub use intr_coro_end::*;
pub use intr_coro_free::*;
pub use intr_coro_id::*;
pub use intr_coro_promise::*;
pub use intr_coro_resume::*;
pub use intr_coro_save::*;
pub use intr_coro_size::*;
pub use intr_coro_suspend::*;
pub use intr_cos::*;
pub use intr_cosh::*;
pub use intr_ctlz::*;
pub use intr_ctpop::*;
pub use intr_cttz::*;
pub use intr_dbg_label::*;
pub use intr_debugtrap::*;
pub use intr_eh_typeid_for::*;
pub use intr_exp::*;
pub use intr_exp10::*;
pub use intr_exp2::*;
pub use intr_expect::*;
pub use intr_expect_with_probability::*;
pub use intr_experimental_constrained_fadd::*;
pub use intr_experimental_constrained_fdiv::*;
pub use intr_experimental_constrained_fma::*;
pub use intr_experimental_constrained_fmul::*;
pub use intr_experimental_constrained_fmuladd::*;
pub use intr_experimental_constrained_fpext::*;
pub use intr_experimental_constrained_fptrunc::*;
pub use intr_experimental_constrained_frem::*;
pub use intr_experimental_constrained_fsub::*;
pub use intr_experimental_constrained_sitofp::*;
pub use intr_experimental_constrained_uitofp::*;
pub use intr_experimental_noalias_scope_decl::*;
pub use intr_experimental_vp_strided_load::*;
pub use intr_experimental_vp_strided_store::*;
pub use intr_fabs::*;
pub use intr_fake_use::*;
pub use intr_floor::*;
pub use intr_fma::*;
pub use intr_fmuladd::*;
pub use intr_frexp::*;
pub use intr_fshl::*;
pub use intr_fshr::*;
pub use intr_get_active_lane_mask::*;
pub use intr_invariant_end::*;
pub use intr_invariant_start::*;
pub use intr_is_constant::*;
pub use intr_is_fpclass::*;
pub use intr_launder_invariant_group::*;
pub use intr_ldexp::*;
pub use intr_lifetime_end::*;
pub use intr_lifetime_start::*;
pub use intr_llrint::*;
pub use intr_llround::*;
pub use intr_log::*;
pub use intr_log10::*;
pub use intr_log2::*;
pub use intr_lrint::*;
pub use intr_lround::*;
pub use intr_masked_compressstore::*;
pub use intr_masked_expandload::*;
pub use intr_masked_gather::*;
pub use intr_masked_load::*;
pub use intr_masked_scatter::*;
pub use intr_masked_store::*;
pub use intr_matrix_column_major_load::*;
pub use intr_matrix_column_major_store::*;
pub use intr_matrix_multiply::*;
pub use intr_matrix_transpose::*;
pub use intr_maximum::*;
pub use intr_maxnum::*;
pub use intr_memcpy::*;
pub use intr_memcpy_inline::*;
pub use intr_memmove::*;
pub use intr_memset::*;
pub use intr_memset_inline::*;
pub use intr_minimum::*;
pub use intr_minnum::*;
pub use intr_nearbyint::*;
pub use intr_pow::*;
pub use intr_powi::*;
pub use intr_prefetch::*;
pub use intr_ptr_annotation::*;
pub use intr_ptrmask::*;
pub use intr_rint::*;
pub use intr_round::*;
pub use intr_roundeven::*;
pub use intr_sadd_sat::*;
pub use intr_sadd_with_overflow::*;
pub use intr_scmp::*;
pub use intr_sin::*;
pub use intr_sincos::*;
pub use intr_sinh::*;
pub use intr_smax::*;
pub use intr_smin::*;
pub use intr_smul_with_overflow::*;
pub use intr_sqrt::*;
pub use intr_ssa_copy::*;
pub use intr_sshl_sat::*;
pub use intr_ssub_sat::*;
pub use intr_ssub_with_overflow::*;
pub use intr_stackrestore::*;
pub use intr_stacksave::*;
pub use intr_stepvector::*;
pub use intr_strip_invariant_group::*;
pub use intr_tan::*;
pub use intr_tanh::*;
pub use intr_threadlocal_address::*;
pub use intr_trap::*;
pub use intr_trunc::*;
pub use intr_uadd_sat::*;
pub use intr_uadd_with_overflow::*;
pub use intr_ucmp::*;
pub use intr_umax::*;
pub use intr_umin::*;
pub use intr_umul_with_overflow::*;
pub use intr_ushl_sat::*;
pub use intr_usub_sat::*;
pub use intr_usub_with_overflow::*;
pub use intr_vacopy::*;
pub use intr_vaend::*;
pub use intr_var_annotation::*;
pub use intr_vastart::*;
pub use intr_vector_deinterleave2::*;
pub use intr_vector_extract::*;
pub use intr_vector_insert::*;
pub use intr_vector_interleave2::*;
pub use intr_vector_reduce_add::*;
pub use intr_vector_reduce_and::*;
pub use intr_vector_reduce_fadd::*;
pub use intr_vector_reduce_fmax::*;
pub use intr_vector_reduce_fmaximum::*;
pub use intr_vector_reduce_fmin::*;
pub use intr_vector_reduce_fminimum::*;
pub use intr_vector_reduce_fmul::*;
pub use intr_vector_reduce_mul::*;
pub use intr_vector_reduce_or::*;
pub use intr_vector_reduce_smax::*;
pub use intr_vector_reduce_smin::*;
pub use intr_vector_reduce_umax::*;
pub use intr_vector_reduce_umin::*;
pub use intr_vector_reduce_xor::*;
pub use intr_vp_add::*;
pub use intr_vp_and::*;
pub use intr_vp_ashr::*;
pub use intr_vp_fadd::*;
pub use intr_vp_fdiv::*;
pub use intr_vp_fma::*;
pub use intr_vp_fmul::*;
pub use intr_vp_fmuladd::*;
pub use intr_vp_fneg::*;
pub use intr_vp_fpext::*;
pub use intr_vp_fptosi::*;
pub use intr_vp_fptoui::*;
pub use intr_vp_fptrunc::*;
pub use intr_vp_frem::*;
pub use intr_vp_fsub::*;
pub use intr_vp_inttoptr::*;
pub use intr_vp_load::*;
pub use intr_vp_lshr::*;
pub use intr_vp_merge::*;
pub use intr_vp_mul::*;
pub use intr_vp_or::*;
pub use intr_vp_ptrtoint::*;
pub use intr_vp_reduce_add::*;
pub use intr_vp_reduce_and::*;
pub use intr_vp_reduce_fadd::*;
pub use intr_vp_reduce_fmax::*;
pub use intr_vp_reduce_fmin::*;
pub use intr_vp_reduce_fmul::*;
pub use intr_vp_reduce_mul::*;
pub use intr_vp_reduce_or::*;
pub use intr_vp_reduce_smax::*;
pub use intr_vp_reduce_smin::*;
pub use intr_vp_reduce_umax::*;
pub use intr_vp_reduce_umin::*;
pub use intr_vp_reduce_xor::*;
pub use intr_vp_sdiv::*;
pub use intr_vp_select::*;
pub use intr_vp_sext::*;
pub use intr_vp_shl::*;
pub use intr_vp_sitofp::*;
pub use intr_vp_smax::*;
pub use intr_vp_smin::*;
pub use intr_vp_srem::*;
pub use intr_vp_store::*;
pub use intr_vp_sub::*;
pub use intr_vp_trunc::*;
pub use intr_vp_udiv::*;
pub use intr_vp_uitofp::*;
pub use intr_vp_umax::*;
pub use intr_vp_umin::*;
pub use intr_vp_urem::*;
pub use intr_vp_xor::*;
pub use intr_vp_zext::*;
pub use intr_vscale::*;
pub use inttoptr::*;
pub use linker_options::*;
pub use load::*;
pub use lshr::*;
pub use mlir_addressof::*;
pub use mlir_constant::*;
pub use mlir_global_ctors::*;
pub use mlir_global_dtors::*;
pub use mlir_metadata_as_value::*;
pub use mlir_none::*;
pub use mlir_poison::*;
pub use mlir_undef::*;
pub use mlir_zero::*;
pub use module_flags::*;
pub use named_metadata::*;
pub use or::*;
pub use ptrtoaddr::*;
pub use ptrtoint::*;
pub use resume::*;
pub use r#return::*;
pub use sdiv::*;
pub use select::*;
pub use sext::*;
pub use sitofp::*;
pub use srem::*;
pub use store::*;
pub use udiv::*;
pub use uitofp::*;
pub use unreachable::*;
pub use urem::*;
pub use va_arg::*;
pub use xor::*;
pub use zext::*;
