//! The `llvm` dialect, as upstream's `LLVMOps.td`, `LLVMIntrinsicOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::op::by_hand;
use crate::op::has_prop;
use crate::op::named;
use crate::op::prop;
use crate::op::split;
use crate::op::str_of;
use crate::op::visible;
use crate::ir::Attribute;
use crate::ir::Dim;
use crate::ir::FunctionType;
use crate::ir::Operation;
use crate::ir::ShapedKind;
use crate::op::Str;
use crate::op::Template;
use crate::ir::Type;
use crate::llvm;
use crate::parse::Parser;
use crate::parse::R;
use crate::print::Printer;
use alloc::boxed::Box;
use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use crate::ir::NamedAttr;
use alloc::format;
use alloc::string::String;
use crate::op::Content;
use crate::ir::Extended;
use crate::ir::FloatKind;
use crate::ir::Signedness;
use crate::op::MlirOpt;
use mlirformat::mlir;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::ValueId;

mod _syntax;
pub use _syntax::*;
mod _types;
pub use _types::*;
mod add;
pub use add::*;
mod addrspacecast;
pub use addrspacecast::*;
mod alloca;
pub use alloca::*;
mod and;
pub use and::*;
mod ashr;
pub use ashr::*;
mod atomicrmw;
pub use atomicrmw::*;
mod bitcast;
pub use bitcast::*;
mod blockaddress;
pub use blockaddress::*;
mod blocktag;
pub use blocktag::*;
mod br;
pub use br::*;
mod call;
pub use call::*;
mod call_intrinsic;
pub use call_intrinsic::*;
mod cmpxchg;
pub use cmpxchg::*;
mod comdat;
pub use comdat::*;
mod comdat_selector;
pub use comdat_selector::*;
mod cond_br;
pub use cond_br::*;
mod dso_local_equivalent;
pub use dso_local_equivalent::*;
mod extractelement;
pub use extractelement::*;
mod extractvalue;
pub use extractvalue::*;
mod fadd;
pub use fadd::*;
mod fcmp;
pub use fcmp::*;
mod fdiv;
pub use fdiv::*;
mod fence;
pub use fence::*;
mod fmul;
pub use fmul::*;
mod fneg;
pub use fneg::*;
mod fpext;
pub use fpext::*;
mod fptosi;
pub use fptosi::*;
mod fptoui;
pub use fptoui::*;
mod fptrunc;
pub use fptrunc::*;
mod freeze;
pub use freeze::*;
mod frem;
pub use frem::*;
mod fsub;
pub use fsub::*;
mod func;
pub use func::*;
mod getelementptr;
pub use getelementptr::*;
mod icmp;
pub use icmp::*;
mod indirectbr;
pub use indirectbr::*;
mod inline_asm;
pub use inline_asm::*;
mod insertelement;
pub use insertelement::*;
mod insertvalue;
pub use insertvalue::*;
mod intr_abs;
pub use intr_abs::*;
mod intr_acos;
pub use intr_acos::*;
mod intr_annotation;
pub use intr_annotation::*;
mod intr_arithmetic_fence;
pub use intr_arithmetic_fence::*;
mod intr_asin;
pub use intr_asin::*;
mod intr_assume;
pub use intr_assume::*;
mod intr_atan;
pub use intr_atan::*;
mod intr_atan2;
pub use intr_atan2::*;
mod intr_bitreverse;
pub use intr_bitreverse::*;
mod intr_bswap;
pub use intr_bswap::*;
mod intr_ceil;
pub use intr_ceil::*;
mod intr_copysign;
pub use intr_copysign::*;
mod intr_coro_align;
pub use intr_coro_align::*;
mod intr_coro_begin;
pub use intr_coro_begin::*;
mod intr_coro_end;
pub use intr_coro_end::*;
mod intr_coro_free;
pub use intr_coro_free::*;
mod intr_coro_id;
pub use intr_coro_id::*;
mod intr_coro_promise;
pub use intr_coro_promise::*;
mod intr_coro_resume;
pub use intr_coro_resume::*;
mod intr_coro_save;
pub use intr_coro_save::*;
mod intr_coro_size;
pub use intr_coro_size::*;
mod intr_coro_suspend;
pub use intr_coro_suspend::*;
mod intr_cos;
pub use intr_cos::*;
mod intr_cosh;
pub use intr_cosh::*;
mod intr_ctlz;
pub use intr_ctlz::*;
mod intr_ctpop;
pub use intr_ctpop::*;
mod intr_cttz;
pub use intr_cttz::*;
mod intr_dbg_declare;
pub use intr_dbg_declare::*;
mod intr_dbg_label;
pub use intr_dbg_label::*;
mod intr_dbg_value;
pub use intr_dbg_value::*;
mod intr_debugtrap;
pub use intr_debugtrap::*;
mod intr_eh_typeid_for;
pub use intr_eh_typeid_for::*;
mod intr_exp;
pub use intr_exp::*;
mod intr_exp10;
pub use intr_exp10::*;
mod intr_exp2;
pub use intr_exp2::*;
mod intr_expect;
pub use intr_expect::*;
mod intr_expect_with_probability;
pub use intr_expect_with_probability::*;
mod intr_experimental_constrained_fadd;
pub use intr_experimental_constrained_fadd::*;
mod intr_experimental_constrained_fdiv;
pub use intr_experimental_constrained_fdiv::*;
mod intr_experimental_constrained_fma;
pub use intr_experimental_constrained_fma::*;
mod intr_experimental_constrained_fmul;
pub use intr_experimental_constrained_fmul::*;
mod intr_experimental_constrained_fmuladd;
pub use intr_experimental_constrained_fmuladd::*;
mod intr_experimental_constrained_fpext;
pub use intr_experimental_constrained_fpext::*;
mod intr_experimental_constrained_fptrunc;
pub use intr_experimental_constrained_fptrunc::*;
mod intr_experimental_constrained_frem;
pub use intr_experimental_constrained_frem::*;
mod intr_experimental_constrained_fsub;
pub use intr_experimental_constrained_fsub::*;
mod intr_experimental_constrained_sitofp;
pub use intr_experimental_constrained_sitofp::*;
mod intr_experimental_constrained_uitofp;
pub use intr_experimental_constrained_uitofp::*;
mod intr_experimental_noalias_scope_decl;
pub use intr_experimental_noalias_scope_decl::*;
mod intr_experimental_vp_strided_load;
pub use intr_experimental_vp_strided_load::*;
mod intr_experimental_vp_strided_store;
pub use intr_experimental_vp_strided_store::*;
mod intr_fabs;
pub use intr_fabs::*;
mod intr_fake_use;
pub use intr_fake_use::*;
mod intr_floor;
pub use intr_floor::*;
mod intr_fma;
pub use intr_fma::*;
mod intr_fmuladd;
pub use intr_fmuladd::*;
mod intr_frexp;
pub use intr_frexp::*;
mod intr_fshl;
pub use intr_fshl::*;
mod intr_fshr;
pub use intr_fshr::*;
mod intr_get_active_lane_mask;
pub use intr_get_active_lane_mask::*;
mod intr_invariant_end;
pub use intr_invariant_end::*;
mod intr_invariant_start;
pub use intr_invariant_start::*;
mod intr_is_constant;
pub use intr_is_constant::*;
mod intr_is_fpclass;
pub use intr_is_fpclass::*;
mod intr_launder_invariant_group;
pub use intr_launder_invariant_group::*;
mod intr_ldexp;
pub use intr_ldexp::*;
mod intr_lifetime_end;
pub use intr_lifetime_end::*;
mod intr_lifetime_start;
pub use intr_lifetime_start::*;
mod intr_llrint;
pub use intr_llrint::*;
mod intr_llround;
pub use intr_llround::*;
mod intr_log;
pub use intr_log::*;
mod intr_log10;
pub use intr_log10::*;
mod intr_log2;
pub use intr_log2::*;
mod intr_lrint;
pub use intr_lrint::*;
mod intr_lround;
pub use intr_lround::*;
mod intr_masked_compressstore;
pub use intr_masked_compressstore::*;
mod intr_masked_expandload;
pub use intr_masked_expandload::*;
mod intr_masked_gather;
pub use intr_masked_gather::*;
mod intr_masked_load;
pub use intr_masked_load::*;
mod intr_masked_scatter;
pub use intr_masked_scatter::*;
mod intr_masked_store;
pub use intr_masked_store::*;
mod intr_matrix_column_major_load;
pub use intr_matrix_column_major_load::*;
mod intr_matrix_column_major_store;
pub use intr_matrix_column_major_store::*;
mod intr_matrix_multiply;
pub use intr_matrix_multiply::*;
mod intr_matrix_transpose;
pub use intr_matrix_transpose::*;
mod intr_maximum;
pub use intr_maximum::*;
mod intr_maxnum;
pub use intr_maxnum::*;
mod intr_memcpy;
pub use intr_memcpy::*;
mod intr_memcpy_inline;
pub use intr_memcpy_inline::*;
mod intr_memmove;
pub use intr_memmove::*;
mod intr_memset;
pub use intr_memset::*;
mod intr_memset_inline;
pub use intr_memset_inline::*;
mod intr_minimum;
pub use intr_minimum::*;
mod intr_minnum;
pub use intr_minnum::*;
mod intr_nearbyint;
pub use intr_nearbyint::*;
mod intr_pow;
pub use intr_pow::*;
mod intr_powi;
pub use intr_powi::*;
mod intr_prefetch;
pub use intr_prefetch::*;
mod intr_ptr_annotation;
pub use intr_ptr_annotation::*;
mod intr_ptrmask;
pub use intr_ptrmask::*;
mod intr_rint;
pub use intr_rint::*;
mod intr_round;
pub use intr_round::*;
mod intr_roundeven;
pub use intr_roundeven::*;
mod intr_sadd_sat;
pub use intr_sadd_sat::*;
mod intr_sadd_with_overflow;
pub use intr_sadd_with_overflow::*;
mod intr_scmp;
pub use intr_scmp::*;
mod intr_sin;
pub use intr_sin::*;
mod intr_sincos;
pub use intr_sincos::*;
mod intr_sinh;
pub use intr_sinh::*;
mod intr_smax;
pub use intr_smax::*;
mod intr_smin;
pub use intr_smin::*;
mod intr_smul_with_overflow;
pub use intr_smul_with_overflow::*;
mod intr_sqrt;
pub use intr_sqrt::*;
mod intr_ssa_copy;
pub use intr_ssa_copy::*;
mod intr_sshl_sat;
pub use intr_sshl_sat::*;
mod intr_ssub_sat;
pub use intr_ssub_sat::*;
mod intr_ssub_with_overflow;
pub use intr_ssub_with_overflow::*;
mod intr_stackrestore;
pub use intr_stackrestore::*;
mod intr_stacksave;
pub use intr_stacksave::*;
mod intr_stepvector;
pub use intr_stepvector::*;
mod intr_strip_invariant_group;
pub use intr_strip_invariant_group::*;
mod intr_tan;
pub use intr_tan::*;
mod intr_tanh;
pub use intr_tanh::*;
mod intr_threadlocal_address;
pub use intr_threadlocal_address::*;
mod intr_trap;
pub use intr_trap::*;
mod intr_trunc;
pub use intr_trunc::*;
mod intr_uadd_sat;
pub use intr_uadd_sat::*;
mod intr_uadd_with_overflow;
pub use intr_uadd_with_overflow::*;
mod intr_ubsantrap;
pub use intr_ubsantrap::*;
mod intr_ucmp;
pub use intr_ucmp::*;
mod intr_umax;
pub use intr_umax::*;
mod intr_umin;
pub use intr_umin::*;
mod intr_umul_with_overflow;
pub use intr_umul_with_overflow::*;
mod intr_ushl_sat;
pub use intr_ushl_sat::*;
mod intr_usub_sat;
pub use intr_usub_sat::*;
mod intr_usub_with_overflow;
pub use intr_usub_with_overflow::*;
mod intr_vacopy;
pub use intr_vacopy::*;
mod intr_vaend;
pub use intr_vaend::*;
mod intr_var_annotation;
pub use intr_var_annotation::*;
mod intr_vastart;
pub use intr_vastart::*;
mod intr_vector_deinterleave2;
pub use intr_vector_deinterleave2::*;
mod intr_vector_extract;
pub use intr_vector_extract::*;
mod intr_vector_insert;
pub use intr_vector_insert::*;
mod intr_vector_interleave2;
pub use intr_vector_interleave2::*;
mod intr_vector_reduce_add;
pub use intr_vector_reduce_add::*;
mod intr_vector_reduce_and;
pub use intr_vector_reduce_and::*;
mod intr_vector_reduce_fadd;
pub use intr_vector_reduce_fadd::*;
mod intr_vector_reduce_fmax;
pub use intr_vector_reduce_fmax::*;
mod intr_vector_reduce_fmaximum;
pub use intr_vector_reduce_fmaximum::*;
mod intr_vector_reduce_fmin;
pub use intr_vector_reduce_fmin::*;
mod intr_vector_reduce_fminimum;
pub use intr_vector_reduce_fminimum::*;
mod intr_vector_reduce_fmul;
pub use intr_vector_reduce_fmul::*;
mod intr_vector_reduce_mul;
pub use intr_vector_reduce_mul::*;
mod intr_vector_reduce_or;
pub use intr_vector_reduce_or::*;
mod intr_vector_reduce_smax;
pub use intr_vector_reduce_smax::*;
mod intr_vector_reduce_smin;
pub use intr_vector_reduce_smin::*;
mod intr_vector_reduce_umax;
pub use intr_vector_reduce_umax::*;
mod intr_vector_reduce_umin;
pub use intr_vector_reduce_umin::*;
mod intr_vector_reduce_xor;
pub use intr_vector_reduce_xor::*;
mod intr_vp_add;
pub use intr_vp_add::*;
mod intr_vp_and;
pub use intr_vp_and::*;
mod intr_vp_ashr;
pub use intr_vp_ashr::*;
mod intr_vp_fadd;
pub use intr_vp_fadd::*;
mod intr_vp_fdiv;
pub use intr_vp_fdiv::*;
mod intr_vp_fma;
pub use intr_vp_fma::*;
mod intr_vp_fmul;
pub use intr_vp_fmul::*;
mod intr_vp_fmuladd;
pub use intr_vp_fmuladd::*;
mod intr_vp_fneg;
pub use intr_vp_fneg::*;
mod intr_vp_fpext;
pub use intr_vp_fpext::*;
mod intr_vp_fptosi;
pub use intr_vp_fptosi::*;
mod intr_vp_fptoui;
pub use intr_vp_fptoui::*;
mod intr_vp_fptrunc;
pub use intr_vp_fptrunc::*;
mod intr_vp_frem;
pub use intr_vp_frem::*;
mod intr_vp_fsub;
pub use intr_vp_fsub::*;
mod intr_vp_inttoptr;
pub use intr_vp_inttoptr::*;
mod intr_vp_load;
pub use intr_vp_load::*;
mod intr_vp_lshr;
pub use intr_vp_lshr::*;
mod intr_vp_merge;
pub use intr_vp_merge::*;
mod intr_vp_mul;
pub use intr_vp_mul::*;
mod intr_vp_or;
pub use intr_vp_or::*;
mod intr_vp_ptrtoint;
pub use intr_vp_ptrtoint::*;
mod intr_vp_reduce_add;
pub use intr_vp_reduce_add::*;
mod intr_vp_reduce_and;
pub use intr_vp_reduce_and::*;
mod intr_vp_reduce_fadd;
pub use intr_vp_reduce_fadd::*;
mod intr_vp_reduce_fmax;
pub use intr_vp_reduce_fmax::*;
mod intr_vp_reduce_fmin;
pub use intr_vp_reduce_fmin::*;
mod intr_vp_reduce_fmul;
pub use intr_vp_reduce_fmul::*;
mod intr_vp_reduce_mul;
pub use intr_vp_reduce_mul::*;
mod intr_vp_reduce_or;
pub use intr_vp_reduce_or::*;
mod intr_vp_reduce_smax;
pub use intr_vp_reduce_smax::*;
mod intr_vp_reduce_smin;
pub use intr_vp_reduce_smin::*;
mod intr_vp_reduce_umax;
pub use intr_vp_reduce_umax::*;
mod intr_vp_reduce_umin;
pub use intr_vp_reduce_umin::*;
mod intr_vp_reduce_xor;
pub use intr_vp_reduce_xor::*;
mod intr_vp_sdiv;
pub use intr_vp_sdiv::*;
mod intr_vp_select;
pub use intr_vp_select::*;
mod intr_vp_sext;
pub use intr_vp_sext::*;
mod intr_vp_shl;
pub use intr_vp_shl::*;
mod intr_vp_sitofp;
pub use intr_vp_sitofp::*;
mod intr_vp_smax;
pub use intr_vp_smax::*;
mod intr_vp_smin;
pub use intr_vp_smin::*;
mod intr_vp_srem;
pub use intr_vp_srem::*;
mod intr_vp_store;
pub use intr_vp_store::*;
mod intr_vp_sub;
pub use intr_vp_sub::*;
mod intr_vp_trunc;
pub use intr_vp_trunc::*;
mod intr_vp_udiv;
pub use intr_vp_udiv::*;
mod intr_vp_uitofp;
pub use intr_vp_uitofp::*;
mod intr_vp_umax;
pub use intr_vp_umax::*;
mod intr_vp_umin;
pub use intr_vp_umin::*;
mod intr_vp_urem;
pub use intr_vp_urem::*;
mod intr_vp_xor;
pub use intr_vp_xor::*;
mod intr_vp_zext;
pub use intr_vp_zext::*;
mod intr_vscale;
pub use intr_vscale::*;
mod inttoptr;
pub use inttoptr::*;
mod invoke;
pub use invoke::*;
mod landingpad;
pub use landingpad::*;
mod linker_options;
pub use linker_options::*;
mod load;
pub use load::*;
mod lshr;
pub use lshr::*;
mod mlir_addressof;
pub use mlir_addressof::*;
mod mlir_alias;
pub use mlir_alias::*;
mod mlir_constant;
pub use mlir_constant::*;
mod mlir_global;
pub use mlir_global::*;
mod mlir_global_ctors;
pub use mlir_global_ctors::*;
mod mlir_global_dtors;
pub use mlir_global_dtors::*;
mod mlir_ifunc;
pub use mlir_ifunc::*;
mod mlir_metadata_as_value;
pub use mlir_metadata_as_value::*;
mod mlir_none;
pub use mlir_none::*;
mod mlir_poison;
pub use mlir_poison::*;
mod mlir_undef;
pub use mlir_undef::*;
mod mlir_zero;
pub use mlir_zero::*;
mod module_flags;
pub use module_flags::*;
mod mul;
pub use mul::*;
mod named_metadata;
pub use named_metadata::*;
mod or;
pub use or::*;
mod ptrtoaddr;
pub use ptrtoaddr::*;
mod ptrtoint;
pub use ptrtoint::*;
mod resume;
pub use resume::*;
mod r#return;
pub use r#return::*;
mod sdiv;
pub use sdiv::*;
mod select;
pub use select::*;
mod sext;
pub use sext::*;
mod shl;
pub use shl::*;
mod shufflevector;
pub use shufflevector::*;
mod sitofp;
pub use sitofp::*;
mod srem;
pub use srem::*;
mod store;
pub use store::*;
mod sub;
pub use sub::*;
mod switch;
pub use switch::*;
mod trunc;
pub use trunc::*;
mod udiv;
pub use udiv::*;
mod uitofp;
pub use uitofp::*;
mod unreachable;
pub use unreachable::*;
mod urem;
pub use urem::*;
mod va_arg;
pub use va_arg::*;
mod xor;
pub use xor::*;
mod zext;
pub use zext::*;

/// The `llvm` dialect.
#[mlir::dialect(
    "llvm",
    ops = [ACosOp, AShrOp, ASinOp, ATan2Op, ATanOp, AbsOp, AddOp, AddrSpaceCastOp, AddressOfOp, AliasOp, AllocaOp, AndOp, Annotation, ArithmeticFenceOp, AssumeOp, AtomicCmpXchgOp, AtomicRMWOp, BitReverseOp, BitcastOp, BlockAddressOp, BlockTagOp, BrOp, ByteSwapOp, CallIntrinsicOp, CallOp, ComdatOp, ComdatSelectorOp, CondBrOp, ConstantOp, ConstrainedFAddIntr, ConstrainedFDivIntr, ConstrainedFMAIntr, ConstrainedFMulAddIntr, ConstrainedFMulIntr, ConstrainedFPExtIntr, ConstrainedFPTruncIntr, ConstrainedFRemIntr, ConstrainedFSubIntr, ConstrainedSIToFP, ConstrainedUIToFP, CopySignOp, CoroAlignOp, CoroBeginOp, CoroEndOp, CoroFreeOp, CoroIdOp, CoroPromiseOp, CoroResumeOp, CoroSaveOp, CoroSizeOp, CoroSuspendOp, CosOp, CoshOp, CountLeadingZerosOp, CountTrailingZerosOp, CtPopOp, DSOLocalEquivalentOp, DbgDeclareOp, DbgLabelOp, DbgValueOp, DebugTrap, EhTypeidForOp, Exp10Op, Exp2Op, ExpOp, ExpectOp, ExpectWithProbabilityOp, ExtractElementOp, ExtractValueOp, FAbsOp, FAddOp, FCeilOp, FCmpOp, FDivOp, FFloorOp, FMAOp, FMulAddOp, FMulOp, FNegOp, FPExtOp, FPToSIOp, FPToUIOp, FPTruncOp, FRemOp, FSubOp, FTruncOp, FakeUseOp, FenceOp, FractionExpOp, FreezeOp, FshlOp, FshrOp, GEPOp, GetActiveLaneMaskOp, GlobalCtorsOp, GlobalDtorsOp, GlobalOp, ICmpOp, IFuncOp, IndirectBrOp, InlineAsmOp, InsertElementOp, InsertValueOp, IntToPtrOp, InvariantEndOp, InvariantStartOp, InvokeOp, IsConstantOp, IsFPClass, LLVMFuncOp, LShrOp, LandingpadOp, LaunderInvariantGroupOp, LifetimeEndOp, LifetimeStartOp, LinkerOptionsOp, LlrintOp, LlroundOp, LoadExpOp, LoadOp, Log10Op, Log2Op, LogOp, LrintOp, LroundOp, MaskedLoadOp, MaskedStoreOp, MatrixColumnMajorLoadOp, MatrixColumnMajorStoreOp, MatrixMultiplyOp, MatrixTransposeOp, MaxNumOp, MaximumOp, MemcpyInlineOp, MemcpyOp, MemmoveOp, MemsetInlineOp, MemsetOp, MetadataAsValueOp, MinNumOp, MinimumOp, ModuleFlagsOp, MulOp, NamedMetadataOp, NearbyintOp, NoAliasScopeDeclOp, NoneTokenOp, OrOp, PoisonOp, PowIOp, PowOp, Prefetch, PtrAnnotation, PtrMaskOp, PtrToAddrOp, PtrToIntOp, ResumeOp, ReturnOp, RintOp, RoundEvenOp, RoundOp, SAddSat, SAddWithOverflowOp, SCmpOp, SDivOp, SExtOp, SIToFPOp, SMaxOp, SMinOp, SMulWithOverflowOp, SRemOp, SSACopyOp, SSHLSat, SSubSat, SSubWithOverflowOp, SelectOp, ShlOp, ShuffleVectorOp, SinOp, SincosOp, SinhOp, SqrtOp, StackRestoreOp, StackSaveOp, StepVectorOp, StoreOp, StripInvariantGroupOp, SubOp, SwitchOp, TanOp, TanhOp, ThreadlocalAddressOp, Trap, TruncOp, UAddSat, UAddWithOverflowOp, UBSanTrap, UCmpOp, UDivOp, UIToFPOp, UMaxOp, UMinOp, UMulWithOverflowOp, URemOp, USHLSat, USubSat, USubWithOverflowOp, UndefOp, UnreachableOp, VPAShrOp, VPAddOp, VPAndOp, VPFAddOp, VPFDivOp, VPFMulAddOp, VPFMulOp, VPFNegOp, VPFPExtOp, VPFPToSIOp, VPFPToUIOp, VPFPTruncOp, VPFRemOp, VPFSubOp, VPFmaOp, VPIntToPtrOp, VPLShrOp, VPLoadOp, VPMergeMinOp, VPMulOp, VPOrOp, VPPtrToIntOp, VPReduceAddOp, VPReduceAndOp, VPReduceFAddOp, VPReduceFMaxOp, VPReduceFMinOp, VPReduceFMulOp, VPReduceMulOp, VPReduceOrOp, VPReduceSMaxOp, VPReduceSMinOp, VPReduceUMaxOp, VPReduceUMinOp, VPReduceXorOp, VPSDivOp, VPSExtOp, VPSIToFPOp, VPSMaxOp, VPSMinOp, VPSRemOp, VPSelectMinOp, VPShlOp, VPStoreOp, VPStridedLoadOp, VPStridedStoreOp, VPSubOp, VPTruncOp, VPUDivOp, VPUIToFPOp, VPUMaxOp, VPUMinOp, VPURemOp, VPXorOp, VPZExtOp, VaArgOp, VaCopyOp, VaEndOp, VaStartOp, VarAnnotation, XOrOp, ZExtOp, ZeroOp, masked_compressstore, masked_expandload, masked_gather, masked_scatter, vector_deinterleave2, vector_extract, vector_insert, vector_interleave2, vector_reduce_add, vector_reduce_and, vector_reduce_fadd, vector_reduce_fmax, vector_reduce_fmaximum, vector_reduce_fmin, vector_reduce_fminimum, vector_reduce_fmul, vector_reduce_mul, vector_reduce_or, vector_reduce_smax, vector_reduce_smin, vector_reduce_umax, vector_reduce_umin, vector_reduce_xor, vscale],
    materializer
)]
pub struct LlvmDialect;

// the dialect's verification rules (registered with the dialect by MlirOpt::upstream)
mod _verify;
pub(crate) use _verify::Llvm as Rules;

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept llvm_combined_0 {
            input: r#"llvm.func @_QQmain() {
  %0 = llvm.mlir.constant(0 : index) : i64
  %1 = llvm.mlir.constant(5 : index) : i64
  %2 = llvm.mlir.constant(1 : index) : i64
  %3 = llvm.mlir.constant(1 : i64) : i64
  %4 = llvm.alloca %3 x i32 : (i64) -> !llvm.ptr
  omp.taskgroup   {
    %5 = llvm.trunc %2 : i64 to i32
    llvm.br ^bb1(%5, %1 : i32, i64)
  ^bb1(%6: i32, %7: i64):  // 2 preds: ^bb0, ^bb2
    %8 = llvm.icmp "sgt" %7, %0 : i64
    llvm.cond_br %8, ^bb2, ^bb3
  ^bb2:  // pred: ^bb1
    llvm.store %6, %4 : i32, !llvm.ptr
    omp.task   {
      llvm.call @_QFPdo_work(%4) : (!llvm.ptr) -> ()
      omp.terminator
    }
    %9 = llvm.load %4 : !llvm.ptr -> i32
    %10 = llvm.add %9, %5  : i32
    %11 = llvm.sub %7, %2  : i64
    llvm.br ^bb1(%10, %11 : i32, i64)
  ^bb3:  // pred: ^bb1
    llvm.store %6, %4 : i32, !llvm.ptr
    omp.terminator
  }
  llvm.return
}
llvm.func @_QFPdo_work(%arg0: !llvm.ptr {fir.bindc_name = "i"}) {
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @_QQmain() {
    %0 = llvm.mlir.constant(0 : index) : i64
    %1 = llvm.mlir.constant(5 : index) : i64
    %2 = llvm.mlir.constant(1 : index) : i64
    %3 = llvm.mlir.constant(1 : i64) : i64
    %4 = llvm.alloca %3 x i32 : (i64) -> !llvm.ptr
    omp.taskgroup {
      %5 = llvm.trunc %2 : i64 to i32
      llvm.br ^bb1(%5, %1 : i32, i64)
    ^bb1(%6: i32, %7: i64):  // 2 preds: ^bb0, ^bb2
      %8 = llvm.icmp "sgt" %7, %0 : i64
      llvm.cond_br %8, ^bb2, ^bb3
    ^bb2:  // pred: ^bb1
      llvm.store %6, %4 : i32, !llvm.ptr
      omp.task {
        llvm.call @_QFPdo_work(%4) : (!llvm.ptr) -> ()
        omp.terminator
      }
      %9 = llvm.load %4 : !llvm.ptr -> i32
      %10 = llvm.add %9, %5 : i32
      %11 = llvm.sub %7, %2 : i64
      llvm.br ^bb1(%10, %11 : i32, i64)
    ^bb3:  // pred: ^bb1
      llvm.store %6, %4 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
  llvm.func @_QFPdo_work(%arg0: !llvm.ptr {fir.bindc_name = "i"}) {
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QQmain", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
    %1 = "llvm.mlir.constant"() <{value = 5 : index}> : () -> i64
    %2 = "llvm.mlir.constant"() <{value = 1 : index}> : () -> i64
    %3 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %4 = "llvm.alloca"(%3) <{elem_type = i32}> : (i64) -> !llvm.ptr
    "omp.taskgroup"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> ({
      %5 = "llvm.trunc"(%2) <{overflowFlags = 0 : i32}> : (i64) -> i32
      "llvm.br"(%5, %1)[^bb1] : (i32, i64) -> ()
    ^bb1(%6: i32, %7: i64):  // 2 preds: ^bb0, ^bb2
      %8 = "llvm.icmp"(%7, %0) <{predicate = 4 : i64}> : (i64, i64) -> i1
      "llvm.cond_br"(%8)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb2:  // pred: ^bb1
      "llvm.store"(%6, %4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.task"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        "llvm.call"(%4) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_QFPdo_work, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      %9 = "llvm.load"(%4) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %10 = "llvm.add"(%9, %5) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      %11 = "llvm.sub"(%7, %2) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      "llvm.br"(%10, %11)[^bb1] : (i32, i64) -> ()
    ^bb3:  // pred: ^bb1
      "llvm.store"(%6, %4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{fir.bindc_name = "i"}], function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QFPdo_work", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_combined_1 {
            input: r#"llvm.func @supported_operations(%arg0: !llvm.ptr {llvm.noalias}, %arg1: !llvm.ptr {llvm.noalias}) {
  %0 = llvm.mlir.constant(5 : i64) : i32
  llvm.store %0, %arg1 : i32, !llvm.ptr
  %1 = llvm.load %arg1 : !llvm.ptr -> i32
  "llvm.intr.memcpy"(%arg0, %arg1, %1) <{ isVolatile = false }> : (!llvm.ptr, !llvm.ptr, i32) -> ()
  "llvm.intr.memmove"(%arg0, %arg1, %1) <{ isVolatile = false }> : (!llvm.ptr, !llvm.ptr, i32) -> ()
  "llvm.intr.memcpy.inline"(%arg0, %arg1) <{ isVolatile = false, len = 4 : i32}> : (!llvm.ptr, !llvm.ptr) -> ()
  %2 = llvm.trunc %0 : i32 to i8
  "llvm.intr.memset"(%arg0, %2, %1) <{ isVolatile = false}> : (!llvm.ptr, i8, i32) -> ()
  %3 = llvm.cmpxchg %arg0, %0, %1 seq_cst seq_cst : !llvm.ptr, i32
  %4 = llvm.atomicrmw add %arg0, %0 seq_cst : !llvm.ptr, i32
  llvm.return
}

llvm.func @bar(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr) {
  llvm.call @supported_operations(%arg0, %arg2) : (!llvm.ptr, !llvm.ptr) -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @supported_operations(%arg0: !llvm.ptr {llvm.noalias}, %arg1: !llvm.ptr {llvm.noalias}) {
    %0 = llvm.mlir.constant(5 : i64) : i32
    llvm.store %0, %arg1 : i32, !llvm.ptr
    %1 = llvm.load %arg1 : !llvm.ptr -> i32
    "llvm.intr.memcpy"(%arg0, %arg1, %1) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    "llvm.intr.memmove"(%arg0, %arg1, %1) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    "llvm.intr.memcpy.inline"(%arg0, %arg1) <{isVolatile = false, len = 4 : i32}> : (!llvm.ptr, !llvm.ptr) -> ()
    %2 = llvm.trunc %0 : i32 to i8
    "llvm.intr.memset"(%arg0, %2, %1) <{isVolatile = false}> : (!llvm.ptr, i8, i32) -> ()
    %3 = llvm.cmpxchg %arg0, %0, %1 seq_cst seq_cst : !llvm.ptr, i32
    %4 = llvm.atomicrmw add %arg0, %0 seq_cst : !llvm.ptr, i32
    llvm.return
  }
  llvm.func @bar(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr) {
    llvm.call @supported_operations(%arg0, %arg2) : (!llvm.ptr, !llvm.ptr) -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{llvm.noalias}, {llvm.noalias}], function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "supported_operations", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: !llvm.ptr, %arg4: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 5 : i64}> : () -> i32
    "llvm.store"(%0, %arg4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %1 = "llvm.load"(%arg4) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.intr.memcpy"(%arg3, %arg4, %1) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    "llvm.intr.memmove"(%arg3, %arg4, %1) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    "llvm.intr.memcpy.inline"(%arg3, %arg4) <{isVolatile = false, len = 4 : i32}> : (!llvm.ptr, !llvm.ptr) -> ()
    %2 = "llvm.trunc"(%0) <{overflowFlags = 0 : i32}> : (i32) -> i8
    "llvm.intr.memset"(%arg3, %2, %1) <{isVolatile = false}> : (!llvm.ptr, i8, i32) -> ()
    %3 = "llvm.cmpxchg"(%arg3, %0, %1) <{failure_ordering = 7 : i64, success_ordering = 7 : i64}> : (!llvm.ptr, i32, i32) -> !llvm.struct<(i32, i1)>
    %4 = "llvm.atomicrmw"(%arg3, %0) <{bin_op = 1 : i64, ordering = 7 : i64}> : (!llvm.ptr, i32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "bar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr):
    "llvm.call"(%arg0, %arg2) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @supported_operations, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 2, 0>}> : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_combined_2 {
            input: r#"llvm.func @alloca_with_lifetime(%cond: i1) -> f32 {
  %0 = llvm.mlir.constant(4 : i32) : i32
  %1 = llvm.alloca %0 x f32 : (i32) -> !llvm.ptr
  llvm.intr.lifetime.start %1 : !llvm.ptr
  %2 = llvm.load %1 : !llvm.ptr -> f32
  llvm.intr.lifetime.end %1 : !llvm.ptr
  %3 = llvm.fadd %2, %2 : f32
  llvm.return %3 : f32
}

llvm.func @test_inline(%cond0 : i1, %cond1 : i1, %funcArg : f32) -> f32 {
  llvm.cond_br %cond0, ^bb1, ^bb2
^bb1:
  %0 = llvm.call @alloca_with_lifetime(%cond1) : (i1) -> f32
  llvm.br ^bb3(%0: f32)
^bb2:
  llvm.br ^bb3(%funcArg: f32)
^bb3(%blockArg: f32):
  llvm.return %blockArg : f32
}
"#,
            custom: r#"module {
  llvm.func @alloca_with_lifetime(%arg0: i1) -> f32 {
    %0 = llvm.mlir.constant(4 : i32) : i32
    %1 = llvm.alloca %0 x f32 : (i32) -> !llvm.ptr
    llvm.intr.lifetime.start %1 : !llvm.ptr
    %2 = llvm.load %1 : !llvm.ptr -> f32
    llvm.intr.lifetime.end %1 : !llvm.ptr
    %3 = llvm.fadd %2, %2 : f32
    llvm.return %3 : f32
  }
  llvm.func @test_inline(%arg0: i1, %arg1: i1, %arg2: f32) -> f32 {
    llvm.cond_br %arg0, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    %0 = llvm.call @alloca_with_lifetime(%arg1) : (i1) -> f32
    llvm.br ^bb3(%0 : f32)
  ^bb2:  // pred: ^bb0
    llvm.br ^bb3(%arg2 : f32)
  ^bb3(%1: f32):  // 2 preds: ^bb1, ^bb2
    llvm.return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (i1)>, linkage = #llvm.linkage<external>, sym_name = "alloca_with_lifetime", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: i1):
    %2 = "llvm.mlir.constant"() <{value = 4 : i32}> : () -> i32
    %3 = "llvm.alloca"(%2) <{elem_type = f32}> : (i32) -> !llvm.ptr
    "llvm.intr.lifetime.start"(%3) : (!llvm.ptr) -> ()
    %4 = "llvm.load"(%3) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
    "llvm.intr.lifetime.end"(%3) : (!llvm.ptr) -> ()
    %5 = "llvm.fadd"(%4, %4) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    "llvm.return"(%5) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (i1, i1, f32)>, linkage = #llvm.linkage<external>, sym_name = "test_inline", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i1, %arg1: i1, %arg2: f32):
    "llvm.cond_br"(%arg0)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    %0 = "llvm.call"(%arg1) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @alloca_with_lifetime, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i1) -> f32
    "llvm.br"(%0)[^bb3] : (f32) -> ()
  ^bb2:  // pred: ^bb0
    "llvm.br"(%arg2)[^bb3] : (f32) -> ()
  ^bb3(%1: f32):  // 2 preds: ^bb1, ^bb2
    "llvm.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_0 {
            input: r#"omp.private {type = private} @simple_var.privatizer : i32

llvm.func @target_map_single_private() attributes {fir.internal_name = "_QPtarget_map_single_private"} {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %1 = llvm.alloca %0 x i32 {bindc_name = "simple_var"} : (i64) -> !llvm.ptr
  %3 = llvm.alloca %0 x i32 {bindc_name = "a"} : (i64) -> !llvm.ptr
  %4 = llvm.mlir.constant(2 : i32) : i32
  llvm.store %4, %3 : i32, !llvm.ptr
  %5 = omp.map.info var_ptr(%3 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr {name = "a"}
  omp.target kernel_type(generic) map_entries(%5 -> %arg0 : !llvm.ptr) private(@simple_var.privatizer %1 -> %arg1 : !llvm.ptr) {
    %6 = llvm.mlir.constant(10 : i32) : i32
    %7 = llvm.load %arg0 : !llvm.ptr -> i32
    %8 = llvm.add %7, %6 : i32
    llvm.store %8, %arg1 : i32, !llvm.ptr
    omp.terminator
  }
  llvm.return
}

omp.private {type = private} @n.privatizer : f32

llvm.func @target_map_2_privates() attributes {fir.internal_name = "_QPtarget_map_2_privates"} {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %1 = llvm.alloca %0 x i32 {bindc_name = "simple_var"} : (i64) -> !llvm.ptr
  %3 = llvm.alloca %0 x f32 {bindc_name = "n"} : (i64) -> !llvm.ptr
  %5 = llvm.alloca %0 x i32 {bindc_name = "a"} : (i64) -> !llvm.ptr
  %6 = llvm.mlir.constant(2 : i32) : i32
  llvm.store %6, %5 : i32, !llvm.ptr
  %7 = omp.map.info var_ptr(%5 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr {name = "a"}
  omp.target kernel_type(generic) map_entries(%7 -> %arg0 : !llvm.ptr) private(@simple_var.privatizer %1 -> %arg1, @n.privatizer %3 -> %arg2 : !llvm.ptr, !llvm.ptr) {
    %8 = llvm.mlir.constant(1.100000e+01 : f32) : f32
    %9 = llvm.mlir.constant(10 : i32) : i32
    %10 = llvm.load %arg0 : !llvm.ptr -> i32
    %11 = llvm.add %10, %9 : i32
    llvm.store %11, %arg1 : i32, !llvm.ptr
    %12 = llvm.load %arg1 : !llvm.ptr -> i32
    %13 = llvm.sitofp %12 : i32 to f32
    %14 = llvm.fadd %13, %8  {fastmathFlags = #llvm.fastmath<contract>} : f32
    llvm.store %14, %arg2 : f32, !llvm.ptr
    omp.terminator
  }
  llvm.return
}


// An entirely artifical privatizer that is meant to check multi-block
// privatizers. The idea here is to prove that we set the correct
// insertion points for the builder when generating, first, LLVM IR for the
// privatizer and then for the actual target region.
omp.private {type = private} @multi_block.privatizer : f32 init {
^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
  llvm.br ^bb1

^bb1:
  omp.yield(%arg1 : !llvm.ptr)
}

llvm.func @target_op_private_multi_block(%arg0: !llvm.ptr) {
  omp.target kernel_type(generic) private(@multi_block.privatizer %arg0 -> %arg2 : !llvm.ptr) {
    %0 = llvm.load %arg2 : !llvm.ptr -> f32
    omp.terminator
  }
  llvm.return
}

// Descriptors are needed for CHARACTER arrays and their type is
// !fir.boxchar<KIND>. When such arrays are used in the private construct, the
// privatizer takes a !fir.boxchar<KIND> as input. This type is lowered to
// !llvm.struct<(ptr, i64)>. This is unique because with other types of data,
// typically, the privatizer funtion takes a !llvm.ptr. Now, on the host side,
// we map the descriptor using the map clause of the omp.target op. Map clauses
// take only !llvm.ptr types. This means, we have a case where the descriptor is
// mapped by its pointer whereas the privatizer function expects the descriptor
// by value. So, we have this test to ensure that the compiler correctly loads
// from the mapped pointer before passing that to the privatizer function.
omp.private {type = private} @_QFtarget_boxcharEchar_var_private_boxchar_c8xU : !llvm.struct<(ptr, i64)> init {
^bb0(%arg0: !llvm.struct<(ptr, i64)>, %arg1: !llvm.struct<(ptr, i64)>):
  %0 = llvm.extractvalue %arg0[0] : !llvm.struct<(ptr, i64)>
  %1 = llvm.extractvalue %arg0[1] : !llvm.struct<(ptr, i64)>
  %2 = llvm.mlir.constant(1 : i64) : i64
  %3 = llvm.alloca %1 x i8 {bindc_name = "char_var", pinned} : (i64) -> !llvm.ptr
  %4 = llvm.mlir.undef : !llvm.struct<(ptr, i64)>
  %5 = llvm.insertvalue %3, %4[0] : !llvm.struct<(ptr, i64)>
  %6 = llvm.insertvalue %1, %5[1] : !llvm.struct<(ptr, i64)>
  omp.yield(%6 : !llvm.struct<(ptr, i64)>)
}
llvm.func @target_boxchar_(%arg0: !llvm.ptr {fir.bindc_name = "l"}) attributes {fir.internal_name = "_QPtarget_boxchar"} {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %1 = llvm.alloca %0 x i32 {bindc_name = "mapped_var"} : (i64) -> !llvm.ptr
  %3 = llvm.alloca %0 x !llvm.struct<(ptr, i64)> : (i64) -> !llvm.ptr
  %4 = llvm.mlir.constant(0 : i64) : i64
  %5 = llvm.load %arg0 : !llvm.ptr -> i64
  %6 = llvm.icmp "sgt" %5, %4 : i64
  %7 = llvm.select %6, %5, %4 : i1, i64
  %9 = llvm.alloca %7 x i8 {bindc_name = "char_var"} : (i64) -> !llvm.ptr
  %10 = llvm.mlir.undef : !llvm.struct<(ptr, i64)>
  %11 = llvm.insertvalue %9, %10[0] : !llvm.struct<(ptr, i64)>
  %12 = llvm.insertvalue %7, %11[1] : !llvm.struct<(ptr, i64)>
  %13 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(implicit, exit_release_or_enter_alloc) capture(ByCopy) -> !llvm.ptr {name = "mapped_var"}
  llvm.store %12, %3 : !llvm.struct<(ptr, i64)>, !llvm.ptr
  %14 = omp.map.info var_ptr(%3 : !llvm.ptr, !llvm.struct<(ptr, i64)>) map_clauses(to) capture(ByRef) -> !llvm.ptr
  omp.target kernel_type(generic) map_entries(%13 -> %arg1, %14 -> %arg2 : !llvm.ptr, !llvm.ptr) private(@_QFtarget_boxcharEchar_var_private_boxchar_c8xU %12 -> %arg3 [map_idx=1] : !llvm.struct<(ptr, i64)>) {
    %15 = llvm.mlir.constant(0 : index) : i64
    %16 = llvm.mlir.constant(32 : i8) : i8
    %17 = llvm.mlir.constant(1 : index) : i64
    %18 = llvm.mlir.constant(false) : i1
    %19 = llvm.mlir.constant(5 : index) : i64
    %20 = llvm.mlir.constant(5 : i32) : i32
    %21 = llvm.extractvalue %arg3[0] : !llvm.struct<(ptr, i64)>
    %22 = llvm.extractvalue %arg3[1] : !llvm.struct<(ptr, i64)>
    llvm.store %20, %arg1 : i32, !llvm.ptr
    %23 = llvm.mlir.addressof @_QQclX68656C6C6F : !llvm.ptr
    %24 = llvm.icmp "slt" %22, %19 : i64
    %25 = llvm.select %24, %22, %19 : i1, i64
    llvm.call @llvm.memmove.p0.p0.i64(%21, %23, %25, %18) : (!llvm.ptr, !llvm.ptr, i64, i1) -> ()
    %26 = llvm.sub %22, %17 : i64
    %27 = llvm.mlir.undef : !llvm.array<1 x i8>
    %28 = llvm.insertvalue %16, %27[0] : !llvm.array<1 x i8>
    %29 = llvm.sub %26, %25 : i64
    %30 = llvm.add %29, %17 : i64
    llvm.br ^bb1(%25, %30 : i64, i64)
  ^bb1(%31: i64, %32: i64):  // 2 preds: ^bb0, ^bb2
    %33 = llvm.icmp "sgt" %32, %15 : i64
    llvm.cond_br %33, ^bb2, ^bb3
  ^bb2:  // pred: ^bb1
    %34 = llvm.getelementptr %21[%31] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.array<1 x i8>
    llvm.store %28, %34 : !llvm.array<1 x i8>, !llvm.ptr
    %35 = llvm.add %31, %17 : i64
    %36 = llvm.sub %32, %17 : i64
    llvm.br ^bb1(%35, %36 : i64, i64)
  ^bb3:  // pred: ^bb1
    omp.terminator
  }
  llvm.return
}
llvm.mlir.global linkonce constant @_QQclX68656C6C6F() comdat(@__llvm_comdat::@_QQclX68656C6C6F) {addr_space = 0 : i32} : !llvm.array<5 x i8> {
  %0 = llvm.mlir.constant("hello") : !llvm.array<5 x i8>
  llvm.return %0 : !llvm.array<5 x i8>
}
llvm.comdat @__llvm_comdat {
  llvm.comdat_selector @_QQclX68656C6C6F any
}
llvm.func @llvm.memmove.p0.p0.i64(!llvm.ptr, !llvm.ptr, i64, i1) attributes {sym_visibility = "private"}



omp.private {type = firstprivate} @sf.firstprivate : f32 copy {
^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
  %0 = llvm.load %arg0 : !llvm.ptr -> f32
  llvm.store %0, %arg1 : f32, !llvm.ptr
  omp.yield(%arg1 : !llvm.ptr)
}
omp.private {type = firstprivate} @sv.firstprivate : i32 copy {
^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
  %0 = llvm.load %arg0 : !llvm.ptr -> i32
  llvm.store %0, %arg1 : i32, !llvm.ptr
  omp.yield(%arg1 : !llvm.ptr)
}
llvm.func @target_firstprivate_() attributes {fir.internal_name = "_QPtarget_firstprivate"} {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %sv = llvm.alloca %0 x i32 {bindc_name = "sv"} : (i64) -> !llvm.ptr
  %sf = llvm.alloca %0 x f32 {bindc_name = "sf"} : (i64) -> !llvm.ptr
  %6 = omp.map.info var_ptr(%sv : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr
  %7 = omp.map.info var_ptr(%sf : !llvm.ptr, f32) map_clauses(to) capture(ByRef) -> !llvm.ptr
  omp.target kernel_type(generic) map_entries(%6 -> %arg0, %7 -> %arg1 : !llvm.ptr, !llvm.ptr) private(@sv.firstprivate %sv -> %arg2 [map_idx=0], @sf.firstprivate %sf -> %arg3 [map_idx=1] : !llvm.ptr, !llvm.ptr) {
    %8 = llvm.mlir.constant(2.000000e+00 : f64) : f64
    %9 = llvm.mlir.constant(10 : i32) : i32
    %10 = llvm.load %arg2 : !llvm.ptr -> i32
    %11 = llvm.add %10, %9 : i32
    llvm.store %11, %arg2 : i32, !llvm.ptr
    %12 = llvm.load %arg3 : !llvm.ptr -> f32
    %13 = llvm.fpext %12 : f32 to f64
    %14 = llvm.fadd %13, %8 {fastmathFlags = #llvm.fastmath<contract>} : f64
    %15 = llvm.fptrunc %14 : f64 to f32
    llvm.store %15, %arg3 : f32, !llvm.ptr
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  omp.private {type = private} @simple_var.privatizer : i32
  llvm.func @target_map_single_private() attributes {fir.internal_name = "_QPtarget_map_single_private"} {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "simple_var"} : (i64) -> !llvm.ptr
    %2 = llvm.alloca %0 x i32 {bindc_name = "a"} : (i64) -> !llvm.ptr
    %3 = llvm.mlir.constant(2 : i32) : i32
    llvm.store %3, %2 : i32, !llvm.ptr
    %4 = omp.map.info var_ptr(%2 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr {name = "a"}
    omp.target kernel_type(generic) map_entries(%4 -> %arg0 : !llvm.ptr) private(@simple_var.privatizer %1 -> %arg1 : !llvm.ptr) {
      %5 = llvm.mlir.constant(10 : i32) : i32
      %6 = llvm.load %arg0 : !llvm.ptr -> i32
      %7 = llvm.add %6, %5 : i32
      llvm.store %7, %arg1 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
  omp.private {type = private} @n.privatizer : f32
  llvm.func @target_map_2_privates() attributes {fir.internal_name = "_QPtarget_map_2_privates"} {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "simple_var"} : (i64) -> !llvm.ptr
    %2 = llvm.alloca %0 x f32 {bindc_name = "n"} : (i64) -> !llvm.ptr
    %3 = llvm.alloca %0 x i32 {bindc_name = "a"} : (i64) -> !llvm.ptr
    %4 = llvm.mlir.constant(2 : i32) : i32
    llvm.store %4, %3 : i32, !llvm.ptr
    %5 = omp.map.info var_ptr(%3 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr {name = "a"}
    omp.target kernel_type(generic) map_entries(%5 -> %arg0 : !llvm.ptr) private(@simple_var.privatizer %1 -> %arg1, @n.privatizer %2 -> %arg2 : !llvm.ptr, !llvm.ptr) {
      %6 = llvm.mlir.constant(1.100000e+01 : f32) : f32
      %7 = llvm.mlir.constant(10 : i32) : i32
      %8 = llvm.load %arg0 : !llvm.ptr -> i32
      %9 = llvm.add %8, %7 : i32
      llvm.store %9, %arg1 : i32, !llvm.ptr
      %10 = llvm.load %arg1 : !llvm.ptr -> i32
      %11 = llvm.sitofp %10 : i32 to f32
      %12 = llvm.fadd %11, %6 {fastmathFlags = #llvm.fastmath<contract>} : f32
      llvm.store %12, %arg2 : f32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
  omp.private {type = private} @multi_block.privatizer : f32 init {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    llvm.br ^bb1
  ^bb1:  // pred: ^bb0
    omp.yield(%arg1 : !llvm.ptr)
  }
  llvm.func @target_op_private_multi_block(%arg0: !llvm.ptr) {
    omp.target kernel_type(generic) private(@multi_block.privatizer %arg0 -> %arg1 : !llvm.ptr) {
      %0 = llvm.load %arg1 : !llvm.ptr -> f32
      omp.terminator
    }
    llvm.return
  }
  omp.private {type = private} @_QFtarget_boxcharEchar_var_private_boxchar_c8xU : !llvm.struct<(ptr, i64)> init {
  ^bb0(%arg0: !llvm.struct<(ptr, i64)>, %arg1: !llvm.struct<(ptr, i64)>):
    %0 = llvm.extractvalue %arg0[0] : !llvm.struct<(ptr, i64)> 
    %1 = llvm.extractvalue %arg0[1] : !llvm.struct<(ptr, i64)> 
    %2 = llvm.mlir.constant(1 : i64) : i64
    %3 = llvm.alloca %1 x i8 {bindc_name = "char_var", pinned} : (i64) -> !llvm.ptr
    %4 = llvm.mlir.undef : !llvm.struct<(ptr, i64)>
    %5 = llvm.insertvalue %3, %4[0] : !llvm.struct<(ptr, i64)> 
    %6 = llvm.insertvalue %1, %5[1] : !llvm.struct<(ptr, i64)> 
    omp.yield(%6 : !llvm.struct<(ptr, i64)>)
  }
  llvm.func @target_boxchar_(%arg0: !llvm.ptr {fir.bindc_name = "l"}) attributes {fir.internal_name = "_QPtarget_boxchar"} {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "mapped_var"} : (i64) -> !llvm.ptr
    %2 = llvm.alloca %0 x !llvm.struct<(ptr, i64)> : (i64) -> !llvm.ptr
    %3 = llvm.mlir.constant(0 : i64) : i64
    %4 = llvm.load %arg0 : !llvm.ptr -> i64
    %5 = llvm.icmp "sgt" %4, %3 : i64
    %6 = llvm.select %5, %4, %3 : i1, i64
    %7 = llvm.alloca %6 x i8 {bindc_name = "char_var"} : (i64) -> !llvm.ptr
    %8 = llvm.mlir.undef : !llvm.struct<(ptr, i64)>
    %9 = llvm.insertvalue %7, %8[0] : !llvm.struct<(ptr, i64)> 
    %10 = llvm.insertvalue %6, %9[1] : !llvm.struct<(ptr, i64)> 
    %11 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(implicit) capture(ByCopy) -> !llvm.ptr {name = "mapped_var"}
    llvm.store %10, %2 : !llvm.struct<(ptr, i64)>, !llvm.ptr
    %12 = omp.map.info var_ptr(%2 : !llvm.ptr, !llvm.struct<(ptr, i64)>) map_clauses(to) capture(ByRef) -> !llvm.ptr
    omp.target kernel_type(generic) map_entries(%11 -> %arg1, %12 -> %arg2 : !llvm.ptr, !llvm.ptr) private(@_QFtarget_boxcharEchar_var_private_boxchar_c8xU %10 -> %arg3 [map_idx=1] : !llvm.struct<(ptr, i64)>) {
      %13 = llvm.mlir.constant(0 : index) : i64
      %14 = llvm.mlir.constant(32 : i8) : i8
      %15 = llvm.mlir.constant(1 : index) : i64
      %16 = llvm.mlir.constant(false) : i1
      %17 = llvm.mlir.constant(5 : index) : i64
      %18 = llvm.mlir.constant(5 : i32) : i32
      %19 = llvm.extractvalue %arg3[0] : !llvm.struct<(ptr, i64)> 
      %20 = llvm.extractvalue %arg3[1] : !llvm.struct<(ptr, i64)> 
      llvm.store %18, %arg1 : i32, !llvm.ptr
      %21 = llvm.mlir.addressof @_QQclX68656C6C6F : !llvm.ptr
      %22 = llvm.icmp "slt" %20, %17 : i64
      %23 = llvm.select %22, %20, %17 : i1, i64
      llvm.call @llvm.memmove.p0.p0.i64(%19, %21, %23, %16) : (!llvm.ptr, !llvm.ptr, i64, i1) -> ()
      %24 = llvm.sub %20, %15 : i64
      %25 = llvm.mlir.undef : !llvm.array<1 x i8>
      %26 = llvm.insertvalue %14, %25[0] : !llvm.array<1 x i8> 
      %27 = llvm.sub %24, %23 : i64
      %28 = llvm.add %27, %15 : i64
      llvm.br ^bb1(%23, %28 : i64, i64)
    ^bb1(%29: i64, %30: i64):  // 2 preds: ^bb0, ^bb2
      %31 = llvm.icmp "sgt" %30, %13 : i64
      llvm.cond_br %31, ^bb2, ^bb3
    ^bb2:  // pred: ^bb1
      %32 = llvm.getelementptr %19[%29] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.array<1 x i8>
      llvm.store %26, %32 : !llvm.array<1 x i8>, !llvm.ptr
      %33 = llvm.add %29, %15 : i64
      %34 = llvm.sub %30, %15 : i64
      llvm.br ^bb1(%33, %34 : i64, i64)
    ^bb3:  // pred: ^bb1
      omp.terminator
    }
    llvm.return
  }
  llvm.mlir.global linkonce constant @_QQclX68656C6C6F() comdat(@__llvm_comdat::@_QQclX68656C6C6F) {addr_space = 0 : i32} : !llvm.array<5 x i8> {
    %0 = llvm.mlir.constant("hello") : !llvm.array<5 x i8>
    llvm.return %0 : !llvm.array<5 x i8>
  }
  llvm.comdat @__llvm_comdat {
    llvm.comdat_selector @_QQclX68656C6C6F any
  }
  llvm.func @llvm.memmove.p0.p0.i64(!llvm.ptr, !llvm.ptr, i64, i1) attributes {sym_visibility = "private"}
  omp.private {type = firstprivate} @sf.firstprivate : f32 copy {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = llvm.load %arg0 : !llvm.ptr -> f32
    llvm.store %0, %arg1 : f32, !llvm.ptr
    omp.yield(%arg1 : !llvm.ptr)
  }
  omp.private {type = firstprivate} @sv.firstprivate : i32 copy {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = llvm.load %arg0 : !llvm.ptr -> i32
    llvm.store %0, %arg1 : i32, !llvm.ptr
    omp.yield(%arg1 : !llvm.ptr)
  }
  llvm.func @target_firstprivate_() attributes {fir.internal_name = "_QPtarget_firstprivate"} {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "sv"} : (i64) -> !llvm.ptr
    %2 = llvm.alloca %0 x f32 {bindc_name = "sf"} : (i64) -> !llvm.ptr
    %3 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr
    %4 = omp.map.info var_ptr(%2 : !llvm.ptr, f32) map_clauses(to) capture(ByRef) -> !llvm.ptr
    omp.target kernel_type(generic) map_entries(%3 -> %arg0, %4 -> %arg1 : !llvm.ptr, !llvm.ptr) private(@sv.firstprivate %1 -> %arg2 [map_idx=0], @sf.firstprivate %2 -> %arg3 [map_idx=1] : !llvm.ptr, !llvm.ptr) {
      %5 = llvm.mlir.constant(2.000000e+00 : f64) : f64
      %6 = llvm.mlir.constant(10 : i32) : i32
      %7 = llvm.load %arg2 : !llvm.ptr -> i32
      %8 = llvm.add %7, %6 : i32
      llvm.store %8, %arg2 : i32, !llvm.ptr
      %9 = llvm.load %arg3 : !llvm.ptr -> f32
      %10 = llvm.fpext %9 : f32 to f64
      %11 = llvm.fadd %10, %5 {fastmathFlags = #llvm.fastmath<contract>} : f64
      %12 = llvm.fptrunc %11 : f64 to f32
      llvm.store %12, %arg3 : f32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "simple_var.privatizer", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "target_map_single_private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %72 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %73 = "llvm.alloca"(%72) <{elem_type = i32}> {bindc_name = "simple_var"} : (i64) -> !llvm.ptr
    %74 = "llvm.alloca"(%72) <{elem_type = i32}> {bindc_name = "a"} : (i64) -> !llvm.ptr
    %75 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
    "llvm.store"(%75, %74) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %76 = "omp.map.info"(%74) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, name = "a", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%76, %73) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0>, private_maps = array<i64: -1>, private_syms = [@simple_var.privatizer]}> ({
    ^bb0(%arg21: !llvm.ptr, %arg22: !llvm.ptr):
      %77 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
      %78 = "llvm.load"(%arg21) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %79 = "llvm.add"(%78, %77) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%79, %arg22) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {fir.internal_name = "_QPtarget_map_single_private"} : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "n.privatizer", type = f32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "target_map_2_privates", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %59 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %60 = "llvm.alloca"(%59) <{elem_type = i32}> {bindc_name = "simple_var"} : (i64) -> !llvm.ptr
    %61 = "llvm.alloca"(%59) <{elem_type = f32}> {bindc_name = "n"} : (i64) -> !llvm.ptr
    %62 = "llvm.alloca"(%59) <{elem_type = i32}> {bindc_name = "a"} : (i64) -> !llvm.ptr
    %63 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
    "llvm.store"(%63, %62) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %64 = "omp.map.info"(%62) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, name = "a", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%64, %60, %61) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 2, 0>, private_maps = array<i64: -1, -1>, private_syms = [@simple_var.privatizer, @n.privatizer]}> ({
    ^bb0(%arg18: !llvm.ptr, %arg19: !llvm.ptr, %arg20: !llvm.ptr):
      %65 = "llvm.mlir.constant"() <{value = 1.100000e+01 : f32}> : () -> f32
      %66 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
      %67 = "llvm.load"(%arg18) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %68 = "llvm.add"(%67, %66) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%68, %arg19) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      %69 = "llvm.load"(%arg19) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %70 = "llvm.sitofp"(%69) : (i32) -> f32
      %71 = "llvm.fadd"(%70, %65) <{fastmathFlags = #llvm.fastmath<contract>}> : (f32, f32) -> f32
      "llvm.store"(%71, %arg20) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {fir.internal_name = "_QPtarget_map_2_privates"} : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "multi_block.privatizer", type = f32}> ({
  ^bb0(%arg16: !llvm.ptr, %arg17: !llvm.ptr):
    "llvm.br"()[^bb1] : () -> ()
  ^bb1:  // pred: ^bb0
    "omp.yield"(%arg17) : (!llvm.ptr) -> ()
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "target_op_private_multi_block", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg14: !llvm.ptr):
    "omp.target"(%arg14) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0>, private_maps = array<i64: -1>, private_syms = [@multi_block.privatizer]}> ({
    ^bb0(%arg15: !llvm.ptr):
      %58 = "llvm.load"(%arg15) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFtarget_boxcharEchar_var_private_boxchar_c8xU", type = !llvm.struct<(ptr, i64)>}> ({
  ^bb0(%arg12: !llvm.struct<(ptr, i64)>, %arg13: !llvm.struct<(ptr, i64)>):
    %51 = "llvm.extractvalue"(%arg12) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i64)>) -> !llvm.ptr
    %52 = "llvm.extractvalue"(%arg12) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, i64)>) -> i64
    %53 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %54 = "llvm.alloca"(%52) <{elem_type = i8}> {bindc_name = "char_var", pinned} : (i64) -> !llvm.ptr
    %55 = "llvm.mlir.undef"() : () -> !llvm.struct<(ptr, i64)>
    %56 = "llvm.insertvalue"(%55, %54) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i64)>, !llvm.ptr) -> !llvm.struct<(ptr, i64)>
    %57 = "llvm.insertvalue"(%56, %52) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, i64)>, i64) -> !llvm.struct<(ptr, i64)>
    "omp.yield"(%57) : (!llvm.struct<(ptr, i64)>) -> ()
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{fir.bindc_name = "l"}], function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "target_boxchar_", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg8: !llvm.ptr):
    %16 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %17 = "llvm.alloca"(%16) <{elem_type = i32}> {bindc_name = "mapped_var"} : (i64) -> !llvm.ptr
    %18 = "llvm.alloca"(%16) <{elem_type = !llvm.struct<(ptr, i64)>}> : (i64) -> !llvm.ptr
    %19 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    %20 = "llvm.load"(%arg8) <{ordering = 0 : i64}> : (!llvm.ptr) -> i64
    %21 = "llvm.icmp"(%20, %19) <{predicate = 4 : i64}> : (i64, i64) -> i1
    %22 = "llvm.select"(%21, %20, %19) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, i64, i64) -> i64
    %23 = "llvm.alloca"(%22) <{elem_type = i8}> {bindc_name = "char_var"} : (i64) -> !llvm.ptr
    %24 = "llvm.mlir.undef"() : () -> !llvm.struct<(ptr, i64)>
    %25 = "llvm.insertvalue"(%24, %23) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i64)>, !llvm.ptr) -> !llvm.struct<(ptr, i64)>
    %26 = "llvm.insertvalue"(%25, %22) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, i64)>, i64) -> !llvm.struct<(ptr, i64)>
    %27 = "omp.map.info"(%17) <{map_capture_type = #omp<variable_capture_kind(ByCopy)>, map_type = #omp<clause_map_flags implicit>, name = "mapped_var", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "llvm.store"(%26, %18) <{ordering = 0 : i64}> : (!llvm.struct<(ptr, i64)>, !llvm.ptr) -> ()
    %28 = "omp.map.info"(%18) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = !llvm.struct<(ptr, i64)>}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%27, %28, %26) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 1, 0>, private_maps = array<i64: 1>, private_syms = [@_QFtarget_boxcharEchar_var_private_boxchar_c8xU]}> ({
    ^bb0(%arg9: !llvm.ptr, %arg10: !llvm.ptr, %arg11: !llvm.struct<(ptr, i64)>):
      %29 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
      %30 = "llvm.mlir.constant"() <{value = 32 : i8}> : () -> i8
      %31 = "llvm.mlir.constant"() <{value = 1 : index}> : () -> i64
      %32 = "llvm.mlir.constant"() <{value = false}> : () -> i1
      %33 = "llvm.mlir.constant"() <{value = 5 : index}> : () -> i64
      %34 = "llvm.mlir.constant"() <{value = 5 : i32}> : () -> i32
      %35 = "llvm.extractvalue"(%arg11) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i64)>) -> !llvm.ptr
      %36 = "llvm.extractvalue"(%arg11) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, i64)>) -> i64
      "llvm.store"(%34, %arg9) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      %37 = "llvm.mlir.addressof"() <{global_name = @_QQclX68656C6C6F}> : () -> !llvm.ptr
      %38 = "llvm.icmp"(%36, %33) <{predicate = 2 : i64}> : (i64, i64) -> i1
      %39 = "llvm.select"(%38, %36, %33) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, i64, i64) -> i64
      "llvm.call"(%35, %37, %39, %32) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @llvm.memmove.p0.p0.i64, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 4, 0>}> : (!llvm.ptr, !llvm.ptr, i64, i1) -> ()
      %40 = "llvm.sub"(%36, %31) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      %41 = "llvm.mlir.undef"() : () -> !llvm.array<1 x i8>
      %42 = "llvm.insertvalue"(%41, %30) <{position = array<i64: 0>}> : (!llvm.array<1 x i8>, i8) -> !llvm.array<1 x i8>
      %43 = "llvm.sub"(%40, %39) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      %44 = "llvm.add"(%43, %31) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      "llvm.br"(%39, %44)[^bb1] : (i64, i64) -> ()
    ^bb1(%45: i64, %46: i64):  // 2 preds: ^bb0, ^bb2
      %47 = "llvm.icmp"(%46, %29) <{predicate = 4 : i64}> : (i64, i64) -> i1
      "llvm.cond_br"(%47)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb2:  // pred: ^bb1
      %48 = "llvm.getelementptr"(%35, %45) <{elem_type = !llvm.array<1 x i8>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
      "llvm.store"(%42, %48) <{ordering = 0 : i64}> : (!llvm.array<1 x i8>, !llvm.ptr) -> ()
      %49 = "llvm.add"(%45, %31) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      %50 = "llvm.sub"(%46, %31) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      "llvm.br"(%49, %50)[^bb1] : (i64, i64) -> ()
    ^bb3:  // pred: ^bb1
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr, !llvm.struct<(ptr, i64)>) -> ()
    "llvm.return"() : () -> ()
  }) {fir.internal_name = "_QPtarget_boxchar"} : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, comdat = @__llvm_comdat::@_QQclX68656C6C6F, constant, global_type = !llvm.array<5 x i8>, linkage = #llvm.linkage<linkonce>, sym_name = "_QQclX68656C6C6F", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %15 = "llvm.mlir.constant"() <{value = "hello"}> : () -> !llvm.array<5 x i8>
    "llvm.return"(%15) : (!llvm.array<5 x i8>) -> ()
  }) : () -> ()
  "llvm.comdat"() <{sym_name = "__llvm_comdat"}> ({
    "llvm.comdat_selector"() <{comdat = 0 : i64, sym_name = "_QQclX68656C6C6F"}> : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr, i64, i1)>, linkage = #llvm.linkage<external>, sym_name = "llvm.memmove.p0.p0.i64", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "sf.firstprivate", type = f32}> ({
  }, {
  ^bb0(%arg6: !llvm.ptr, %arg7: !llvm.ptr):
    %14 = "llvm.load"(%arg6) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
    "llvm.store"(%14, %arg7) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
    "omp.yield"(%arg7) : (!llvm.ptr) -> ()
  }, {
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "sv.firstprivate", type = i32}> ({
  }, {
  ^bb0(%arg4: !llvm.ptr, %arg5: !llvm.ptr):
    %13 = "llvm.load"(%arg4) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.store"(%13, %arg5) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.yield"(%arg5) : (!llvm.ptr) -> ()
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "target_firstprivate_", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = i32}> {bindc_name = "sv"} : (i64) -> !llvm.ptr
    %2 = "llvm.alloca"(%0) <{elem_type = f32}> {bindc_name = "sf"} : (i64) -> !llvm.ptr
    %3 = "omp.map.info"(%1) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %4 = "omp.map.info"(%2) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = f32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%3, %4, %1, %2) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 2, 0>, private_maps = array<i64: 0, 1>, private_syms = [@sv.firstprivate, @sf.firstprivate]}> ({
    ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr, %arg3: !llvm.ptr):
      %5 = "llvm.mlir.constant"() <{value = 2.000000e+00 : f64}> : () -> f64
      %6 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
      %7 = "llvm.load"(%arg2) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %8 = "llvm.add"(%7, %6) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%8, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      %9 = "llvm.load"(%arg3) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
      %10 = "llvm.fpext"(%9) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f64
      %11 = "llvm.fadd"(%10, %5) <{fastmathFlags = #llvm.fastmath<contract>}> : (f64, f64) -> f64
      %12 = "llvm.fptrunc"(%11) <{fastmathFlags = #llvm.fastmath<none>}> : (f64) -> f32
      "llvm.store"(%12, %arg3) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {fir.internal_name = "_QPtarget_firstprivate"} : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_1 {
            input: r#"module attributes {omp.is_target_device = true} {
  llvm.func @external() attributes {sym_visibility = "private"}

  llvm.func @basic_checks(%arg0: !llvm.ptr) -> !llvm.struct<(i32, f32)> {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 : (i64) -> !llvm.ptr
    %2 = llvm.mlir.constant(10 : i32) : i32
    %3 = llvm.mlir.constant(2.500000e+00 : f32) : f32

    llvm.call @foo() : () -> ()

    %4 = llvm.mlir.addressof @global_scalar : !llvm.ptr
    %5 = llvm.mlir.constant(1 : i64) : i64

    %6 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %7 = omp.map.info var_ptr(%4 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %8 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %9 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

    omp.target kernel_type(generic) has_device_addr(%8 -> %arg1 : !llvm.ptr) map_entries(%6 -> %arg2, %7 -> %arg3, %9 -> %arg4 : !llvm.ptr, !llvm.ptr, !llvm.ptr) {
      llvm.call @foo() : () -> ()
      omp.terminator
    }

    omp.parallel {
      llvm.call @foo() : () -> ()
      omp.terminator
    }

    %10 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %11 = omp.map.info var_ptr(%4 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %12 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %13 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

    omp.target_data map_entries(%10, %11, %12, %13 : !llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) {
      llvm.call @foo() : () -> ()
      omp.terminator
    }

    %14 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr
    omp.target_enter_data map_entries(%14 : !llvm.ptr)
    %15 = omp.map.info var_ptr(%4 : !llvm.ptr, i32) map_clauses(from) capture(ByRef) -> !llvm.ptr
    omp.target_exit_data map_entries(%15 : !llvm.ptr)
    %16 = omp.map.info var_ptr(%1 : !llvm.ptr, !llvm.ptr) map_clauses(to) capture(ByRef) -> !llvm.ptr
    omp.target_update map_entries(%16 : !llvm.ptr)

    llvm.call @foo() : () -> ()

    %17 = llvm.mlir.poison : !llvm.struct<(i32, f32)>
    %18 = llvm.insertvalue %2, %17[0] : !llvm.struct<(i32, f32)>
    %19 = llvm.insertvalue %3, %18[1] : !llvm.struct<(i32, f32)>
    llvm.return %19 : !llvm.struct<(i32, f32)>
  }

  llvm.func @member_map_complex_init(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
    %2 = llvm.mlir.constant(1 : i64) : i64
    %3 = llvm.alloca %2 x !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)> : (i64) -> !llvm.ptr
    %4 = llvm.mlir.constant(1 : i64) : i64
    %5 = llvm.alloca %4 x !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)> : (i64) -> !llvm.ptr
    %6 = llvm.mlir.constant(1 : i32) : i32
    %7 = llvm.mlir.constant(0 : i8) : i8
    %8 = llvm.mlir.constant(1 : i64) : i64
    %9 = llvm.mlir.constant(1 : i64) : i64
    %10 = llvm.mlir.zero : !llvm.ptr
    llvm.call @LangRTPlaceholderFunc(%5, %arg0, %10, %7, %6) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, i8, i32) -> ()
    %11 = llvm.mlir.constant(384 : i32) : i32
    "llvm.intr.memcpy"(%1, %5, %11) <{arg_attrs = [{llvm.align = 8 : i64}, {llvm.align = 8 : i64}, {}], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    %12 = llvm.mlir.constant(24 : i32) : i32
    %13 = llvm.getelementptr %1[0, 3] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>
    %14 = llvm.load %13 : !llvm.ptr -> i8
    %15 = llvm.sext %14 : i8 to i32
    %16 = llvm.mlir.constant(24 : i32) : i32
    %17 = llvm.mul %16, %15 : i32
    %18 = llvm.add %12, %17 : i32
    "llvm.intr.memcpy"(%3, %1, %18) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    %19 = llvm.getelementptr %3[0, 0] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>

    %20 = omp.map.info var_ptr(%3 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>) map_clauses(tofrom) capture(ByRef) var_ptr_ptr(%19 : !llvm.ptr, f32) -> !llvm.ptr
    %21 = omp.map.info var_ptr(%3 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>) map_clauses(to) capture(ByRef) members(%20 : [0] : !llvm.ptr) -> !llvm.ptr

    omp.target kernel_type(generic) map_entries(%21 -> %arg1, %20 -> %arg2 : !llvm.ptr, !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }

  llvm.func @target_data(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %1 = omp.map.info var_ptr(%arg1 : !llvm.ptr, i32) map_clauses(return_param) capture(ByRef) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%arg2 : !llvm.ptr, !llvm.struct<"MyStruct", (i64)>) map_clauses(return_param) capture(ByRef) -> !llvm.ptr

    omp.target_data map_entries(%0 : !llvm.ptr) use_device_addr(%1 -> %arg3 : !llvm.ptr) use_device_ptr(%2 -> %arg4 : !llvm.ptr) {
      %3 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      %4 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      %5 = omp.map.info var_ptr(%arg4 : !llvm.ptr, !llvm.struct<"MyStruct", (i64)>) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

      llvm.call @foo() : () -> ()

      omp.target kernel_type(generic) map_entries(%3 -> %arg5, %4 -> %arg6, %5 -> %arg7 : !llvm.ptr, !llvm.ptr, !llvm.ptr) {
        omp.terminator
      }

      llvm.call @foo() : () -> ()
      omp.terminator
    }

    llvm.return
  }

  llvm.func @no_target(%arg0: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target_data map_entries(%0 : !llvm.ptr) {
      %1 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      omp.target_data map_entries(%1 : !llvm.ptr) {
        llvm.call @foo() : () -> ()
        omp.terminator
      }
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    llvm.return
  }

  llvm.func @map_info_members(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
    %2 = llvm.mlir.constant(0 : index) : i64
    %3 = llvm.mlir.constant(1 : index) : i64
    %4 = llvm.mlir.constant(9 : index) : i64
    %5 = llvm.mlir.constant(48 : i32) : i32
    "llvm.intr.memcpy"(%1, %arg0, %5) <{arg_attrs = [{llvm.align = 8 : i64}, {llvm.align = 8 : i64}, {}], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    %6 = llvm.getelementptr %1[0, 7, %2, 0] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>
    %7 = llvm.load %6 : !llvm.ptr -> i64
    %8 = llvm.getelementptr %1[0, 7, %2, 1] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>
    %9 = llvm.load %8 : !llvm.ptr -> i64
    %10 = llvm.getelementptr %1[0, 7, %2, 2] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>
    %11 = llvm.load %10 : !llvm.ptr -> i64
    %12 = llvm.sub %3, %7 : i64
    %13 = llvm.sub %4, %7 : i64
    %14 = omp.map.bounds lower_bound(%12 : i64) upper_bound(%13 : i64) extent(%9 : i64) stride(%11 : i64) start_idx(%7 : i64) {stride_in_bytes = true}
    %15 = llvm.getelementptr %arg0[0, 0] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>

    %16 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>) map_clauses(tofrom) capture(ByRef) var_ptr_ptr(%15 : !llvm.ptr, f32) bounds(%14) -> !llvm.ptr
    %17 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>) map_clauses(to) capture(ByRef) members(%16 : [0] : !llvm.ptr) -> !llvm.ptr

    omp.target kernel_type(generic) map_entries(%17 -> %arg1, %16 -> %arg2 : !llvm.ptr, !llvm.ptr) {
      omp.terminator
    }

    llvm.return
  }

  llvm.func @control_flow(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    %0 = llvm.load %arg1 : !llvm.ptr -> i32
    %1 = llvm.mlir.constant(0 : i32) : i32
    %2 = llvm.icmp "ne" %0, %1 : i32
    llvm.cond_br %2, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    llvm.call @foo() : () -> ()
    %3 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

    omp.target kernel_type(generic) map_entries(%3 -> %arg2 : !llvm.ptr) {
      omp.terminator
    }
    llvm.call @foo() : () -> ()
    llvm.br ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    llvm.call @foo() : () -> ()

    %4 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target_data map_entries(%4 : !llvm.ptr) {
      llvm.call @foo() : () -> ()
      %5 = llvm.load %arg1 : !llvm.ptr -> i32
      %6 = llvm.mlir.constant(0 : i32) : i32
      %7 = llvm.icmp "ne" %5, %6 : i32
      llvm.cond_br %7, ^bb1, ^bb2
    ^bb1:  // pred: ^bb0
      llvm.call @foo() : () -> ()
      %8 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

      omp.target kernel_type(generic) map_entries(%8 -> %arg2 : !llvm.ptr) {
        omp.terminator
      }

      llvm.call @foo() : () -> ()
      llvm.br ^bb2
    ^bb2:  // 2 preds: ^bb0, ^bb1
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    llvm.call @foo() : () -> ()

    llvm.return
  }

  llvm.func @block_args(%arg0: !llvm.ptr) {
    omp.parallel private(@privatizer %arg0 -> %arg1 : !llvm.ptr) {
      %0 = omp.map.info var_ptr(%arg1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

      omp.target kernel_type(generic) map_entries(%0 -> %arg2 : !llvm.ptr) {
        omp.terminator
      }
      omp.terminator
    }

    omp.parallel private(@privatizer %arg0 -> %arg1 : !llvm.ptr) {
      %0 = omp.map.info var_ptr(%arg1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      omp.target_data map_entries(%0 : !llvm.ptr) {
        omp.parallel private(@privatizer %arg1 -> %arg2 : !llvm.ptr) {
          %1 = omp.map.info var_ptr(%arg2 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

          omp.target kernel_type(generic) map_entries(%1 -> %arg3 : !llvm.ptr) {
            omp.terminator
          }
          omp.terminator
        }
        omp.terminator
      }
      omp.terminator
    }

    llvm.return
  }

  llvm.func @reuse_tests() {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.mlir.addressof @global_scalar : !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target_data map_entries(%2 : !llvm.ptr) {
      %5 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      %6 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

      omp.target kernel_type(generic) map_entries(%5 -> %arg0, %6 -> %arg1 : !llvm.ptr, !llvm.ptr) {
        omp.terminator
      }
      omp.terminator
    }

    %3 = llvm.load %1 : !llvm.ptr -> i32
    %4 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

    omp.target kernel_type(generic) thread_limit(%3 : i32) map_entries(%4 -> %arg0 : !llvm.ptr) {
      omp.terminator
    }

    omp.target kernel_type(generic) thread_limit(%0 : i32) {
      omp.terminator
    }

    omp.target kernel_type(generic) thread_limit(%0 : i32) {
      omp.terminator
    }

    llvm.return
  }

  llvm.func @all_non_map_clauses(%arg0: !llvm.ptr, %arg1: i32, %arg2: i1) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target_data device(%arg1 : i32) if(%arg2) map_entries(%0 : !llvm.ptr) {
      omp.terminator
    }

    omp.target kernel_type(generic) allocate(%arg0 : !llvm.ptr -> %arg0 : !llvm.ptr) depend(taskdependin -> %arg0 : !llvm.ptr) device(%arg1 : i32) if(%arg2) thread_limit(%arg1 : i32) in_reduction(@reduction %arg0 -> %arg3 : !llvm.ptr) private(@privatizer %arg0 -> %arg4 : !llvm.ptr) {
      omp.terminator
    }

    omp.target_enter_data depend(taskdependin -> %arg0 : !llvm.ptr) device(%arg1 : i32) if(%arg2)
    omp.target_exit_data depend(taskdependin -> %arg0 : !llvm.ptr) device(%arg1 : i32) if(%arg2)
    omp.target_update depend(taskdependin -> %arg0 : !llvm.ptr) device(%arg1 : i32) if(%arg2)

    llvm.return
  }

  llvm.func @private_with_map_idx(%arg0: !llvm.ptr, %arg1: i64) {
    %0 = llvm.mlir.undef : !llvm.struct<(ptr, i64)>
    %1 = llvm.insertvalue %arg0, %0[0] : !llvm.struct<(ptr, i64)>
    %2 = llvm.insertvalue %arg1, %1[1] : !llvm.struct<(ptr, i64)>
    %3 = llvm.extractvalue %2[0] : !llvm.struct<(ptr, i64)>
    %4 = llvm.extractvalue %2[1] : !llvm.struct<(ptr, i64)>
    %5 = llvm.mlir.undef : !llvm.struct<(ptr, i64)>
    %6 = llvm.insertvalue %3, %5[0] : !llvm.struct<(ptr, i64)>
    %7 = llvm.insertvalue %4, %6[1] : !llvm.struct<(ptr, i64)>

    omp.target kernel_type(generic) private(@struct_firstprivatizer %7 -> %arg2 [map_idx=0] : !llvm.struct<(ptr, i64)>) {
      omp.terminator
    }

    llvm.return
  }

  omp.private {type = firstprivate} @struct_firstprivatizer : !llvm.struct<(ptr, i64)> copy {
  ^bb0(%arg0: !llvm.struct<(ptr, i64)>, %arg1: !llvm.struct<(ptr, i64)>):
    omp.yield(%arg0 : !llvm.struct<(ptr, i64)>)
  }

  llvm.func @map_from_global_gep(%arg0: i64) {
    %0 = llvm.mlir.addressof @global_array : !llvm.ptr
    %1 = llvm.getelementptr %0[%arg0] : (!llvm.ptr, i64) -> !llvm.ptr, i8

    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

    omp.target kernel_type(generic) map_entries(%2 -> %arg1 : !llvm.ptr) {
      omp.terminator
    }

    llvm.return
  }

  llvm.func @reciprocal_a() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 : (i64) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

    omp.target kernel_type(generic) map_entries(%2 -> %arg0 : !llvm.ptr) {
      omp.terminator
    }

    llvm.call @reciprocal_b(%0) : (i64) -> ()

    llvm.return
  }

  llvm.func @reciprocal_b(%arg0 : i64) {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 : (i64) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

    omp.target kernel_type(generic) map_entries(%2 -> %arg1 : !llvm.ptr) {
      omp.terminator
    }

    llvm.call @reciprocal_a() : () -> ()

    llvm.return
  }

  llvm.func @foo() attributes {omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (enter)>, sym_visibility = "private"}
  omp.private {type = firstprivate} @privatizer : i32 copy {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = llvm.load %arg0 : !llvm.ptr -> i32
    llvm.store %0, %arg1 : i32, !llvm.ptr
    omp.yield(%arg1 : !llvm.ptr)
  }
  omp.declare_reduction @reduction : i32 init {

  ^bb0(%arg0: i32):
    %0 = llvm.mlir.constant(0 : i32) : i32
    omp.yield(%0 : i32)
  } combiner {

  ^bb0(%arg0: i32, %arg1: i32):
    %0 = llvm.add %arg0, %arg1 : i32
    omp.yield(%0 : i32)
  }

  llvm.mlir.global external constant @global_scalar() {addr_space = 0 : i32} : i32
  llvm.mlir.global external @global_array() {addr_space = 0 : i32} : !llvm.array<8 x i8>

  llvm.mlir.global external @declare_target_enter_any() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (enter), automap = false>} : i32
  llvm.mlir.global external @declare_target_enter_host() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (enter), automap = false>} : i32
  llvm.mlir.global external @declare_target_enter_nohost() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (nohost), capture_clause = (enter), automap = false>} : i32

  llvm.mlir.global external @declare_target_link_any() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (link), automap = false>} : i32
  llvm.mlir.global external @declare_target_link_host() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (link), automap = false>} : i32
  llvm.mlir.global external @declare_target_link_nohost() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (nohost), capture_clause = (link), automap = false>} : i32

  llvm.func @LangRTPlaceholderFunc(!llvm.ptr {llvm.nocapture}, !llvm.ptr {llvm.nocapture}, !llvm.ptr, i8 {llvm.signext}, i32) attributes {sym_visibility = "private"}
}
"#,
            custom: r#"module attributes {omp.is_target_device = true} {
  llvm.func @external() attributes {sym_visibility = "private"}
  llvm.func @basic_checks(%arg0: !llvm.ptr) -> !llvm.struct<(i32, f32)> {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 : (i64) -> !llvm.ptr
    %2 = llvm.mlir.constant(10 : i32) : i32
    %3 = llvm.mlir.constant(2.500000e+00 : f32) : f32
    llvm.call @foo() : () -> ()
    %4 = llvm.mlir.addressof @global_scalar : !llvm.ptr
    %5 = llvm.mlir.constant(1 : i64) : i64
    %6 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %7 = omp.map.info var_ptr(%4 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %8 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %9 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target kernel_type(generic) has_device_addr(%8 -> %arg1 : !llvm.ptr) map_entries(%6 -> %arg2, %7 -> %arg3, %9 -> %arg4 : !llvm.ptr, !llvm.ptr, !llvm.ptr) {
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    omp.parallel {
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    %10 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %11 = omp.map.info var_ptr(%4 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %12 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %13 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target_data map_entries(%10, %11, %12, %13 : !llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) {
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    %14 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr
    omp.target_enter_data map_entries(%14 : !llvm.ptr)
    %15 = omp.map.info var_ptr(%4 : !llvm.ptr, i32) map_clauses(from) capture(ByRef) -> !llvm.ptr
    omp.target_exit_data map_entries(%15 : !llvm.ptr)
    %16 = omp.map.info var_ptr(%1 : !llvm.ptr, !llvm.ptr) map_clauses(to) capture(ByRef) -> !llvm.ptr
    omp.target_update map_entries(%16 : !llvm.ptr)
    llvm.call @foo() : () -> ()
    %17 = llvm.mlir.poison : !llvm.struct<(i32, f32)>
    %18 = llvm.insertvalue %2, %17[0] : !llvm.struct<(i32, f32)> 
    %19 = llvm.insertvalue %3, %18[1] : !llvm.struct<(i32, f32)> 
    llvm.return %19 : !llvm.struct<(i32, f32)>
  }
  llvm.func @member_map_complex_init(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
    %2 = llvm.mlir.constant(1 : i64) : i64
    %3 = llvm.alloca %2 x !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)> : (i64) -> !llvm.ptr
    %4 = llvm.mlir.constant(1 : i64) : i64
    %5 = llvm.alloca %4 x !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)> : (i64) -> !llvm.ptr
    %6 = llvm.mlir.constant(1 : i32) : i32
    %7 = llvm.mlir.constant(0 : i8) : i8
    %8 = llvm.mlir.constant(1 : i64) : i64
    %9 = llvm.mlir.constant(1 : i64) : i64
    %10 = llvm.mlir.zero : !llvm.ptr
    llvm.call @LangRTPlaceholderFunc(%5, %arg0, %10, %7, %6) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, i8, i32) -> ()
    %11 = llvm.mlir.constant(384 : i32) : i32
    "llvm.intr.memcpy"(%1, %5, %11) <{arg_attrs = [{llvm.align = 8 : i64}, {llvm.align = 8 : i64}, {}], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    %12 = llvm.mlir.constant(24 : i32) : i32
    %13 = llvm.getelementptr %1[0, 3] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>
    %14 = llvm.load %13 : !llvm.ptr -> i8
    %15 = llvm.sext %14 : i8 to i32
    %16 = llvm.mlir.constant(24 : i32) : i32
    %17 = llvm.mul %16, %15 : i32
    %18 = llvm.add %12, %17 : i32
    "llvm.intr.memcpy"(%3, %1, %18) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    %19 = llvm.getelementptr %3[0, 0] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>
    %20 = omp.map.info var_ptr(%3 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>) map_clauses(tofrom) capture(ByRef) var_ptr_ptr(%19 : !llvm.ptr, f32) -> !llvm.ptr
    %21 = omp.map.info var_ptr(%3 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>) map_clauses(to) capture(ByRef) members(%20 : [0] : !llvm.ptr) -> !llvm.ptr
    omp.target kernel_type(generic) map_entries(%21 -> %arg1, %20 -> %arg2 : !llvm.ptr, !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
  llvm.func @target_data(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %1 = omp.map.info var_ptr(%arg1 : !llvm.ptr, i32) map_clauses(return_param) capture(ByRef) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%arg2 : !llvm.ptr, !llvm.struct<"MyStruct", (i64)>) map_clauses(return_param) capture(ByRef) -> !llvm.ptr
    omp.target_data map_entries(%0 : !llvm.ptr) use_device_addr(%1 -> %arg3 : !llvm.ptr) use_device_ptr(%2 -> %arg4 : !llvm.ptr) {
      %3 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      %4 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      %5 = omp.map.info var_ptr(%arg4 : !llvm.ptr, !llvm.struct<"MyStruct", (i64)>) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      llvm.call @foo() : () -> ()
      omp.target kernel_type(generic) map_entries(%3 -> %arg5, %4 -> %arg6, %5 -> %arg7 : !llvm.ptr, !llvm.ptr, !llvm.ptr) {
        omp.terminator
      }
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    llvm.return
  }
  llvm.func @no_target(%arg0: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target_data map_entries(%0 : !llvm.ptr) {
      %1 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      omp.target_data map_entries(%1 : !llvm.ptr) {
        llvm.call @foo() : () -> ()
        omp.terminator
      }
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    llvm.return
  }
  llvm.func @map_info_members(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
    %2 = llvm.mlir.constant(0 : index) : i64
    %3 = llvm.mlir.constant(1 : index) : i64
    %4 = llvm.mlir.constant(9 : index) : i64
    %5 = llvm.mlir.constant(48 : i32) : i32
    "llvm.intr.memcpy"(%1, %arg0, %5) <{arg_attrs = [{llvm.align = 8 : i64}, {llvm.align = 8 : i64}, {}], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    %6 = llvm.getelementptr %1[0, 7, %2, 0] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>
    %7 = llvm.load %6 : !llvm.ptr -> i64
    %8 = llvm.getelementptr %1[0, 7, %2, 1] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>
    %9 = llvm.load %8 : !llvm.ptr -> i64
    %10 = llvm.getelementptr %1[0, 7, %2, 2] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>
    %11 = llvm.load %10 : !llvm.ptr -> i64
    %12 = llvm.sub %3, %7 : i64
    %13 = llvm.sub %4, %7 : i64
    %14 = omp.map.bounds lower_bound(%12 : i64) upper_bound(%13 : i64) extent(%9 : i64) stride(%11 : i64) start_idx(%7 : i64) {stride_in_bytes = true}
    %15 = llvm.getelementptr %arg0[0, 0] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>
    %16 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>) map_clauses(tofrom) capture(ByRef) var_ptr_ptr(%15 : !llvm.ptr, f32) bounds(%14) -> !llvm.ptr
    %17 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>) map_clauses(to) capture(ByRef) members(%16 : [0] : !llvm.ptr) -> !llvm.ptr
    omp.target kernel_type(generic) map_entries(%17 -> %arg1, %16 -> %arg2 : !llvm.ptr, !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
  llvm.func @control_flow(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    %0 = llvm.load %arg1 : !llvm.ptr -> i32
    %1 = llvm.mlir.constant(0 : i32) : i32
    %2 = llvm.icmp "ne" %0, %1 : i32
    llvm.cond_br %2, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    llvm.call @foo() : () -> ()
    %3 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target kernel_type(generic) map_entries(%3 -> %arg2 : !llvm.ptr) {
      omp.terminator
    }
    llvm.call @foo() : () -> ()
    llvm.br ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    llvm.call @foo() : () -> ()
    %4 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target_data map_entries(%4 : !llvm.ptr) {
      llvm.call @foo() : () -> ()
      %5 = llvm.load %arg1 : !llvm.ptr -> i32
      %6 = llvm.mlir.constant(0 : i32) : i32
      %7 = llvm.icmp "ne" %5, %6 : i32
      llvm.cond_br %7, ^bb1, ^bb2
    ^bb1:  // pred: ^bb0
      llvm.call @foo() : () -> ()
      %8 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      omp.target kernel_type(generic) map_entries(%8 -> %arg2 : !llvm.ptr) {
        omp.terminator
      }
      llvm.call @foo() : () -> ()
      llvm.br ^bb2
    ^bb2:  // 2 preds: ^bb0, ^bb1
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    llvm.call @foo() : () -> ()
    llvm.return
  }
  llvm.func @block_args(%arg0: !llvm.ptr) {
    omp.parallel private(@privatizer %arg0 -> %arg1 : !llvm.ptr) {
      %0 = omp.map.info var_ptr(%arg1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      omp.target kernel_type(generic) map_entries(%0 -> %arg2 : !llvm.ptr) {
        omp.terminator
      }
      omp.terminator
    }
    omp.parallel private(@privatizer %arg0 -> %arg1 : !llvm.ptr) {
      %0 = omp.map.info var_ptr(%arg1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      omp.target_data map_entries(%0 : !llvm.ptr) {
        omp.parallel private(@privatizer %arg1 -> %arg2 : !llvm.ptr) {
          %1 = omp.map.info var_ptr(%arg2 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
          omp.target kernel_type(generic) map_entries(%1 -> %arg3 : !llvm.ptr) {
            omp.terminator
          }
          omp.terminator
        }
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
  llvm.func @reuse_tests() {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.mlir.addressof @global_scalar : !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target_data map_entries(%2 : !llvm.ptr) {
      %5 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      %6 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      omp.target kernel_type(generic) map_entries(%5 -> %arg0, %6 -> %arg1 : !llvm.ptr, !llvm.ptr) {
        omp.terminator
      }
      omp.terminator
    }
    %3 = llvm.load %1 : !llvm.ptr -> i32
    %4 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target kernel_type(generic) thread_limit(%3 : i32) map_entries(%4 -> %arg0 : !llvm.ptr) {
      omp.terminator
    }
    omp.target kernel_type(generic) thread_limit(%0 : i32) {
      omp.terminator
    }
    omp.target kernel_type(generic) thread_limit(%0 : i32) {
      omp.terminator
    }
    llvm.return
  }
  llvm.func @all_non_map_clauses(%arg0: !llvm.ptr, %arg1: i32, %arg2: i1) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target_data device(%arg1 : i32) if(%arg2) map_entries(%0 : !llvm.ptr) {
      omp.terminator
    }
    omp.target kernel_type(generic) allocate(%arg0 : !llvm.ptr -> %arg0 : !llvm.ptr) depend(taskdependin -> %arg0 : !llvm.ptr) device(%arg1 : i32) if(%arg2) thread_limit(%arg1 : i32) in_reduction(@reduction %arg0 -> %arg3 : !llvm.ptr) private(@privatizer %arg0 -> %arg4 : !llvm.ptr) {
      omp.terminator
    }
    omp.target_enter_data depend(taskdependin -> %arg0 : !llvm.ptr) device(%arg1 : i32) if(%arg2)
    omp.target_exit_data depend(taskdependin -> %arg0 : !llvm.ptr) device(%arg1 : i32) if(%arg2)
    omp.target_update depend(taskdependin -> %arg0 : !llvm.ptr) device(%arg1 : i32) if(%arg2)
    llvm.return
  }
  llvm.func @private_with_map_idx(%arg0: !llvm.ptr, %arg1: i64) {
    %0 = llvm.mlir.undef : !llvm.struct<(ptr, i64)>
    %1 = llvm.insertvalue %arg0, %0[0] : !llvm.struct<(ptr, i64)> 
    %2 = llvm.insertvalue %arg1, %1[1] : !llvm.struct<(ptr, i64)> 
    %3 = llvm.extractvalue %2[0] : !llvm.struct<(ptr, i64)> 
    %4 = llvm.extractvalue %2[1] : !llvm.struct<(ptr, i64)> 
    %5 = llvm.mlir.undef : !llvm.struct<(ptr, i64)>
    %6 = llvm.insertvalue %3, %5[0] : !llvm.struct<(ptr, i64)> 
    %7 = llvm.insertvalue %4, %6[1] : !llvm.struct<(ptr, i64)> 
    omp.target kernel_type(generic) private(@struct_firstprivatizer %7 -> %arg2 [map_idx=0] : !llvm.struct<(ptr, i64)>) {
      omp.terminator
    }
    llvm.return
  }
  omp.private {type = firstprivate} @struct_firstprivatizer : !llvm.struct<(ptr, i64)> copy {
  ^bb0(%arg0: !llvm.struct<(ptr, i64)>, %arg1: !llvm.struct<(ptr, i64)>):
    omp.yield(%arg0 : !llvm.struct<(ptr, i64)>)
  }
  llvm.func @map_from_global_gep(%arg0: i64) {
    %0 = llvm.mlir.addressof @global_array : !llvm.ptr
    %1 = llvm.getelementptr %0[%arg0] : (!llvm.ptr, i64) -> !llvm.ptr, i8
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target kernel_type(generic) map_entries(%2 -> %arg1 : !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
  llvm.func @reciprocal_a() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 : (i64) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target kernel_type(generic) map_entries(%2 -> %arg0 : !llvm.ptr) {
      omp.terminator
    }
    llvm.call @reciprocal_b(%0) : (i64) -> ()
    llvm.return
  }
  llvm.func @reciprocal_b(%arg0: i64) {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 : (i64) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target kernel_type(generic) map_entries(%2 -> %arg1 : !llvm.ptr) {
      omp.terminator
    }
    llvm.call @reciprocal_a() : () -> ()
    llvm.return
  }
  llvm.func @foo() attributes {omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (enter)>, sym_visibility = "private"}
  omp.private {type = firstprivate} @privatizer : i32 copy {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = llvm.load %arg0 : !llvm.ptr -> i32
    llvm.store %0, %arg1 : i32, !llvm.ptr
    omp.yield(%arg1 : !llvm.ptr)
  }
  omp.declare_reduction @reduction : i32 init {
  ^bb0(%arg0: i32):
    %0 = llvm.mlir.constant(0 : i32) : i32
    omp.yield(%0 : i32)
  } combiner {
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = llvm.add %arg0, %arg1 : i32
    omp.yield(%0 : i32)
  }
  llvm.mlir.global external constant @global_scalar() {addr_space = 0 : i32} : i32
  llvm.mlir.global external @global_array() {addr_space = 0 : i32} : !llvm.array<8 x i8>
  llvm.mlir.global external @declare_target_enter_any() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (enter), automap = false>} : i32
  llvm.mlir.global external @declare_target_enter_host() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (enter), automap = false>} : i32
  llvm.mlir.global external @declare_target_enter_nohost() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (nohost), capture_clause = (enter), automap = false>} : i32
  llvm.mlir.global external @declare_target_link_any() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (link), automap = false>} : i32
  llvm.mlir.global external @declare_target_link_host() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (link), automap = false>} : i32
  llvm.mlir.global external @declare_target_link_nohost() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (nohost), capture_clause = (link), automap = false>} : i32
  llvm.func @LangRTPlaceholderFunc(!llvm.ptr {llvm.nocapture}, !llvm.ptr {llvm.nocapture}, !llvm.ptr, i8 {llvm.signext}, i32) attributes {sym_visibility = "private"}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "external", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(i32, f32)> (ptr)>, linkage = #llvm.linkage<external>, sym_name = "basic_checks", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg48: !llvm.ptr):
    %88 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %89 = "llvm.alloca"(%88) <{elem_type = i32}> : (i64) -> !llvm.ptr
    %90 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
    %91 = "llvm.mlir.constant"() <{value = 2.500000e+00 : f32}> : () -> f32
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %92 = "llvm.mlir.addressof"() <{global_name = @global_scalar}> : () -> !llvm.ptr
    %93 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %94 = "omp.map.info"(%arg48) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %95 = "omp.map.info"(%92) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %96 = "omp.map.info"(%89) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %97 = "omp.map.info"(%89) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%96, %94, %95, %97) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 3, 0, 0, 0>}> ({
    ^bb0(%arg49: !llvm.ptr, %arg50: !llvm.ptr, %arg51: !llvm.ptr, %arg52: !llvm.ptr):
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    %98 = "omp.map.info"(%arg48) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %99 = "omp.map.info"(%92) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %100 = "omp.map.info"(%89) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %101 = "omp.map.info"(%89) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_data"(%98, %99, %100, %101) <{operandSegmentSizes = array<i32: 0, 0, 4, 0, 0, 0>}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
    %102 = "omp.map.info"(%arg48) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_enter_data"(%102) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0>}> : (!llvm.ptr) -> ()
    %103 = "omp.map.info"(%92) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_exit_data"(%103) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0>}> : (!llvm.ptr) -> ()
    %104 = "omp.map.info"(%89) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = !llvm.ptr}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_update"(%104) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0>}> : (!llvm.ptr) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %105 = "llvm.mlir.poison"() : () -> !llvm.struct<(i32, f32)>
    %106 = "llvm.insertvalue"(%105, %90) <{position = array<i64: 0>}> : (!llvm.struct<(i32, f32)>, i32) -> !llvm.struct<(i32, f32)>
    %107 = "llvm.insertvalue"(%106, %91) <{position = array<i64: 1>}> : (!llvm.struct<(i32, f32)>, f32) -> !llvm.struct<(i32, f32)>
    "llvm.return"(%107) : (!llvm.struct<(i32, f32)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "member_map_complex_init", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg45: !llvm.ptr):
    %66 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %67 = "llvm.alloca"(%66) <{alignment = 8 : i64, elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>}> : (i32) -> !llvm.ptr
    %68 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %69 = "llvm.alloca"(%68) <{elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>}> : (i64) -> !llvm.ptr
    %70 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %71 = "llvm.alloca"(%70) <{elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>}> : (i64) -> !llvm.ptr
    %72 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %73 = "llvm.mlir.constant"() <{value = 0 : i8}> : () -> i8
    %74 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %75 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %76 = "llvm.mlir.zero"() : () -> !llvm.ptr
    "llvm.call"(%71, %arg45, %76, %73, %72) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @LangRTPlaceholderFunc, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 5, 0>}> : (!llvm.ptr, !llvm.ptr, !llvm.ptr, i8, i32) -> ()
    %77 = "llvm.mlir.constant"() <{value = 384 : i32}> : () -> i32
    "llvm.intr.memcpy"(%67, %71, %77) <{arg_attrs = [{llvm.align = 8 : i64}, {llvm.align = 8 : i64}, {}], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    %78 = "llvm.mlir.constant"() <{value = 24 : i32}> : () -> i32
    %79 = "llvm.getelementptr"(%67) <{elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 0, 3>}> : (!llvm.ptr) -> !llvm.ptr
    %80 = "llvm.load"(%79) <{ordering = 0 : i64}> : (!llvm.ptr) -> i8
    %81 = "llvm.sext"(%80) : (i8) -> i32
    %82 = "llvm.mlir.constant"() <{value = 24 : i32}> : () -> i32
    %83 = "llvm.mul"(%82, %81) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    %84 = "llvm.add"(%78, %83) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.intr.memcpy"(%69, %67, %84) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    %85 = "llvm.getelementptr"(%69) <{elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 0, 0>}> : (!llvm.ptr) -> !llvm.ptr
    %86 = "omp.map.info"(%69, %85) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, partial_map = false, var_ptr_ptr_type = f32, var_ptr_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>}> : (!llvm.ptr, !llvm.ptr) -> !llvm.ptr
    %87 = "omp.map.info"(%69, %86) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, members_index = [[0]], operandSegmentSizes = array<i32: 1, 0, 1, 0>, partial_map = false, var_ptr_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>}> : (!llvm.ptr, !llvm.ptr) -> !llvm.ptr
    "omp.target"(%87, %86) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0>}> ({
    ^bb0(%arg46: !llvm.ptr, %arg47: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "target_data", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg37: !llvm.ptr, %arg38: !llvm.ptr, %arg39: !llvm.ptr):
    %60 = "omp.map.info"(%arg37) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %61 = "omp.map.info"(%arg38) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags return_param>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %62 = "omp.map.info"(%arg39) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags return_param>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = !llvm.struct<"MyStruct", (i64)>}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_data"(%60, %61, %62) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 1, 1>}> ({
    ^bb0(%arg40: !llvm.ptr, %arg41: !llvm.ptr):
      %63 = "omp.map.info"(%arg37) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      %64 = "omp.map.info"(%arg40) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      %65 = "omp.map.info"(%arg41) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = !llvm.struct<"MyStruct", (i64)>}> : (!llvm.ptr) -> !llvm.ptr
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.target"(%63, %64, %65) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0>}> ({
      ^bb0(%arg42: !llvm.ptr, %arg43: !llvm.ptr, %arg44: !llvm.ptr):
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "no_target", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg36: !llvm.ptr):
    %58 = "omp.map.info"(%arg36) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_data"(%58) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0>}> ({
      %59 = "omp.map.info"(%arg36) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      "omp.target_data"(%59) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0>}> ({
        "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr) -> ()
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "map_info_members", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg33: !llvm.ptr):
    %40 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %41 = "llvm.alloca"(%40) <{alignment = 8 : i64, elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>}> : (i32) -> !llvm.ptr
    %42 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
    %43 = "llvm.mlir.constant"() <{value = 1 : index}> : () -> i64
    %44 = "llvm.mlir.constant"() <{value = 9 : index}> : () -> i64
    %45 = "llvm.mlir.constant"() <{value = 48 : i32}> : () -> i32
    "llvm.intr.memcpy"(%41, %arg33, %45) <{arg_attrs = [{llvm.align = 8 : i64}, {llvm.align = 8 : i64}, {}], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    %46 = "llvm.getelementptr"(%41, %42) <{elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 0, 7, -2147483648, 0>}> : (!llvm.ptr, i64) -> !llvm.ptr
    %47 = "llvm.load"(%46) <{ordering = 0 : i64}> : (!llvm.ptr) -> i64
    %48 = "llvm.getelementptr"(%41, %42) <{elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 0, 7, -2147483648, 1>}> : (!llvm.ptr, i64) -> !llvm.ptr
    %49 = "llvm.load"(%48) <{ordering = 0 : i64}> : (!llvm.ptr) -> i64
    %50 = "llvm.getelementptr"(%41, %42) <{elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 0, 7, -2147483648, 2>}> : (!llvm.ptr, i64) -> !llvm.ptr
    %51 = "llvm.load"(%50) <{ordering = 0 : i64}> : (!llvm.ptr) -> i64
    %52 = "llvm.sub"(%43, %47) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
    %53 = "llvm.sub"(%44, %47) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
    %54 = "omp.map.bounds"(%52, %53, %49, %51, %47) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1>, stride_in_bytes = true}> : (i64, i64, i64, i64, i64) -> !omp.map_bounds_ty
    %55 = "llvm.getelementptr"(%arg33) <{elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 0, 0>}> : (!llvm.ptr) -> !llvm.ptr
    %56 = "omp.map.info"(%arg33, %55, %54) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 1, 0, 1>, partial_map = false, var_ptr_ptr_type = f32, var_ptr_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>}> : (!llvm.ptr, !llvm.ptr, !omp.map_bounds_ty) -> !llvm.ptr
    %57 = "omp.map.info"(%arg33, %56) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, members_index = [[0]], operandSegmentSizes = array<i32: 1, 0, 1, 0>, partial_map = false, var_ptr_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>}> : (!llvm.ptr, !llvm.ptr) -> !llvm.ptr
    "omp.target"(%57, %56) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0>}> ({
    ^bb0(%arg34: !llvm.ptr, %arg35: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "control_flow", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg29: !llvm.ptr, %arg30: !llvm.ptr):
    %31 = "llvm.load"(%arg30) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    %32 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %33 = "llvm.icmp"(%31, %32) <{predicate = 1 : i64}> : (i32, i32) -> i1
    "llvm.cond_br"(%33)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %34 = "omp.map.info"(%arg29) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%34) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    ^bb0(%arg32: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.br"()[^bb2] : () -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb1
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %35 = "omp.map.info"(%arg29) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_data"(%35) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0>}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      %36 = "llvm.load"(%arg30) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %37 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
      %38 = "llvm.icmp"(%36, %37) <{predicate = 1 : i64}> : (i32, i32) -> i1
      "llvm.cond_br"(%38)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb1:  // pred: ^bb0
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      %39 = "omp.map.info"(%arg29) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      "omp.target"(%39) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
      ^bb0(%arg31: !llvm.ptr):
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr) -> ()
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "llvm.br"()[^bb2] : () -> ()
    ^bb2:  // 2 preds: ^bb0, ^bb1
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "block_args", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg23: !llvm.ptr):
    "omp.parallel"(%arg23) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0>, private_syms = [@privatizer]}> ({
    ^bb0(%arg27: !llvm.ptr):
      %30 = "omp.map.info"(%arg27) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      "omp.target"(%30) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
      ^bb0(%arg28: !llvm.ptr):
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "omp.parallel"(%arg23) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0>, private_syms = [@privatizer]}> ({
    ^bb0(%arg24: !llvm.ptr):
      %28 = "omp.map.info"(%arg24) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      "omp.target_data"(%28) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0>}> ({
        "omp.parallel"(%arg24) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0>, private_syms = [@privatizer]}> ({
        ^bb0(%arg25: !llvm.ptr):
          %29 = "omp.map.info"(%arg25) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
          "omp.target"(%29) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
          ^bb0(%arg26: !llvm.ptr):
            "omp.terminator"() : () -> ()
          }) : (!llvm.ptr) -> ()
          "omp.terminator"() : () -> ()
        }) : (!llvm.ptr) -> ()
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "reuse_tests", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %21 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %22 = "llvm.mlir.addressof"() <{global_name = @global_scalar}> : () -> !llvm.ptr
    %23 = "omp.map.info"(%22) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_data"(%23) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0>}> ({
      %26 = "omp.map.info"(%22) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      %27 = "omp.map.info"(%22) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      "omp.target"(%26, %27) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0>}> ({
      ^bb0(%arg21: !llvm.ptr, %arg22: !llvm.ptr):
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    %24 = "llvm.load"(%22) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    %25 = "omp.map.info"(%22) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%25, %24) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1>}> ({
    ^bb0(%arg20: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, i32) -> ()
    "omp.target"(%21) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "omp.target"(%21) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "all_non_map_clauses", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg15: !llvm.ptr, %arg16: i32, %arg17: i1):
    %20 = "omp.map.info"(%arg15) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_data"(%arg16, %arg17, %20) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i32, i1, !llvm.ptr) -> ()
    "omp.target"(%arg15, %arg15, %arg15, %arg16, %arg17, %arg15, %arg15, %arg16) <{depend_iterated_kinds = [], depend_kinds = [#omp<clause_task_depend(taskdependin)>], in_reduction_byref = array<i1: false>, in_reduction_syms = [@reduction], kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 1, 1, 1, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 1, 1>, private_maps = array<i64: -1>, private_syms = [@privatizer]}> ({
    ^bb0(%arg18: !llvm.ptr, %arg19: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, i32, i1, !llvm.ptr, !llvm.ptr, i32) -> ()
    "omp.target_enter_data"(%arg15, %arg16, %arg17) <{depend_iterated_kinds = [], depend_kinds = [#omp<clause_task_depend(taskdependin)>], operandSegmentSizes = array<i32: 1, 0, 1, 1, 0, 0>}> : (!llvm.ptr, i32, i1) -> ()
    "omp.target_exit_data"(%arg15, %arg16, %arg17) <{depend_iterated_kinds = [], depend_kinds = [#omp<clause_task_depend(taskdependin)>], operandSegmentSizes = array<i32: 1, 0, 1, 1, 0, 0>}> : (!llvm.ptr, i32, i1) -> ()
    "omp.target_update"(%arg15, %arg16, %arg17) <{depend_iterated_kinds = [], depend_kinds = [#omp<clause_task_depend(taskdependin)>], operandSegmentSizes = array<i32: 1, 0, 1, 1, 0, 0>}> : (!llvm.ptr, i32, i1) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i64)>, linkage = #llvm.linkage<external>, sym_name = "private_with_map_idx", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg12: !llvm.ptr, %arg13: i64):
    %12 = "llvm.mlir.undef"() : () -> !llvm.struct<(ptr, i64)>
    %13 = "llvm.insertvalue"(%12, %arg12) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i64)>, !llvm.ptr) -> !llvm.struct<(ptr, i64)>
    %14 = "llvm.insertvalue"(%13, %arg13) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, i64)>, i64) -> !llvm.struct<(ptr, i64)>
    %15 = "llvm.extractvalue"(%14) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i64)>) -> !llvm.ptr
    %16 = "llvm.extractvalue"(%14) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, i64)>) -> i64
    %17 = "llvm.mlir.undef"() : () -> !llvm.struct<(ptr, i64)>
    %18 = "llvm.insertvalue"(%17, %15) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i64)>, !llvm.ptr) -> !llvm.struct<(ptr, i64)>
    %19 = "llvm.insertvalue"(%18, %16) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, i64)>, i64) -> !llvm.struct<(ptr, i64)>
    "omp.target"(%19) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0>, private_maps = array<i64: 0>, private_syms = [@struct_firstprivatizer]}> ({
    ^bb0(%arg14: !llvm.struct<(ptr, i64)>):
      "omp.terminator"() : () -> ()
    }) : (!llvm.struct<(ptr, i64)>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "struct_firstprivatizer", type = !llvm.struct<(ptr, i64)>}> ({
  }, {
  ^bb0(%arg10: !llvm.struct<(ptr, i64)>, %arg11: !llvm.struct<(ptr, i64)>):
    "omp.yield"(%arg10) : (!llvm.struct<(ptr, i64)>) -> ()
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64)>, linkage = #llvm.linkage<external>, sym_name = "map_from_global_gep", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg8: i64):
    %9 = "llvm.mlir.addressof"() <{global_name = @global_array}> : () -> !llvm.ptr
    %10 = "llvm.getelementptr"(%9, %arg8) <{elem_type = i8, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
    %11 = "omp.map.info"(%10) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%11) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    ^bb0(%arg9: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "reciprocal_a", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %6 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %7 = "llvm.alloca"(%6) <{elem_type = i32}> : (i64) -> !llvm.ptr
    %8 = "omp.map.info"(%7) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%8) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    ^bb0(%arg7: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.call"(%6) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @reciprocal_b, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64)>, linkage = #llvm.linkage<external>, sym_name = "reciprocal_b", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg5: i64):
    %3 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %4 = "llvm.alloca"(%3) <{elem_type = i32}> : (i64) -> !llvm.ptr
    %5 = "omp.map.info"(%4) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%5) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    ^bb0(%arg6: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @reciprocal_a, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "foo", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) {omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (enter)>} : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "privatizer", type = i32}> ({
  }, {
  ^bb0(%arg3: !llvm.ptr, %arg4: !llvm.ptr):
    %2 = "llvm.load"(%arg3) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.store"(%2, %arg4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.yield"(%arg4) : (!llvm.ptr) -> ()
  }, {
  }) : () -> ()
  "omp.declare_reduction"() <{sym_name = "reduction", type = i32}> ({
  }, {
  ^bb0(%arg2: i32):
    %1 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "omp.yield"(%1) : (i32) -> ()
  }, {
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "llvm.add"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "omp.yield"(%0) : (i32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, constant, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "global_scalar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = !llvm.array<8 x i8>, linkage = #llvm.linkage<external>, sym_name = "global_array", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "declare_target_enter_any", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) {omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (enter), automap = false>} : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "declare_target_enter_host", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) {omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (enter), automap = false>} : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "declare_target_enter_nohost", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) {omp.declare_target = #omp.declaretarget<device_type = (nohost), capture_clause = (enter), automap = false>} : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "declare_target_link_any", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) {omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (link), automap = false>} : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "declare_target_link_host", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) {omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (link), automap = false>} : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "declare_target_link_nohost", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) {omp.declare_target = #omp.declaretarget<device_type = (nohost), capture_clause = (link), automap = false>} : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{llvm.nocapture}, {llvm.nocapture}, {}, {llvm.signext}, {}], function_type = !llvm.func<void (ptr, ptr, ptr, i8, i32)>, linkage = #llvm.linkage<external>, sym_name = "LangRTPlaceholderFunc", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) {omp.is_target_device = true} : () -> ()

"#,
        }
        accept llvm_dialect_cover_2 {
            input: r#"llvm.func @fastmathFlagsFunc(f32) -> f32

llvm.func @fastmathFlags(%arg0: f32, %arg1 : vector<2xf32>) {
  %0 = llvm.fadd %arg0, %arg0 {fastmathFlags = #llvm.fastmath<nnan, ninf>} : f32
  %1 = llvm.fsub %arg0, %arg0 {fastmathFlags = #llvm.fastmath<nnan, ninf>} : f32
  %2 = llvm.fmul %arg0, %arg0 {fastmathFlags = #llvm.fastmath<nnan, ninf>} : f32
  %3 = llvm.fdiv %arg0, %arg0 {fastmathFlags = #llvm.fastmath<nnan, ninf>} : f32
  %4 = llvm.frem %arg0, %arg0 {fastmathFlags = #llvm.fastmath<nnan, ninf>} : f32

  %5 = llvm.fcmp "oeq" %arg0, %arg0 {fastmathFlags = #llvm.fastmath<nnan, ninf>} : f32

  %6 = llvm.fneg %arg0 {fastmathFlags = #llvm.fastmath<nnan, ninf>} : f32

  %8 = llvm.call @fastmathFlagsFunc(%arg0) {fastmathFlags = #llvm.fastmath<none>} : (f32) -> (f32)
  %9 = llvm.call @fastmathFlagsFunc(%arg0) {fastmathFlags = #llvm.fastmath<nnan>} : (f32) -> (f32)
  %10 = llvm.call @fastmathFlagsFunc(%arg0) {fastmathFlags = #llvm.fastmath<ninf>} : (f32) -> (f32)
  %11 = llvm.call @fastmathFlagsFunc(%arg0) {fastmathFlags = #llvm.fastmath<nsz>} : (f32) -> (f32)
  %12 = llvm.call @fastmathFlagsFunc(%arg0) {fastmathFlags = #llvm.fastmath<arcp>} : (f32) -> (f32)
  %13 = llvm.call @fastmathFlagsFunc(%arg0) {fastmathFlags = #llvm.fastmath<contract>} : (f32) -> (f32)
  %14 = llvm.call @fastmathFlagsFunc(%arg0) {fastmathFlags = #llvm.fastmath<afn>} : (f32) -> (f32)
  %15 = llvm.call @fastmathFlagsFunc(%arg0) {fastmathFlags = #llvm.fastmath<reassoc>} : (f32) -> (f32)
  %16 = llvm.call @fastmathFlagsFunc(%arg0) {fastmathFlags = #llvm.fastmath<fast>} : (f32) -> (f32)

  %17 = "llvm.intr.copysign"(%arg0, %arg0) {fastmathFlags = #llvm.fastmath<fast>} : (f32, f32) -> f32
  %18 = "llvm.intr.copysign"(%arg0, %arg0) {fastmathFlags = #llvm.fastmath<afn>} : (f32, f32) -> f32

  %exp = llvm.mlir.constant(1 : i32) : i32
  %19 = "llvm.intr.powi"(%arg0, %exp) {fastmathFlags = #llvm.fastmath<fast>} : (f32, i32) -> f32
  %20 = "llvm.intr.powi"(%arg0, %exp) {fastmathFlags = #llvm.fastmath<afn>} : (f32, i32) -> f32

  %21 = llvm.intr.vector.reduce.fmax(%arg1) {fastmathFlags = #llvm.fastmath<nnan>} : (vector<2xf32>) -> f32
  %22 = llvm.intr.vector.reduce.fmin(%arg1) {fastmathFlags = #llvm.fastmath<nnan>} : (vector<2xf32>) -> f32

  %23 = llvm.intr.vector.reduce.fmaximum(%arg1) {fastmathFlags = #llvm.fastmath<nnan>} : (vector<2xf32>) -> f32
  %24 = llvm.intr.vector.reduce.fminimum(%arg1) {fastmathFlags = #llvm.fastmath<nnan>} : (vector<2xf32>) -> f32

  %25 = llvm.mlir.constant(true) : i1
  %26 = llvm.select %25, %arg0, %20 {fastmathFlags = #llvm.fastmath<contract>} : i1, f32

  %27 = llvm.fpext %arg0 fastmath<nnan> : f32 to f64
  %28 = llvm.fptrunc %arg0 fastmath<fast> : f32 to f16
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @fastmathFlagsFunc(f32) -> f32
  llvm.func @fastmathFlags(%arg0: f32, %arg1: vector<2xf32>) {
    %0 = llvm.fadd %arg0, %arg0 {fastmathFlags = #llvm.fastmath<nnan, ninf>} : f32
    %1 = llvm.fsub %arg0, %arg0 {fastmathFlags = #llvm.fastmath<nnan, ninf>} : f32
    %2 = llvm.fmul %arg0, %arg0 {fastmathFlags = #llvm.fastmath<nnan, ninf>} : f32
    %3 = llvm.fdiv %arg0, %arg0 {fastmathFlags = #llvm.fastmath<nnan, ninf>} : f32
    %4 = llvm.frem %arg0, %arg0 {fastmathFlags = #llvm.fastmath<nnan, ninf>} : f32
    %5 = llvm.fcmp "oeq" %arg0, %arg0 {fastmathFlags = #llvm.fastmath<nnan, ninf>} : f32
    %6 = llvm.fneg %arg0 {fastmathFlags = #llvm.fastmath<nnan, ninf>} : f32
    %7 = llvm.call @fastmathFlagsFunc(%arg0) : (f32) -> f32
    %8 = llvm.call @fastmathFlagsFunc(%arg0) {fastmathFlags = #llvm.fastmath<nnan>} : (f32) -> f32
    %9 = llvm.call @fastmathFlagsFunc(%arg0) {fastmathFlags = #llvm.fastmath<ninf>} : (f32) -> f32
    %10 = llvm.call @fastmathFlagsFunc(%arg0) {fastmathFlags = #llvm.fastmath<nsz>} : (f32) -> f32
    %11 = llvm.call @fastmathFlagsFunc(%arg0) {fastmathFlags = #llvm.fastmath<arcp>} : (f32) -> f32
    %12 = llvm.call @fastmathFlagsFunc(%arg0) {fastmathFlags = #llvm.fastmath<contract>} : (f32) -> f32
    %13 = llvm.call @fastmathFlagsFunc(%arg0) {fastmathFlags = #llvm.fastmath<afn>} : (f32) -> f32
    %14 = llvm.call @fastmathFlagsFunc(%arg0) {fastmathFlags = #llvm.fastmath<reassoc>} : (f32) -> f32
    %15 = llvm.call @fastmathFlagsFunc(%arg0) {fastmathFlags = #llvm.fastmath<fast>} : (f32) -> f32
    %16 = llvm.intr.copysign(%arg0, %arg0) {fastmathFlags = #llvm.fastmath<fast>} : (f32, f32) -> f32
    %17 = llvm.intr.copysign(%arg0, %arg0) {fastmathFlags = #llvm.fastmath<afn>} : (f32, f32) -> f32
    %18 = llvm.mlir.constant(1 : i32) : i32
    %19 = llvm.intr.powi(%arg0, %18) {fastmathFlags = #llvm.fastmath<fast>} : (f32, i32) -> f32
    %20 = llvm.intr.powi(%arg0, %18) {fastmathFlags = #llvm.fastmath<afn>} : (f32, i32) -> f32
    %21 = llvm.intr.vector.reduce.fmax(%arg1) {fastmathFlags = #llvm.fastmath<nnan>} : (vector<2xf32>) -> f32
    %22 = llvm.intr.vector.reduce.fmin(%arg1) {fastmathFlags = #llvm.fastmath<nnan>} : (vector<2xf32>) -> f32
    %23 = llvm.intr.vector.reduce.fmaximum(%arg1) {fastmathFlags = #llvm.fastmath<nnan>} : (vector<2xf32>) -> f32
    %24 = llvm.intr.vector.reduce.fminimum(%arg1) {fastmathFlags = #llvm.fastmath<nnan>} : (vector<2xf32>) -> f32
    %25 = llvm.mlir.constant(true) : i1
    %26 = llvm.select %25, %arg0, %20 {fastmathFlags = #llvm.fastmath<contract>} : i1, f32
    %27 = llvm.fpext %arg0 fastmath<nnan> : f32 to f64
    %28 = llvm.fptrunc %arg0 fastmath<fast> : f32 to f16
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "fastmathFlagsFunc", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<2xf32>)>, linkage = #llvm.linkage<external>, sym_name = "fastmathFlags", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: vector<2xf32>):
    %0 = "llvm.fadd"(%arg0, %arg0) <{fastmathFlags = #llvm.fastmath<nnan, ninf>}> : (f32, f32) -> f32
    %1 = "llvm.fsub"(%arg0, %arg0) <{fastmathFlags = #llvm.fastmath<nnan, ninf>}> : (f32, f32) -> f32
    %2 = "llvm.fmul"(%arg0, %arg0) <{fastmathFlags = #llvm.fastmath<nnan, ninf>}> : (f32, f32) -> f32
    %3 = "llvm.fdiv"(%arg0, %arg0) <{fastmathFlags = #llvm.fastmath<nnan, ninf>}> : (f32, f32) -> f32
    %4 = "llvm.frem"(%arg0, %arg0) <{fastmathFlags = #llvm.fastmath<nnan, ninf>}> : (f32, f32) -> f32
    %5 = "llvm.fcmp"(%arg0, %arg0) <{fastmathFlags = #llvm.fastmath<nnan, ninf>, predicate = 1 : i64}> : (f32, f32) -> i1
    %6 = "llvm.fneg"(%arg0) <{fastmathFlags = #llvm.fastmath<nnan, ninf>}> : (f32) -> f32
    %7 = "llvm.call"(%arg0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @fastmathFlagsFunc, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> f32
    %8 = "llvm.call"(%arg0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @fastmathFlagsFunc, fastmathFlags = #llvm.fastmath<nnan>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> f32
    %9 = "llvm.call"(%arg0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @fastmathFlagsFunc, fastmathFlags = #llvm.fastmath<ninf>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> f32
    %10 = "llvm.call"(%arg0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @fastmathFlagsFunc, fastmathFlags = #llvm.fastmath<nsz>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> f32
    %11 = "llvm.call"(%arg0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @fastmathFlagsFunc, fastmathFlags = #llvm.fastmath<arcp>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> f32
    %12 = "llvm.call"(%arg0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @fastmathFlagsFunc, fastmathFlags = #llvm.fastmath<contract>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> f32
    %13 = "llvm.call"(%arg0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @fastmathFlagsFunc, fastmathFlags = #llvm.fastmath<afn>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> f32
    %14 = "llvm.call"(%arg0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @fastmathFlagsFunc, fastmathFlags = #llvm.fastmath<reassoc>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> f32
    %15 = "llvm.call"(%arg0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @fastmathFlagsFunc, fastmathFlags = #llvm.fastmath<fast>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> f32
    %16 = "llvm.intr.copysign"(%arg0, %arg0) <{fastmathFlags = #llvm.fastmath<fast>}> : (f32, f32) -> f32
    %17 = "llvm.intr.copysign"(%arg0, %arg0) <{fastmathFlags = #llvm.fastmath<afn>}> : (f32, f32) -> f32
    %18 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %19 = "llvm.intr.powi"(%arg0, %18) <{fastmathFlags = #llvm.fastmath<fast>}> : (f32, i32) -> f32
    %20 = "llvm.intr.powi"(%arg0, %18) <{fastmathFlags = #llvm.fastmath<afn>}> : (f32, i32) -> f32
    %21 = "llvm.intr.vector.reduce.fmax"(%arg1) <{fastmathFlags = #llvm.fastmath<nnan>}> : (vector<2xf32>) -> f32
    %22 = "llvm.intr.vector.reduce.fmin"(%arg1) <{fastmathFlags = #llvm.fastmath<nnan>}> : (vector<2xf32>) -> f32
    %23 = "llvm.intr.vector.reduce.fmaximum"(%arg1) <{fastmathFlags = #llvm.fastmath<nnan>}> : (vector<2xf32>) -> f32
    %24 = "llvm.intr.vector.reduce.fminimum"(%arg1) <{fastmathFlags = #llvm.fastmath<nnan>}> : (vector<2xf32>) -> f32
    %25 = "llvm.mlir.constant"() <{value = true}> : () -> i1
    %26 = "llvm.select"(%25, %arg0, %20) <{fastmathFlags = #llvm.fastmath<contract>}> : (i1, f32, f32) -> f32
    %27 = "llvm.fpext"(%arg0) <{fastmathFlags = #llvm.fastmath<nnan>}> : (f32) -> f64
    %28 = "llvm.fptrunc"(%arg0) <{fastmathFlags = #llvm.fastmath<fast>}> : (f32) -> f16
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_3 {
            input: r#"#file = #llvm.di_file<"foo.mlir" in "/foo/">
#variable = #llvm.di_local_variable<scope = #file>
#variableAddr = #llvm.di_local_variable<scope = #file>
#label = #llvm.di_label<scope = #file>

func.func @inner_func_inlinable(%ptr : !llvm.ptr) -> i32 {
  %0 = llvm.mlir.constant(42 : i32) : i32
  %stack = llvm.intr.stacksave : !llvm.ptr
  llvm.store %0, %ptr { alignment = 8 } : i32, !llvm.ptr
  %1 = llvm.load %ptr { alignment = 8 } : !llvm.ptr -> i32
  llvm.intr.dbg.value #variable = %0 : i32
  llvm.intr.dbg.declare #variableAddr = %ptr : !llvm.ptr
  llvm.intr.dbg.label #label
  %byte = llvm.mlir.constant(43 : i8) : i8
  %true = llvm.mlir.constant(1 : i1) : i1
  "llvm.intr.memset"(%ptr, %byte, %0) <{isVolatile = true}> : (!llvm.ptr, i8, i32) -> ()
  "llvm.intr.memmove"(%ptr, %ptr, %0) <{isVolatile = true}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
  "llvm.intr.memcpy"(%ptr, %ptr, %0) <{isVolatile = true}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
  llvm.intr.assume %true : i1
  llvm.fence release
  %2 = llvm.atomicrmw add %ptr, %0 monotonic : !llvm.ptr, i32
  %3 = llvm.cmpxchg %ptr, %0, %1 acq_rel monotonic : !llvm.ptr, i32
  llvm.inline_asm has_side_effects "foo", "bar" : () -> ()
  llvm.cond_br %true, ^bb1, ^bb2
^bb1:
  llvm.unreachable
^bb2:
  llvm.intr.stackrestore %stack : !llvm.ptr
  llvm.call_intrinsic "llvm.x86.sse41.round.ss"() : () -> (vector<8xf32>)
  return %1 : i32
}

func.func @test_inline(%ptr : !llvm.ptr) -> i32 {
  %0 = call @inner_func_inlinable(%ptr) : (!llvm.ptr) -> i32
  return %0 : i32
}
"#,
            custom: r#"#di_file = #llvm.di_file<"foo.mlir" in "/foo/">
#di_label = #llvm.di_label<scope = #di_file>
#di_local_variable = #llvm.di_local_variable<scope = #di_file>
module {
  func.func @inner_func_inlinable(%arg0: !llvm.ptr) -> i32 {
    %0 = llvm.mlir.constant(42 : i32) : i32
    %1 = llvm.intr.stacksave : !llvm.ptr
    llvm.store %0, %arg0 {alignment = 8 : i64} : i32, !llvm.ptr
    %2 = llvm.load %arg0 {alignment = 8 : i64} : !llvm.ptr -> i32
    llvm.intr.dbg.value #di_local_variable = %0 : i32
    llvm.intr.dbg.declare #di_local_variable = %arg0 : !llvm.ptr
    llvm.intr.dbg.label #di_label
    %3 = llvm.mlir.constant(43 : i8) : i8
    %4 = llvm.mlir.constant(true) : i1
    "llvm.intr.memset"(%arg0, %3, %0) <{isVolatile = true}> : (!llvm.ptr, i8, i32) -> ()
    "llvm.intr.memmove"(%arg0, %arg0, %0) <{isVolatile = true}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    "llvm.intr.memcpy"(%arg0, %arg0, %0) <{isVolatile = true}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    llvm.intr.assume %4 : i1
    llvm.fence release
    %5 = llvm.atomicrmw add %arg0, %0 monotonic : !llvm.ptr, i32
    %6 = llvm.cmpxchg %arg0, %0, %2 acq_rel monotonic : !llvm.ptr, i32
    llvm.inline_asm has_side_effects "foo", "bar"  : () -> ()
    llvm.cond_br %4, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    llvm.unreachable
  ^bb2:  // pred: ^bb0
    llvm.intr.stackrestore %1 : !llvm.ptr
    %7 = llvm.call_intrinsic "llvm.x86.sse41.round.ss"() : () -> vector<8xf32>
    return %2 : i32
  }
  func.func @test_inline(%arg0: !llvm.ptr) -> i32 {
    %0 = call @inner_func_inlinable(%arg0) : (!llvm.ptr) -> i32
    return %0 : i32
  }
}

"#,
            generic: r#"#di_file = #llvm.di_file<"foo.mlir" in "/foo/">
#di_label = #llvm.di_label<scope = #di_file>
#di_local_variable = #llvm.di_local_variable<scope = #di_file>
"builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> i32, sym_name = "inner_func_inlinable"}> ({
  ^bb0(%arg1: !llvm.ptr):
    %1 = "llvm.mlir.constant"() <{value = 42 : i32}> : () -> i32
    %2 = "llvm.intr.stacksave"() : () -> !llvm.ptr
    "llvm.store"(%1, %arg1) <{alignment = 8 : i64, ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %3 = "llvm.load"(%arg1) <{alignment = 8 : i64, ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.intr.dbg.value"(%1) <{locationExpr = #llvm.di_expression<>, varInfo = #di_local_variable}> : (i32) -> ()
    "llvm.intr.dbg.declare"(%arg1) <{locationExpr = #llvm.di_expression<>, varInfo = #di_local_variable}> : (!llvm.ptr) -> ()
    "llvm.intr.dbg.label"() <{label = #di_label}> : () -> ()
    %4 = "llvm.mlir.constant"() <{value = 43 : i8}> : () -> i8
    %5 = "llvm.mlir.constant"() <{value = true}> : () -> i1
    "llvm.intr.memset"(%arg1, %4, %1) <{isVolatile = true}> : (!llvm.ptr, i8, i32) -> ()
    "llvm.intr.memmove"(%arg1, %arg1, %1) <{isVolatile = true}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    "llvm.intr.memcpy"(%arg1, %arg1, %1) <{isVolatile = true}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    "llvm.intr.assume"(%5) <{op_bundle_sizes = array<i32>}> : (i1) -> ()
    "llvm.fence"() <{ordering = 5 : i64}> : () -> ()
    %6 = "llvm.atomicrmw"(%arg1, %1) <{bin_op = 1 : i64, ordering = 2 : i64}> : (!llvm.ptr, i32) -> i32
    %7 = "llvm.cmpxchg"(%arg1, %1, %3) <{failure_ordering = 2 : i64, success_ordering = 6 : i64}> : (!llvm.ptr, i32, i32) -> !llvm.struct<(i32, i1)>
    "llvm.inline_asm"() <{asm_string = "foo", constraints = "bar", has_side_effects, tail_call_kind = #llvm.tailcallkind<none>}> : () -> ()
    "llvm.cond_br"(%5)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    "llvm.unreachable"() : () -> ()
  ^bb2:  // pred: ^bb0
    "llvm.intr.stackrestore"(%2) : (!llvm.ptr) -> ()
    %8 = "llvm.call_intrinsic"() <{fastmathFlags = #llvm.fastmath<none>, intrin = "llvm.x86.sse41.round.ss", op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> vector<8xf32>
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr) -> i32, sym_name = "test_inline"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "func.call"(%arg0) <{callee = @inner_func_inlinable}> : (!llvm.ptr) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_4 {
            input: r#"llvm.func @omp_atomic_capture_prefix_update(
  %x: !llvm.ptr, %v: !llvm.ptr, %expr: i32,
  %xf: !llvm.ptr, %vf: !llvm.ptr, %exprf: f32) -> () {
  omp.atomic.capture {
    omp.atomic.update %x : !llvm.ptr {
    ^bb0(%xval: i32):
      %newval = llvm.add %xval, %expr : i32
      omp.yield(%newval : i32)
    }
    omp.atomic.read %v = %x : !llvm.ptr, !llvm.ptr, i32
  }

  omp.atomic.capture {
    omp.atomic.update %x : !llvm.ptr {
    ^bb0(%xval: i32):
      %newval = llvm.sub %xval, %expr : i32
      omp.yield(%newval : i32)
    }
    omp.atomic.read %v = %x : !llvm.ptr, !llvm.ptr, i32
  }

  omp.atomic.capture {
    omp.atomic.update %x : !llvm.ptr {
    ^bb0(%xval: i32):
      %newval = llvm.and %xval, %expr : i32
      omp.yield(%newval : i32)
    }
    omp.atomic.read %v = %x : !llvm.ptr, !llvm.ptr, i32
  }

  omp.atomic.capture {
    omp.atomic.update %x : !llvm.ptr {
    ^bb0(%xval: i32):
      %newval = llvm.or %xval, %expr : i32
      omp.yield(%newval : i32)
    }
    omp.atomic.read %v = %x : !llvm.ptr, !llvm.ptr, i32
  }

  omp.atomic.capture {
    omp.atomic.update %x : !llvm.ptr {
    ^bb0(%xval: i32):
      %newval = llvm.xor %xval, %expr : i32
      omp.yield(%newval : i32)
    }
    omp.atomic.read %v = %x : !llvm.ptr, !llvm.ptr, i32
  }

  omp.atomic.capture {
    omp.atomic.update %x : !llvm.ptr {
    ^bb0(%xval: i32):
      %newval = llvm.mul %xval, %expr : i32
      omp.yield(%newval : i32)
    }
    omp.atomic.read %v = %x : !llvm.ptr, !llvm.ptr, i32
  }

  omp.atomic.capture {
    omp.atomic.update %x : !llvm.ptr {
    ^bb0(%xval: i32):
      %newval = llvm.sdiv %xval, %expr : i32
      omp.yield(%newval : i32)
    }
    omp.atomic.read %v = %x : !llvm.ptr, !llvm.ptr, i32
  }

  omp.atomic.capture {
    omp.atomic.update %x : !llvm.ptr {
    ^bb0(%xval: i32):
      %newval = llvm.udiv %xval, %expr : i32
      omp.yield(%newval : i32)
    }
    omp.atomic.read %v = %x : !llvm.ptr, !llvm.ptr, i32
  }

  omp.atomic.capture {
    omp.atomic.update %x : !llvm.ptr {
    ^bb0(%xval: i32):
      %newval = llvm.shl %xval, %expr : i32
      omp.yield(%newval : i32)
    }
    omp.atomic.read %v = %x : !llvm.ptr, !llvm.ptr, i32
  }

  omp.atomic.capture {
    omp.atomic.update %x : !llvm.ptr {
    ^bb0(%xval: i32):
      %newval = llvm.lshr %xval, %expr : i32
      omp.yield(%newval : i32)
    }
    omp.atomic.read %v = %x : !llvm.ptr, !llvm.ptr, i32
  }

  omp.atomic.capture {
    omp.atomic.update %x : !llvm.ptr {
    ^bb0(%xval: i32):
      %newval = llvm.ashr %xval, %expr : i32
      omp.yield(%newval : i32)
    }
    omp.atomic.read %v = %x : !llvm.ptr, !llvm.ptr, i32
  }

  omp.atomic.capture {
    omp.atomic.update %x : !llvm.ptr {
    ^bb0(%xval: i32):
      %newval = "llvm.intr.smax"(%xval, %expr) : (i32, i32) -> i32
      omp.yield(%newval : i32)
    }
    omp.atomic.read %v = %x : !llvm.ptr, !llvm.ptr, i32
  }

  omp.atomic.capture {
    omp.atomic.update %x : !llvm.ptr {
    ^bb0(%xval: i32):
      %newval = "llvm.intr.smin"(%xval, %expr) : (i32, i32) -> i32
      omp.yield(%newval : i32)
    }
    omp.atomic.read %v = %x : !llvm.ptr, !llvm.ptr, i32
  }

  omp.atomic.capture {
    omp.atomic.update %x : !llvm.ptr {
    ^bb0(%xval: i32):
      %newval = "llvm.intr.umax"(%xval, %expr) : (i32, i32) -> i32
      omp.yield(%newval : i32)
    }
    omp.atomic.read %v = %x : !llvm.ptr, !llvm.ptr, i32
  }

  omp.atomic.capture {
    omp.atomic.update %x : !llvm.ptr {
    ^bb0(%xval: i32):
      %newval = "llvm.intr.umin"(%xval, %expr) : (i32, i32) -> i32
      omp.yield(%newval : i32)
    }
    omp.atomic.read %v = %x : !llvm.ptr, !llvm.ptr, i32
  }

  omp.atomic.capture {
    omp.atomic.update %xf : !llvm.ptr {
    ^bb0(%xval: f32):
      %newval = llvm.fadd %xval, %exprf : f32
      omp.yield(%newval : f32)
    }
    omp.atomic.read %vf = %xf : !llvm.ptr, !llvm.ptr, f32
  }

  omp.atomic.capture {
    omp.atomic.update %xf : !llvm.ptr {
    ^bb0(%xval: f32):
      %newval = llvm.fsub %xval, %exprf : f32
      omp.yield(%newval : f32)
    }
    omp.atomic.read %vf = %xf : !llvm.ptr, !llvm.ptr, f32
  }

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_atomic_capture_prefix_update(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: i32, %arg3: !llvm.ptr, %arg4: !llvm.ptr, %arg5: f32) {
    omp.atomic.capture {
      omp.atomic.update %arg0 : !llvm.ptr {
      ^bb0(%arg6: i32):
        %0 = llvm.add %arg6, %arg2 : i32
        omp.yield(%0 : i32)
      }
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32
    }
    omp.atomic.capture {
      omp.atomic.update %arg0 : !llvm.ptr {
      ^bb0(%arg6: i32):
        %0 = llvm.sub %arg6, %arg2 : i32
        omp.yield(%0 : i32)
      }
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32
    }
    omp.atomic.capture {
      omp.atomic.update %arg0 : !llvm.ptr {
      ^bb0(%arg6: i32):
        %0 = llvm.and %arg6, %arg2 : i32
        omp.yield(%0 : i32)
      }
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32
    }
    omp.atomic.capture {
      omp.atomic.update %arg0 : !llvm.ptr {
      ^bb0(%arg6: i32):
        %0 = llvm.or %arg6, %arg2 : i32
        omp.yield(%0 : i32)
      }
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32
    }
    omp.atomic.capture {
      omp.atomic.update %arg0 : !llvm.ptr {
      ^bb0(%arg6: i32):
        %0 = llvm.xor %arg6, %arg2 : i32
        omp.yield(%0 : i32)
      }
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32
    }
    omp.atomic.capture {
      omp.atomic.update %arg0 : !llvm.ptr {
      ^bb0(%arg6: i32):
        %0 = llvm.mul %arg6, %arg2 : i32
        omp.yield(%0 : i32)
      }
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32
    }
    omp.atomic.capture {
      omp.atomic.update %arg0 : !llvm.ptr {
      ^bb0(%arg6: i32):
        %0 = llvm.sdiv %arg6, %arg2 : i32
        omp.yield(%0 : i32)
      }
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32
    }
    omp.atomic.capture {
      omp.atomic.update %arg0 : !llvm.ptr {
      ^bb0(%arg6: i32):
        %0 = llvm.udiv %arg6, %arg2 : i32
        omp.yield(%0 : i32)
      }
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32
    }
    omp.atomic.capture {
      omp.atomic.update %arg0 : !llvm.ptr {
      ^bb0(%arg6: i32):
        %0 = llvm.shl %arg6, %arg2 : i32
        omp.yield(%0 : i32)
      }
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32
    }
    omp.atomic.capture {
      omp.atomic.update %arg0 : !llvm.ptr {
      ^bb0(%arg6: i32):
        %0 = llvm.lshr %arg6, %arg2 : i32
        omp.yield(%0 : i32)
      }
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32
    }
    omp.atomic.capture {
      omp.atomic.update %arg0 : !llvm.ptr {
      ^bb0(%arg6: i32):
        %0 = llvm.ashr %arg6, %arg2 : i32
        omp.yield(%0 : i32)
      }
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32
    }
    omp.atomic.capture {
      omp.atomic.update %arg0 : !llvm.ptr {
      ^bb0(%arg6: i32):
        %0 = llvm.intr.smax(%arg6, %arg2) : (i32, i32) -> i32
        omp.yield(%0 : i32)
      }
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32
    }
    omp.atomic.capture {
      omp.atomic.update %arg0 : !llvm.ptr {
      ^bb0(%arg6: i32):
        %0 = llvm.intr.smin(%arg6, %arg2) : (i32, i32) -> i32
        omp.yield(%0 : i32)
      }
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32
    }
    omp.atomic.capture {
      omp.atomic.update %arg0 : !llvm.ptr {
      ^bb0(%arg6: i32):
        %0 = llvm.intr.umax(%arg6, %arg2) : (i32, i32) -> i32
        omp.yield(%0 : i32)
      }
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32
    }
    omp.atomic.capture {
      omp.atomic.update %arg0 : !llvm.ptr {
      ^bb0(%arg6: i32):
        %0 = llvm.intr.umin(%arg6, %arg2) : (i32, i32) -> i32
        omp.yield(%0 : i32)
      }
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32
    }
    omp.atomic.capture {
      omp.atomic.update %arg3 : !llvm.ptr {
      ^bb0(%arg6: f32):
        %0 = llvm.fadd %arg6, %arg5 : f32
        omp.yield(%0 : f32)
      }
      omp.atomic.read %arg4 = %arg3 : !llvm.ptr, !llvm.ptr, f32
    }
    omp.atomic.capture {
      omp.atomic.update %arg3 : !llvm.ptr {
      ^bb0(%arg6: f32):
        %0 = llvm.fsub %arg6, %arg5 : f32
        omp.yield(%0 : f32)
      }
      omp.atomic.read %arg4 = %arg3 : !llvm.ptr, !llvm.ptr, f32
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr, i32, ptr, ptr, f32)>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_capture_prefix_update", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: i32, %arg3: !llvm.ptr, %arg4: !llvm.ptr, %arg5: f32):
    "omp.atomic.capture"() ({
      "omp.atomic.update"(%arg0) ({
      ^bb0(%arg22: i32):
        %16 = "llvm.add"(%arg22, %arg2) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
        "omp.yield"(%16) : (i32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.atomic.capture"() ({
      "omp.atomic.update"(%arg0) ({
      ^bb0(%arg21: i32):
        %15 = "llvm.sub"(%arg21, %arg2) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
        "omp.yield"(%15) : (i32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.atomic.capture"() ({
      "omp.atomic.update"(%arg0) ({
      ^bb0(%arg20: i32):
        %14 = "llvm.and"(%arg20, %arg2) : (i32, i32) -> i32
        "omp.yield"(%14) : (i32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.atomic.capture"() ({
      "omp.atomic.update"(%arg0) ({
      ^bb0(%arg19: i32):
        %13 = "llvm.or"(%arg19, %arg2) : (i32, i32) -> i32
        "omp.yield"(%13) : (i32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.atomic.capture"() ({
      "omp.atomic.update"(%arg0) ({
      ^bb0(%arg18: i32):
        %12 = "llvm.xor"(%arg18, %arg2) : (i32, i32) -> i32
        "omp.yield"(%12) : (i32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.atomic.capture"() ({
      "omp.atomic.update"(%arg0) ({
      ^bb0(%arg17: i32):
        %11 = "llvm.mul"(%arg17, %arg2) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
        "omp.yield"(%11) : (i32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.atomic.capture"() ({
      "omp.atomic.update"(%arg0) ({
      ^bb0(%arg16: i32):
        %10 = "llvm.sdiv"(%arg16, %arg2) : (i32, i32) -> i32
        "omp.yield"(%10) : (i32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.atomic.capture"() ({
      "omp.atomic.update"(%arg0) ({
      ^bb0(%arg15: i32):
        %9 = "llvm.udiv"(%arg15, %arg2) : (i32, i32) -> i32
        "omp.yield"(%9) : (i32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.atomic.capture"() ({
      "omp.atomic.update"(%arg0) ({
      ^bb0(%arg14: i32):
        %8 = "llvm.shl"(%arg14, %arg2) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
        "omp.yield"(%8) : (i32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.atomic.capture"() ({
      "omp.atomic.update"(%arg0) ({
      ^bb0(%arg13: i32):
        %7 = "llvm.lshr"(%arg13, %arg2) : (i32, i32) -> i32
        "omp.yield"(%7) : (i32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.atomic.capture"() ({
      "omp.atomic.update"(%arg0) ({
      ^bb0(%arg12: i32):
        %6 = "llvm.ashr"(%arg12, %arg2) : (i32, i32) -> i32
        "omp.yield"(%6) : (i32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.atomic.capture"() ({
      "omp.atomic.update"(%arg0) ({
      ^bb0(%arg11: i32):
        %5 = "llvm.intr.smax"(%arg11, %arg2) : (i32, i32) -> i32
        "omp.yield"(%5) : (i32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.atomic.capture"() ({
      "omp.atomic.update"(%arg0) ({
      ^bb0(%arg10: i32):
        %4 = "llvm.intr.smin"(%arg10, %arg2) : (i32, i32) -> i32
        "omp.yield"(%4) : (i32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.atomic.capture"() ({
      "omp.atomic.update"(%arg0) ({
      ^bb0(%arg9: i32):
        %3 = "llvm.intr.umax"(%arg9, %arg2) : (i32, i32) -> i32
        "omp.yield"(%3) : (i32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.atomic.capture"() ({
      "omp.atomic.update"(%arg0) ({
      ^bb0(%arg8: i32):
        %2 = "llvm.intr.umin"(%arg8, %arg2) : (i32, i32) -> i32
        "omp.yield"(%2) : (i32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.atomic.capture"() ({
      "omp.atomic.update"(%arg3) ({
      ^bb0(%arg7: f32):
        %1 = "llvm.fadd"(%arg7, %arg5) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
        "omp.yield"(%1) : (f32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.atomic.read"(%arg3, %arg4) <{element_type = f32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.atomic.capture"() ({
      "omp.atomic.update"(%arg3) ({
      ^bb0(%arg6: f32):
        %0 = "llvm.fsub"(%arg6, %arg5) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
        "omp.yield"(%0) : (f32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.atomic.read"(%arg3, %arg4) <{element_type = f32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_5 {
            input: r#"llvm.func @arm_sve_sdot(%arg0: vector<[16]xi8>,
                        %arg1: vector<[16]xi8>,
                        %arg2: vector<[4]xi32>)
                        -> vector<[4]xi32> {
  %0 = "arm_sve.intr.sdot"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_smmla(%arg0: vector<[16]xi8>,
                         %arg1: vector<[16]xi8>,
                         %arg2: vector<[4]xi32>)
                         -> vector<[4]xi32> {
  %0 = "arm_sve.intr.smmla"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_udot(%arg0: vector<[16]xi8>,
                        %arg1: vector<[16]xi8>,
                        %arg2: vector<[4]xi32>)
                        -> vector<[4]xi32> {
  %0 = "arm_sve.intr.udot"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_ummla(%arg0: vector<[16]xi8>,
                         %arg1: vector<[16]xi8>,
                         %arg2: vector<[4]xi32>)
                         -> vector<[4]xi32> {
  %0 = "arm_sve.intr.ummla"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_usmmla(%arg0: vector<[16]xi8>,
                         %arg1: vector<[16]xi8>,
                         %arg2: vector<[4]xi32>)
                         -> vector<[4]xi32> {
  %0 = "arm_sve.intr.usmmla"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_bfmmla(%arg0: vector<[8]xbf16>,
                          %arg1: vector<[8]xbf16>,
                          %arg2: vector<[4]xf32>)
                          -> vector<[4]xf32> {
  %0 = "arm_sve.intr.bfmmla"(%arg2, %arg0, %arg1) :
    (vector<[4]xf32>, vector<[8]xbf16>, vector<[8]xbf16>)
        -> vector<[4]xf32>
  llvm.return %0 : vector<[4]xf32>
}

llvm.func @arm_sve_arithi(%arg0: vector<[4]xi32>,
                          %arg1: vector<[4]xi32>,
                          %arg2: vector<[4]xi32>)
                          -> vector<[4]xi32> {
  %0 = llvm.mul %arg0, %arg1 : vector<[4]xi32>
  %1 = llvm.add %0, %arg2 : vector<[4]xi32>
  llvm.return %1 : vector<[4]xi32>
}

llvm.func @arm_sve_arithf(%arg0: vector<[4]xf32>,
                          %arg1: vector<[4]xf32>,
                          %arg2: vector<[4]xf32>)
                          -> vector<[4]xf32> {
  %0 = llvm.fmul %arg0, %arg1 : vector<[4]xf32>
  %1 = llvm.fadd %0, %arg2 : vector<[4]xf32>
  llvm.return %1 : vector<[4]xf32>
}

llvm.func @arm_sve_arithi_masked(%arg0: vector<[4]xi32>,
                                 %arg1: vector<[4]xi32>,
                                 %arg2: vector<[4]xi32>,
                                 %arg3: vector<[4]xi32>,
                                 %arg4: vector<[4]xi32>,
                                 %arg5: vector<[4]xi1>)
                                 -> vector<[4]xi32> {
  %0 = "arm_sve.intr.add"(%arg5, %arg0, %arg1) : (vector<[4]xi1>,
                                                  vector<[4]xi32>,
                                                  vector<[4]xi32>)
                                                  -> vector<[4]xi32>
  %1 = "arm_sve.intr.sub"(%arg5, %0, %arg1) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %2 = "arm_sve.intr.mul"(%arg5, %1, %arg3) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %3 = "arm_sve.intr.sdiv"(%arg5, %2, %arg4) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %4 = "arm_sve.intr.udiv"(%arg5, %3, %arg4) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  llvm.return %4 : vector<[4]xi32>
}

llvm.func @arm_sve_arithf_masked(%arg0: vector<[4]xf32>,
                                 %arg1: vector<[4]xf32>,
                                 %arg2: vector<[4]xf32>,
                                 %arg3: vector<[4]xf32>,
                                 %arg4: vector<[4]xf32>,
                                 %arg5: vector<[4]xi1>)
                                 -> vector<[4]xf32> {
  %0 = "arm_sve.intr.fadd"(%arg5, %arg0, %arg1) : (vector<[4]xi1>,
                                                   vector<[4]xf32>,
                                                   vector<[4]xf32>)
                                                   -> vector<[4]xf32>
  %1 = "arm_sve.intr.fsub"(%arg5, %0, %arg2) : (vector<[4]xi1>,
                                                vector<[4]xf32>,
                                                vector<[4]xf32>)
                                                -> vector<[4]xf32>
  %2 = "arm_sve.intr.fmul"(%arg5, %1, %arg3) : (vector<[4]xi1>,
                                                vector<[4]xf32>,
                                                vector<[4]xf32>)
                                                -> vector<[4]xf32>
  %3 = "arm_sve.intr.fdiv"(%arg5, %2, %arg4) : (vector<[4]xi1>,
                                                vector<[4]xf32>,
                                                vector<[4]xf32>)
                                                -> vector<[4]xf32>
  llvm.return %3 : vector<[4]xf32>
}

llvm.func @arm_sve_mask_genf(%arg0: vector<[4]xf32>,
                             %arg1: vector<[4]xf32>)
                             -> vector<[4]xi1> {
  %0 = llvm.fcmp "oeq" %arg0, %arg1 : vector<[4]xf32>
  llvm.return %0 : vector<[4]xi1>
}

llvm.func @arm_sve_mask_geni(%arg0: vector<[4]xi32>,
                             %arg1: vector<[4]xi32>)
                             -> vector<[4]xi1> {
  %0 = llvm.icmp "uge" %arg0, %arg1 : vector<[4]xi32>
  llvm.return %0 : vector<[4]xi1>
}

llvm.func @arm_sve_abs_diff(%arg0: vector<[4]xi32>,
                            %arg1: vector<[4]xi32>)
                            -> vector<[4]xi32> {
  %0 = llvm.sub %arg0, %arg0  : vector<[4]xi32>
  %1 = llvm.icmp "sge" %arg0, %arg1 : vector<[4]xi32>
  %2 = llvm.icmp "slt" %arg0, %arg1 : vector<[4]xi32>
  %3 = "arm_sve.intr.sub"(%1, %arg0, %arg1) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %4 = "arm_sve.intr.sub"(%2, %arg1, %arg0) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %5 = "arm_sve.intr.add"(%1, %0, %3) : (vector<[4]xi1>,
                                         vector<[4]xi32>,
                                         vector<[4]xi32>)
                                         -> vector<[4]xi32>
  %6 = "arm_sve.intr.add"(%2, %5, %4) : (vector<[4]xi1>,
                                         vector<[4]xi32>,
                                         vector<[4]xi32>)
                                         -> vector<[4]xi32>
  llvm.return %6 : vector<[4]xi32>
}

llvm.func @memcopy(%arg0: !llvm.ptr, %arg1: !llvm.ptr,
                   %arg2: i64, %arg3: i64, %arg4: i64,
                   %arg5: !llvm.ptr, %arg6: !llvm.ptr,
                   %arg7: i64, %arg8: i64, %arg9: i64,
                   %arg10: i64) {
  %0 = llvm.mlir.undef : !llvm.struct<(ptr, ptr, i64,
                                       array<1 x i64>, array<1 x i64>)>
  %1 = llvm.insertvalue %arg0, %0[0] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %2 = llvm.insertvalue %arg1, %1[1] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %3 = llvm.insertvalue %arg2, %2[2] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %4 = llvm.insertvalue %arg3, %3[3, 0] : !llvm.struct<(ptr, ptr, i64,
                                                        array<1 x i64>,
                                                        array<1 x i64>)>
  %5 = llvm.insertvalue %arg4, %4[4, 0] : !llvm.struct<(ptr, ptr, i64,
                                                        array<1 x i64>,
                                                        array<1 x i64>)>
  %6 = llvm.mlir.undef : !llvm.struct<(ptr, ptr, i64,
                                       array<1 x i64>,
                                       array<1 x i64>)>
  %7 = llvm.insertvalue %arg5, %6[0] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %8 = llvm.insertvalue %arg6, %7[1] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %9 = llvm.insertvalue %arg7, %8[2] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %10 = llvm.insertvalue %arg8, %9[3, 0] : !llvm.struct<(ptr, ptr, i64,
                                                         array<1 x i64>,
                                                         array<1 x i64>)>
  %11 = llvm.insertvalue %arg9, %10[4, 0] : !llvm.struct<(ptr, ptr, i64,
                                                         array<1 x i64>,
                                                         array<1 x i64>)>
  %12 = llvm.mlir.constant(0 : index) : i64
  %13 = llvm.mlir.constant(4 : index) : i64
  %14 = "llvm.intr.vscale"() : () -> i64
  %15 = llvm.mul %14, %13  : i64
  llvm.br ^bb1(%12 : i64)
^bb1(%16: i64):
  %17 = llvm.icmp "slt" %16, %arg10 : i64
  llvm.cond_br %17, ^bb2, ^bb3
^bb2:
  %18 = llvm.extractvalue %5[1] : !llvm.struct<(ptr, ptr, i64,
                                                array<1 x i64>,
                                                array<1 x i64>)>
  %19 = llvm.getelementptr %18[%16] : (!llvm.ptr, i64) -> !llvm.ptr, f32
  %21 = llvm.load %19 : !llvm.ptr -> vector<[4]xf32>
  %22 = llvm.extractvalue %11[1] : !llvm.struct<(ptr, ptr, i64,
                                                 array<1 x i64>,
                                                 array<1 x i64>)>
  %23 = llvm.getelementptr %22[%16] : (!llvm.ptr, i64) -> !llvm.ptr, f32
  llvm.store %21, %23 : vector<[4]xf32>, !llvm.ptr
  %25 = llvm.add %16, %15  : i64
  llvm.br ^bb1(%25 : i64)
^bb3:
  llvm.return
}

llvm.func @get_vector_scale() -> i64 {
  %0 = "llvm.intr.vscale"() : () -> i64
  llvm.return %0 : i64
}

llvm.func @arm_sve_convert_from_svbool(%nxv16i1 : vector<[16]xi1>) {
  %res0 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[8]xi1>
  %res1 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[4]xi1>
  %res2 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[2]xi1>
  %res3 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[1]xi1>
  llvm.return
}

llvm.func @arm_sve_convert_to_svbool(
                                       %nxv8i1  : vector<[8]xi1>,
                                       %nxv4i1  : vector<[4]xi1>,
                                       %nxv2i1  : vector<[2]xi1>,
                                       %nxv1i1  : vector<[1]xi1>
) {
  %res0 = "arm_sve.intr.convert.to.svbool"(%nxv8i1)
    : (vector<[8]xi1>) -> vector<[16]xi1>
  %res1 = "arm_sve.intr.convert.to.svbool"(%nxv4i1)
    : (vector<[4]xi1>) -> vector<[16]xi1>
  %res2 = "arm_sve.intr.convert.to.svbool"(%nxv2i1)
    : (vector<[2]xi1>) -> vector<[16]xi1>
  %res3 = "arm_sve.intr.convert.to.svbool"(%nxv1i1)
    : (vector<[1]xi1>) -> vector<[16]xi1>
  llvm.return
}

llvm.func @arm_sve_zip_x2(%nxv16i8: vector<[16]xi8>, %nxv8i16: vector<[8]xi16>, %nxv4i32: vector<[4]xi32>, %nxv2i64: vector<[2]xi64>) {
  %0 = "arm_sve.intr.zip.x2"(%nxv16i8, %nxv16i8) : (vector<[16]xi8>, vector<[16]xi8>)
    -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>)>
  %1 = "arm_sve.intr.zip.x2"(%nxv8i16, %nxv8i16) : (vector<[8]xi16>, vector<[8]xi16>)
    -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>)>
  %2 = "arm_sve.intr.zip.x2"(%nxv4i32, %nxv4i32) : (vector<[4]xi32>, vector<[4]xi32>)
    -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>)>
  %3 = "arm_sve.intr.zip.x2"(%nxv2i64, %nxv2i64) : (vector<[2]xi64>, vector<[2]xi64>)
     -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>)>
  llvm.return
}

llvm.func @arm_sve_zip_x4(%nxv16i8: vector<[16]xi8>, %nxv8i16: vector<[8]xi16>, %nxv4i32: vector<[4]xi32>, %nxv2i64: vector<[2]xi64>) {
  %0 = "arm_sve.intr.zip.x4"(%nxv16i8, %nxv16i8, %nxv16i8, %nxv16i8) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)
    -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)>
  %1 = "arm_sve.intr.zip.x4"(%nxv8i16, %nxv8i16, %nxv8i16, %nxv8i16) : (vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)
    -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)>
  %2 = "arm_sve.intr.zip.x4"(%nxv4i32, %nxv4i32, %nxv4i32, %nxv4i32) : (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)
    -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>
  %3 = "arm_sve.intr.zip.x4"(%nxv2i64, %nxv2i64, %nxv2i64, %nxv2i64) : (vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)
     -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)>
  llvm.return
}

llvm.func @arm_sve_whilelt(%base: i64, %n: i64) {
  // call <vscale x 2 x i1> @llvm.aarch64.sve.whilelt.nxv2i1.i64(i64 %[[BASE]], i64 %[[N]])
  %1 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[2]xi1>
  // call <vscale x 4 x i1> @llvm.aarch64.sve.whilelt.nxv4i1.i64(i64 %[[BASE]], i64 %[[N]])
  %2 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[4]xi1>
  // call <vscale x 8 x i1> @llvm.aarch64.sve.whilelt.nxv8i1.i64(i64 %[[BASE]], i64 %[[N]])
  %3 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[8]xi1>
  // call <vscale x 16 x i1> @llvm.aarch64.sve.whilelt.nxv16i1.i64(i64 %[[BASE]], i64 %[[N]])
  %4 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[16]xi1>
  llvm.return
}

llvm.func @arm_sve_psel(%pn: vector<[16]xi1>, %p1: vector<[2]xi1>, %p2: vector<[4]xi1>, %p3: vector<[8]xi1>, %p4: vector<[16]xi1>, %index: i32) {
  "arm_sve.intr.psel"(%pn, %p1, %index) : (vector<[16]xi1>, vector<[2]xi1>, i32) -> vector<[16]xi1>
  "arm_sve.intr.psel"(%pn, %p2, %index) : (vector<[16]xi1>, vector<[4]xi1>, i32) -> vector<[16]xi1>
  "arm_sve.intr.psel"(%pn, %p3, %index) : (vector<[16]xi1>, vector<[8]xi1>, i32) -> vector<[16]xi1>
  "arm_sve.intr.psel"(%pn, %p4, %index) : (vector<[16]xi1>, vector<[16]xi1>, i32) -> vector<[16]xi1>
  llvm.return
}

llvm.func @arm_sve_dupq_lane(%nxv16i8: vector<[16]xi8>, %nxv8i16:  vector<[8]xi16>,
                             %nxv8f16: vector<[8]xf16>, %nxv8bf16: vector<[8]xbf16>,
                             %nxv4i32: vector<[4]xi32>, %nxv4f32:  vector<[4]xf32>,
                             %nxv2i64: vector<[2]xi64>, %nxv2f64:  vector<[2]xf64>) {
  %0 = "arm_sve.intr.dupq_lane"(%nxv16i8) <{lane = 0 : i64}> : (vector<[16]xi8>) -> vector<[16]xi8>
  %1 = "arm_sve.intr.dupq_lane"(%nxv8i16) <{lane = 1 : i64}> : (vector<[8]xi16>) -> vector<[8]xi16>
  %2 = "arm_sve.intr.dupq_lane"(%nxv8f16) <{lane = 2 : i64}> : (vector<[8]xf16>) -> vector<[8]xf16>
  %3 = "arm_sve.intr.dupq_lane"(%nxv8bf16) <{lane = 3 : i64}> : (vector<[8]xbf16>) -> vector<[8]xbf16>
  %4 = "arm_sve.intr.dupq_lane"(%nxv4i32) <{lane = 4 : i64}> : (vector<[4]xi32>) -> vector<[4]xi32>
  %5 = "arm_sve.intr.dupq_lane"(%nxv4f32) <{lane = 5 : i64}> : (vector<[4]xf32>) -> vector<[4]xf32>
  %6 = "arm_sve.intr.dupq_lane"(%nxv2i64) <{lane = 6 : i64}> : (vector<[2]xi64>) -> vector<[2]xi64>
  %7 = "arm_sve.intr.dupq_lane"(%nxv2f64) <{lane = 7 : i64}> : (vector<[2]xf64>) -> vector<[2]xf64>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sve_sdot(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.sdot"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_smmla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.smmla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_udot(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.udot"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_ummla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.ummla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_usmmla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.usmmla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_bfmmla(%arg0: vector<[8]xbf16>, %arg1: vector<[8]xbf16>, %arg2: vector<[4]xf32>) -> vector<[4]xf32> {
    %0 = arm_sve.intr.bfmmla %arg2, %arg0, %arg1 : vector<[8]xbf16> to vector<[4]xf32>
    llvm.return %0 : vector<[4]xf32>
  }
  llvm.func @arm_sve_arithi(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = llvm.mul %arg0, %arg1 : vector<[4]xi32>
    %1 = llvm.add %0, %arg2 : vector<[4]xi32>
    llvm.return %1 : vector<[4]xi32>
  }
  llvm.func @arm_sve_arithf(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>, %arg2: vector<[4]xf32>) -> vector<[4]xf32> {
    %0 = llvm.fmul %arg0, %arg1 : vector<[4]xf32>
    %1 = llvm.fadd %0, %arg2 : vector<[4]xf32>
    llvm.return %1 : vector<[4]xf32>
  }
  llvm.func @arm_sve_arithi_masked(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>, %arg2: vector<[4]xi32>, %arg3: vector<[4]xi32>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xi1>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.add"(%arg5, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %1 = "arm_sve.intr.sub"(%arg5, %0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %2 = "arm_sve.intr.mul"(%arg5, %1, %arg3) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %3 = "arm_sve.intr.sdiv"(%arg5, %2, %arg4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %4 = "arm_sve.intr.udiv"(%arg5, %3, %arg4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    llvm.return %4 : vector<[4]xi32>
  }
  llvm.func @arm_sve_arithf_masked(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>, %arg2: vector<[4]xf32>, %arg3: vector<[4]xf32>, %arg4: vector<[4]xf32>, %arg5: vector<[4]xi1>) -> vector<[4]xf32> {
    %0 = "arm_sve.intr.fadd"(%arg5, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %1 = "arm_sve.intr.fsub"(%arg5, %0, %arg2) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %2 = "arm_sve.intr.fmul"(%arg5, %1, %arg3) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %3 = "arm_sve.intr.fdiv"(%arg5, %2, %arg4) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    llvm.return %3 : vector<[4]xf32>
  }
  llvm.func @arm_sve_mask_genf(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>) -> vector<[4]xi1> {
    %0 = llvm.fcmp "oeq" %arg0, %arg1 : vector<[4]xf32>
    llvm.return %0 : vector<[4]xi1>
  }
  llvm.func @arm_sve_mask_geni(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>) -> vector<[4]xi1> {
    %0 = llvm.icmp "uge" %arg0, %arg1 : vector<[4]xi32>
    llvm.return %0 : vector<[4]xi1>
  }
  llvm.func @arm_sve_abs_diff(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = llvm.sub %arg0, %arg0 : vector<[4]xi32>
    %1 = llvm.icmp "sge" %arg0, %arg1 : vector<[4]xi32>
    %2 = llvm.icmp "slt" %arg0, %arg1 : vector<[4]xi32>
    %3 = "arm_sve.intr.sub"(%1, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %4 = "arm_sve.intr.sub"(%2, %arg1, %arg0) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %5 = "arm_sve.intr.add"(%1, %0, %3) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %6 = "arm_sve.intr.add"(%2, %5, %4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    llvm.return %6 : vector<[4]xi32>
  }
  llvm.func @memcopy(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: i64, %arg3: i64, %arg4: i64, %arg5: !llvm.ptr, %arg6: !llvm.ptr, %arg7: i64, %arg8: i64, %arg9: i64, %arg10: i64) {
    %0 = llvm.mlir.undef : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %1 = llvm.insertvalue %arg0, %0[0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %2 = llvm.insertvalue %arg1, %1[1] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %3 = llvm.insertvalue %arg2, %2[2] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %4 = llvm.insertvalue %arg3, %3[3, 0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %5 = llvm.insertvalue %arg4, %4[4, 0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %6 = llvm.mlir.undef : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %7 = llvm.insertvalue %arg5, %6[0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %8 = llvm.insertvalue %arg6, %7[1] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %9 = llvm.insertvalue %arg7, %8[2] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %10 = llvm.insertvalue %arg8, %9[3, 0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %11 = llvm.insertvalue %arg9, %10[4, 0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %12 = llvm.mlir.constant(0 : index) : i64
    %13 = llvm.mlir.constant(4 : index) : i64
    %14 = "llvm.intr.vscale"() : () -> i64
    %15 = llvm.mul %14, %13 : i64
    llvm.br ^bb1(%12 : i64)
  ^bb1(%16: i64):  // 2 preds: ^bb0, ^bb2
    %17 = llvm.icmp "slt" %16, %arg10 : i64
    llvm.cond_br %17, ^bb2, ^bb3
  ^bb2:  // pred: ^bb1
    %18 = llvm.extractvalue %5[1] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %19 = llvm.getelementptr %18[%16] : (!llvm.ptr, i64) -> !llvm.ptr, f32
    %20 = llvm.load %19 : !llvm.ptr -> vector<[4]xf32>
    %21 = llvm.extractvalue %11[1] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %22 = llvm.getelementptr %21[%16] : (!llvm.ptr, i64) -> !llvm.ptr, f32
    llvm.store %20, %22 : vector<[4]xf32>, !llvm.ptr
    %23 = llvm.add %16, %15 : i64
    llvm.br ^bb1(%23 : i64)
  ^bb3:  // pred: ^bb1
    llvm.return
  }
  llvm.func @get_vector_scale() -> i64 {
    %0 = "llvm.intr.vscale"() : () -> i64
    llvm.return %0 : i64
  }
  llvm.func @arm_sve_convert_from_svbool(%arg0: vector<[16]xi1>) {
    %0 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[8]xi1>
    %1 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[4]xi1>
    %2 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[2]xi1>
    %3 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[1]xi1>
    llvm.return
  }
  llvm.func @arm_sve_convert_to_svbool(%arg0: vector<[8]xi1>, %arg1: vector<[4]xi1>, %arg2: vector<[2]xi1>, %arg3: vector<[1]xi1>) {
    %0 = "arm_sve.intr.convert.to.svbool"(%arg0) : (vector<[8]xi1>) -> vector<[16]xi1>
    %1 = "arm_sve.intr.convert.to.svbool"(%arg1) : (vector<[4]xi1>) -> vector<[16]xi1>
    %2 = "arm_sve.intr.convert.to.svbool"(%arg2) : (vector<[2]xi1>) -> vector<[16]xi1>
    %3 = "arm_sve.intr.convert.to.svbool"(%arg3) : (vector<[1]xi1>) -> vector<[16]xi1>
    llvm.return
  }
  llvm.func @arm_sve_zip_x2(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[4]xi32>, %arg3: vector<[2]xi64>) {
    %0 = "arm_sve.intr.zip.x2"(%arg0, %arg0) : (vector<[16]xi8>, vector<[16]xi8>) -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>)>
    %1 = "arm_sve.intr.zip.x2"(%arg1, %arg1) : (vector<[8]xi16>, vector<[8]xi16>) -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>)>
    %2 = "arm_sve.intr.zip.x2"(%arg2, %arg2) : (vector<[4]xi32>, vector<[4]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>)>
    %3 = "arm_sve.intr.zip.x2"(%arg3, %arg3) : (vector<[2]xi64>, vector<[2]xi64>) -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>)>
    llvm.return
  }
  llvm.func @arm_sve_zip_x4(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[4]xi32>, %arg3: vector<[2]xi64>) {
    %0 = "arm_sve.intr.zip.x4"(%arg0, %arg0, %arg0, %arg0) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)>
    %1 = "arm_sve.intr.zip.x4"(%arg1, %arg1, %arg1, %arg1) : (vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>) -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)>
    %2 = "arm_sve.intr.zip.x4"(%arg2, %arg2, %arg2, %arg2) : (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>
    %3 = "arm_sve.intr.zip.x4"(%arg3, %arg3, %arg3, %arg3) : (vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>) -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)>
    llvm.return
  }
  llvm.func @arm_sve_whilelt(%arg0: i64, %arg1: i64) {
    %0 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[2]xi1>
    %1 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[4]xi1>
    %2 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[8]xi1>
    %3 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[16]xi1>
    llvm.return
  }
  llvm.func @arm_sve_psel(%arg0: vector<[16]xi1>, %arg1: vector<[2]xi1>, %arg2: vector<[4]xi1>, %arg3: vector<[8]xi1>, %arg4: vector<[16]xi1>, %arg5: i32) {
    %0 = "arm_sve.intr.psel"(%arg0, %arg1, %arg5) : (vector<[16]xi1>, vector<[2]xi1>, i32) -> vector<[16]xi1>
    %1 = "arm_sve.intr.psel"(%arg0, %arg2, %arg5) : (vector<[16]xi1>, vector<[4]xi1>, i32) -> vector<[16]xi1>
    %2 = "arm_sve.intr.psel"(%arg0, %arg3, %arg5) : (vector<[16]xi1>, vector<[8]xi1>, i32) -> vector<[16]xi1>
    %3 = "arm_sve.intr.psel"(%arg0, %arg4, %arg5) : (vector<[16]xi1>, vector<[16]xi1>, i32) -> vector<[16]xi1>
    llvm.return
  }
  llvm.func @arm_sve_dupq_lane(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[8]xf16>, %arg3: vector<[8]xbf16>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xf32>, %arg6: vector<[2]xi64>, %arg7: vector<[2]xf64>) {
    %0 = "arm_sve.intr.dupq_lane"(%arg0) <{lane = 0 : i64}> : (vector<[16]xi8>) -> vector<[16]xi8>
    %1 = "arm_sve.intr.dupq_lane"(%arg1) <{lane = 1 : i64}> : (vector<[8]xi16>) -> vector<[8]xi16>
    %2 = "arm_sve.intr.dupq_lane"(%arg2) <{lane = 2 : i64}> : (vector<[8]xf16>) -> vector<[8]xf16>
    %3 = "arm_sve.intr.dupq_lane"(%arg3) <{lane = 3 : i64}> : (vector<[8]xbf16>) -> vector<[8]xbf16>
    %4 = "arm_sve.intr.dupq_lane"(%arg4) <{lane = 4 : i64}> : (vector<[4]xi32>) -> vector<[4]xi32>
    %5 = "arm_sve.intr.dupq_lane"(%arg5) <{lane = 5 : i64}> : (vector<[4]xf32>) -> vector<[4]xf32>
    %6 = "arm_sve.intr.dupq_lane"(%arg6) <{lane = 6 : i64}> : (vector<[2]xi64>) -> vector<[2]xi64>
    %7 = "arm_sve.intr.dupq_lane"(%arg7) <{lane = 7 : i64}> : (vector<[2]xf64>) -> vector<[2]xf64>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_sdot", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg79: vector<[16]xi8>, %arg80: vector<[16]xi8>, %arg81: vector<[4]xi32>):
    %84 = "arm_sve.intr.sdot"(%arg81, %arg79, %arg80) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%84) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_smmla", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg76: vector<[16]xi8>, %arg77: vector<[16]xi8>, %arg78: vector<[4]xi32>):
    %83 = "arm_sve.intr.smmla"(%arg78, %arg76, %arg77) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%83) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_udot", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg73: vector<[16]xi8>, %arg74: vector<[16]xi8>, %arg75: vector<[4]xi32>):
    %82 = "arm_sve.intr.udot"(%arg75, %arg73, %arg74) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%82) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_ummla", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg70: vector<[16]xi8>, %arg71: vector<[16]xi8>, %arg72: vector<[4]xi32>):
    %81 = "arm_sve.intr.ummla"(%arg72, %arg70, %arg71) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%81) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_usmmla", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg67: vector<[16]xi8>, %arg68: vector<[16]xi8>, %arg69: vector<[4]xi32>):
    %80 = "arm_sve.intr.usmmla"(%arg69, %arg67, %arg68) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%80) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xf32> (vector<[8]xbf16>, vector<[8]xbf16>, vector<[4]xf32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_bfmmla", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg64: vector<[8]xbf16>, %arg65: vector<[8]xbf16>, %arg66: vector<[4]xf32>):
    %79 = "arm_sve.intr.bfmmla"(%arg66, %arg64, %arg65) : (vector<[4]xf32>, vector<[8]xbf16>, vector<[8]xbf16>) -> vector<[4]xf32>
    "llvm.return"(%79) : (vector<[4]xf32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_arithi", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg61: vector<[4]xi32>, %arg62: vector<[4]xi32>, %arg63: vector<[4]xi32>):
    %77 = "llvm.mul"(%arg61, %arg62) <{overflowFlags = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %78 = "llvm.add"(%77, %arg63) <{overflowFlags = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "llvm.return"(%78) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xf32> (vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_arithf", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg58: vector<[4]xf32>, %arg59: vector<[4]xf32>, %arg60: vector<[4]xf32>):
    %75 = "llvm.fmul"(%arg58, %arg59) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %76 = "llvm.fadd"(%75, %arg60) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    "llvm.return"(%76) : (vector<[4]xf32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_arithi_masked", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg52: vector<[4]xi32>, %arg53: vector<[4]xi32>, %arg54: vector<[4]xi32>, %arg55: vector<[4]xi32>, %arg56: vector<[4]xi32>, %arg57: vector<[4]xi1>):
    %70 = "arm_sve.intr.add"(%arg57, %arg52, %arg53) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %71 = "arm_sve.intr.sub"(%arg57, %70, %arg53) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %72 = "arm_sve.intr.mul"(%arg57, %71, %arg55) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %73 = "arm_sve.intr.sdiv"(%arg57, %72, %arg56) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %74 = "arm_sve.intr.udiv"(%arg57, %73, %arg56) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "llvm.return"(%74) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xf32> (vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_arithf_masked", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg46: vector<[4]xf32>, %arg47: vector<[4]xf32>, %arg48: vector<[4]xf32>, %arg49: vector<[4]xf32>, %arg50: vector<[4]xf32>, %arg51: vector<[4]xi1>):
    %66 = "arm_sve.intr.fadd"(%arg51, %arg46, %arg47) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %67 = "arm_sve.intr.fsub"(%arg51, %66, %arg48) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %68 = "arm_sve.intr.fmul"(%arg51, %67, %arg49) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %69 = "arm_sve.intr.fdiv"(%arg51, %68, %arg50) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    "llvm.return"(%69) : (vector<[4]xf32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi1> (vector<[4]xf32>, vector<[4]xf32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_mask_genf", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg44: vector<[4]xf32>, %arg45: vector<[4]xf32>):
    %65 = "llvm.fcmp"(%arg44, %arg45) <{fastmathFlags = #llvm.fastmath<none>, predicate = 1 : i64}> : (vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xi1>
    "llvm.return"(%65) : (vector<[4]xi1>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi1> (vector<[4]xi32>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_mask_geni", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg42: vector<[4]xi32>, %arg43: vector<[4]xi32>):
    %64 = "llvm.icmp"(%arg42, %arg43) <{predicate = 9 : i64}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi1>
    "llvm.return"(%64) : (vector<[4]xi1>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[4]xi32>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_abs_diff", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg40: vector<[4]xi32>, %arg41: vector<[4]xi32>):
    %57 = "llvm.sub"(%arg40, %arg40) <{overflowFlags = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %58 = "llvm.icmp"(%arg40, %arg41) <{predicate = 5 : i64}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi1>
    %59 = "llvm.icmp"(%arg40, %arg41) <{predicate = 2 : i64}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi1>
    %60 = "arm_sve.intr.sub"(%58, %arg40, %arg41) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %61 = "arm_sve.intr.sub"(%59, %arg41, %arg40) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %62 = "arm_sve.intr.add"(%58, %57, %60) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %63 = "arm_sve.intr.add"(%59, %62, %61) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "llvm.return"(%63) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr, i64, i64, i64, ptr, ptr, i64, i64, i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "memcopy", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg29: !llvm.ptr, %arg30: !llvm.ptr, %arg31: i64, %arg32: i64, %arg33: i64, %arg34: !llvm.ptr, %arg35: !llvm.ptr, %arg36: i64, %arg37: i64, %arg38: i64, %arg39: i64):
    %33 = "llvm.mlir.undef"() : () -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %34 = "llvm.insertvalue"(%33, %arg29) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, !llvm.ptr) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %35 = "llvm.insertvalue"(%34, %arg30) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, !llvm.ptr) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %36 = "llvm.insertvalue"(%35, %arg31) <{position = array<i64: 2>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %37 = "llvm.insertvalue"(%36, %arg32) <{position = array<i64: 3, 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %38 = "llvm.insertvalue"(%37, %arg33) <{position = array<i64: 4, 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %39 = "llvm.mlir.undef"() : () -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %40 = "llvm.insertvalue"(%39, %arg34) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, !llvm.ptr) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %41 = "llvm.insertvalue"(%40, %arg35) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, !llvm.ptr) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %42 = "llvm.insertvalue"(%41, %arg36) <{position = array<i64: 2>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %43 = "llvm.insertvalue"(%42, %arg37) <{position = array<i64: 3, 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %44 = "llvm.insertvalue"(%43, %arg38) <{position = array<i64: 4, 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %45 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
    %46 = "llvm.mlir.constant"() <{value = 4 : index}> : () -> i64
    %47 = "llvm.intr.vscale"() : () -> i64
    %48 = "llvm.mul"(%47, %46) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
    "llvm.br"(%45)[^bb1] : (i64) -> ()
  ^bb1(%49: i64):  // 2 preds: ^bb0, ^bb2
    %50 = "llvm.icmp"(%49, %arg39) <{predicate = 2 : i64}> : (i64, i64) -> i1
    "llvm.cond_br"(%50)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb2:  // pred: ^bb1
    %51 = "llvm.extractvalue"(%38) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>) -> !llvm.ptr
    %52 = "llvm.getelementptr"(%51, %49) <{elem_type = f32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
    %53 = "llvm.load"(%52) <{ordering = 0 : i64}> : (!llvm.ptr) -> vector<[4]xf32>
    %54 = "llvm.extractvalue"(%44) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>) -> !llvm.ptr
    %55 = "llvm.getelementptr"(%54, %49) <{elem_type = f32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
    "llvm.store"(%53, %55) <{ordering = 0 : i64}> : (vector<[4]xf32>, !llvm.ptr) -> ()
    %56 = "llvm.add"(%49, %48) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
    "llvm.br"(%56)[^bb1] : (i64) -> ()
  ^bb3:  // pred: ^bb1
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 ()>, linkage = #llvm.linkage<external>, sym_name = "get_vector_scale", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %32 = "llvm.intr.vscale"() : () -> i64
    "llvm.return"(%32) : (i64) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_convert_from_svbool", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg28: vector<[16]xi1>):
    %28 = "arm_sve.intr.convert.from.svbool"(%arg28) : (vector<[16]xi1>) -> vector<[8]xi1>
    %29 = "arm_sve.intr.convert.from.svbool"(%arg28) : (vector<[16]xi1>) -> vector<[4]xi1>
    %30 = "arm_sve.intr.convert.from.svbool"(%arg28) : (vector<[16]xi1>) -> vector<[2]xi1>
    %31 = "arm_sve.intr.convert.from.svbool"(%arg28) : (vector<[16]xi1>) -> vector<[1]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[8]xi1>, vector<[4]xi1>, vector<[2]xi1>, vector<[1]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_convert_to_svbool", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg24: vector<[8]xi1>, %arg25: vector<[4]xi1>, %arg26: vector<[2]xi1>, %arg27: vector<[1]xi1>):
    %24 = "arm_sve.intr.convert.to.svbool"(%arg24) : (vector<[8]xi1>) -> vector<[16]xi1>
    %25 = "arm_sve.intr.convert.to.svbool"(%arg25) : (vector<[4]xi1>) -> vector<[16]xi1>
    %26 = "arm_sve.intr.convert.to.svbool"(%arg26) : (vector<[2]xi1>) -> vector<[16]xi1>
    %27 = "arm_sve.intr.convert.to.svbool"(%arg27) : (vector<[1]xi1>) -> vector<[16]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi8>, vector<[8]xi16>, vector<[4]xi32>, vector<[2]xi64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_zip_x2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg20: vector<[16]xi8>, %arg21: vector<[8]xi16>, %arg22: vector<[4]xi32>, %arg23: vector<[2]xi64>):
    %20 = "arm_sve.intr.zip.x2"(%arg20, %arg20) : (vector<[16]xi8>, vector<[16]xi8>) -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>)>
    %21 = "arm_sve.intr.zip.x2"(%arg21, %arg21) : (vector<[8]xi16>, vector<[8]xi16>) -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>)>
    %22 = "arm_sve.intr.zip.x2"(%arg22, %arg22) : (vector<[4]xi32>, vector<[4]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>)>
    %23 = "arm_sve.intr.zip.x2"(%arg23, %arg23) : (vector<[2]xi64>, vector<[2]xi64>) -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>)>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi8>, vector<[8]xi16>, vector<[4]xi32>, vector<[2]xi64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_zip_x4", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg16: vector<[16]xi8>, %arg17: vector<[8]xi16>, %arg18: vector<[4]xi32>, %arg19: vector<[2]xi64>):
    %16 = "arm_sve.intr.zip.x4"(%arg16, %arg16, %arg16, %arg16) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)>
    %17 = "arm_sve.intr.zip.x4"(%arg17, %arg17, %arg17, %arg17) : (vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>) -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)>
    %18 = "arm_sve.intr.zip.x4"(%arg18, %arg18, %arg18, %arg18) : (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>
    %19 = "arm_sve.intr.zip.x4"(%arg19, %arg19, %arg19, %arg19) : (vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>) -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_whilelt", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg14: i64, %arg15: i64):
    %12 = "arm_sve.intr.whilelt"(%arg14, %arg15) : (i64, i64) -> vector<[2]xi1>
    %13 = "arm_sve.intr.whilelt"(%arg14, %arg15) : (i64, i64) -> vector<[4]xi1>
    %14 = "arm_sve.intr.whilelt"(%arg14, %arg15) : (i64, i64) -> vector<[8]xi1>
    %15 = "arm_sve.intr.whilelt"(%arg14, %arg15) : (i64, i64) -> vector<[16]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi1>, vector<[2]xi1>, vector<[4]xi1>, vector<[8]xi1>, vector<[16]xi1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_psel", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg8: vector<[16]xi1>, %arg9: vector<[2]xi1>, %arg10: vector<[4]xi1>, %arg11: vector<[8]xi1>, %arg12: vector<[16]xi1>, %arg13: i32):
    %8 = "arm_sve.intr.psel"(%arg8, %arg9, %arg13) : (vector<[16]xi1>, vector<[2]xi1>, i32) -> vector<[16]xi1>
    %9 = "arm_sve.intr.psel"(%arg8, %arg10, %arg13) : (vector<[16]xi1>, vector<[4]xi1>, i32) -> vector<[16]xi1>
    %10 = "arm_sve.intr.psel"(%arg8, %arg11, %arg13) : (vector<[16]xi1>, vector<[8]xi1>, i32) -> vector<[16]xi1>
    %11 = "arm_sve.intr.psel"(%arg8, %arg12, %arg13) : (vector<[16]xi1>, vector<[16]xi1>, i32) -> vector<[16]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi8>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xi32>, vector<[4]xf32>, vector<[2]xi64>, vector<[2]xf64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_dupq_lane", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[8]xf16>, %arg3: vector<[8]xbf16>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xf32>, %arg6: vector<[2]xi64>, %arg7: vector<[2]xf64>):
    %0 = "arm_sve.intr.dupq_lane"(%arg0) <{lane = 0 : i64}> : (vector<[16]xi8>) -> vector<[16]xi8>
    %1 = "arm_sve.intr.dupq_lane"(%arg1) <{lane = 1 : i64}> : (vector<[8]xi16>) -> vector<[8]xi16>
    %2 = "arm_sve.intr.dupq_lane"(%arg2) <{lane = 2 : i64}> : (vector<[8]xf16>) -> vector<[8]xf16>
    %3 = "arm_sve.intr.dupq_lane"(%arg3) <{lane = 3 : i64}> : (vector<[8]xbf16>) -> vector<[8]xbf16>
    %4 = "arm_sve.intr.dupq_lane"(%arg4) <{lane = 4 : i64}> : (vector<[4]xi32>) -> vector<[4]xi32>
    %5 = "arm_sve.intr.dupq_lane"(%arg5) <{lane = 5 : i64}> : (vector<[4]xf32>) -> vector<[4]xf32>
    %6 = "arm_sve.intr.dupq_lane"(%arg6) <{lane = 6 : i64}> : (vector<[2]xi64>) -> vector<[2]xi64>
    %7 = "arm_sve.intr.dupq_lane"(%arg7) <{lane = 7 : i64}> : (vector<[2]xf64>) -> vector<[2]xf64>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_6 {
            input: r#"// End-to-end test of all int reduction intrinsics (not exhaustive unit tests).
module {
  llvm.func @printNewline()
  llvm.func @printI64(i64)
  llvm.func @entry() {
    // Setup (1,2,3,4).
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.mlir.constant(2 : i64) : i64
    %2 = llvm.mlir.constant(3 : i64) : i64
    %3 = llvm.mlir.constant(4 : i64) : i64
    %4 = llvm.mlir.undef : vector<4xi64>
    %5 = llvm.mlir.constant(0 : index) : i64
    %6 = llvm.insertelement %0, %4[%5 : i64] : vector<4xi64>
    %7 = llvm.shufflevector %6, %4 [0, 0, 0, 0] : vector<4xi64>
    %8 = llvm.mlir.constant(1 : i64) : i64
    %9 = llvm.insertelement %1, %7[%8 : i64] : vector<4xi64>
    %10 = llvm.mlir.constant(2 : i64) : i64
    %11 = llvm.insertelement %2, %9[%10 : i64] : vector<4xi64>
    %12 = llvm.mlir.constant(3 : i64) : i64
    %v = llvm.insertelement %3, %11[%12 : i64] : vector<4xi64>

    %add = "llvm.intr.vector.reduce.add"(%v)
        : (vector<4xi64>) -> i64
    llvm.call @printI64(%add) : (i64) -> ()
    llvm.call @printNewline() : () -> ()

    %and = "llvm.intr.vector.reduce.and"(%v)
        : (vector<4xi64>) -> i64
    llvm.call @printI64(%and) : (i64) -> ()
    llvm.call @printNewline() : () -> ()

    %mul = "llvm.intr.vector.reduce.mul"(%v)
        : (vector<4xi64>) -> i64
    llvm.call @printI64(%mul) : (i64) -> ()
    llvm.call @printNewline() : () -> ()

    %or = "llvm.intr.vector.reduce.or"(%v)
        : (vector<4xi64>) -> i64
    llvm.call @printI64(%or) : (i64) -> ()
    llvm.call @printNewline() : () -> ()

    %smax = "llvm.intr.vector.reduce.smax"(%v)
        : (vector<4xi64>) -> i64
    llvm.call @printI64(%smax) : (i64) -> ()
    llvm.call @printNewline() : () -> ()

    %smin = "llvm.intr.vector.reduce.smin"(%v)
        : (vector<4xi64>) -> i64
    llvm.call @printI64(%smin) : (i64) -> ()
    llvm.call @printNewline() : () -> ()

    %umax = "llvm.intr.vector.reduce.umax"(%v)
        : (vector<4xi64>) -> i64
    llvm.call @printI64(%umax) : (i64) -> ()
    llvm.call @printNewline() : () -> ()

    %umin = "llvm.intr.vector.reduce.umin"(%v)
        : (vector<4xi64>) -> i64
    llvm.call @printI64(%umin) : (i64) -> ()
    llvm.call @printNewline() : () -> ()

    %xor = "llvm.intr.vector.reduce.xor"(%v)
        : (vector<4xi64>) -> i64
    llvm.call @printI64(%xor) : (i64) -> ()
    llvm.call @printNewline() : () -> ()

    llvm.return
  }
}
"#,
            custom: r#"module {
  llvm.func @printNewline()
  llvm.func @printI64(i64)
  llvm.func @entry() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.mlir.constant(2 : i64) : i64
    %2 = llvm.mlir.constant(3 : i64) : i64
    %3 = llvm.mlir.constant(4 : i64) : i64
    %4 = llvm.mlir.undef : vector<4xi64>
    %5 = llvm.mlir.constant(0 : index) : i64
    %6 = llvm.insertelement %0, %4[%5 : i64] : vector<4xi64>
    %7 = llvm.shufflevector %6, %4 [0, 0, 0, 0] : vector<4xi64> 
    %8 = llvm.mlir.constant(1 : i64) : i64
    %9 = llvm.insertelement %1, %7[%8 : i64] : vector<4xi64>
    %10 = llvm.mlir.constant(2 : i64) : i64
    %11 = llvm.insertelement %2, %9[%10 : i64] : vector<4xi64>
    %12 = llvm.mlir.constant(3 : i64) : i64
    %13 = llvm.insertelement %3, %11[%12 : i64] : vector<4xi64>
    %14 = "llvm.intr.vector.reduce.add"(%13) : (vector<4xi64>) -> i64
    llvm.call @printI64(%14) : (i64) -> ()
    llvm.call @printNewline() : () -> ()
    %15 = "llvm.intr.vector.reduce.and"(%13) : (vector<4xi64>) -> i64
    llvm.call @printI64(%15) : (i64) -> ()
    llvm.call @printNewline() : () -> ()
    %16 = "llvm.intr.vector.reduce.mul"(%13) : (vector<4xi64>) -> i64
    llvm.call @printI64(%16) : (i64) -> ()
    llvm.call @printNewline() : () -> ()
    %17 = "llvm.intr.vector.reduce.or"(%13) : (vector<4xi64>) -> i64
    llvm.call @printI64(%17) : (i64) -> ()
    llvm.call @printNewline() : () -> ()
    %18 = "llvm.intr.vector.reduce.smax"(%13) : (vector<4xi64>) -> i64
    llvm.call @printI64(%18) : (i64) -> ()
    llvm.call @printNewline() : () -> ()
    %19 = "llvm.intr.vector.reduce.smin"(%13) : (vector<4xi64>) -> i64
    llvm.call @printI64(%19) : (i64) -> ()
    llvm.call @printNewline() : () -> ()
    %20 = "llvm.intr.vector.reduce.umax"(%13) : (vector<4xi64>) -> i64
    llvm.call @printI64(%20) : (i64) -> ()
    llvm.call @printNewline() : () -> ()
    %21 = "llvm.intr.vector.reduce.umin"(%13) : (vector<4xi64>) -> i64
    llvm.call @printI64(%21) : (i64) -> ()
    llvm.call @printNewline() : () -> ()
    %22 = "llvm.intr.vector.reduce.xor"(%13) : (vector<4xi64>) -> i64
    llvm.call @printI64(%22) : (i64) -> ()
    llvm.call @printNewline() : () -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "printNewline", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64)>, linkage = #llvm.linkage<external>, sym_name = "printI64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "entry", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.mlir.constant"() <{value = 2 : i64}> : () -> i64
    %2 = "llvm.mlir.constant"() <{value = 3 : i64}> : () -> i64
    %3 = "llvm.mlir.constant"() <{value = 4 : i64}> : () -> i64
    %4 = "llvm.mlir.undef"() : () -> vector<4xi64>
    %5 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
    %6 = "llvm.insertelement"(%4, %0, %5) : (vector<4xi64>, i64, i64) -> vector<4xi64>
    %7 = "llvm.shufflevector"(%6, %4) <{mask = array<i32: 0, 0, 0, 0>}> : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %8 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %9 = "llvm.insertelement"(%7, %1, %8) : (vector<4xi64>, i64, i64) -> vector<4xi64>
    %10 = "llvm.mlir.constant"() <{value = 2 : i64}> : () -> i64
    %11 = "llvm.insertelement"(%9, %2, %10) : (vector<4xi64>, i64, i64) -> vector<4xi64>
    %12 = "llvm.mlir.constant"() <{value = 3 : i64}> : () -> i64
    %13 = "llvm.insertelement"(%11, %3, %12) : (vector<4xi64>, i64, i64) -> vector<4xi64>
    %14 = "llvm.intr.vector.reduce.add"(%13) : (vector<4xi64>) -> i64
    "llvm.call"(%14) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printI64, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %15 = "llvm.intr.vector.reduce.and"(%13) : (vector<4xi64>) -> i64
    "llvm.call"(%15) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printI64, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %16 = "llvm.intr.vector.reduce.mul"(%13) : (vector<4xi64>) -> i64
    "llvm.call"(%16) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printI64, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %17 = "llvm.intr.vector.reduce.or"(%13) : (vector<4xi64>) -> i64
    "llvm.call"(%17) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printI64, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %18 = "llvm.intr.vector.reduce.smax"(%13) : (vector<4xi64>) -> i64
    "llvm.call"(%18) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printI64, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %19 = "llvm.intr.vector.reduce.smin"(%13) : (vector<4xi64>) -> i64
    "llvm.call"(%19) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printI64, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %20 = "llvm.intr.vector.reduce.umax"(%13) : (vector<4xi64>) -> i64
    "llvm.call"(%20) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printI64, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %21 = "llvm.intr.vector.reduce.umin"(%13) : (vector<4xi64>) -> i64
    "llvm.call"(%21) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printI64, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %22 = "llvm.intr.vector.reduce.xor"(%13) : (vector<4xi64>) -> i64
    "llvm.call"(%22) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printI64, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_7 {
            input: r#"// Varaidic argument list (va_list) and the extraction logics are ABI-specific.

// Check if variadic functions can be called and the correct variadic argument
// can be extracted.

llvm.func @caller() -> i32 {
  %0 = llvm.mlir.constant(3 : i32) : i32
  %1 = llvm.mlir.constant(2 : i32) : i32
  %2 = llvm.mlir.constant(1 : i32) : i32
  %3 = llvm.call @foo(%2, %1, %0) vararg(!llvm.func<i32 (i32, ...)>) : (i32, i32, i32) -> i32
  llvm.return %3 : i32
}

// Equivalent C code:
// int foo(int X, ...) {
//  va_list args;
//  va_start(args, X);
//  int num = va_arg(args, int);
//  va_end(args);
//  return num;
//}
llvm.func @foo(%arg0: i32, ...) -> i32 {
  %0 = llvm.mlir.constant(8 : i64) : i64
  %1 = llvm.mlir.constant(2 : i32) : i32
  %2 = llvm.mlir.constant(0 : i64) : i64
  %3 = llvm.mlir.constant(0 : i64) : i64
  %4 = llvm.mlir.constant(8 : i32) : i32
  %5 = llvm.mlir.constant(3 : i32) : i32
  %6 = llvm.mlir.constant(0 : i64) : i64
  %7 = llvm.mlir.constant(0 : i64) : i64
  %8 = llvm.mlir.constant(41 : i32) : i32
  %9 = llvm.mlir.constant(0 : i32) : i32
  %10 = llvm.mlir.constant(0 : i64) : i64
  %11 = llvm.mlir.constant(0 : i64) : i64
  %12 = llvm.mlir.constant(1 : i32) : i32
  %13 = llvm.alloca %12 x !llvm.array<1 x struct<"struct.va_list", (i32, i32, ptr, ptr)>> {alignment = 8 : i64} : (i32) -> !llvm.ptr
  llvm.intr.vastart %13 : !llvm.ptr
  %15 = llvm.getelementptr %13[%11, %10, 0] : (!llvm.ptr, i64, i64) -> !llvm.ptr, !llvm.array<1 x struct<"struct.va_list", (i32, i32, ptr, ptr)>>
  %16 = llvm.load %15 : !llvm.ptr -> i32
  %17 = llvm.icmp "ult" %16, %8 : i32
  llvm.cond_br %17, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  %18 = llvm.getelementptr %13[%7, %6, 3] : (!llvm.ptr, i64, i64) -> !llvm.ptr, !llvm.array<1 x struct<"struct.va_list", (i32, i32, ptr, ptr)>>
  %19 = llvm.load %18 : !llvm.ptr -> !llvm.ptr
  %20 = llvm.zext %16 : i32 to i64
  %21 = llvm.getelementptr %19[%20] : (!llvm.ptr, i64) -> !llvm.ptr, i8
  %22 = llvm.add %16, %4  : i32
  llvm.store %22, %15 : i32, !llvm.ptr
  llvm.br ^bb3(%21 : !llvm.ptr)
^bb2:  // pred: ^bb0
  %23 = llvm.getelementptr %13[%3, %2, 2] : (!llvm.ptr, i64, i64) -> !llvm.ptr, !llvm.array<1 x struct<"struct.va_list", (i32, i32, ptr, ptr)>>
  %24 = llvm.load %23 : !llvm.ptr -> !llvm.ptr
  %25 = llvm.getelementptr %24[%0] : (!llvm.ptr, i64) -> !llvm.ptr, i8
  llvm.store %25, %23 : !llvm.ptr, !llvm.ptr
  llvm.br ^bb3(%24 : !llvm.ptr)
^bb3(%26: !llvm.ptr):  // 2 preds: ^bb1, ^bb2
  %28 = llvm.load %26 : !llvm.ptr -> i32
  llvm.intr.vaend %13 : !llvm.ptr
  llvm.return %28 : i32
}
"#,
            custom: r#"module {
  llvm.func @caller() -> i32 {
    %0 = llvm.mlir.constant(3 : i32) : i32
    %1 = llvm.mlir.constant(2 : i32) : i32
    %2 = llvm.mlir.constant(1 : i32) : i32
    %3 = llvm.call @foo(%2, %1, %0) vararg(!llvm.func<i32 (i32, ...)>) : (i32, i32, i32) -> i32
    llvm.return %3 : i32
  }
  llvm.func @foo(%arg0: i32, ...) -> i32 {
    %0 = llvm.mlir.constant(8 : i64) : i64
    %1 = llvm.mlir.constant(2 : i32) : i32
    %2 = llvm.mlir.constant(0 : i64) : i64
    %3 = llvm.mlir.constant(0 : i64) : i64
    %4 = llvm.mlir.constant(8 : i32) : i32
    %5 = llvm.mlir.constant(3 : i32) : i32
    %6 = llvm.mlir.constant(0 : i64) : i64
    %7 = llvm.mlir.constant(0 : i64) : i64
    %8 = llvm.mlir.constant(41 : i32) : i32
    %9 = llvm.mlir.constant(0 : i32) : i32
    %10 = llvm.mlir.constant(0 : i64) : i64
    %11 = llvm.mlir.constant(0 : i64) : i64
    %12 = llvm.mlir.constant(1 : i32) : i32
    %13 = llvm.alloca %12 x !llvm.array<1 x struct<"struct.va_list", (i32, i32, ptr, ptr)>> {alignment = 8 : i64} : (i32) -> !llvm.ptr
    llvm.intr.vastart %13 : !llvm.ptr
    %14 = llvm.getelementptr %13[%11, %10, 0] : (!llvm.ptr, i64, i64) -> !llvm.ptr, !llvm.array<1 x struct<"struct.va_list", (i32, i32, ptr, ptr)>>
    %15 = llvm.load %14 : !llvm.ptr -> i32
    %16 = llvm.icmp "ult" %15, %8 : i32
    llvm.cond_br %16, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    %17 = llvm.getelementptr %13[%7, %6, 3] : (!llvm.ptr, i64, i64) -> !llvm.ptr, !llvm.array<1 x struct<"struct.va_list", (i32, i32, ptr, ptr)>>
    %18 = llvm.load %17 : !llvm.ptr -> !llvm.ptr
    %19 = llvm.zext %15 : i32 to i64
    %20 = llvm.getelementptr %18[%19] : (!llvm.ptr, i64) -> !llvm.ptr, i8
    %21 = llvm.add %15, %4 : i32
    llvm.store %21, %14 : i32, !llvm.ptr
    llvm.br ^bb3(%20 : !llvm.ptr)
  ^bb2:  // pred: ^bb0
    %22 = llvm.getelementptr %13[%3, %2, 2] : (!llvm.ptr, i64, i64) -> !llvm.ptr, !llvm.array<1 x struct<"struct.va_list", (i32, i32, ptr, ptr)>>
    %23 = llvm.load %22 : !llvm.ptr -> !llvm.ptr
    %24 = llvm.getelementptr %23[%0] : (!llvm.ptr, i64) -> !llvm.ptr, i8
    llvm.store %24, %22 : !llvm.ptr, !llvm.ptr
    llvm.br ^bb3(%23 : !llvm.ptr)
  ^bb3(%25: !llvm.ptr):  // 2 preds: ^bb1, ^bb2
    %26 = llvm.load %25 : !llvm.ptr -> i32
    llvm.intr.vaend %13 : !llvm.ptr
    llvm.return %26 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "caller", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %27 = "llvm.mlir.constant"() <{value = 3 : i32}> : () -> i32
    %28 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
    %29 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %30 = "llvm.call"(%29, %28, %27) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 3, 0>, var_callee_type = !llvm.func<i32 (i32, ...)>}> : (i32, i32, i32) -> i32
    "llvm.return"(%30) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, ...)>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.mlir.constant"() <{value = 8 : i64}> : () -> i64
    %1 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
    %2 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    %3 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    %4 = "llvm.mlir.constant"() <{value = 8 : i32}> : () -> i32
    %5 = "llvm.mlir.constant"() <{value = 3 : i32}> : () -> i32
    %6 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    %7 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    %8 = "llvm.mlir.constant"() <{value = 41 : i32}> : () -> i32
    %9 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %10 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    %11 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    %12 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %13 = "llvm.alloca"(%12) <{alignment = 8 : i64, elem_type = !llvm.array<1 x struct<"struct.va_list", (i32, i32, ptr, ptr)>>}> : (i32) -> !llvm.ptr
    "llvm.intr.vastart"(%13) : (!llvm.ptr) -> ()
    %14 = "llvm.getelementptr"(%13, %11, %10) <{elem_type = !llvm.array<1 x struct<"struct.va_list", (i32, i32, ptr, ptr)>>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648, -2147483648, 0>}> : (!llvm.ptr, i64, i64) -> !llvm.ptr
    %15 = "llvm.load"(%14) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    %16 = "llvm.icmp"(%15, %8) <{predicate = 6 : i64}> : (i32, i32) -> i1
    "llvm.cond_br"(%16)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    %17 = "llvm.getelementptr"(%13, %7, %6) <{elem_type = !llvm.array<1 x struct<"struct.va_list", (i32, i32, ptr, ptr)>>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648, -2147483648, 3>}> : (!llvm.ptr, i64, i64) -> !llvm.ptr
    %18 = "llvm.load"(%17) <{ordering = 0 : i64}> : (!llvm.ptr) -> !llvm.ptr
    %19 = "llvm.zext"(%15) : (i32) -> i64
    %20 = "llvm.getelementptr"(%18, %19) <{elem_type = i8, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
    %21 = "llvm.add"(%15, %4) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.store"(%21, %14) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.br"(%20)[^bb3] : (!llvm.ptr) -> ()
  ^bb2:  // pred: ^bb0
    %22 = "llvm.getelementptr"(%13, %3, %2) <{elem_type = !llvm.array<1 x struct<"struct.va_list", (i32, i32, ptr, ptr)>>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648, -2147483648, 2>}> : (!llvm.ptr, i64, i64) -> !llvm.ptr
    %23 = "llvm.load"(%22) <{ordering = 0 : i64}> : (!llvm.ptr) -> !llvm.ptr
    %24 = "llvm.getelementptr"(%23, %0) <{elem_type = i8, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
    "llvm.store"(%24, %22) <{ordering = 0 : i64}> : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.br"(%23)[^bb3] : (!llvm.ptr) -> ()
  ^bb3(%25: !llvm.ptr):  // 2 preds: ^bb1, ^bb2
    %26 = "llvm.load"(%25) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.intr.vaend"(%13) : (!llvm.ptr) -> ()
    "llvm.return"(%26) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_8 {
            input: r#"// This tests checks that a target op inside a data op
// We are only interested in ensuring that the -mlir-to-llmvir pass doesn't crash.
module attributes {omp.target_triples = ["amdgcn-amd-amdhsa"]} {
  llvm.mlir.global weak_odr hidden local_unnamed_addr constant @__oclc_ABI_version(400 : i32) {addr_space = 4 : i32} : i32
  llvm.func @_QQmain() attributes {fir.bindc_name = "main", omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (to)>} {
    %0 = llvm.mlir.constant(99 : index) : i64
    %1 = llvm.mlir.constant(0 : index) : i64
    %2 = llvm.mlir.constant(1 : index) : i64
    %3 = llvm.mlir.constant(100 : index) : i64
    %4 = llvm.mlir.constant(1 : i64) : i64
    %5 = llvm.alloca %4 x i32 {bindc_name = "array_length"} : (i64) -> !llvm.ptr<5>
    %6 = llvm.addrspacecast %5 : !llvm.ptr<5> to !llvm.ptr
    %7 = llvm.mlir.constant(1 : i64) : i64
    %8 = llvm.alloca %7 x i32 {bindc_name = "index_"} : (i64) -> !llvm.ptr<5>
    %9 = llvm.addrspacecast %8 : !llvm.ptr<5> to !llvm.ptr
    %10 = llvm.mlir.addressof @_QFEint_array : !llvm.ptr
    %11 = omp.map.bounds lower_bound(%1 : i64) upper_bound(%0 : i64) extent(%3 : i64) stride(%2 : i64) start_idx(%2 : i64)
    %12 = omp.map.info var_ptr(%10 : !llvm.ptr, !llvm.array<100 x i32>) map_clauses(from) capture(ByRef) bounds(%11) -> !llvm.ptr {name = "int_array"}
    omp.target_data map_entries(%12 : !llvm.ptr) {
      %13 = omp.map.info var_ptr(%10 : !llvm.ptr, !llvm.array<100 x i32>) map_clauses(from) capture(ByRef) bounds(%11) -> !llvm.ptr {name = "int_array"}
      %14 = omp.map.info var_ptr(%9 : !llvm.ptr, i32) map_clauses(implicit, exit_release_or_enter_alloc) capture(ByCopy) -> !llvm.ptr {name = "index_"}
      %15 = llvm.mlir.constant(100 : i32) : i32
      %16 = llvm.mlir.constant(1 : i32) : i32
      omp.target kernel_type(spmd) host_eval(%15 -> %arg0, %16 -> %arg1 : i32, i32) map_entries(%13 -> %arg2, %14 -> %arg3 : !llvm.ptr, !llvm.ptr) {
        %17 = llvm.mlir.constant(100 : index) : i64
        omp.parallel {
          %18 = llvm.mlir.constant(1 : i64) : i64
          %19 = llvm.alloca %18 x i32 {pinned} : (i64) -> !llvm.ptr<5>
          %20 = llvm.addrspacecast %19 : !llvm.ptr<5> to !llvm.ptr
          omp.wsloop {
            omp.loop_nest (%arg4) : i32 = (%arg1) to (%arg0) inclusive step (%arg1) {
              llvm.store %arg4, %20 : i32, !llvm.ptr
              %21 = llvm.load %20 : !llvm.ptr -> i32
              %22 = llvm.sext %21 : i32 to i64
              %23 = llvm.mlir.constant(1 : i64) : i64
              %24 = llvm.mlir.constant(0 : i64) : i64
              %25 = llvm.sub %22, %23 overflow<nsw>  : i64
              %26 = llvm.mul %25, %23 overflow<nsw>  : i64
              %27 = llvm.mul %26, %23 overflow<nsw>  : i64
              %28 = llvm.add %27, %24 overflow<nsw>  : i64
              %29 = llvm.mul %23, %17 overflow<nsw>  : i64
              %30 = llvm.getelementptr %arg2[%28] : (!llvm.ptr, i64) -> !llvm.ptr, i32
              llvm.store %21, %30 : i32, !llvm.ptr
              omp.yield
            }
          }
          omp.terminator
        } {omp.combined}
        omp.terminator
      } {omp.combined}
      omp.terminator
    }
    llvm.return
  }
  llvm.mlir.global internal @_QFEint_array() {addr_space = 0 : i32} : !llvm.array<100 x i32> {
    %0 = llvm.mlir.zero : !llvm.array<100 x i32>
    llvm.return %0 : !llvm.array<100 x i32>
  }
}
"#,
            custom: r#"module attributes {omp.target_triples = ["amdgcn-amd-amdhsa"]} {
  llvm.mlir.global weak_odr hidden local_unnamed_addr constant @__oclc_ABI_version(400 : i32) {addr_space = 4 : i32} : i32
  llvm.func @_QQmain() attributes {fir.bindc_name = "main", omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (to)>} {
    %0 = llvm.mlir.constant(99 : index) : i64
    %1 = llvm.mlir.constant(0 : index) : i64
    %2 = llvm.mlir.constant(1 : index) : i64
    %3 = llvm.mlir.constant(100 : index) : i64
    %4 = llvm.mlir.constant(1 : i64) : i64
    %5 = llvm.alloca %4 x i32 {bindc_name = "array_length"} : (i64) -> !llvm.ptr<5>
    %6 = llvm.addrspacecast %5 : !llvm.ptr<5> to !llvm.ptr
    %7 = llvm.mlir.constant(1 : i64) : i64
    %8 = llvm.alloca %7 x i32 {bindc_name = "index_"} : (i64) -> !llvm.ptr<5>
    %9 = llvm.addrspacecast %8 : !llvm.ptr<5> to !llvm.ptr
    %10 = llvm.mlir.addressof @_QFEint_array : !llvm.ptr
    %11 = omp.map.bounds lower_bound(%1 : i64) upper_bound(%0 : i64) extent(%3 : i64) stride(%2 : i64) start_idx(%2 : i64)
    %12 = omp.map.info var_ptr(%10 : !llvm.ptr, !llvm.array<100 x i32>) map_clauses(from) capture(ByRef) bounds(%11) -> !llvm.ptr {name = "int_array"}
    omp.target_data map_entries(%12 : !llvm.ptr) {
      %13 = omp.map.info var_ptr(%10 : !llvm.ptr, !llvm.array<100 x i32>) map_clauses(from) capture(ByRef) bounds(%11) -> !llvm.ptr {name = "int_array"}
      %14 = omp.map.info var_ptr(%9 : !llvm.ptr, i32) map_clauses(implicit) capture(ByCopy) -> !llvm.ptr {name = "index_"}
      %15 = llvm.mlir.constant(100 : i32) : i32
      %16 = llvm.mlir.constant(1 : i32) : i32
      omp.target kernel_type(spmd) host_eval(%15 -> %arg0, %16 -> %arg1 : i32, i32) map_entries(%13 -> %arg2, %14 -> %arg3 : !llvm.ptr, !llvm.ptr) {
        %17 = llvm.mlir.constant(100 : index) : i64
        omp.parallel {
          %18 = llvm.mlir.constant(1 : i64) : i64
          %19 = llvm.alloca %18 x i32 {pinned} : (i64) -> !llvm.ptr<5>
          %20 = llvm.addrspacecast %19 : !llvm.ptr<5> to !llvm.ptr
          omp.wsloop {
            omp.loop_nest (%arg4) : i32 = (%arg1) to (%arg0) inclusive step (%arg1) {
              llvm.store %arg4, %20 : i32, !llvm.ptr
              %21 = llvm.load %20 : !llvm.ptr -> i32
              %22 = llvm.sext %21 : i32 to i64
              %23 = llvm.mlir.constant(1 : i64) : i64
              %24 = llvm.mlir.constant(0 : i64) : i64
              %25 = llvm.sub %22, %23 overflow<nsw> : i64
              %26 = llvm.mul %25, %23 overflow<nsw> : i64
              %27 = llvm.mul %26, %23 overflow<nsw> : i64
              %28 = llvm.add %27, %24 overflow<nsw> : i64
              %29 = llvm.mul %23, %17 overflow<nsw> : i64
              %30 = llvm.getelementptr %arg2[%28] : (!llvm.ptr, i64) -> !llvm.ptr, i32
              llvm.store %21, %30 : i32, !llvm.ptr
              omp.yield
            }
          }
          omp.terminator
        } {omp.combined}
        omp.terminator
      } {omp.combined}
      omp.terminator
    }
    llvm.return
  }
  llvm.mlir.global internal @_QFEint_array() {addr_space = 0 : i32} : !llvm.array<100 x i32> {
    %0 = llvm.mlir.zero : !llvm.array<100 x i32>
    llvm.return %0 : !llvm.array<100 x i32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 4 : i32, constant, global_type = i32, linkage = #llvm.linkage<weak_odr>, sym_name = "__oclc_ABI_version", unnamed_addr = 1 : i64, value = 400 : i32, visibility_ = 1 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QQmain", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %1 = "llvm.mlir.constant"() <{value = 99 : index}> : () -> i64
    %2 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
    %3 = "llvm.mlir.constant"() <{value = 1 : index}> : () -> i64
    %4 = "llvm.mlir.constant"() <{value = 100 : index}> : () -> i64
    %5 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %6 = "llvm.alloca"(%5) <{elem_type = i32}> {bindc_name = "array_length"} : (i64) -> !llvm.ptr<5>
    %7 = "llvm.addrspacecast"(%6) : (!llvm.ptr<5>) -> !llvm.ptr
    %8 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %9 = "llvm.alloca"(%8) <{elem_type = i32}> {bindc_name = "index_"} : (i64) -> !llvm.ptr<5>
    %10 = "llvm.addrspacecast"(%9) : (!llvm.ptr<5>) -> !llvm.ptr
    %11 = "llvm.mlir.addressof"() <{global_name = @_QFEint_array}> : () -> !llvm.ptr
    %12 = "omp.map.bounds"(%2, %1, %4, %3, %3) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1>, stride_in_bytes = false}> : (i64, i64, i64, i64, i64) -> !omp.map_bounds_ty
    %13 = "omp.map.info"(%11, %12) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags from>, name = "int_array", operandSegmentSizes = array<i32: 1, 0, 0, 1>, partial_map = false, var_ptr_type = !llvm.array<100 x i32>}> : (!llvm.ptr, !omp.map_bounds_ty) -> !llvm.ptr
    "omp.target_data"(%13) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0>}> ({
      %14 = "omp.map.info"(%11, %12) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags from>, name = "int_array", operandSegmentSizes = array<i32: 1, 0, 0, 1>, partial_map = false, var_ptr_type = !llvm.array<100 x i32>}> : (!llvm.ptr, !omp.map_bounds_ty) -> !llvm.ptr
      %15 = "omp.map.info"(%10) <{map_capture_type = #omp<variable_capture_kind(ByCopy)>, map_type = #omp<clause_map_flags implicit>, name = "index_", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      %16 = "llvm.mlir.constant"() <{value = 100 : i32}> : () -> i32
      %17 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
      "omp.target"(%16, %17, %14, %15) <{kernel_type = #omp<kernel_type(spmd)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 2, 0, 0, 0>}> ({
      ^bb0(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr, %arg3: !llvm.ptr):
        %18 = "llvm.mlir.constant"() <{value = 100 : index}> : () -> i64
        "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
          %19 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
          %20 = "llvm.alloca"(%19) <{elem_type = i32}> {pinned} : (i64) -> !llvm.ptr<5>
          %21 = "llvm.addrspacecast"(%20) : (!llvm.ptr<5>) -> !llvm.ptr
          "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>}> ({
            "omp.loop_nest"(%arg1, %arg0, %arg1) <{loop_inclusive}> ({
            ^bb0(%arg4: i32):
              "llvm.store"(%arg4, %21) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
              %22 = "llvm.load"(%21) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
              %23 = "llvm.sext"(%22) : (i32) -> i64
              %24 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
              %25 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
              %26 = "llvm.sub"(%23, %24) <{overflowFlags = 1 : i32}> : (i64, i64) -> i64
              %27 = "llvm.mul"(%26, %24) <{overflowFlags = 1 : i32}> : (i64, i64) -> i64
              %28 = "llvm.mul"(%27, %24) <{overflowFlags = 1 : i32}> : (i64, i64) -> i64
              %29 = "llvm.add"(%28, %25) <{overflowFlags = 1 : i32}> : (i64, i64) -> i64
              %30 = "llvm.mul"(%24, %18) <{overflowFlags = 1 : i32}> : (i64, i64) -> i64
              %31 = "llvm.getelementptr"(%arg2, %29) <{elem_type = i32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
              "llvm.store"(%22, %31) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
              "omp.yield"() : () -> ()
            }) : (i32, i32, i32) -> ()
          }) : () -> ()
          "omp.terminator"() : () -> ()
        }) {omp.combined} : () -> ()
        "omp.terminator"() : () -> ()
      }) {omp.combined} : (i32, i32, !llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {fir.bindc_name = "main", omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (to)>} : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = !llvm.array<100 x i32>, linkage = #llvm.linkage<internal>, sym_name = "_QFEint_array", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.zero"() : () -> !llvm.array<100 x i32>
    "llvm.return"(%0) : (!llvm.array<100 x i32>) -> ()
  }) : () -> ()
}) {omp.target_triples = ["amdgcn-amd-amdhsa"]} : () -> ()

"#,
        }
        accept llvm_dialect_cover_9 {
            input: r#"llvm.func @llvm_crash() -> i32 {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.mlir.constant(0 : i32) : i32
  %2 = llvm.mlir.addressof @j : !llvm.ptr
  %3 = llvm.mlir.constant(0 : i8) : i8
  %4 = llvm.alloca %0 x i32 {alignment = 4 : i64} : (i32) -> !llvm.ptr
  %5 = llvm.alloca %0 x i32 {alignment = 4 : i64} : (i32) -> !llvm.ptr
  %6 = llvm.alloca %0 x i32 {alignment = 4 : i64} : (i32) -> !llvm.ptr
  %7 = llvm.bitcast %1 : i32 to i32
  llvm.store volatile %1, %5 {alignment = 4 : i64} : i32, !llvm.ptr
  %8 = llvm.call @_setjmp(%2) : (!llvm.ptr) -> i32
  %9 = llvm.icmp "ne" %8, %1 : i32
  %10 = llvm.zext %9 : i1 to i8
  %11 = llvm.icmp "ne" %10, %3 : i8
  llvm.cond_br %11, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  %12 = llvm.load volatile %5 {alignment = 4 : i64} : !llvm.ptr -> i32
  llvm.store %12, %6 {alignment = 4 : i64} : i32, !llvm.ptr
  llvm.br ^bb3
^bb2:  // pred: ^bb0
  llvm.store volatile %0, %5 {alignment = 4 : i64} : i32, !llvm.ptr
  llvm.call @g() : () -> ()
  llvm.store %1, %6 {alignment = 4 : i64} : i32, !llvm.ptr
  llvm.br ^bb3
^bb3:  // 2 preds: ^bb1, ^bb2
  %13 = llvm.load %6 {alignment = 4 : i64} : !llvm.ptr -> i32
  llvm.store %13, %4 {alignment = 4 : i64} : i32, !llvm.ptr
  llvm.br ^bb4
^bb4:  // pred: ^bb3
  %14 = llvm.load %4 {alignment = 4 : i64} : !llvm.ptr -> i32
  llvm.return %14 : i32
}
llvm.mlir.global external @j() {addr_space = 0 : i32} : !llvm.array<1 x struct<"struct.__jmp_buf_tag", (array<6 x i32>, i32, struct<"struct.__sigset_t", (array<32 x i32>)>)>>
llvm.func @_setjmp(!llvm.ptr) -> i32 attributes {passthrough = ["returns_twice"]}
llvm.func @g()
"#,
            custom: r#"module {
  llvm.func @llvm_crash() -> i32 {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.mlir.constant(0 : i32) : i32
    %2 = llvm.mlir.addressof @j : !llvm.ptr
    %3 = llvm.mlir.constant(0 : i8) : i8
    %4 = llvm.alloca %0 x i32 {alignment = 4 : i64} : (i32) -> !llvm.ptr
    %5 = llvm.alloca %0 x i32 {alignment = 4 : i64} : (i32) -> !llvm.ptr
    %6 = llvm.alloca %0 x i32 {alignment = 4 : i64} : (i32) -> !llvm.ptr
    %7 = llvm.bitcast %1 : i32 to i32
    llvm.store volatile %1, %5 {alignment = 4 : i64} : i32, !llvm.ptr
    %8 = llvm.call @_setjmp(%2) : (!llvm.ptr) -> i32
    %9 = llvm.icmp "ne" %8, %1 : i32
    %10 = llvm.zext %9 : i1 to i8
    %11 = llvm.icmp "ne" %10, %3 : i8
    llvm.cond_br %11, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    %12 = llvm.load volatile %5 {alignment = 4 : i64} : !llvm.ptr -> i32
    llvm.store %12, %6 {alignment = 4 : i64} : i32, !llvm.ptr
    llvm.br ^bb3
  ^bb2:  // pred: ^bb0
    llvm.store volatile %0, %5 {alignment = 4 : i64} : i32, !llvm.ptr
    llvm.call @g() : () -> ()
    llvm.store %1, %6 {alignment = 4 : i64} : i32, !llvm.ptr
    llvm.br ^bb3
  ^bb3:  // 2 preds: ^bb1, ^bb2
    %13 = llvm.load %6 {alignment = 4 : i64} : !llvm.ptr -> i32
    llvm.store %13, %4 {alignment = 4 : i64} : i32, !llvm.ptr
    llvm.br ^bb4
  ^bb4:  // pred: ^bb3
    %14 = llvm.load %4 {alignment = 4 : i64} : !llvm.ptr -> i32
    llvm.return %14 : i32
  }
  llvm.mlir.global external @j() {addr_space = 0 : i32} : !llvm.array<1 x struct<"struct.__jmp_buf_tag", (array<6 x i32>, i32, struct<"struct.__sigset_t", (array<32 x i32>)>)>>
  llvm.func @_setjmp(!llvm.ptr) -> i32 attributes {passthrough = ["returns_twice"]}
  llvm.func @g()
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "llvm_crash", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %2 = "llvm.mlir.addressof"() <{global_name = @j}> : () -> !llvm.ptr
    %3 = "llvm.mlir.constant"() <{value = 0 : i8}> : () -> i8
    %4 = "llvm.alloca"(%0) <{alignment = 4 : i64, elem_type = i32}> : (i32) -> !llvm.ptr
    %5 = "llvm.alloca"(%0) <{alignment = 4 : i64, elem_type = i32}> : (i32) -> !llvm.ptr
    %6 = "llvm.alloca"(%0) <{alignment = 4 : i64, elem_type = i32}> : (i32) -> !llvm.ptr
    %7 = "llvm.bitcast"(%1) : (i32) -> i32
    "llvm.store"(%1, %5) <{alignment = 4 : i64, ordering = 0 : i64, volatile_}> : (i32, !llvm.ptr) -> ()
    %8 = "llvm.call"(%2) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_setjmp, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> i32
    %9 = "llvm.icmp"(%8, %1) <{predicate = 1 : i64}> : (i32, i32) -> i1
    %10 = "llvm.zext"(%9) : (i1) -> i8
    %11 = "llvm.icmp"(%10, %3) <{predicate = 1 : i64}> : (i8, i8) -> i1
    "llvm.cond_br"(%11)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    %12 = "llvm.load"(%5) <{alignment = 4 : i64, ordering = 0 : i64, volatile_}> : (!llvm.ptr) -> i32
    "llvm.store"(%12, %6) <{alignment = 4 : i64, ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.br"()[^bb3] : () -> ()
  ^bb2:  // pred: ^bb0
    "llvm.store"(%0, %5) <{alignment = 4 : i64, ordering = 0 : i64, volatile_}> : (i32, !llvm.ptr) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @g, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.store"(%1, %6) <{alignment = 4 : i64, ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.br"()[^bb3] : () -> ()
  ^bb3:  // 2 preds: ^bb1, ^bb2
    %13 = "llvm.load"(%6) <{alignment = 4 : i64, ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.store"(%13, %4) <{alignment = 4 : i64, ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.br"()[^bb4] : () -> ()
  ^bb4:  // pred: ^bb3
    %14 = "llvm.load"(%4) <{alignment = 4 : i64, ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.return"(%14) : (i32) -> ()
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = !llvm.array<1 x struct<"struct.__jmp_buf_tag", (array<6 x i32>, i32, struct<"struct.__sigset_t", (array<32 x i32>)>)>>, linkage = #llvm.linkage<external>, sym_name = "j", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (ptr)>, linkage = #llvm.linkage<external>, passthrough = ["returns_twice"], sym_name = "_setjmp", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "g", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_10 {
            input: r#"// End-to-end test of all fp reduction intrinsics (not exhaustive unit tests).
module {
  llvm.func @printNewline()
  llvm.func @printF32(f32)
  llvm.func @entry() {
    // Setup (1,2,3,4).
    %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
    %1 = llvm.mlir.constant(2.000000e+00 : f32) : f32
    %2 = llvm.mlir.constant(3.000000e+00 : f32) : f32
    %3 = llvm.mlir.constant(4.000000e+00 : f32) : f32
    %4 = llvm.mlir.undef : vector<4xf32>
    %5 = llvm.mlir.constant(0 : index) : i64
    %6 = llvm.insertelement %0, %4[%5 : i64] : vector<4xf32>
    %7 = llvm.shufflevector %6, %4 [0, 0, 0, 0] : vector<4xf32>
    %8 = llvm.mlir.constant(1 : i64) : i64
    %9 = llvm.insertelement %1, %7[%8 : i64] : vector<4xf32>
    %10 = llvm.mlir.constant(2 : i64) : i64
    %11 = llvm.insertelement %2, %9[%10 : i64] : vector<4xf32>
    %12 = llvm.mlir.constant(3 : i64) : i64
    %v = llvm.insertelement %3, %11[%12 : i64] : vector<4xf32>

    %max = llvm.intr.vector.reduce.fmax(%v)
        : (vector<4xf32>) -> f32
    llvm.call @printF32(%max) : (f32) -> ()
    llvm.call @printNewline() : () -> ()

    %min = llvm.intr.vector.reduce.fmin(%v)
        : (vector<4xf32>) -> f32
    llvm.call @printF32(%min) : (f32) -> ()
    llvm.call @printNewline() : () -> ()

    %maximum = llvm.intr.vector.reduce.fmaximum(%v)
        : (vector<4xf32>) -> f32
    llvm.call @printF32(%maximum) : (f32) -> ()
    llvm.call @printNewline() : () -> ()

    %minimum = llvm.intr.vector.reduce.fminimum(%v)
        : (vector<4xf32>) -> f32
    llvm.call @printF32(%minimum) : (f32) -> ()
    llvm.call @printNewline() : () -> ()

    %add1 = "llvm.intr.vector.reduce.fadd"(%0, %v)
        : (f32, vector<4xf32>) -> f32
    llvm.call @printF32(%add1) : (f32) -> ()
    llvm.call @printNewline() : () -> ()

    %add1r = "llvm.intr.vector.reduce.fadd"(%0, %v)
        {reassoc = true} : (f32, vector<4xf32>) -> f32
    llvm.call @printF32(%add1r) : (f32) -> ()
    llvm.call @printNewline() : () -> ()

    %add2 = "llvm.intr.vector.reduce.fadd"(%1, %v)
        : (f32, vector<4xf32>) -> f32
    llvm.call @printF32(%add2) : (f32) -> ()
    llvm.call @printNewline() : () -> ()

    %add2r = "llvm.intr.vector.reduce.fadd"(%1, %v)
        {reassoc = true} : (f32, vector<4xf32>) -> f32
    llvm.call @printF32(%add2r) : (f32) -> ()
    llvm.call @printNewline() : () -> ()

    %mul1 = "llvm.intr.vector.reduce.fmul"(%0, %v)
        : (f32, vector<4xf32>) -> f32
    llvm.call @printF32(%mul1) : (f32) -> ()
    llvm.call @printNewline() : () -> ()

    %mul1r = "llvm.intr.vector.reduce.fmul"(%0, %v)
        {reassoc = true} : (f32, vector<4xf32>) -> f32
    llvm.call @printF32(%mul1r) : (f32) -> ()
    llvm.call @printNewline() : () -> ()

    %mul2 = "llvm.intr.vector.reduce.fmul"(%1, %v)
        : (f32, vector<4xf32>) -> f32
    llvm.call @printF32(%mul2) : (f32) -> ()
    llvm.call @printNewline() : () -> ()

    %mul2r = "llvm.intr.vector.reduce.fmul"(%1, %v)
        {reassoc = true} : (f32, vector<4xf32>) -> f32
    llvm.call @printF32(%mul2r) : (f32) -> ()
    llvm.call @printNewline() : () -> ()

    llvm.return
  }
}
"#,
            custom: r#"module {
  llvm.func @printNewline()
  llvm.func @printF32(f32)
  llvm.func @entry() {
    %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
    %1 = llvm.mlir.constant(2.000000e+00 : f32) : f32
    %2 = llvm.mlir.constant(3.000000e+00 : f32) : f32
    %3 = llvm.mlir.constant(4.000000e+00 : f32) : f32
    %4 = llvm.mlir.undef : vector<4xf32>
    %5 = llvm.mlir.constant(0 : index) : i64
    %6 = llvm.insertelement %0, %4[%5 : i64] : vector<4xf32>
    %7 = llvm.shufflevector %6, %4 [0, 0, 0, 0] : vector<4xf32> 
    %8 = llvm.mlir.constant(1 : i64) : i64
    %9 = llvm.insertelement %1, %7[%8 : i64] : vector<4xf32>
    %10 = llvm.mlir.constant(2 : i64) : i64
    %11 = llvm.insertelement %2, %9[%10 : i64] : vector<4xf32>
    %12 = llvm.mlir.constant(3 : i64) : i64
    %13 = llvm.insertelement %3, %11[%12 : i64] : vector<4xf32>
    %14 = llvm.intr.vector.reduce.fmax(%13) : (vector<4xf32>) -> f32
    llvm.call @printF32(%14) : (f32) -> ()
    llvm.call @printNewline() : () -> ()
    %15 = llvm.intr.vector.reduce.fmin(%13) : (vector<4xf32>) -> f32
    llvm.call @printF32(%15) : (f32) -> ()
    llvm.call @printNewline() : () -> ()
    %16 = llvm.intr.vector.reduce.fmaximum(%13) : (vector<4xf32>) -> f32
    llvm.call @printF32(%16) : (f32) -> ()
    llvm.call @printNewline() : () -> ()
    %17 = llvm.intr.vector.reduce.fminimum(%13) : (vector<4xf32>) -> f32
    llvm.call @printF32(%17) : (f32) -> ()
    llvm.call @printNewline() : () -> ()
    %18 = "llvm.intr.vector.reduce.fadd"(%0, %13) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, vector<4xf32>) -> f32
    llvm.call @printF32(%18) : (f32) -> ()
    llvm.call @printNewline() : () -> ()
    %19 = "llvm.intr.vector.reduce.fadd"(%0, %13) <{fastmathFlags = #llvm.fastmath<none>}> {reassoc = true} : (f32, vector<4xf32>) -> f32
    llvm.call @printF32(%19) : (f32) -> ()
    llvm.call @printNewline() : () -> ()
    %20 = "llvm.intr.vector.reduce.fadd"(%1, %13) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, vector<4xf32>) -> f32
    llvm.call @printF32(%20) : (f32) -> ()
    llvm.call @printNewline() : () -> ()
    %21 = "llvm.intr.vector.reduce.fadd"(%1, %13) <{fastmathFlags = #llvm.fastmath<none>}> {reassoc = true} : (f32, vector<4xf32>) -> f32
    llvm.call @printF32(%21) : (f32) -> ()
    llvm.call @printNewline() : () -> ()
    %22 = "llvm.intr.vector.reduce.fmul"(%0, %13) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, vector<4xf32>) -> f32
    llvm.call @printF32(%22) : (f32) -> ()
    llvm.call @printNewline() : () -> ()
    %23 = "llvm.intr.vector.reduce.fmul"(%0, %13) <{fastmathFlags = #llvm.fastmath<none>}> {reassoc = true} : (f32, vector<4xf32>) -> f32
    llvm.call @printF32(%23) : (f32) -> ()
    llvm.call @printNewline() : () -> ()
    %24 = "llvm.intr.vector.reduce.fmul"(%1, %13) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, vector<4xf32>) -> f32
    llvm.call @printF32(%24) : (f32) -> ()
    llvm.call @printNewline() : () -> ()
    %25 = "llvm.intr.vector.reduce.fmul"(%1, %13) <{fastmathFlags = #llvm.fastmath<none>}> {reassoc = true} : (f32, vector<4xf32>) -> f32
    llvm.call @printF32(%25) : (f32) -> ()
    llvm.call @printNewline() : () -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "printNewline", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32)>, linkage = #llvm.linkage<external>, sym_name = "printF32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "entry", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %1 = "llvm.mlir.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %2 = "llvm.mlir.constant"() <{value = 3.000000e+00 : f32}> : () -> f32
    %3 = "llvm.mlir.constant"() <{value = 4.000000e+00 : f32}> : () -> f32
    %4 = "llvm.mlir.undef"() : () -> vector<4xf32>
    %5 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
    %6 = "llvm.insertelement"(%4, %0, %5) : (vector<4xf32>, f32, i64) -> vector<4xf32>
    %7 = "llvm.shufflevector"(%6, %4) <{mask = array<i32: 0, 0, 0, 0>}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    %8 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %9 = "llvm.insertelement"(%7, %1, %8) : (vector<4xf32>, f32, i64) -> vector<4xf32>
    %10 = "llvm.mlir.constant"() <{value = 2 : i64}> : () -> i64
    %11 = "llvm.insertelement"(%9, %2, %10) : (vector<4xf32>, f32, i64) -> vector<4xf32>
    %12 = "llvm.mlir.constant"() <{value = 3 : i64}> : () -> i64
    %13 = "llvm.insertelement"(%11, %3, %12) : (vector<4xf32>, f32, i64) -> vector<4xf32>
    %14 = "llvm.intr.vector.reduce.fmax"(%13) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<4xf32>) -> f32
    "llvm.call"(%14) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printF32, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %15 = "llvm.intr.vector.reduce.fmin"(%13) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<4xf32>) -> f32
    "llvm.call"(%15) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printF32, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %16 = "llvm.intr.vector.reduce.fmaximum"(%13) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<4xf32>) -> f32
    "llvm.call"(%16) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printF32, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %17 = "llvm.intr.vector.reduce.fminimum"(%13) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<4xf32>) -> f32
    "llvm.call"(%17) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printF32, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %18 = "llvm.intr.vector.reduce.fadd"(%0, %13) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, vector<4xf32>) -> f32
    "llvm.call"(%18) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printF32, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %19 = "llvm.intr.vector.reduce.fadd"(%0, %13) <{fastmathFlags = #llvm.fastmath<none>}> {reassoc = true} : (f32, vector<4xf32>) -> f32
    "llvm.call"(%19) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printF32, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %20 = "llvm.intr.vector.reduce.fadd"(%1, %13) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, vector<4xf32>) -> f32
    "llvm.call"(%20) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printF32, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %21 = "llvm.intr.vector.reduce.fadd"(%1, %13) <{fastmathFlags = #llvm.fastmath<none>}> {reassoc = true} : (f32, vector<4xf32>) -> f32
    "llvm.call"(%21) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printF32, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %22 = "llvm.intr.vector.reduce.fmul"(%0, %13) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, vector<4xf32>) -> f32
    "llvm.call"(%22) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printF32, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %23 = "llvm.intr.vector.reduce.fmul"(%0, %13) <{fastmathFlags = #llvm.fastmath<none>}> {reassoc = true} : (f32, vector<4xf32>) -> f32
    "llvm.call"(%23) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printF32, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %24 = "llvm.intr.vector.reduce.fmul"(%1, %13) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, vector<4xf32>) -> f32
    "llvm.call"(%24) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printF32, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %25 = "llvm.intr.vector.reduce.fmul"(%1, %13) <{fastmathFlags = #llvm.fastmath<none>}> {reassoc = true} : (f32, vector<4xf32>) -> f32
    "llvm.call"(%25) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printF32, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_11 {
            input: r#"llvm.func @foo(%arg0: !llvm.ptr)

#alias_scope_domain = #llvm.alias_scope_domain<id = "domain1", description = "The domain">
#alias_scope1 = #llvm.alias_scope<id = "scope1", domain = #alias_scope_domain, description = "The first scope">
#alias_scope2 = #llvm.alias_scope<id = "scope2", domain = #alias_scope_domain>
#alias_scope3 = #llvm.alias_scope<id = "scope3", domain = #alias_scope_domain>

llvm.func @alias_scopes(%arg1 : !llvm.ptr) {
  %0 = llvm.mlir.constant(0 : i32) : i32
  llvm.intr.experimental.noalias.scope.decl #alias_scope1
  llvm.store %0, %arg1 {alias_scopes = [#alias_scope1], noalias_scopes = [#alias_scope2, #alias_scope3]} : i32, !llvm.ptr
  %1 = llvm.load %arg1 {alias_scopes = [#alias_scope2], noalias_scopes = [#alias_scope1, #alias_scope3]} : !llvm.ptr -> i32
  %2 = llvm.atomicrmw add %arg1, %0 monotonic {alias_scopes = [#alias_scope3], noalias_scopes = [#alias_scope1, #alias_scope2]} : !llvm.ptr, i32
  %3 = llvm.cmpxchg %arg1, %1, %2 acq_rel monotonic {alias_scopes = [#alias_scope3]} : !llvm.ptr, i32
  %5 = llvm.mlir.constant(42 : i8) : i8
  "llvm.intr.memcpy"(%arg1, %arg1, %0) <{isVolatile = false}> {alias_scopes = [#alias_scope3]} : (!llvm.ptr, !llvm.ptr, i32) -> ()
  "llvm.intr.memset"(%arg1, %5, %0) <{isVolatile = false}> {noalias_scopes = [#alias_scope3]} : (!llvm.ptr, i8, i32) -> ()
  llvm.call @foo(%arg1) {alias_scopes = [#alias_scope3]} : (!llvm.ptr) -> ()
  llvm.call @foo(%arg1) {noalias_scopes = [#alias_scope3]} : (!llvm.ptr) -> ()
  llvm.return
}

// Check the intrinsic declarations.

// Check the translated metadata.
"#,
            custom: r#"#alias_scope_domain = #llvm.alias_scope_domain<id = "domain1", description = "The domain">
#alias_scope = #llvm.alias_scope<id = "scope1", domain = #alias_scope_domain, description = "The first scope">
#alias_scope1 = #llvm.alias_scope<id = "scope2", domain = #alias_scope_domain>
#alias_scope2 = #llvm.alias_scope<id = "scope3", domain = #alias_scope_domain>
module {
  llvm.func @foo(!llvm.ptr)
  llvm.func @alias_scopes(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(0 : i32) : i32
    llvm.intr.experimental.noalias.scope.decl #alias_scope
    llvm.store %0, %arg0 {alias_scopes = [#alias_scope], noalias_scopes = [#alias_scope1, #alias_scope2]} : i32, !llvm.ptr
    %1 = llvm.load %arg0 {alias_scopes = [#alias_scope1], noalias_scopes = [#alias_scope, #alias_scope2]} : !llvm.ptr -> i32
    %2 = llvm.atomicrmw add %arg0, %0 monotonic {alias_scopes = [#alias_scope2], noalias_scopes = [#alias_scope, #alias_scope1]} : !llvm.ptr, i32
    %3 = llvm.cmpxchg %arg0, %1, %2 acq_rel monotonic {alias_scopes = [#alias_scope2]} : !llvm.ptr, i32
    %4 = llvm.mlir.constant(42 : i8) : i8
    "llvm.intr.memcpy"(%arg0, %arg0, %0) <{alias_scopes = [#alias_scope2], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    "llvm.intr.memset"(%arg0, %4, %0) <{isVolatile = false, noalias_scopes = [#alias_scope2]}> : (!llvm.ptr, i8, i32) -> ()
    llvm.call @foo(%arg0) {alias_scopes = [#alias_scope2]} : (!llvm.ptr) -> ()
    llvm.call @foo(%arg0) {noalias_scopes = [#alias_scope2]} : (!llvm.ptr) -> ()
    llvm.return
  }
}

"#,
            generic: r#"#alias_scope_domain = #llvm.alias_scope_domain<id = "domain1", description = "The domain">
#alias_scope = #llvm.alias_scope<id = "scope1", domain = #alias_scope_domain, description = "The first scope">
#alias_scope1 = #llvm.alias_scope<id = "scope2", domain = #alias_scope_domain>
#alias_scope2 = #llvm.alias_scope<id = "scope3", domain = #alias_scope_domain>
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "alias_scopes", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "llvm.intr.experimental.noalias.scope.decl"() <{scope = #alias_scope}> : () -> ()
    "llvm.store"(%0, %arg0) <{alias_scopes = [#alias_scope], noalias_scopes = [#alias_scope1, #alias_scope2], ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %1 = "llvm.load"(%arg0) <{alias_scopes = [#alias_scope1], noalias_scopes = [#alias_scope, #alias_scope2], ordering = 0 : i64}> : (!llvm.ptr) -> i32
    %2 = "llvm.atomicrmw"(%arg0, %0) <{alias_scopes = [#alias_scope2], bin_op = 1 : i64, noalias_scopes = [#alias_scope, #alias_scope1], ordering = 2 : i64}> : (!llvm.ptr, i32) -> i32
    %3 = "llvm.cmpxchg"(%arg0, %1, %2) <{alias_scopes = [#alias_scope2], failure_ordering = 2 : i64, success_ordering = 6 : i64}> : (!llvm.ptr, i32, i32) -> !llvm.struct<(i32, i1)>
    %4 = "llvm.mlir.constant"() <{value = 42 : i8}> : () -> i8
    "llvm.intr.memcpy"(%arg0, %arg0, %0) <{alias_scopes = [#alias_scope2], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    "llvm.intr.memset"(%arg0, %4, %0) <{isVolatile = false, noalias_scopes = [#alias_scope2]}> : (!llvm.ptr, i8, i32) -> ()
    "llvm.call"(%arg0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, alias_scopes = [#alias_scope2], callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
    "llvm.call"(%arg0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, noalias_scopes = [#alias_scope2], op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_12 {
            input: r#"// Verify that the MDNode's created for the access tags are not uniqued
// before they are finalized. In the process of creating the MDNodes for
// the tag operations we used to produce incomplete MDNodes like:
//   #tbaa_tag_4 => !{!null, !null, i64 0}
//   #tbaa_tag_7 => !{!null, !null, i64 0}
// This caused the two tags to map to the same incomplete MDNode due to
// uniquing. To prevent this, we have to use temporary MDNodes
// instead of !null's.

#tbaa_root_0 = #llvm.tbaa_root<id = "Simple C/C++ TBAA">
#tbaa_type_desc_1 = #llvm.tbaa_type_desc<id = "omnipotent char", members = {<#tbaa_root_0, 0>}>
#tbaa_type_desc_2 = #llvm.tbaa_type_desc<id = "float", members = {<#tbaa_type_desc_1, 0>}>
#tbaa_type_desc_3 = #llvm.tbaa_type_desc<id = "agg2_t", members = {<#tbaa_type_desc_2, 0>, <#tbaa_type_desc_2, 4>}>
#tbaa_tag_4 = #llvm.tbaa_tag<access_type = #tbaa_type_desc_2, base_type = #tbaa_type_desc_3, offset = 0>
#tbaa_type_desc_5 = #llvm.tbaa_type_desc<id = "int", members = {<#tbaa_type_desc_1, 0>}>
#tbaa_type_desc_6 = #llvm.tbaa_type_desc<id = "agg1_t", members = {<#tbaa_type_desc_5, 0>, <#tbaa_type_desc_5, 4>}>
#tbaa_tag_7 = #llvm.tbaa_tag<access_type = #tbaa_type_desc_5, base_type = #tbaa_type_desc_6, offset = 0>


llvm.func @foo(%arg0: !llvm.ptr)
llvm.func @tbaa2(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
  %0 = llvm.mlir.constant(0 : i32) : i32
  %1 = llvm.mlir.constant(1 : i32) : i32
  %2 = llvm.getelementptr inbounds %arg1[%0, 0] : (!llvm.ptr, i32) -> !llvm.ptr, !llvm.struct<"struct.agg2_t", (f32, f32)>
  %3 = llvm.load %2 {tbaa = [#tbaa_tag_4]} : !llvm.ptr -> f32
  %4 = llvm.fptosi %3 : f32 to i32
  %5 = llvm.getelementptr inbounds %arg0[%0, 0] : (!llvm.ptr, i32) -> !llvm.ptr, !llvm.struct<"struct.agg1_t", (i32, i32)>
  llvm.store %4, %5 {tbaa = [#tbaa_tag_7]} : i32, !llvm.ptr
  %6 = llvm.atomicrmw add %5, %4 monotonic {tbaa = [#tbaa_tag_7]} : !llvm.ptr, i32
  %7 = llvm.cmpxchg %5, %6, %4 acq_rel monotonic {tbaa = [#tbaa_tag_7]} : !llvm.ptr, i32
  %9 = llvm.mlir.constant(42 : i8) : i8
  "llvm.intr.memcpy"(%arg1, %arg1, %0) <{isVolatile = false}> {tbaa = [#tbaa_tag_7]} : (!llvm.ptr, !llvm.ptr, i32) -> ()
  "llvm.intr.memset"(%arg1, %9, %0) <{isVolatile = false}> {tbaa = [#tbaa_tag_7]} : (!llvm.ptr, i8, i32) -> ()
  llvm.call @foo(%arg1) {tbaa = [#tbaa_tag_7]} : (!llvm.ptr) -> ()
  llvm.return
}
"#,
            custom: r#"#tbaa_root = #llvm.tbaa_root<id = "Simple C/C++ TBAA">
#tbaa_type_desc = #llvm.tbaa_type_desc<id = "omnipotent char", members = {<#tbaa_root, 0>}>
#tbaa_type_desc1 = #llvm.tbaa_type_desc<id = "float", members = {<#tbaa_type_desc, 0>}>
#tbaa_type_desc2 = #llvm.tbaa_type_desc<id = "int", members = {<#tbaa_type_desc, 0>}>
#tbaa_type_desc3 = #llvm.tbaa_type_desc<id = "agg2_t", members = {<#tbaa_type_desc1, 0>, <#tbaa_type_desc1, 4>}>
#tbaa_type_desc4 = #llvm.tbaa_type_desc<id = "agg1_t", members = {<#tbaa_type_desc2, 0>, <#tbaa_type_desc2, 4>}>
#tbaa_tag = #llvm.tbaa_tag<base_type = #tbaa_type_desc3, access_type = #tbaa_type_desc1, offset = 0>
#tbaa_tag1 = #llvm.tbaa_tag<base_type = #tbaa_type_desc4, access_type = #tbaa_type_desc2, offset = 0>
module {
  llvm.func @foo(!llvm.ptr)
  llvm.func @tbaa2(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = llvm.mlir.constant(1 : i32) : i32
    %2 = llvm.getelementptr inbounds %arg1[%0, 0] : (!llvm.ptr, i32) -> !llvm.ptr, !llvm.struct<"struct.agg2_t", (f32, f32)>
    %3 = llvm.load %2 {tbaa = [#tbaa_tag]} : !llvm.ptr -> f32
    %4 = llvm.fptosi %3 : f32 to i32
    %5 = llvm.getelementptr inbounds %arg0[%0, 0] : (!llvm.ptr, i32) -> !llvm.ptr, !llvm.struct<"struct.agg1_t", (i32, i32)>
    llvm.store %4, %5 {tbaa = [#tbaa_tag1]} : i32, !llvm.ptr
    %6 = llvm.atomicrmw add %5, %4 monotonic {tbaa = [#tbaa_tag1]} : !llvm.ptr, i32
    %7 = llvm.cmpxchg %5, %6, %4 acq_rel monotonic {tbaa = [#tbaa_tag1]} : !llvm.ptr, i32
    %8 = llvm.mlir.constant(42 : i8) : i8
    "llvm.intr.memcpy"(%arg1, %arg1, %0) <{isVolatile = false, tbaa = [#tbaa_tag1]}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    "llvm.intr.memset"(%arg1, %8, %0) <{isVolatile = false, tbaa = [#tbaa_tag1]}> : (!llvm.ptr, i8, i32) -> ()
    llvm.call @foo(%arg1) {tbaa = [#tbaa_tag1]} : (!llvm.ptr) -> ()
    llvm.return
  }
}

"#,
            generic: r#"#tbaa_root = #llvm.tbaa_root<id = "Simple C/C++ TBAA">
#tbaa_type_desc = #llvm.tbaa_type_desc<id = "omnipotent char", members = {<#tbaa_root, 0>}>
#tbaa_type_desc1 = #llvm.tbaa_type_desc<id = "float", members = {<#tbaa_type_desc, 0>}>
#tbaa_type_desc2 = #llvm.tbaa_type_desc<id = "int", members = {<#tbaa_type_desc, 0>}>
#tbaa_type_desc3 = #llvm.tbaa_type_desc<id = "agg2_t", members = {<#tbaa_type_desc1, 0>, <#tbaa_type_desc1, 4>}>
#tbaa_type_desc4 = #llvm.tbaa_type_desc<id = "agg1_t", members = {<#tbaa_type_desc2, 0>, <#tbaa_type_desc2, 4>}>
#tbaa_tag = #llvm.tbaa_tag<base_type = #tbaa_type_desc3, access_type = #tbaa_type_desc1, offset = 0>
#tbaa_tag1 = #llvm.tbaa_tag<base_type = #tbaa_type_desc4, access_type = #tbaa_type_desc2, offset = 0>
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "tbaa2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %2 = "llvm.getelementptr"(%arg1, %0) <{elem_type = !llvm.struct<"struct.agg2_t", (f32, f32)>, noWrapFlags = 3 : i32, rawConstantIndices = array<i32: -2147483648, 0>}> : (!llvm.ptr, i32) -> !llvm.ptr
    %3 = "llvm.load"(%2) <{ordering = 0 : i64, tbaa = [#tbaa_tag]}> : (!llvm.ptr) -> f32
    %4 = "llvm.fptosi"(%3) : (f32) -> i32
    %5 = "llvm.getelementptr"(%arg0, %0) <{elem_type = !llvm.struct<"struct.agg1_t", (i32, i32)>, noWrapFlags = 3 : i32, rawConstantIndices = array<i32: -2147483648, 0>}> : (!llvm.ptr, i32) -> !llvm.ptr
    "llvm.store"(%4, %5) <{ordering = 0 : i64, tbaa = [#tbaa_tag1]}> : (i32, !llvm.ptr) -> ()
    %6 = "llvm.atomicrmw"(%5, %4) <{bin_op = 1 : i64, ordering = 2 : i64, tbaa = [#tbaa_tag1]}> : (!llvm.ptr, i32) -> i32
    %7 = "llvm.cmpxchg"(%5, %6, %4) <{failure_ordering = 2 : i64, success_ordering = 6 : i64, tbaa = [#tbaa_tag1]}> : (!llvm.ptr, i32, i32) -> !llvm.struct<(i32, i1)>
    %8 = "llvm.mlir.constant"() <{value = 42 : i8}> : () -> i8
    "llvm.intr.memcpy"(%arg1, %arg1, %0) <{isVolatile = false, tbaa = [#tbaa_tag1]}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    "llvm.intr.memset"(%arg1, %8, %0) <{isVolatile = false, tbaa = [#tbaa_tag1]}> : (!llvm.ptr, i8, i32) -> ()
    "llvm.call"(%arg1) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>, tbaa = [#tbaa_tag1]}> : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_13 {
            input: r#"module attributes {"test.name" = "Invoke call"} {

  llvm.mlir.global external constant @_ZTIi() : !llvm.ptr
  llvm.func @foo(%arg0: i32) -> !llvm.struct<(i32, f64, i32)>
  llvm.func @bar(!llvm.ptr, !llvm.ptr, !llvm.ptr)
  llvm.func @__gxx_personality_v0(...) -> i32

  llvm.func @invokeLandingpad() -> i32 attributes { personality = @__gxx_personality_v0 } {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = llvm.mlir.constant(3 : i32) : i32
    %2 = llvm.mlir.constant("\01") : !llvm.array<1 x i8>
    %3 = llvm.mlir.zero : !llvm.ptr
    %4 = llvm.mlir.zero : !llvm.ptr
    %5 = llvm.mlir.addressof @_ZTIi : !llvm.ptr
    %6 = llvm.mlir.constant(1 : i32) : i32
    %7 = llvm.alloca %6 x i8 : (i32) -> !llvm.ptr
    %8 = llvm.invoke @foo(%6) to ^bb2 unwind ^bb1 : (i32) -> !llvm.struct<(i32, f64, i32)>

  ^bb1:
    %10 = llvm.landingpad cleanup (catch %3 : !llvm.ptr) (catch %5 : !llvm.ptr) (filter %2 : !llvm.array<1 x i8>) : !llvm.struct<(ptr, i32)>
    %11 = llvm.intr.eh.typeid.for %5 : (!llvm.ptr) -> i32
    llvm.resume %10 : !llvm.struct<(ptr, i32)>

  ^bb2:
    llvm.return %6 : i32

  ^bb3:
    llvm.invoke @bar(%7, %5, %4) to ^bb2 unwind ^bb1 : (!llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()

  ^bb4:
    llvm.return %0 : i32
  }
}
"#,
            custom: r#"module attributes {test.name = "Invoke call"} {
  llvm.mlir.global external constant @_ZTIi() {addr_space = 0 : i32} : !llvm.ptr
  llvm.func @foo(i32) -> !llvm.struct<(i32, f64, i32)>
  llvm.func @bar(!llvm.ptr, !llvm.ptr, !llvm.ptr)
  llvm.func @__gxx_personality_v0(...) -> i32
  llvm.func @invokeLandingpad() -> i32 attributes {personality = @__gxx_personality_v0} {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = llvm.mlir.constant(3 : i32) : i32
    %2 = llvm.mlir.constant("\01") : !llvm.array<1 x i8>
    %3 = llvm.mlir.zero : !llvm.ptr
    %4 = llvm.mlir.zero : !llvm.ptr
    %5 = llvm.mlir.addressof @_ZTIi : !llvm.ptr
    %6 = llvm.mlir.constant(1 : i32) : i32
    %7 = llvm.alloca %6 x i8 : (i32) -> !llvm.ptr
    %8 = llvm.invoke @foo(%6) to ^bb2 unwind ^bb1 : (i32) -> !llvm.struct<(i32, f64, i32)>
  ^bb1:  // 2 preds: ^bb0, ^bb3
    %9 = llvm.landingpad cleanup (catch %3 : !llvm.ptr) (catch %5 : !llvm.ptr) (filter %2 : !llvm.array<1 x i8>) : !llvm.struct<(ptr, i32)>
    %10 = llvm.intr.eh.typeid.for %5 : (!llvm.ptr) -> i32
    llvm.resume %9 : !llvm.struct<(ptr, i32)>
  ^bb2:  // 2 preds: ^bb0, ^bb3
    llvm.return %6 : i32
  ^bb3:  // no predecessors
    llvm.invoke @bar(%7, %5, %4) to ^bb2 unwind ^bb1 : (!llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
  ^bb4:  // no predecessors
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, constant, global_type = !llvm.ptr, linkage = #llvm.linkage<external>, sym_name = "_ZTIi", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(i32, f64, i32)> (i32)>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "bar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (...)>, linkage = #llvm.linkage<external>, sym_name = "__gxx_personality_v0", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, personality = @__gxx_personality_v0, sym_name = "invokeLandingpad", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 3 : i32}> : () -> i32
    %2 = "llvm.mlir.constant"() <{value = "\01"}> : () -> !llvm.array<1 x i8>
    %3 = "llvm.mlir.zero"() : () -> !llvm.ptr
    %4 = "llvm.mlir.zero"() : () -> !llvm.ptr
    %5 = "llvm.mlir.addressof"() <{global_name = @_ZTIi}> : () -> !llvm.ptr
    %6 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %7 = "llvm.alloca"(%6) <{elem_type = i8}> : (i32) -> !llvm.ptr
    %8 = "llvm.invoke"(%6)[^bb2, ^bb1] <{CConv = #llvm.cconv<ccc>, callee = @foo, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0, 0, 0>}> : (i32) -> !llvm.struct<(i32, f64, i32)>
  ^bb1:  // 2 preds: ^bb0, ^bb3
    %9 = "llvm.landingpad"(%3, %5, %2) <{cleanup}> : (!llvm.ptr, !llvm.ptr, !llvm.array<1 x i8>) -> !llvm.struct<(ptr, i32)>
    %10 = "llvm.intr.eh.typeid.for"(%5) : (!llvm.ptr) -> i32
    "llvm.resume"(%9) : (!llvm.struct<(ptr, i32)>) -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb3
    "llvm.return"(%6) : (i32) -> ()
  ^bb3:  // no predecessors
    "llvm.invoke"(%7, %5, %4)[^bb2, ^bb1] <{CConv = #llvm.cconv<ccc>, callee = @bar, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 3, 0, 0, 0>}> : (!llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
  ^bb4:  // no predecessors
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) {test.name = "Invoke call"} : () -> ()

"#,
        }
        accept llvm_dialect_cover_14 {
            input: r#"llvm.func @free(!llvm.ptr)

llvm.func @parallel_op_dealloc(%arg0: !llvm.ptr) {
  omp.parallel private(@x.privatizer %arg0 -> %arg2 : !llvm.ptr) {
    %0 = llvm.load %arg2 : !llvm.ptr -> f32
    omp.terminator
  }
  llvm.return
}

omp.private {type = firstprivate} @x.privatizer : f32 copy {
^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
  %0 = llvm.load %arg0 : !llvm.ptr -> f32
  llvm.store %0, %arg1 : f32, !llvm.ptr
  omp.yield(%arg1 : !llvm.ptr)
} dealloc {
^bb0(%arg0: !llvm.ptr):
  %0 = llvm.ptrtoint %arg0 : !llvm.ptr to i64
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %1 = llvm.icmp "ne" %0, %c0 : i64
  llvm.cond_br %1, ^bb1, ^bb2

^bb1:
  llvm.call @free(%arg0) : (!llvm.ptr) -> ()
  llvm.br ^bb2

^bb2:
  omp.yield
}
"#,
            custom: r#"module {
  llvm.func @free(!llvm.ptr)
  llvm.func @parallel_op_dealloc(%arg0: !llvm.ptr) {
    omp.parallel private(@x.privatizer %arg0 -> %arg1 : !llvm.ptr) {
      %0 = llvm.load %arg1 : !llvm.ptr -> f32
      omp.terminator
    }
    llvm.return
  }
  omp.private {type = firstprivate} @x.privatizer : f32 copy {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = llvm.load %arg0 : !llvm.ptr -> f32
    llvm.store %0, %arg1 : f32, !llvm.ptr
    omp.yield(%arg1 : !llvm.ptr)
  } dealloc {
  ^bb0(%arg0: !llvm.ptr):
    %0 = llvm.ptrtoint %arg0 : !llvm.ptr to i64
    %1 = llvm.mlir.constant(0 : i64) : i64
    %2 = llvm.icmp "ne" %0, %1 : i64
    llvm.cond_br %2, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    llvm.call @free(%arg0) : (!llvm.ptr) -> ()
    llvm.br ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    omp.yield
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "free", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "parallel_op_dealloc", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: !llvm.ptr):
    "omp.parallel"(%arg3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0>, private_syms = [@x.privatizer]}> ({
    ^bb0(%arg4: !llvm.ptr):
      %4 = "llvm.load"(%arg4) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "x.privatizer", type = f32}> ({
  }, {
  ^bb0(%arg1: !llvm.ptr, %arg2: !llvm.ptr):
    %3 = "llvm.load"(%arg1) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
    "llvm.store"(%3, %arg2) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
    "omp.yield"(%arg2) : (!llvm.ptr) -> ()
  }, {
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.ptrtoint"(%arg0) : (!llvm.ptr) -> i64
    %1 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    %2 = "llvm.icmp"(%0, %1) <{predicate = 1 : i64}> : (i64, i64) -> i1
    "llvm.cond_br"(%2)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    "llvm.call"(%arg0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @free, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
    "llvm.br"()[^bb2] : () -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb1
    "omp.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_15 {
            input: r#"llvm.func @callee(!llvm.ptr, i32, i32) -> i32
llvm.func @test_indirectbr_phi(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr, %arg3: i32) -> i32 {
  %0 = llvm.mlir.undef : i1
  %1 = llvm.mlir.addressof @test_indirectbr_phi : !llvm.ptr
  %2 = llvm.blockaddress <function = @test_indirectbr_phi, tag = <id = 1>> : !llvm.ptr
  %3 = llvm.mlir.constant(1 : i32) : i32
  %4 = llvm.mlir.constant(2 : i32) : i32
  %5 = llvm.select %0, %2, %arg0 : i1, !llvm.ptr
  llvm.indirectbr %5 : !llvm.ptr, [
  ^bb1,
  ^bb2(%3 : i32)
  ]
^bb1:
  %6 = llvm.select %0, %2, %arg0 : i1, !llvm.ptr
  llvm.indirectbr %6 : !llvm.ptr, [
  ^bb2(%4 : i32),
  ^bb3
  ]
^bb2(%7: i32):
  %8 = llvm.call @callee(%arg1, %arg3, %7) : (!llvm.ptr, i32, i32) -> i32
  llvm.return %8 : i32
^bb3:
  llvm.blocktag <id = 1>
  llvm.return %arg3 : i32
}
"#,
            custom: r#"module {
  llvm.func @callee(!llvm.ptr, i32, i32) -> i32
  llvm.func @test_indirectbr_phi(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr, %arg3: i32) -> i32 {
    %0 = llvm.mlir.undef : i1
    %1 = llvm.mlir.addressof @test_indirectbr_phi : !llvm.ptr
    %2 = llvm.blockaddress <function = @test_indirectbr_phi, tag = <id = 1>> : !llvm.ptr
    %3 = llvm.mlir.constant(1 : i32) : i32
    %4 = llvm.mlir.constant(2 : i32) : i32
    %5 = llvm.select %0, %2, %arg0 : i1, !llvm.ptr
    llvm.indirectbr %5 : !llvm.ptr, [
    ^bb1,
    ^bb2(%3 : i32)
    ]
  ^bb1:  // pred: ^bb0
    %6 = llvm.select %0, %2, %arg0 : i1, !llvm.ptr
    llvm.indirectbr %6 : !llvm.ptr, [
    ^bb2(%4 : i32),
    ^bb3
    ]
  ^bb2(%7: i32):  // 2 preds: ^bb0, ^bb1
    %8 = llvm.call @callee(%arg1, %arg3, %7) : (!llvm.ptr, i32, i32) -> i32
    llvm.return %8 : i32
  ^bb3:  // pred: ^bb1
    llvm.blocktag <id = 1>
    llvm.return %arg3 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (ptr, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "callee", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (ptr, ptr, ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_indirectbr_phi", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr, %arg3: i32):
    %0 = "llvm.mlir.undef"() : () -> i1
    %1 = "llvm.mlir.addressof"() <{global_name = @test_indirectbr_phi}> : () -> !llvm.ptr
    %2 = "llvm.blockaddress"() <{block_addr = #llvm.blockaddress<function = @test_indirectbr_phi, tag = <id = 1>>}> : () -> !llvm.ptr
    %3 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %4 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
    %5 = "llvm.select"(%0, %2, %arg0) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, !llvm.ptr, !llvm.ptr) -> !llvm.ptr
    "llvm.indirectbr"(%5, %3)[^bb1, ^bb2] <{indbr_operand_segments = array<i32: 0, 1>}> : (!llvm.ptr, i32) -> ()
  ^bb1:  // pred: ^bb0
    %6 = "llvm.select"(%0, %2, %arg0) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, !llvm.ptr, !llvm.ptr) -> !llvm.ptr
    "llvm.indirectbr"(%6, %4)[^bb2, ^bb3] <{indbr_operand_segments = array<i32: 1, 0>}> : (!llvm.ptr, i32) -> ()
  ^bb2(%7: i32):  // 2 preds: ^bb0, ^bb1
    %8 = "llvm.call"(%arg1, %arg3, %7) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @callee, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 3, 0>}> : (!llvm.ptr, i32, i32) -> i32
    "llvm.return"(%8) : (i32) -> ()
  ^bb3:  // pred: ^bb1
    "llvm.blocktag"() <{tag = #llvm.blocktag<id = 1>}> : () -> ()
    "llvm.return"(%arg3) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_16 {
            input: r#"llvm.func @memset_inline_double_use() -> i32 {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.alloca %0 x !llvm.struct<"foo", (i32, f32)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
  %memset_value = llvm.mlir.constant(42 : i8) : i8
  // We expect two generated memset, one for each field.
  // After SROA, only one i32 will be actually used, so only 4 bytes will be set.
  // 8 bytes means it will span over the two i32 entries.
  "llvm.intr.memset.inline"(%1, %memset_value) <{isVolatile = false, len = 8}> : (!llvm.ptr, i8) -> ()
  %2 = llvm.getelementptr %1[0, 0] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<"foo", (i32, f32)>
  %3 = llvm.load %2 : !llvm.ptr -> i32
  %4 = llvm.getelementptr %1[0, 1] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<"foo", (i32, f32)>
  %5 = llvm.load %4 : !llvm.ptr -> f32
  // We use this exotic bitcast to use the f32 easily. Semantics do not matter here.
  %6 = llvm.bitcast %5 : f32 to i32
  %7 = llvm.add %3, %6 : i32
  llvm.return %7 : i32
}
"#,
            custom: r#"module {
  llvm.func @memset_inline_double_use() -> i32 {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x !llvm.struct<"foo", (i32, f32)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
    %2 = llvm.mlir.constant(42 : i8) : i8
    "llvm.intr.memset.inline"(%1, %2) <{isVolatile = false, len = 8 : i64}> : (!llvm.ptr, i8) -> ()
    %3 = llvm.getelementptr %1[0, 0] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<"foo", (i32, f32)>
    %4 = llvm.load %3 : !llvm.ptr -> i32
    %5 = llvm.getelementptr %1[0, 1] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<"foo", (i32, f32)>
    %6 = llvm.load %5 : !llvm.ptr -> f32
    %7 = llvm.bitcast %6 : f32 to i32
    %8 = llvm.add %4, %7 : i32
    llvm.return %8 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "memset_inline_double_use", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.alloca"(%0) <{alignment = 8 : i64, elem_type = !llvm.struct<"foo", (i32, f32)>}> : (i32) -> !llvm.ptr
    %2 = "llvm.mlir.constant"() <{value = 42 : i8}> : () -> i8
    "llvm.intr.memset.inline"(%1, %2) <{isVolatile = false, len = 8 : i64}> : (!llvm.ptr, i8) -> ()
    %3 = "llvm.getelementptr"(%1) <{elem_type = !llvm.struct<"foo", (i32, f32)>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 0, 0>}> : (!llvm.ptr) -> !llvm.ptr
    %4 = "llvm.load"(%3) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    %5 = "llvm.getelementptr"(%1) <{elem_type = !llvm.struct<"foo", (i32, f32)>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 0, 1>}> : (!llvm.ptr) -> !llvm.ptr
    %6 = "llvm.load"(%5) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
    %7 = "llvm.bitcast"(%6) : (f32) -> i32
    %8 = "llvm.add"(%4, %7) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.return"(%8) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_17 {
            input: r#"llvm.func @opaque_ptr_load(%arg0: !llvm.ptr) -> i32 {
  %0 = llvm.load %arg0 : !llvm.ptr -> i32
  llvm.return %0 : i32
}

llvm.func @opaque_ptr_store(%arg0: i32, %arg1: !llvm.ptr){
  llvm.store %arg0, %arg1 : i32, !llvm.ptr
  llvm.return
}

llvm.func @opaque_ptr_ptr_store(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
  llvm.store %arg0, %arg1 : !llvm.ptr, !llvm.ptr
  llvm.return
}

llvm.func @opaque_ptr_alloca(%arg0: i32) -> !llvm.ptr {
  %0 = llvm.alloca %arg0 x f32 : (i32) -> !llvm.ptr
  llvm.return %0 : !llvm.ptr
}

llvm.func @opaque_ptr_gep(%arg0: !llvm.ptr, %arg1: i32) -> !llvm.ptr {
  %0 = llvm.getelementptr %arg0[%arg1] : (!llvm.ptr, i32) -> !llvm.ptr, f32
  llvm.return %0 : !llvm.ptr
}

llvm.func @opaque_ptr_gep_struct(%arg0: !llvm.ptr, %arg1: i32) -> !llvm.ptr {
  %0 = llvm.getelementptr %arg0[%arg1, 0, 1] : (!llvm.ptr, i32) -> !llvm.ptr, !llvm.struct<(struct<(f32, f64)>, struct<(i32, i64)>)>
  llvm.return %0 : !llvm.ptr
}

llvm.func @opaque_ptr_matrix_load_store(%ptr: !llvm.ptr, %stride: i64) -> vector<48 x f32> {
  %0 = llvm.intr.matrix.column.major.load %ptr, <stride=%stride>
    { isVolatile = 0: i1, rows = 3: i32, columns = 16: i32} :
    vector<48 x f32> from !llvm.ptr stride i64
  llvm.intr.matrix.column.major.store %0, %ptr, <stride=%stride>
    { isVolatile = 0: i1, rows = 3: i32, columns = 16: i32} :
    vector<48 x f32> to !llvm.ptr stride i64
  llvm.return %0 : vector<48 x f32>
}

llvm.func @opaque_ptr_masked_load(%arg0: !llvm.ptr, %arg1: vector<7xi1>) -> vector<7xf32> {
  %0 = llvm.intr.masked.load %arg0, %arg1 { alignment = 1: i32} :
    (!llvm.ptr, vector<7xi1>) -> vector<7xf32>
  llvm.return %0 : vector<7 x f32>
}

llvm.func @opaque_ptr_gather(%M: vector<7x!llvm.ptr>, %mask: vector<7xi1>) -> vector<7xf32> {
  %a = llvm.intr.masked.gather %M, %mask { alignment = 1: i32} :
      (vector<7x!llvm.ptr>, vector<7xi1>) -> vector<7xf32>
  llvm.return %a : vector<7xf32>
}
"#,
            custom: r#"module {
  llvm.func @opaque_ptr_load(%arg0: !llvm.ptr) -> i32 {
    %0 = llvm.load %arg0 : !llvm.ptr -> i32
    llvm.return %0 : i32
  }
  llvm.func @opaque_ptr_store(%arg0: i32, %arg1: !llvm.ptr) {
    llvm.store %arg0, %arg1 : i32, !llvm.ptr
    llvm.return
  }
  llvm.func @opaque_ptr_ptr_store(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    llvm.store %arg0, %arg1 : !llvm.ptr, !llvm.ptr
    llvm.return
  }
  llvm.func @opaque_ptr_alloca(%arg0: i32) -> !llvm.ptr {
    %0 = llvm.alloca %arg0 x f32 : (i32) -> !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
  llvm.func @opaque_ptr_gep(%arg0: !llvm.ptr, %arg1: i32) -> !llvm.ptr {
    %0 = llvm.getelementptr %arg0[%arg1] : (!llvm.ptr, i32) -> !llvm.ptr, f32
    llvm.return %0 : !llvm.ptr
  }
  llvm.func @opaque_ptr_gep_struct(%arg0: !llvm.ptr, %arg1: i32) -> !llvm.ptr {
    %0 = llvm.getelementptr %arg0[%arg1, 0, 1] : (!llvm.ptr, i32) -> !llvm.ptr, !llvm.struct<(struct<(f32, f64)>, struct<(i32, i64)>)>
    llvm.return %0 : !llvm.ptr
  }
  llvm.func @opaque_ptr_matrix_load_store(%arg0: !llvm.ptr, %arg1: i64) -> vector<48xf32> {
    %0 = llvm.intr.matrix.column.major.load %arg0, <stride = %arg1> {columns = 16 : i32, isVolatile = false, rows = 3 : i32} : vector<48xf32> from !llvm.ptr stride i64
    llvm.intr.matrix.column.major.store %0, %arg0, <stride = %arg1> {columns = 16 : i32, isVolatile = false, rows = 3 : i32} : vector<48xf32> to !llvm.ptr stride i64
    llvm.return %0 : vector<48xf32>
  }
  llvm.func @opaque_ptr_masked_load(%arg0: !llvm.ptr, %arg1: vector<7xi1>) -> vector<7xf32> {
    %0 = llvm.intr.masked.load %arg0, %arg1 {alignment = 1 : i32} : (!llvm.ptr, vector<7xi1>) -> vector<7xf32>
    llvm.return %0 : vector<7xf32>
  }
  llvm.func @opaque_ptr_gather(%arg0: vector<7x!llvm.ptr>, %arg1: vector<7xi1>) -> vector<7xf32> {
    %0 = llvm.intr.masked.gather %arg0, %arg1 {alignment = 1 : i32} : (vector<7x!llvm.ptr>, vector<7xi1>) -> vector<7xf32>
    llvm.return %0 : vector<7xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (ptr)>, linkage = #llvm.linkage<external>, sym_name = "opaque_ptr_load", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg15: !llvm.ptr):
    %6 = "llvm.load"(%arg15) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.return"(%6) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "opaque_ptr_store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg13: i32, %arg14: !llvm.ptr):
    "llvm.store"(%arg13, %arg14) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "opaque_ptr_ptr_store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg11: !llvm.ptr, %arg12: !llvm.ptr):
    "llvm.store"(%arg11, %arg12) <{ordering = 0 : i64}> : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr (i32)>, linkage = #llvm.linkage<external>, sym_name = "opaque_ptr_alloca", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg10: i32):
    %5 = "llvm.alloca"(%arg10) <{elem_type = f32}> : (i32) -> !llvm.ptr
    "llvm.return"(%5) : (!llvm.ptr) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "opaque_ptr_gep", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg8: !llvm.ptr, %arg9: i32):
    %4 = "llvm.getelementptr"(%arg8, %arg9) <{elem_type = f32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i32) -> !llvm.ptr
    "llvm.return"(%4) : (!llvm.ptr) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "opaque_ptr_gep_struct", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: !llvm.ptr, %arg7: i32):
    %3 = "llvm.getelementptr"(%arg6, %arg7) <{elem_type = !llvm.struct<(struct<(f32, f64)>, struct<(i32, i64)>)>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648, 0, 1>}> : (!llvm.ptr, i32) -> !llvm.ptr
    "llvm.return"(%3) : (!llvm.ptr) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<48xf32> (ptr, i64)>, linkage = #llvm.linkage<external>, sym_name = "opaque_ptr_matrix_load_store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: !llvm.ptr, %arg5: i64):
    %2 = "llvm.intr.matrix.column.major.load"(%arg4, %arg5) <{columns = 16 : i32, isVolatile = false, rows = 3 : i32}> : (!llvm.ptr, i64) -> vector<48xf32>
    "llvm.intr.matrix.column.major.store"(%2, %arg4, %arg5) <{columns = 16 : i32, isVolatile = false, rows = 3 : i32}> : (vector<48xf32>, !llvm.ptr, i64) -> ()
    "llvm.return"(%2) : (vector<48xf32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<7xf32> (ptr, vector<7xi1>)>, linkage = #llvm.linkage<external>, sym_name = "opaque_ptr_masked_load", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: !llvm.ptr, %arg3: vector<7xi1>):
    %1 = "llvm.intr.masked.load"(%arg2, %arg3) <{alignment = 1 : i32}> : (!llvm.ptr, vector<7xi1>) -> vector<7xf32>
    "llvm.return"(%1) : (vector<7xf32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<7xf32> (vector<7x!llvm.ptr>, vector<7xi1>)>, linkage = #llvm.linkage<external>, sym_name = "opaque_ptr_gather", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<7x!llvm.ptr>, %arg1: vector<7xi1>):
    %0 = "llvm.intr.masked.gather"(%arg0, %arg1) <{alignment = 1 : i32}> : (vector<7x!llvm.ptr>, vector<7xi1>) -> vector<7xf32>
    "llvm.return"(%0) : (vector<7xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_18 {
            input: r#"llvm.func @callFreezeOp(%x : i32) {
  %0 = llvm.freeze %x : i32
  %1 = llvm.mlir.undef : i32
  %2 = llvm.freeze %1 : i32
  %3 = llvm.mlir.poison : i32
  %4 = llvm.freeze %3 : i32
  llvm.return
}

llvm.func @freezeUsed(%x : i32) -> i64 {
  %frozen = llvm.freeze %x : i32
  %ext = llvm.sext %frozen : i32 to i64
  llvm.return %ext : i64
}

llvm.func @boolConstArg() -> i1 {
  %0 = llvm.mlir.constant(true) : i1
  %1 = llvm.mlir.constant(false) : i1
  %2 = llvm.and %0, %1 : i1
  llvm.return %2 : i1
}

llvm.func @callFenceInst() {
  llvm.fence syncscope("agent") release
  llvm.fence release
  llvm.fence syncscope("") release
  llvm.return
}

llvm.func @passthrough() attributes {passthrough = [["alignstack", "4"], "null_pointer_is_valid", ["foo", "bar"]]} {
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @callFreezeOp(%arg0: i32) {
    %0 = llvm.freeze %arg0 : i32
    %1 = llvm.mlir.undef : i32
    %2 = llvm.freeze %1 : i32
    %3 = llvm.mlir.poison : i32
    %4 = llvm.freeze %3 : i32
    llvm.return
  }
  llvm.func @freezeUsed(%arg0: i32) -> i64 {
    %0 = llvm.freeze %arg0 : i32
    %1 = llvm.sext %0 : i32 to i64
    llvm.return %1 : i64
  }
  llvm.func @boolConstArg() -> i1 {
    %0 = llvm.mlir.constant(true) : i1
    %1 = llvm.mlir.constant(false) : i1
    %2 = llvm.and %0, %1 : i1
    llvm.return %2 : i1
  }
  llvm.func @callFenceInst() {
    llvm.fence syncscope("agent") release
    llvm.fence release
    llvm.fence syncscope("") release
    llvm.return
  }
  llvm.func @passthrough() attributes {passthrough = [["alignstack", "4"], "null_pointer_is_valid", ["foo", "bar"]]} {
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "callFreezeOp", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: i32):
    %5 = "llvm.freeze"(%arg1) : (i32) -> i32
    %6 = "llvm.mlir.undef"() : () -> i32
    %7 = "llvm.freeze"(%6) : (i32) -> i32
    %8 = "llvm.mlir.poison"() : () -> i32
    %9 = "llvm.freeze"(%8) : (i32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 (i32)>, linkage = #llvm.linkage<external>, sym_name = "freezeUsed", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %3 = "llvm.freeze"(%arg0) : (i32) -> i32
    %4 = "llvm.sext"(%3) : (i32) -> i64
    "llvm.return"(%4) : (i64) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i1 ()>, linkage = #llvm.linkage<external>, sym_name = "boolConstArg", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = true}> : () -> i1
    %1 = "llvm.mlir.constant"() <{value = false}> : () -> i1
    %2 = "llvm.and"(%0, %1) : (i1, i1) -> i1
    "llvm.return"(%2) : (i1) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "callFenceInst", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.fence"() <{ordering = 5 : i64, syncscope = "agent"}> : () -> ()
    "llvm.fence"() <{ordering = 5 : i64}> : () -> ()
    "llvm.fence"() <{ordering = 5 : i64, syncscope = ""}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, passthrough = [["alignstack", "4"], "null_pointer_is_valid", ["foo", "bar"]], sym_name = "passthrough", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_19 {
            input: r#"//
// Zero-initialize operation.
//

llvm.mlir.global linkonce @partially_zeroinit_aggregate() : !llvm.struct<(i32, i64, !llvm.array<3 x i8>)> {
  %0 = llvm.mlir.zero : !llvm.struct<(i32, i64, !llvm.array<3 x i8>)>
  %1 = llvm.mlir.constant(1 : i64) : i64
  %2 = llvm.insertvalue %1, %0[1] : !llvm.struct<(i32, i64, !llvm.array<3 x i8>)>
  llvm.return %2 : !llvm.struct<(i32, i64, !llvm.array<3 x i8>)>
}

llvm.func @zeroinit_complex_local_aggregate() {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %1 = llvm.alloca %0 x !llvm.array<1000 x !llvm.struct<(i32, !llvm.array<3 x !llvm.struct<(f64, vector<4 x !llvm.ptr>, !llvm.array<2 x ptr>)>>, !llvm.array<6 x ptr>)>> : (i64) -> !llvm.ptr

  %2 = llvm.mlir.zero : !llvm.array<1000 x !llvm.struct<(i32, !llvm.array<3 x !llvm.struct<(f64, vector<4 x !llvm.ptr>, !llvm.array<2 x ptr>)>>, !llvm.array<6 x ptr>)>>
  llvm.store %2, %1 : !llvm.array<1000 x !llvm.struct<(i32, !llvm.array<3 x !llvm.struct<(f64, vector<4 x !llvm.ptr>, !llvm.array<2 x ptr>)>>, !llvm.array<6 x ptr>)>>, !llvm.ptr

  llvm.return
}

llvm.linker_options ["/DEFAULTLIB:", "libcmt"]
llvm.linker_options ["/DEFAULTLIB:", "libcmtd"]
"#,
            custom: r#"module {
  llvm.mlir.global linkonce @partially_zeroinit_aggregate() {addr_space = 0 : i32} : !llvm.struct<(i32, i64, array<3 x i8>)> {
    %0 = llvm.mlir.zero : !llvm.struct<(i32, i64, array<3 x i8>)>
    %1 = llvm.mlir.constant(1 : i64) : i64
    %2 = llvm.insertvalue %1, %0[1] : !llvm.struct<(i32, i64, array<3 x i8>)> 
    llvm.return %2 : !llvm.struct<(i32, i64, array<3 x i8>)>
  }
  llvm.func @zeroinit_complex_local_aggregate() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x !llvm.array<1000 x struct<(i32, array<3 x struct<(f64, vector<4x!llvm.ptr>, array<2 x ptr>)>>, array<6 x ptr>)>> : (i64) -> !llvm.ptr
    %2 = llvm.mlir.zero : !llvm.array<1000 x struct<(i32, array<3 x struct<(f64, vector<4x!llvm.ptr>, array<2 x ptr>)>>, array<6 x ptr>)>>
    llvm.store %2, %1 : !llvm.array<1000 x struct<(i32, array<3 x struct<(f64, vector<4x!llvm.ptr>, array<2 x ptr>)>>, array<6 x ptr>)>>, !llvm.ptr
    llvm.return
  }
  llvm.linker_options ["/DEFAULTLIB:", "libcmt"]
  llvm.linker_options ["/DEFAULTLIB:", "libcmtd"]
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = !llvm.struct<(i32, i64, array<3 x i8>)>, linkage = #llvm.linkage<linkonce>, sym_name = "partially_zeroinit_aggregate", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %3 = "llvm.mlir.zero"() : () -> !llvm.struct<(i32, i64, array<3 x i8>)>
    %4 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %5 = "llvm.insertvalue"(%3, %4) <{position = array<i64: 1>}> : (!llvm.struct<(i32, i64, array<3 x i8>)>, i64) -> !llvm.struct<(i32, i64, array<3 x i8>)>
    "llvm.return"(%5) : (!llvm.struct<(i32, i64, array<3 x i8>)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "zeroinit_complex_local_aggregate", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = !llvm.array<1000 x struct<(i32, array<3 x struct<(f64, vector<4x!llvm.ptr>, array<2 x ptr>)>>, array<6 x ptr>)>>}> : (i64) -> !llvm.ptr
    %2 = "llvm.mlir.zero"() : () -> !llvm.array<1000 x struct<(i32, array<3 x struct<(f64, vector<4x!llvm.ptr>, array<2 x ptr>)>>, array<6 x ptr>)>>
    "llvm.store"(%2, %1) <{ordering = 0 : i64}> : (!llvm.array<1000 x struct<(i32, array<3 x struct<(f64, vector<4x!llvm.ptr>, array<2 x ptr>)>>, array<6 x ptr>)>>, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.linker_options"() <{options = ["/DEFAULTLIB:", "libcmt"]}> : () -> ()
  "llvm.linker_options"() <{options = ["/DEFAULTLIB:", "libcmtd"]}> : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_20 {
            input: r#"llvm.mlir.global external constant @const() {addr_space = 0 : i32, dso_local} : i32 {
  %0 = llvm.mlir.addressof @const : !llvm.ptr
  %1 = llvm.ptrtoint %0 : !llvm.ptr to i64
  %2 = llvm.dso_local_equivalent @extern_func : !llvm.ptr
  %3 = llvm.ptrtoint %2 : !llvm.ptr to i64
  %4 = llvm.sub %3, %1 : i64
  %5 = llvm.trunc %4 : i64 to i32
  llvm.return %5 : i32
}

llvm.func @extern_func()
"#,
            custom: r#"module {
  llvm.mlir.global external constant @const() {addr_space = 0 : i32, dso_local} : i32 {
    %0 = llvm.mlir.addressof @const : !llvm.ptr
    %1 = llvm.ptrtoint %0 : !llvm.ptr to i64
    %2 = llvm.dso_local_equivalent @extern_func : !llvm.ptr
    %3 = llvm.ptrtoint %2 : !llvm.ptr to i64
    %4 = llvm.sub %3, %1 : i64
    %5 = llvm.trunc %4 : i64 to i32
    llvm.return %5 : i32
  }
  llvm.func @extern_func()
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, constant, dso_local, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "const", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.addressof"() <{global_name = @const}> : () -> !llvm.ptr
    %1 = "llvm.ptrtoint"(%0) : (!llvm.ptr) -> i64
    %2 = "llvm.dso_local_equivalent"() <{function_name = @extern_func}> : () -> !llvm.ptr
    %3 = "llvm.ptrtoint"(%2) : (!llvm.ptr) -> i64
    %4 = "llvm.sub"(%3, %1) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
    %5 = "llvm.trunc"(%4) <{overflowFlags = 0 : i32}> : (i64) -> i32
    "llvm.return"(%5) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "extern_func", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_21 {
            input: r#"llvm.mlir.global private constant @glob.private(dense<0> : tensor<32xi32>) : !llvm.array<32 x i32>

llvm.mlir.alias linkonce_odr hidden @glob {dso_local} : !llvm.array<32 x i32> {
  %0 = llvm.mlir.constant(1234 : i64) : i64
  %1 = llvm.mlir.addressof @glob.private : !llvm.ptr
  %2 = llvm.ptrtoint %1 : !llvm.ptr to i64
  %3 = llvm.add %2, %0 : i64
  %4 = llvm.inttoptr %3 : i64 to !llvm.ptr
  llvm.return %4 : !llvm.ptr
}
"#,
            custom: r#"module {
  llvm.mlir.global private constant @glob.private(dense<0> : tensor<32xi32>) {addr_space = 0 : i32} : !llvm.array<32 x i32>
  llvm.mlir.alias linkonce_odr hidden @glob {dso_local} : !llvm.array<32 x i32> {
    %0 = llvm.mlir.constant(1234 : i64) : i64
    %1 = llvm.mlir.addressof @glob.private : !llvm.ptr
    %2 = llvm.ptrtoint %1 : !llvm.ptr to i64
    %3 = llvm.add %2, %0 : i64
    %4 = llvm.inttoptr %3 : i64 to !llvm.ptr
    llvm.return %4 : !llvm.ptr
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, constant, global_type = !llvm.array<32 x i32>, linkage = #llvm.linkage<private>, sym_name = "glob.private", unnamed_addr = 0 : i64, value = dense<0> : tensor<32xi32>, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.alias"() <{alias_type = !llvm.array<32 x i32>, dso_local, linkage = #llvm.linkage<linkonce_odr>, sym_name = "glob", unnamed_addr = 0 : i64, visibility_ = 1 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1234 : i64}> : () -> i64
    %1 = "llvm.mlir.addressof"() <{global_name = @glob.private}> : () -> !llvm.ptr
    %2 = "llvm.ptrtoint"(%1) : (!llvm.ptr) -> i64
    %3 = "llvm.add"(%2, %0) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
    %4 = "llvm.inttoptr"(%3) : (i64) -> !llvm.ptr
    "llvm.return"(%4) : (!llvm.ptr) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_22 {
            input: r#"llvm.func @discardable_use_tree() {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.mlir.constant(2 : i64) : i64
  %2 = llvm.alloca %0 x i8 {alignment = 8 : i64} : (i32) -> !llvm.ptr
  %3 = llvm.bitcast %2 : !llvm.ptr to !llvm.ptr
  %4 = llvm.bitcast %3 : !llvm.ptr to !llvm.ptr
  llvm.intr.lifetime.start %3 : !llvm.ptr
  llvm.intr.lifetime.start %4 : !llvm.ptr
  %5 = llvm.intr.invariant.start 2, %3 : !llvm.ptr
  llvm.intr.invariant.end %5, 2, %3 : !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @discardable_use_tree() {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.mlir.constant(2 : i64) : i64
    %2 = llvm.alloca %0 x i8 {alignment = 8 : i64} : (i32) -> !llvm.ptr
    %3 = llvm.bitcast %2 : !llvm.ptr to !llvm.ptr
    %4 = llvm.bitcast %3 : !llvm.ptr to !llvm.ptr
    llvm.intr.lifetime.start %3 : !llvm.ptr
    llvm.intr.lifetime.start %4 : !llvm.ptr
    %5 = llvm.intr.invariant.start 2, %3 : !llvm.ptr
    llvm.intr.invariant.end %5, 2, %3 : !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "discardable_use_tree", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 2 : i64}> : () -> i64
    %2 = "llvm.alloca"(%0) <{alignment = 8 : i64, elem_type = i8}> : (i32) -> !llvm.ptr
    %3 = "llvm.bitcast"(%2) : (!llvm.ptr) -> !llvm.ptr
    %4 = "llvm.bitcast"(%3) : (!llvm.ptr) -> !llvm.ptr
    "llvm.intr.lifetime.start"(%3) : (!llvm.ptr) -> ()
    "llvm.intr.lifetime.start"(%4) : (!llvm.ptr) -> ()
    %5 = "llvm.intr.invariant.start"(%3) <{size = 2 : i64}> : (!llvm.ptr) -> !llvm.ptr
    "llvm.intr.invariant.end"(%5, %3) <{size = 2 : i64}> : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_23 {
            input: r#"// Varaidic function definition


llvm.func @vararg_function(%arg0: i32, ...) -> i32 {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.mlir.constant(1 : i32) : i32
  %2 = llvm.alloca %1 x !llvm.struct<"struct.va_list", (ptr)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
  llvm.intr.vastart %2 : !llvm.ptr
  %4 = llvm.alloca %0 x !llvm.ptr {alignment = 8 : i64} : (i32) -> !llvm.ptr
  llvm.intr.vacopy %2 to %4 : !llvm.ptr, !llvm.ptr
  %ret = llvm.va_arg %4 : (!llvm.ptr) -> i32
  llvm.intr.vaend %4 : !llvm.ptr
  llvm.intr.vaend %2 : !llvm.ptr
  llvm.return %ret : i32
}
"#,
            custom: r#"module {
  llvm.func @vararg_function(%arg0: i32, ...) -> i32 {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.mlir.constant(1 : i32) : i32
    %2 = llvm.alloca %1 x !llvm.struct<"struct.va_list", (ptr)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
    llvm.intr.vastart %2 : !llvm.ptr
    %3 = llvm.alloca %0 x !llvm.ptr {alignment = 8 : i64} : (i32) -> !llvm.ptr
    llvm.intr.vacopy %2 to %3 : !llvm.ptr, !llvm.ptr
    %4 = llvm.va_arg %3 : (!llvm.ptr) -> i32
    llvm.intr.vaend %3 : !llvm.ptr
    llvm.intr.vaend %2 : !llvm.ptr
    llvm.return %4 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, ...)>, linkage = #llvm.linkage<external>, sym_name = "vararg_function", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %2 = "llvm.alloca"(%1) <{alignment = 8 : i64, elem_type = !llvm.struct<"struct.va_list", (ptr)>}> : (i32) -> !llvm.ptr
    "llvm.intr.vastart"(%2) : (!llvm.ptr) -> ()
    %3 = "llvm.alloca"(%0) <{alignment = 8 : i64, elem_type = !llvm.ptr}> : (i32) -> !llvm.ptr
    "llvm.intr.vacopy"(%3, %2) : (!llvm.ptr, !llvm.ptr) -> ()
    %4 = "llvm.va_arg"(%3) : (!llvm.ptr) -> i32
    "llvm.intr.vaend"(%3) : (!llvm.ptr) -> ()
    "llvm.intr.vaend"(%2) : (!llvm.ptr) -> ()
    "llvm.return"(%4) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_24 {
            input: r#"omp.private {type = private} @_QFEi_private_i32 : i32
llvm.func @_QPprivate_alloc_with_switch() {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.mlir.constant(30 : i32) : i32
  %2 = llvm.mlir.constant(1 : i64) : i64
  %3 = llvm.alloca %2 x i32 {bindc_name = "n"} : (i64) -> !llvm.ptr
  %4 = llvm.alloca %2 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
  llvm.store %0, %3 : i32, !llvm.ptr
  %5 = llvm.load %3 : !llvm.ptr -> i32
  llvm.switch %5 : i32, ^bb1 [
    1: ^bb1,
    2: ^bb2
  ]
^bb1:  // 2 preds: ^bb0, ^bb0
  omp.simd private(@_QFEi_private_i32 %4 -> %arg0 : !llvm.ptr) {
    omp.loop_nest (%arg1) : i32 = (%0) to (%1) inclusive step (%0) {
      llvm.store %arg1, %arg0 : i32, !llvm.ptr
      omp.yield
    }
  }
  llvm.br ^bb2
^bb2:  // 2 preds: ^bb0, ^bb1
  llvm.return
}
"#,
            custom: r#"module {
  omp.private {type = private} @_QFEi_private_i32 : i32
  llvm.func @_QPprivate_alloc_with_switch() {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.mlir.constant(30 : i32) : i32
    %2 = llvm.mlir.constant(1 : i64) : i64
    %3 = llvm.alloca %2 x i32 {bindc_name = "n"} : (i64) -> !llvm.ptr
    %4 = llvm.alloca %2 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
    llvm.store %0, %3 : i32, !llvm.ptr
    %5 = llvm.load %3 : !llvm.ptr -> i32
    llvm.switch %5 : i32, ^bb1 [
      1: ^bb1,
      2: ^bb2
    ]
  ^bb1:  // 2 preds: ^bb0, ^bb0
    omp.simd private(@_QFEi_private_i32 %4 -> %arg0 : !llvm.ptr) {
      omp.loop_nest (%arg1) : i32 = (%0) to (%1) inclusive step (%0) {
        llvm.store %arg1, %arg0 : i32, !llvm.ptr
        omp.yield
      }
    }
    llvm.br ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFEi_private_i32", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QPprivate_alloc_with_switch", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 30 : i32}> : () -> i32
    %2 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %3 = "llvm.alloca"(%2) <{elem_type = i32}> {bindc_name = "n"} : (i64) -> !llvm.ptr
    %4 = "llvm.alloca"(%2) <{elem_type = i32}> {bindc_name = "i"} : (i64) -> !llvm.ptr
    "llvm.store"(%0, %3) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %5 = "llvm.load"(%3) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.switch"(%5)[^bb1, ^bb1, ^bb2] <{case_operand_segments = array<i32: 0, 0>, case_values = dense<[1, 2]> : vector<2xi32>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> ()
  ^bb1:  // 2 preds: ^bb0, ^bb0
    "omp.simd"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0>, private_syms = [@_QFEi_private_i32]}> ({
    ^bb0(%arg0: !llvm.ptr):
      "omp.loop_nest"(%0, %1, %0) <{loop_inclusive}> ({
      ^bb0(%arg1: i32):
        "llvm.store"(%arg1, %arg0) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.br"()[^bb2] : () -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb1
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_25 {
            input: r#"// tests a wsloop private + firstprivate + reduction to make sure block structure
// is handled properly.

omp.private {type = private} @_QFwsloop_privateEi_private_ref_i32 : i32

llvm.func @foo_free(!llvm.ptr)

omp.private {type = firstprivate} @_QFwsloop_privateEc_firstprivate_ref_c8 : !llvm.array<1 x i8> copy {
^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
  %0 = llvm.load %arg0 : !llvm.ptr -> !llvm.array<1 x i8>
  llvm.store %0, %arg1 : !llvm.array<1 x i8>, !llvm.ptr
  omp.yield(%arg1 : !llvm.ptr)
} dealloc {
^bb0(%arg0: !llvm.ptr):
  llvm.call @foo_free(%arg0) : (!llvm.ptr) -> ()
  omp.yield
}

omp.declare_reduction @max_f32 : f32 init {
^bb0(%arg0: f32):
  %0 = llvm.mlir.constant(-3.40282347E+38 : f32) : f32
  omp.yield(%0 : f32)
} combiner {
^bb0(%arg0: f32, %arg1: f32):
  %0 = llvm.intr.maxnum(%arg0, %arg1) {fastmathFlags = #llvm.fastmath<contract>} : (f32, f32) -> f32
  omp.yield(%0 : f32)
}

llvm.func @wsloop_private_(%arg0: !llvm.ptr {fir.bindc_name = "y"}) attributes {fir.internal_name = "_QPwsloop_private", frame_pointer = #llvm.framePointerKind<all>, target_cpu = "x86-64"} {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %1 = llvm.alloca %0 x f32 {bindc_name = "x"} : (i64) -> !llvm.ptr
  %3 = llvm.alloca %0 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
  %5 = llvm.alloca %0 x !llvm.array<1 x i8> {bindc_name = "c"} : (i64) -> !llvm.ptr
  %6 = llvm.mlir.constant(1 : i32) : i32
  %7 = llvm.mlir.constant(10 : i32) : i32
  %8 = llvm.mlir.constant(0 : i32) : i32
  omp.parallel {
    omp.wsloop private(@_QFwsloop_privateEc_firstprivate_ref_c8 %5 -> %arg1, @_QFwsloop_privateEi_private_ref_i32 %3 -> %arg2 : !llvm.ptr, !llvm.ptr) private_barrier reduction(@max_f32 %1 -> %arg3 : !llvm.ptr) {
      omp.loop_nest (%arg4) : i32 = (%8) to (%7) inclusive step (%6) {
        omp.yield
      }
    }
    omp.terminator
  }
  llvm.return
}



// First, check that all memory for privates and reductions is allocated.


// Second, check that first private was properly copied.

// Third, check that reduction init took place.

// Finally, check for the private dealloc region
"#,
            custom: r#"module {
  omp.private {type = private} @_QFwsloop_privateEi_private_ref_i32 : i32
  llvm.func @foo_free(!llvm.ptr)
  omp.private {type = firstprivate} @_QFwsloop_privateEc_firstprivate_ref_c8 : !llvm.array<1 x i8> copy {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = llvm.load %arg0 : !llvm.ptr -> !llvm.array<1 x i8>
    llvm.store %0, %arg1 : !llvm.array<1 x i8>, !llvm.ptr
    omp.yield(%arg1 : !llvm.ptr)
  } dealloc {
  ^bb0(%arg0: !llvm.ptr):
    llvm.call @foo_free(%arg0) : (!llvm.ptr) -> ()
    omp.yield
  }
  omp.declare_reduction @max_f32 : f32 init {
  ^bb0(%arg0: f32):
    %0 = llvm.mlir.constant(-3.40282347E+38 : f32) : f32
    omp.yield(%0 : f32)
  } combiner {
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = llvm.intr.maxnum(%arg0, %arg1) {fastmathFlags = #llvm.fastmath<contract>} : (f32, f32) -> f32
    omp.yield(%0 : f32)
  }
  llvm.func @wsloop_private_(%arg0: !llvm.ptr {fir.bindc_name = "y"}) attributes {fir.internal_name = "_QPwsloop_private", frame_pointer = #llvm.framePointerKind<all>, target_cpu = "x86-64"} {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x f32 {bindc_name = "x"} : (i64) -> !llvm.ptr
    %2 = llvm.alloca %0 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
    %3 = llvm.alloca %0 x !llvm.array<1 x i8> {bindc_name = "c"} : (i64) -> !llvm.ptr
    %4 = llvm.mlir.constant(1 : i32) : i32
    %5 = llvm.mlir.constant(10 : i32) : i32
    %6 = llvm.mlir.constant(0 : i32) : i32
    omp.parallel {
      omp.wsloop private(@_QFwsloop_privateEc_firstprivate_ref_c8 %3 -> %arg1, @_QFwsloop_privateEi_private_ref_i32 %2 -> %arg2 : !llvm.ptr, !llvm.ptr) private_barrier reduction(@max_f32 %1 -> %arg3 : !llvm.ptr) {
        omp.loop_nest (%arg4) : i32 = (%6) to (%5) inclusive step (%4) {
          omp.yield
        }
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFwsloop_privateEi_private_ref_i32", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "foo_free", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "_QFwsloop_privateEc_firstprivate_ref_c8", type = !llvm.array<1 x i8>}> ({
  }, {
  ^bb0(%arg9: !llvm.ptr, %arg10: !llvm.ptr):
    %9 = "llvm.load"(%arg9) <{ordering = 0 : i64}> : (!llvm.ptr) -> !llvm.array<1 x i8>
    "llvm.store"(%9, %arg10) <{ordering = 0 : i64}> : (!llvm.array<1 x i8>, !llvm.ptr) -> ()
    "omp.yield"(%arg10) : (!llvm.ptr) -> ()
  }, {
  ^bb0(%arg8: !llvm.ptr):
    "llvm.call"(%arg8) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo_free, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
    "omp.yield"() : () -> ()
  }) : () -> ()
  "omp.declare_reduction"() <{sym_name = "max_f32", type = f32}> ({
  }, {
  ^bb0(%arg7: f32):
    %8 = "llvm.mlir.constant"() <{value = -3.40282347E+38 : f32}> : () -> f32
    "omp.yield"(%8) : (f32) -> ()
  }, {
  ^bb0(%arg5: f32, %arg6: f32):
    %7 = "llvm.intr.maxnum"(%arg5, %arg6) <{fastmathFlags = #llvm.fastmath<contract>}> : (f32, f32) -> f32
    "omp.yield"(%7) : (f32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{fir.bindc_name = "y"}], frame_pointer = #llvm.framePointerKind<all>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "wsloop_private_", target_cpu = "x86-64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = f32}> {bindc_name = "x"} : (i64) -> !llvm.ptr
    %2 = "llvm.alloca"(%0) <{elem_type = i32}> {bindc_name = "i"} : (i64) -> !llvm.ptr
    %3 = "llvm.alloca"(%0) <{elem_type = !llvm.array<1 x i8>}> {bindc_name = "c"} : (i64) -> !llvm.ptr
    %4 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %5 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
    %6 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.wsloop"(%3, %2, %1) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 2, 1, 0>, private_needs_barrier, private_syms = [@_QFwsloop_privateEc_firstprivate_ref_c8, @_QFwsloop_privateEi_private_ref_i32], reduction_byref = array<i1: false>, reduction_syms = [@max_f32]}> ({
      ^bb0(%arg1: !llvm.ptr, %arg2: !llvm.ptr, %arg3: !llvm.ptr):
        "omp.loop_nest"(%6, %5, %4) <{loop_inclusive}> ({
        ^bb0(%arg4: i32):
          "omp.yield"() : () -> ()
        }) : (i32, i32, i32) -> ()
      }) : (!llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) {fir.internal_name = "_QPwsloop_private"} : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_26 {
            input: r#"// Ensure the global function definitions and global values are changed to the specified visibility,
// and only when they have default visibility.

llvm.comdat @llvm_comdat {
  llvm.comdat_selector @any any
}

llvm.func @func() {
  llvm.return
}

llvm.func @ifunc_resolver() -> !llvm.ptr {
  %0 = llvm.mlir.addressof @func : !llvm.ptr
  llvm.return %0 : !llvm.ptr
}

// Default visibility

llvm.func @func1() {
  llvm.return
}

llvm.mlir.global internal constant @global1(0 : i32) : i32

llvm.mlir.alias external @func1_alias {addr_space = 0 : i32} : !llvm.ptr {
  %0 = llvm.mlir.addressof @func1 : !llvm.ptr
  llvm.return %0 : !llvm.ptr
}

llvm.func @decl1()

llvm.mlir.global internal constant @comdat1(1 : i64) comdat(@llvm_comdat::@any) : i64

llvm.mlir.ifunc external @ifunc1: !llvm.func<void ()>, !llvm.ptr @ifunc_resolver

// Hidden visibility

llvm.func hidden @func2() {
  llvm.return
}

llvm.mlir.global internal hidden constant @global2(1 : i32) : i32

llvm.mlir.alias external hidden @func2_alias {addr_space = 0 : i32} : !llvm.ptr {
  %0 = llvm.mlir.addressof @func2 : !llvm.ptr
  llvm.return %0 : !llvm.ptr
}

llvm.func hidden @decl2()

llvm.mlir.global internal hidden constant @comdat2(1 : i64) comdat(@llvm_comdat::@any) : i64

llvm.mlir.ifunc external hidden @ifunc2: !llvm.func<void ()>, !llvm.ptr @ifunc_resolver

// Protected visibility

llvm.func protected @func3() {
  llvm.return
}

llvm.mlir.global internal protected constant @global3(2 : i32) : i32

llvm.mlir.alias external protected @func3_alias {addr_space = 0 : i32} : !llvm.ptr {
  %0 = llvm.mlir.addressof @func3 : !llvm.ptr
  llvm.return %0 : !llvm.ptr
}

llvm.func protected @decl3()

llvm.mlir.global internal protected constant @comdat3(1 : i64) comdat(@llvm_comdat::@any) : i64

llvm.mlir.ifunc external protected @ifunc3: !llvm.func<void ()>, !llvm.ptr @ifunc_resolver

// HIDDEN-LABEL:   llvm.comdat @llvm_comdat {
// HIDDEN:           llvm.comdat_selector @any any
// HIDDEN:         }

// HIDDEN-LABEL:   llvm.func hidden @func() {
// HIDDEN:           llvm.return
// HIDDEN:         }

// HIDDEN-LABEL:   llvm.func hidden @ifunc_resolver() -> !llvm.ptr {
// HIDDEN:           %[[MLIR_0:.*]] = llvm.mlir.addressof @func : !llvm.ptr
// HIDDEN:           llvm.return %[[MLIR_0]] : !llvm.ptr
// HIDDEN:         }

// HIDDEN-LABEL:   llvm.func hidden @func1() {
// HIDDEN:           llvm.return
// HIDDEN:         }
// HIDDEN:         llvm.mlir.global internal hidden constant @global1(0 : i32) {addr_space = 0 : i32} : i32

// HIDDEN-LABEL:   llvm.mlir.alias external hidden @func1_alias {addr_space = 0 : i32} : !llvm.ptr {
// HIDDEN:           %[[MLIR_0:.*]] = llvm.mlir.addressof @func1 : !llvm.ptr
// HIDDEN:           llvm.return %[[MLIR_0]] : !llvm.ptr
// HIDDEN:         }
// HIDDEN:         llvm.func hidden @decl1()
// HIDDEN:         llvm.mlir.global internal hidden constant @comdat1(1 : i64) comdat(@llvm_comdat::@any) {addr_space = 0 : i32} : i64
// HIDDEN:         llvm.mlir.ifunc external hidden @ifunc1 : !llvm.func<void ()>, !llvm.ptr @ifunc_resolver

// HIDDEN-LABEL:   llvm.func hidden @func2() {
// HIDDEN:           llvm.return
// HIDDEN:         }
// HIDDEN:         llvm.mlir.global internal hidden constant @global2(1 : i32) {addr_space = 0 : i32} : i32

// HIDDEN-LABEL:   llvm.mlir.alias external hidden @func2_alias {addr_space = 0 : i32} : !llvm.ptr {
// HIDDEN:           %[[MLIR_0:.*]] = llvm.mlir.addressof @func2 : !llvm.ptr
// HIDDEN:           llvm.return %[[MLIR_0]] : !llvm.ptr
// HIDDEN:         }
// HIDDEN:         llvm.func hidden @decl2()
// HIDDEN:         llvm.mlir.global internal hidden constant @comdat2(1 : i64) comdat(@llvm_comdat::@any) {addr_space = 0 : i32} : i64
// HIDDEN:         llvm.mlir.ifunc external hidden @ifunc2 : !llvm.func<void ()>, !llvm.ptr @ifunc_resolver

// HIDDEN-LABEL:   llvm.func protected @func3() {
// HIDDEN:           llvm.return
// HIDDEN:         }
// HIDDEN:         llvm.mlir.global internal protected constant @global3(2 : i32) {addr_space = 0 : i32} : i32

// HIDDEN-LABEL:   llvm.mlir.alias external protected @func3_alias {addr_space = 0 : i32} : !llvm.ptr {
// HIDDEN:           %[[MLIR_0:.*]] = llvm.mlir.addressof @func3 : !llvm.ptr
// HIDDEN:           llvm.return %[[MLIR_0]] : !llvm.ptr
// HIDDEN:         }
// HIDDEN:         llvm.func protected @decl3()
// HIDDEN:         llvm.mlir.global internal protected constant @comdat3(1 : i64) comdat(@llvm_comdat::@any) {addr_space = 0 : i32} : i64
// HIDDEN:         llvm.mlir.ifunc external protected @ifunc3 : !llvm.func<void ()>, !llvm.ptr @ifunc_resolver

// PROTECTED-LABEL:   llvm.comdat @llvm_comdat {
// PROTECTED:           llvm.comdat_selector @any any
// PROTECTED:         }

// PROTECTED-LABEL:   llvm.func protected @func() {
// PROTECTED:           llvm.return
// PROTECTED:         }

// PROTECTED-LABEL:   llvm.func protected @ifunc_resolver() -> !llvm.ptr {
// PROTECTED:           %[[MLIR_0:.*]] = llvm.mlir.addressof @func : !llvm.ptr
// PROTECTED:           llvm.return %[[MLIR_0]] : !llvm.ptr
// PROTECTED:         }

// PROTECTED-LABEL:   llvm.func protected @func1() {
// PROTECTED:           llvm.return
// PROTECTED:         }
// PROTECTED:         llvm.mlir.global internal protected constant @global1(0 : i32) {addr_space = 0 : i32} : i32

// PROTECTED-LABEL:   llvm.mlir.alias external protected @func1_alias {addr_space = 0 : i32} : !llvm.ptr {
// PROTECTED:           %[[MLIR_0:.*]] = llvm.mlir.addressof @func1 : !llvm.ptr
// PROTECTED:           llvm.return %[[MLIR_0]] : !llvm.ptr
// PROTECTED:         }
// PROTECTED:         llvm.func protected @decl1()
// PROTECTED:         llvm.mlir.global internal protected constant @comdat1(1 : i64) comdat(@llvm_comdat::@any) {addr_space = 0 : i32} : i64
// PROTECTED:         llvm.mlir.ifunc external protected @ifunc1 : !llvm.func<void ()>, !llvm.ptr @ifunc_resolver

// PROTECTED-LABEL:   llvm.func hidden @func2() {
// PROTECTED:           llvm.return
// PROTECTED:         }
// PROTECTED:         llvm.mlir.global internal hidden constant @global2(1 : i32) {addr_space = 0 : i32} : i32

// PROTECTED-LABEL:   llvm.mlir.alias external hidden @func2_alias {addr_space = 0 : i32} : !llvm.ptr {
// PROTECTED:           %[[MLIR_0:.*]] = llvm.mlir.addressof @func2 : !llvm.ptr
// PROTECTED:           llvm.return %[[MLIR_0]] : !llvm.ptr
// PROTECTED:         }
// PROTECTED:         llvm.func hidden @decl2()
// PROTECTED:         llvm.mlir.global internal hidden constant @comdat2(1 : i64) comdat(@llvm_comdat::@any) {addr_space = 0 : i32} : i64
// PROTECTED:         llvm.mlir.ifunc external hidden @ifunc2 : !llvm.func<void ()>, !llvm.ptr @ifunc_resolver

// PROTECTED-LABEL:   llvm.func protected @func3() {
// PROTECTED:           llvm.return
// PROTECTED:         }
// PROTECTED:         llvm.mlir.global internal protected constant @global3(2 : i32) {addr_space = 0 : i32} : i32

// PROTECTED-LABEL:   llvm.mlir.alias external protected @func3_alias {addr_space = 0 : i32} : !llvm.ptr {
// PROTECTED:           %[[MLIR_0:.*]] = llvm.mlir.addressof @func3 : !llvm.ptr
// PROTECTED:           llvm.return %[[MLIR_0]] : !llvm.ptr
// PROTECTED:         }
// PROTECTED:         llvm.func protected @decl3()
// PROTECTED:         llvm.mlir.global internal protected constant @comdat3(1 : i64) comdat(@llvm_comdat::@any) {addr_space = 0 : i32} : i64
// PROTECTED:         llvm.mlir.ifunc external protected @ifunc3 : !llvm.func<void ()>, !llvm.ptr @ifunc_resolver
"#,
            custom: r#"module {
  llvm.comdat @llvm_comdat {
    llvm.comdat_selector @any any
  }
  llvm.func @func() {
    llvm.return
  }
  llvm.func @ifunc_resolver() -> !llvm.ptr {
    %0 = llvm.mlir.addressof @func : !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
  llvm.func @func1() {
    llvm.return
  }
  llvm.mlir.global internal constant @global1(0 : i32) {addr_space = 0 : i32} : i32
  llvm.mlir.alias external @func1_alias {addr_space = 0 : i32} : !llvm.ptr {
    %0 = llvm.mlir.addressof @func1 : !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
  llvm.func @decl1()
  llvm.mlir.global internal constant @comdat1(1 : i64) comdat(@llvm_comdat::@any) {addr_space = 0 : i32} : i64
  llvm.mlir.ifunc external @ifunc1 : !llvm.func<void ()>, !llvm.ptr @ifunc_resolver
  llvm.func hidden @func2() {
    llvm.return
  }
  llvm.mlir.global internal hidden constant @global2(1 : i32) {addr_space = 0 : i32} : i32
  llvm.mlir.alias external hidden @func2_alias {addr_space = 0 : i32} : !llvm.ptr {
    %0 = llvm.mlir.addressof @func2 : !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
  llvm.func hidden @decl2()
  llvm.mlir.global internal hidden constant @comdat2(1 : i64) comdat(@llvm_comdat::@any) {addr_space = 0 : i32} : i64
  llvm.mlir.ifunc external hidden @ifunc2 : !llvm.func<void ()>, !llvm.ptr @ifunc_resolver
  llvm.func protected @func3() {
    llvm.return
  }
  llvm.mlir.global internal protected constant @global3(2 : i32) {addr_space = 0 : i32} : i32
  llvm.mlir.alias external protected @func3_alias {addr_space = 0 : i32} : !llvm.ptr {
    %0 = llvm.mlir.addressof @func3 : !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
  llvm.func protected @decl3()
  llvm.mlir.global internal protected constant @comdat3(1 : i64) comdat(@llvm_comdat::@any) {addr_space = 0 : i32} : i64
  llvm.mlir.ifunc external protected @ifunc3 : !llvm.func<void ()>, !llvm.ptr @ifunc_resolver
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.comdat"() <{sym_name = "llvm_comdat"}> ({
    "llvm.comdat_selector"() <{comdat = 0 : i64, sym_name = "any"}> : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "func", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr ()>, linkage = #llvm.linkage<external>, sym_name = "ifunc_resolver", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %3 = "llvm.mlir.addressof"() <{global_name = @func}> : () -> !llvm.ptr
    "llvm.return"(%3) : (!llvm.ptr) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "func1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, constant, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "global1", unnamed_addr = 0 : i64, value = 0 : i32, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.alias"() <{alias_type = !llvm.ptr, linkage = #llvm.linkage<external>, sym_name = "func1_alias", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %2 = "llvm.mlir.addressof"() <{global_name = @func1}> : () -> !llvm.ptr
    "llvm.return"(%2) : (!llvm.ptr) -> ()
  }) {addr_space = 0 : i32} : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "decl1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, comdat = @llvm_comdat::@any, constant, global_type = i64, linkage = #llvm.linkage<internal>, sym_name = "comdat1", unnamed_addr = 0 : i64, value = 1 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.ifunc"() <{address_space = 0 : i32, i_func_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, resolver = @ifunc_resolver, resolver_type = !llvm.ptr, sym_name = "ifunc1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "func2", unnamed_addr = 0 : i64, visibility_ = 1 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, constant, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "global2", unnamed_addr = 0 : i64, value = 1 : i32, visibility_ = 1 : i64}> ({
  }) : () -> ()
  "llvm.mlir.alias"() <{alias_type = !llvm.ptr, linkage = #llvm.linkage<external>, sym_name = "func2_alias", unnamed_addr = 0 : i64, visibility_ = 1 : i64}> ({
    %1 = "llvm.mlir.addressof"() <{global_name = @func2}> : () -> !llvm.ptr
    "llvm.return"(%1) : (!llvm.ptr) -> ()
  }) {addr_space = 0 : i32} : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "decl2", unnamed_addr = 0 : i64, visibility_ = 1 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, comdat = @llvm_comdat::@any, constant, global_type = i64, linkage = #llvm.linkage<internal>, sym_name = "comdat2", unnamed_addr = 0 : i64, value = 1 : i64, visibility_ = 1 : i64}> ({
  }) : () -> ()
  "llvm.mlir.ifunc"() <{address_space = 0 : i32, i_func_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, resolver = @ifunc_resolver, resolver_type = !llvm.ptr, sym_name = "ifunc2", unnamed_addr = 0 : i64, visibility_ = 1 : i64}> : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "func3", unnamed_addr = 0 : i64, visibility_ = 2 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, constant, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "global3", unnamed_addr = 0 : i64, value = 2 : i32, visibility_ = 2 : i64}> ({
  }) : () -> ()
  "llvm.mlir.alias"() <{alias_type = !llvm.ptr, linkage = #llvm.linkage<external>, sym_name = "func3_alias", unnamed_addr = 0 : i64, visibility_ = 2 : i64}> ({
    %0 = "llvm.mlir.addressof"() <{global_name = @func3}> : () -> !llvm.ptr
    "llvm.return"(%0) : (!llvm.ptr) -> ()
  }) {addr_space = 0 : i32} : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "decl3", unnamed_addr = 0 : i64, visibility_ = 2 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, comdat = @llvm_comdat::@any, constant, global_type = i64, linkage = #llvm.linkage<internal>, sym_name = "comdat3", unnamed_addr = 0 : i64, value = 1 : i64, visibility_ = 2 : i64}> ({
  }) : () -> ()
  "llvm.mlir.ifunc"() <{address_space = 0 : i32, i_func_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, resolver = @ifunc_resolver, resolver_type = !llvm.ptr, sym_name = "ifunc3", unnamed_addr = 0 : i64, visibility_ = 2 : i64}> : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_27 {
            input: r#"// Test that the `ctor` executes before `entry` and that `dtor` executes last.
module {
  llvm.func @printNewline()
  llvm.func @printI64(i64)
  llvm.mlir.global_ctors ctors = [@ctor], priorities = [0 : i32], data = [#llvm.zero]
  llvm.mlir.global_dtors dtors = [@dtor], priorities = [0 : i32], data = [#llvm.zero]
  llvm.func @ctor() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    llvm.call @printI64(%0) : (i64) -> ()
    llvm.call @printNewline() : () -> ()
    llvm.return
  }
  llvm.func @entry() {
    %0 = llvm.mlir.constant(2 : i64) : i64
    llvm.call @printI64(%0) : (i64) -> ()
    llvm.call @printNewline() : () -> ()
    llvm.return
  }
  llvm.func @dtor() {
    %0 = llvm.mlir.constant(3 : i64) : i64
    llvm.call @printI64(%0) : (i64) -> ()
    llvm.call @printNewline() : () -> ()
    llvm.return
  }
}
"#,
            custom: r#"module {
  llvm.func @printNewline()
  llvm.func @printI64(i64)
  llvm.mlir.global_ctors ctors = [@ctor], priorities = [0 : i32], data = [#llvm.zero]
  llvm.mlir.global_dtors dtors = [@dtor], priorities = [0 : i32], data = [#llvm.zero]
  llvm.func @ctor() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    llvm.call @printI64(%0) : (i64) -> ()
    llvm.call @printNewline() : () -> ()
    llvm.return
  }
  llvm.func @entry() {
    %0 = llvm.mlir.constant(2 : i64) : i64
    llvm.call @printI64(%0) : (i64) -> ()
    llvm.call @printNewline() : () -> ()
    llvm.return
  }
  llvm.func @dtor() {
    %0 = llvm.mlir.constant(3 : i64) : i64
    llvm.call @printI64(%0) : (i64) -> ()
    llvm.call @printNewline() : () -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "printNewline", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64)>, linkage = #llvm.linkage<external>, sym_name = "printI64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global_ctors"() <{ctors = [@ctor], data = [#llvm.zero], priorities = [0 : i32]}> : () -> ()
  "llvm.mlir.global_dtors"() <{data = [#llvm.zero], dtors = [@dtor], priorities = [0 : i32]}> : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "ctor", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %2 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    "llvm.call"(%2) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printI64, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "entry", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %1 = "llvm.mlir.constant"() <{value = 2 : i64}> : () -> i64
    "llvm.call"(%1) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printI64, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "dtor", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 3 : i64}> : () -> i64
    "llvm.call"(%0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printI64, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @printNewline, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_28 {
            input: r#"llvm.func @ignore_invariant_group() {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.alloca %0 x i32 {alignment = 4 : i64} : (i32) -> !llvm.ptr
  %2 = llvm.intr.launder.invariant.group %1 : !llvm.ptr
  %3 = llvm.intr.strip.invariant.group %2 : !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @ignore_invariant_group() {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x i32 {alignment = 4 : i64} : (i32) -> !llvm.ptr
    %2 = llvm.intr.launder.invariant.group %1 : !llvm.ptr
    %3 = llvm.intr.strip.invariant.group %2 : !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "ignore_invariant_group", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.alloca"(%0) <{alignment = 4 : i64, elem_type = i32}> : (i32) -> !llvm.ptr
    %2 = "llvm.intr.launder.invariant.group"(%1) : (!llvm.ptr) -> !llvm.ptr
    %3 = "llvm.intr.strip.invariant.group"(%2) : (!llvm.ptr) -> !llvm.ptr
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_29 {
            input: r#"llvm.func @metadata_as_value_dedup() -> i32 {
  %0 = llvm.mlir.metadata_as_value #llvm.md_node<#llvm.md_string<"sp">>
  %1 = llvm.mlir.metadata_as_value #llvm.md_node<#llvm.md_string<"sp">>
  %2 = llvm.call_intrinsic "llvm.read_register.i32"(%0) : (!llvm.metadata) -> i32
  %3 = llvm.call_intrinsic "llvm.read_register.i32"(%1) : (!llvm.metadata) -> i32
  %4 = llvm.add %2, %3 : i32
  llvm.return %4 : i32
}
"#,
            custom: r#"module {
  llvm.func @metadata_as_value_dedup() -> i32 {
    %0 = llvm.mlir.metadata_as_value #llvm.md_node<#llvm.md_string<"sp">>
    %1 = llvm.mlir.metadata_as_value #llvm.md_node<#llvm.md_string<"sp">>
    %2 = llvm.call_intrinsic "llvm.read_register.i32"(%0) : (!llvm.metadata) -> i32
    %3 = llvm.call_intrinsic "llvm.read_register.i32"(%1) : (!llvm.metadata) -> i32
    %4 = llvm.add %2, %3 : i32
    llvm.return %4 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "metadata_as_value_dedup", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.metadata_as_value"() <{metadata = #llvm.md_node<#llvm.md_string<"sp">>}> : () -> !llvm.metadata
    %1 = "llvm.mlir.metadata_as_value"() <{metadata = #llvm.md_node<#llvm.md_string<"sp">>}> : () -> !llvm.metadata
    %2 = "llvm.call_intrinsic"(%0) <{fastmathFlags = #llvm.fastmath<none>, intrin = "llvm.read_register.i32", op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.metadata) -> i32
    %3 = "llvm.call_intrinsic"(%1) <{fastmathFlags = #llvm.fastmath<none>, intrin = "llvm.read_register.i32", op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.metadata) -> i32
    %4 = "llvm.add"(%2, %3) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.return"(%4) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_30 {
            input: r#"llvm.func @unreachable_func(%a : i32) -> i32 {
  "llvm.intr.trap"() : () -> ()
  llvm.unreachable
}

llvm.func @caller(%x : i32) -> i32 {
  %z = llvm.call @unreachable_func(%x) : (i32) -> (i32)
  llvm.return %z : i32
}
"#,
            custom: r#"module {
  llvm.func @unreachable_func(%arg0: i32) -> i32 {
    llvm.intr.trap
    llvm.unreachable
  }
  llvm.func @caller(%arg0: i32) -> i32 {
    %0 = llvm.call @unreachable_func(%arg0) : (i32) -> i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32)>, linkage = #llvm.linkage<external>, sym_name = "unreachable_func", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: i32):
    "llvm.intr.trap"() : () -> ()
    "llvm.unreachable"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32)>, linkage = #llvm.linkage<external>, sym_name = "caller", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.call"(%arg0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @unreachable_func, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i32) -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_31 {
            input: r#"func.func @transfer_write_scalable(%arg0: memref<?xf32, strided<[?], offset: ?>>, %arg1: f32) {
  %0 = llvm.mlir.constant(0 : i32) : i32
  %c0 = arith.constant 0 : index
  %dim = memref.dim %arg0, %c0 : memref<?xf32, strided<[?], offset: ?>>
  %1 = llvm.intr.stepvector : vector<[16]xi32>
  %2 = arith.index_cast %dim : index to i32
  %3 = llvm.mlir.undef : vector<[16]xi32>
  %4 = llvm.insertelement %2, %3[%0 : i32] : vector<[16]xi32>
  %5 = llvm.shufflevector %4, %3 [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] : vector<[16]xi32>
  %6 = arith.cmpi slt, %1, %5 : vector<[16]xi32>
  %7 = llvm.mlir.undef : vector<[16]xf32>
  %8 = llvm.insertelement %arg1, %7[%0 : i32] : vector<[16]xf32>
  %9 = llvm.shufflevector %8, %7 [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] : vector<[16]xf32>
  vector.transfer_write %9, %arg0[%c0], %6 {in_bounds = [true]} : vector<[16]xf32>, memref<?xf32, strided<[?], offset: ?>>
  return
}
"#,
            custom: r#"module {
  func.func @transfer_write_scalable(%arg0: memref<?xf32, strided<[?], offset: ?>>, %arg1: f32) {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %c0 = arith.constant 0 : index
    %dim = memref.dim %arg0, %c0 : memref<?xf32, strided<[?], offset: ?>>
    %1 = llvm.intr.stepvector : vector<[16]xi32>
    %2 = arith.index_cast %dim : index to i32
    %3 = llvm.mlir.undef : vector<[16]xi32>
    %4 = llvm.insertelement %2, %3[%0 : i32] : vector<[16]xi32>
    %5 = llvm.shufflevector %4, %3 [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] : vector<[16]xi32> 
    %6 = arith.cmpi slt, %1, %5 : vector<[16]xi32>
    %7 = llvm.mlir.undef : vector<[16]xf32>
    %8 = llvm.insertelement %arg1, %7[%0 : i32] : vector<[16]xf32>
    %9 = llvm.shufflevector %8, %7 [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] : vector<[16]xf32> 
    vector.transfer_write %9, %arg0[%c0], %6 {in_bounds = [true]} : vector<[16]xf32>, memref<?xf32, strided<[?], offset: ?>>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32, strided<[?], offset: ?>>, f32) -> (), sym_name = "transfer_write_scalable"}> ({
  ^bb0(%arg0: memref<?xf32, strided<[?], offset: ?>>, %arg1: f32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "memref.dim"(%arg0, %1) : (memref<?xf32, strided<[?], offset: ?>>, index) -> index
    %3 = "llvm.intr.stepvector"() : () -> vector<[16]xi32>
    %4 = "arith.index_cast"(%2) : (index) -> i32
    %5 = "llvm.mlir.undef"() : () -> vector<[16]xi32>
    %6 = "llvm.insertelement"(%5, %4, %0) : (vector<[16]xi32>, i32, i32) -> vector<[16]xi32>
    %7 = "llvm.shufflevector"(%6, %5) <{mask = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> : (vector<[16]xi32>, vector<[16]xi32>) -> vector<[16]xi32>
    %8 = "arith.cmpi"(%3, %7) <{predicate = 2 : i64}> : (vector<[16]xi32>, vector<[16]xi32>) -> vector<[16]xi1>
    %9 = "llvm.mlir.undef"() : () -> vector<[16]xf32>
    %10 = "llvm.insertelement"(%9, %arg1, %0) : (vector<[16]xf32>, f32, i32) -> vector<[16]xf32>
    %11 = "llvm.shufflevector"(%10, %9) <{mask = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> : (vector<[16]xf32>, vector<[16]xf32>) -> vector<[16]xf32>
    "vector.transfer_write"(%11, %arg0, %1, %8) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 1>, permutation_map = #map}> : (vector<[16]xf32>, memref<?xf32, strided<[?], offset: ?>>, index, vector<[16]xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_32 {
            input: r#"llvm.func @nnegflag_func(%arg0: i32) {
  %0 = llvm.zext nneg %arg0 : i32 to i64
  %1 = llvm.uitofp nneg %arg0 : i32 to f32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nnegflag_func(%arg0: i32) {
    %0 = llvm.zext nneg %arg0 : i32 to i64
    %1 = llvm.uitofp nneg %arg0 : i32 to f32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "nnegflag_func", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.zext"(%arg0) <{nonNeg}> : (i32) -> i64
    %1 = "llvm.uitofp"(%arg0) <{nonNeg}> : (i32) -> f32
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_33 {
            input: r#"module {
  llvm.module_flags [
    #rocdl.buffer_oob_mode_flag<strict>
  ]
  llvm.func @oob_strict() {
    llvm.return
  }
}
"#,
            custom: r#"module {
  llvm.module_flags [#rocdl.buffer_oob_mode_flag<strict>]
  llvm.func @oob_strict() {
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.module_flags"() <{flags = [#rocdl.buffer_oob_mode_flag<strict>]}> : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "oob_strict", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_34 {
            input: r#"gpu.module @bar {
  llvm.func @kernel_a()
    attributes  { gpu.kernel } {
    llvm.return
  }
}


gpu.module @foo {
  llvm.func @fma(%arg0: f32, %arg1: f32) -> f32
    attributes { gpu.kernel } {
    %res = llvm.intr.fma (%arg0, %arg1, %arg1) : (f32, f32, f32) -> f32
    llvm.return %res : f32
  }
}
"#,
            custom: r#"module {
  gpu.module @bar {
    llvm.func @kernel_a() attributes {gpu.kernel} {
      llvm.return
    }
  }
  gpu.module @foo {
    llvm.func @fma(%arg0: f32, %arg1: f32) -> f32 attributes {gpu.kernel} {
      %0 = llvm.intr.fma(%arg0, %arg1, %arg1) : (f32, f32, f32) -> f32
      llvm.return %0 : f32
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "bar"}> ({
    "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "kernel_a", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
      "llvm.return"() : () -> ()
    }) {gpu.kernel} : () -> ()
  }) : () -> ()
  "gpu.module"() <{sym_name = "foo"}> ({
    "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "fma", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    ^bb0(%arg0: f32, %arg1: f32):
      %0 = "llvm.intr.fma"(%arg0, %arg1, %arg1) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32, f32) -> f32
      "llvm.return"(%0) : (f32) -> ()
    }) {gpu.kernel} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_35 {
            input: r#"// Tests LLVM named metadata translation with deeply nested metadata trees.


llvm.func @my_kernel() {
  llvm.return
}

llvm.named_metadata "foo.version" [
  #llvm.md_node<#llvm.md_const<1 : i32>,
                #llvm.md_const<0 : i32>,
                #llvm.md_const<0 : i32>>
]

llvm.named_metadata "foo.language_version" [
  #llvm.md_node<#llvm.md_string<"Bar">,
                #llvm.md_const<1 : i32>,
                #llvm.md_const<2 : i32>,
                #llvm.md_const<3 : i32>>
]

#buf0 = #llvm.md_node<
  #llvm.md_const<0 : i32>, #llvm.md_string<"foo.buffer">,
  #llvm.md_string<"foo.idx">, #llvm.md_const<0 : i32>,
  #llvm.md_const<1 : i32>, #llvm.md_string<"foo.read">,
  #llvm.md_string<"foo.address_space">, #llvm.md_const<1 : i32>,
  #llvm.md_string<"foo.size">, #llvm.md_const<4 : i32>,
  #llvm.md_string<"foo.align_size">, #llvm.md_const<4 : i32>>

llvm.named_metadata "foo.kernel" [
  #llvm.md_node<
    #llvm.md_func<@my_kernel>,
    #llvm.md_node<>,
    #llvm.md_node<#buf0>>
]
"#,
            custom: r#"module {
  llvm.func @my_kernel() {
    llvm.return
  }
  llvm.named_metadata "foo.version" [#llvm.md_node<#llvm.md_const<1 : i32>, #llvm.md_const<0 : i32>, #llvm.md_const<0 : i32>>]
  llvm.named_metadata "foo.language_version" [#llvm.md_node<#llvm.md_string<"Bar">, #llvm.md_const<1 : i32>, #llvm.md_const<2 : i32>, #llvm.md_const<3 : i32>>]
  llvm.named_metadata "foo.kernel" [#llvm.md_node<#llvm.md_func<@my_kernel>, #llvm.md_node<>, #llvm.md_node<#llvm.md_node<#llvm.md_const<0 : i32>, #llvm.md_string<"foo.buffer">, #llvm.md_string<"foo.idx">, #llvm.md_const<0 : i32>, #llvm.md_const<1 : i32>, #llvm.md_string<"foo.read">, #llvm.md_string<"foo.address_space">, #llvm.md_const<1 : i32>, #llvm.md_string<"foo.size">, #llvm.md_const<4 : i32>, #llvm.md_string<"foo.align_size">, #llvm.md_const<4 : i32>>>>]
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "my_kernel", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.named_metadata"() <{metadata_name = "foo.version", nodes = [#llvm.md_node<#llvm.md_const<1 : i32>, #llvm.md_const<0 : i32>, #llvm.md_const<0 : i32>>]}> : () -> ()
  "llvm.named_metadata"() <{metadata_name = "foo.language_version", nodes = [#llvm.md_node<#llvm.md_string<"Bar">, #llvm.md_const<1 : i32>, #llvm.md_const<2 : i32>, #llvm.md_const<3 : i32>>]}> : () -> ()
  "llvm.named_metadata"() <{metadata_name = "foo.kernel", nodes = [#llvm.md_node<#llvm.md_func<@my_kernel>, #llvm.md_node<>, #llvm.md_node<#llvm.md_node<#llvm.md_const<0 : i32>, #llvm.md_string<"foo.buffer">, #llvm.md_string<"foo.idx">, #llvm.md_const<0 : i32>, #llvm.md_const<1 : i32>, #llvm.md_string<"foo.read">, #llvm.md_string<"foo.address_space">, #llvm.md_const<1 : i32>, #llvm.md_string<"foo.size">, #llvm.md_const<4 : i32>, #llvm.md_string<"foo.align_size">, #llvm.md_const<4 : i32>>>>]}> : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_36 {
            input: r#"// %mlir_native_utils_lib_dir is incorrect on Windows

memref.global "private" @gv_i32 : memref<20xi32> =
    dense<[0, 1, 2, 3, 4, 5, 6, 7, 8, 9,
           10, 11, 12, 13, 14, 15, 16, 17, 18, 19]>

func.func @entry() -> i32 {
  %c0 = arith.constant 0 : index
  %c10 = arith.constant 10 : index
  %mem_i32 = memref.get_global @gv_i32 : memref<20xi32>
  // When the vectors are defined as dense constant vector,
  // the vp intrinsic will be optimized/eliminated on some backend (e.g. X86).
  // So this test case loads the vector from a memref to test the vp intrinsic
  // backend support.
  %vec1 = vector.load %mem_i32[%c0] : memref<20xi32>, vector<8xi32>
  %vec2 = vector.load %mem_i32[%c10] : memref<20xi32>, vector<8xi32>
  %mask = arith.constant dense<[1, 0, 1, 0, 1, 0, 1, 0]> : vector<8xi1>
  %evl = arith.constant 4 : i32

  %res = "llvm.intr.vp.add" (%vec1, %vec2, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  vector.print %res : vector<8xi32>

  %ret = arith.constant 0 : i32
  return %ret : i32
}
"#,
            custom: r#"module {
  memref.global "private" @gv_i32 : memref<20xi32> = dense<[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19]>
  func.func @entry() -> i32 {
    %c0 = arith.constant 0 : index
    %c10 = arith.constant 10 : index
    %0 = memref.get_global @gv_i32 : memref<20xi32>
    %1 = vector.load %0[%c0] : memref<20xi32>, vector<8xi32>
    %2 = vector.load %0[%c10] : memref<20xi32>, vector<8xi32>
    %cst = arith.constant dense<[true, false, true, false, true, false, true, false]> : vector<8xi1>
    %c4_i32 = arith.constant 4 : i32
    %3 = "llvm.intr.vp.add"(%1, %2, %cst, %c4_i32) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    vector.print %3 : vector<8xi32>
    %c0_i32 = arith.constant 0 : i32
    return %c0_i32 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "memref.global"() <{initial_value = dense<[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19]> : tensor<20xi32>, sym_name = "gv_i32", sym_visibility = "private", type = memref<20xi32>}> : () -> ()
  "func.func"() <{function_type = () -> i32, sym_name = "entry"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 10 : index}> : () -> index
    %2 = "memref.get_global"() <{name = @gv_i32}> : () -> memref<20xi32>
    %3 = "vector.load"(%2, %0) : (memref<20xi32>, index) -> vector<8xi32>
    %4 = "vector.load"(%2, %1) : (memref<20xi32>, index) -> vector<8xi32>
    %5 = "arith.constant"() <{value = dense<[true, false, true, false, true, false, true, false]> : vector<8xi1>}> : () -> vector<8xi1>
    %6 = "arith.constant"() <{value = 4 : i32}> : () -> i32
    %7 = "llvm.intr.vp.add"(%3, %4, %5, %6) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    "vector.print"(%7) <{punctuation = #vector.punctuation<newline>}> : (vector<8xi32>) -> ()
    %8 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "func.return"(%8) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_37 {
            input: r#"func.func @entry() {
  %f0 = arith.constant 0.0: f64
  %f1 = arith.constant 1.0: f64
  %f2 = arith.constant 2.0: f64
  %f3 = arith.constant 3.0: f64
  %f4 = arith.constant 4.0: f64
  %f5 = arith.constant 5.0: f64
  %f6 = arith.constant 6.0: f64
  %f7 = arith.constant 7.0: f64

  // Construct test vectors.
  %0 = vector.broadcast %f0 : f64 to vector<4xf64>
  %1 = vector.insert %f1, %0[1] : f64 into vector<4xf64>
  %2 = vector.insert %f2, %1[2] : f64 into vector<4xf64>
  %a = vector.insert %f3, %2[3] : f64 into vector<4xf64>
  %3 = vector.broadcast %f4 : f64 to vector<4xf64>
  %4 = vector.insert %f5, %3[1] : f64 into vector<4xf64>
  %5 = vector.insert %f6, %4[2] : f64 into vector<4xf64>
  %b = vector.insert %f7, %5[3] : f64 into vector<4xf64>

  vector.print %a : vector<4xf64>
  vector.print %b : vector<4xf64>
  //
  // test vectors:
  //

  // Performs matrix x matrix, interpreting the vectors as
  // flattened row-major 2-D matrices.
  //
  // ( 0, 1 )     (4, 5)     (  6,  7 )
  //           x          =
  // ( 2, 3 )     (6, 7)     ( 26, 31 )
  //
  %c = llvm.intr.matrix.multiply %a, %b
      { lhs_rows = 2: i32, lhs_columns = 2: i32 , rhs_columns = 2: i32 }
      : (vector<4xf64>, vector<4xf64>) -> vector<4xf64>

  vector.print %c : vector<4xf64>
  //
  // matrix x matrix:
  //

  return
}
"#,
            custom: r#"module {
  func.func @entry() {
    %cst = arith.constant 0.000000e+00 : f64
    %cst_0 = arith.constant 1.000000e+00 : f64
    %cst_1 = arith.constant 2.000000e+00 : f64
    %cst_2 = arith.constant 3.000000e+00 : f64
    %cst_3 = arith.constant 4.000000e+00 : f64
    %cst_4 = arith.constant 5.000000e+00 : f64
    %cst_5 = arith.constant 6.000000e+00 : f64
    %cst_6 = arith.constant 7.000000e+00 : f64
    %0 = vector.broadcast %cst : f64 to vector<4xf64>
    %1 = vector.insert %cst_0, %0 [1] : f64 into vector<4xf64>
    %2 = vector.insert %cst_1, %1 [2] : f64 into vector<4xf64>
    %3 = vector.insert %cst_2, %2 [3] : f64 into vector<4xf64>
    %4 = vector.broadcast %cst_3 : f64 to vector<4xf64>
    %5 = vector.insert %cst_4, %4 [1] : f64 into vector<4xf64>
    %6 = vector.insert %cst_5, %5 [2] : f64 into vector<4xf64>
    %7 = vector.insert %cst_6, %6 [3] : f64 into vector<4xf64>
    vector.print %3 : vector<4xf64>
    vector.print %7 : vector<4xf64>
    %8 = llvm.intr.matrix.multiply %3, %7 {lhs_columns = 2 : i32, lhs_rows = 2 : i32, rhs_columns = 2 : i32} : (vector<4xf64>, vector<4xf64>) -> vector<4xf64>
    vector.print %8 : vector<4xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "entry"}> ({
    %0 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %1 = "arith.constant"() <{value = 1.000000e+00 : f64}> : () -> f64
    %2 = "arith.constant"() <{value = 2.000000e+00 : f64}> : () -> f64
    %3 = "arith.constant"() <{value = 3.000000e+00 : f64}> : () -> f64
    %4 = "arith.constant"() <{value = 4.000000e+00 : f64}> : () -> f64
    %5 = "arith.constant"() <{value = 5.000000e+00 : f64}> : () -> f64
    %6 = "arith.constant"() <{value = 6.000000e+00 : f64}> : () -> f64
    %7 = "arith.constant"() <{value = 7.000000e+00 : f64}> : () -> f64
    %8 = "vector.broadcast"(%0) : (f64) -> vector<4xf64>
    %9 = "vector.insert"(%1, %8) <{static_position = array<i64: 1>}> : (f64, vector<4xf64>) -> vector<4xf64>
    %10 = "vector.insert"(%2, %9) <{static_position = array<i64: 2>}> : (f64, vector<4xf64>) -> vector<4xf64>
    %11 = "vector.insert"(%3, %10) <{static_position = array<i64: 3>}> : (f64, vector<4xf64>) -> vector<4xf64>
    %12 = "vector.broadcast"(%4) : (f64) -> vector<4xf64>
    %13 = "vector.insert"(%5, %12) <{static_position = array<i64: 1>}> : (f64, vector<4xf64>) -> vector<4xf64>
    %14 = "vector.insert"(%6, %13) <{static_position = array<i64: 2>}> : (f64, vector<4xf64>) -> vector<4xf64>
    %15 = "vector.insert"(%7, %14) <{static_position = array<i64: 3>}> : (f64, vector<4xf64>) -> vector<4xf64>
    "vector.print"(%11) <{punctuation = #vector.punctuation<newline>}> : (vector<4xf64>) -> ()
    "vector.print"(%15) <{punctuation = #vector.punctuation<newline>}> : (vector<4xf64>) -> ()
    %16 = "llvm.intr.matrix.multiply"(%11, %15) <{lhs_columns = 2 : i32, lhs_rows = 2 : i32, rhs_columns = 2 : i32}> : (vector<4xf64>, vector<4xf64>) -> vector<4xf64>
    "vector.print"(%16) <{punctuation = #vector.punctuation<newline>}> : (vector<4xf64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_38 {
            input: r#"func.func @entry() {
  %f0 = arith.constant 0.0: f64
  %f1 = arith.constant 1.0: f64
  %f2 = arith.constant 2.0: f64
  %f3 = arith.constant 3.0: f64
  %f4 = arith.constant 4.0: f64
  %f5 = arith.constant 5.0: f64
  %f6 = arith.constant 6.0: f64
  %f7 = arith.constant 7.0: f64

  // Construct test vectors.
  %0 = vector.broadcast %f0 : f64 to vector<4xf64>
  %1 = vector.insert %f1, %0[1] : f64 into vector<4xf64>
  %2 = vector.insert %f2, %1[2] : f64 into vector<4xf64>
  %a = vector.insert %f3, %2[3] : f64 into vector<4xf64>
  %3 = vector.broadcast %f4 : f64 to vector<4xf64>
  %4 = vector.insert %f5, %3[1] : f64 into vector<4xf64>
  %5 = vector.insert %f6, %4[2] : f64 into vector<4xf64>
  %b = vector.insert %f7, %5[3] : f64 into vector<4xf64>
  %6 = vector.broadcast %f0 : f64 to vector<6xf64>
  %7 = vector.insert %f1, %6[1] : f64 into vector<6xf64>
  %8 = vector.insert %f2, %7[2] : f64 into vector<6xf64>
  %9 = vector.insert %f3, %8[3] : f64 into vector<6xf64>
  %10 = vector.insert %f4, %9[4] : f64 into vector<6xf64>
  %c = vector.insert %f5, %10[5] : f64 into vector<6xf64>

  vector.print %a : vector<4xf64>
  vector.print %b : vector<4xf64>
  vector.print %c : vector<6xf64>
  //
  // Test vectors:
  //

  // Performs matrix transpositions interpreting the vectors as
  // flattened row-major 2-D matrices.
  //
  // ( 0, 1 )       ( 0, 2 )
  // ( 2, 3 )    -> ( 1, 3 )
  //
  // ( 4, 5 )       ( 4, 6 )
  // ( 6, 7 )    -> ( 5, 7 )
  //
  // ( 0, 1, 2 )    ( 0, 3 )
  // ( 3, 4, 5 ) -> ( 1, 4 )
  //                ( 2, 5 )
  //
  // ( 0, 1 )        ( 0, 2, 4 )
  // ( 2, 3 )    ->  ( 1, 3, 5 )
  // ( 4, 5 )
  //
  %d = llvm.intr.matrix.transpose %a { rows = 2: i32, columns = 2: i32 } : vector<4xf64> into vector<4xf64>
  %e = llvm.intr.matrix.transpose %b { rows = 2: i32, columns = 2: i32 } : vector<4xf64> into vector<4xf64>
  %f = llvm.intr.matrix.transpose %c { rows = 2: i32, columns = 3: i32 } : vector<6xf64> into vector<6xf64>
  %g = llvm.intr.matrix.transpose %c { rows = 3: i32, columns = 2: i32 } : vector<6xf64> into vector<6xf64>

  vector.print %d : vector<4xf64>
  vector.print %e : vector<4xf64>
  vector.print %f : vector<6xf64>
  vector.print %g : vector<6xf64>
  //
  // Transposed results:
  //

  return
}
"#,
            custom: r#"module {
  func.func @entry() {
    %cst = arith.constant 0.000000e+00 : f64
    %cst_0 = arith.constant 1.000000e+00 : f64
    %cst_1 = arith.constant 2.000000e+00 : f64
    %cst_2 = arith.constant 3.000000e+00 : f64
    %cst_3 = arith.constant 4.000000e+00 : f64
    %cst_4 = arith.constant 5.000000e+00 : f64
    %cst_5 = arith.constant 6.000000e+00 : f64
    %cst_6 = arith.constant 7.000000e+00 : f64
    %0 = vector.broadcast %cst : f64 to vector<4xf64>
    %1 = vector.insert %cst_0, %0 [1] : f64 into vector<4xf64>
    %2 = vector.insert %cst_1, %1 [2] : f64 into vector<4xf64>
    %3 = vector.insert %cst_2, %2 [3] : f64 into vector<4xf64>
    %4 = vector.broadcast %cst_3 : f64 to vector<4xf64>
    %5 = vector.insert %cst_4, %4 [1] : f64 into vector<4xf64>
    %6 = vector.insert %cst_5, %5 [2] : f64 into vector<4xf64>
    %7 = vector.insert %cst_6, %6 [3] : f64 into vector<4xf64>
    %8 = vector.broadcast %cst : f64 to vector<6xf64>
    %9 = vector.insert %cst_0, %8 [1] : f64 into vector<6xf64>
    %10 = vector.insert %cst_1, %9 [2] : f64 into vector<6xf64>
    %11 = vector.insert %cst_2, %10 [3] : f64 into vector<6xf64>
    %12 = vector.insert %cst_3, %11 [4] : f64 into vector<6xf64>
    %13 = vector.insert %cst_4, %12 [5] : f64 into vector<6xf64>
    vector.print %3 : vector<4xf64>
    vector.print %7 : vector<4xf64>
    vector.print %13 : vector<6xf64>
    %14 = llvm.intr.matrix.transpose %3 {columns = 2 : i32, rows = 2 : i32} : vector<4xf64> into vector<4xf64>
    %15 = llvm.intr.matrix.transpose %7 {columns = 2 : i32, rows = 2 : i32} : vector<4xf64> into vector<4xf64>
    %16 = llvm.intr.matrix.transpose %13 {columns = 3 : i32, rows = 2 : i32} : vector<6xf64> into vector<6xf64>
    %17 = llvm.intr.matrix.transpose %13 {columns = 2 : i32, rows = 3 : i32} : vector<6xf64> into vector<6xf64>
    vector.print %14 : vector<4xf64>
    vector.print %15 : vector<4xf64>
    vector.print %16 : vector<6xf64>
    vector.print %17 : vector<6xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "entry"}> ({
    %0 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %1 = "arith.constant"() <{value = 1.000000e+00 : f64}> : () -> f64
    %2 = "arith.constant"() <{value = 2.000000e+00 : f64}> : () -> f64
    %3 = "arith.constant"() <{value = 3.000000e+00 : f64}> : () -> f64
    %4 = "arith.constant"() <{value = 4.000000e+00 : f64}> : () -> f64
    %5 = "arith.constant"() <{value = 5.000000e+00 : f64}> : () -> f64
    %6 = "arith.constant"() <{value = 6.000000e+00 : f64}> : () -> f64
    %7 = "arith.constant"() <{value = 7.000000e+00 : f64}> : () -> f64
    %8 = "vector.broadcast"(%0) : (f64) -> vector<4xf64>
    %9 = "vector.insert"(%1, %8) <{static_position = array<i64: 1>}> : (f64, vector<4xf64>) -> vector<4xf64>
    %10 = "vector.insert"(%2, %9) <{static_position = array<i64: 2>}> : (f64, vector<4xf64>) -> vector<4xf64>
    %11 = "vector.insert"(%3, %10) <{static_position = array<i64: 3>}> : (f64, vector<4xf64>) -> vector<4xf64>
    %12 = "vector.broadcast"(%4) : (f64) -> vector<4xf64>
    %13 = "vector.insert"(%5, %12) <{static_position = array<i64: 1>}> : (f64, vector<4xf64>) -> vector<4xf64>
    %14 = "vector.insert"(%6, %13) <{static_position = array<i64: 2>}> : (f64, vector<4xf64>) -> vector<4xf64>
    %15 = "vector.insert"(%7, %14) <{static_position = array<i64: 3>}> : (f64, vector<4xf64>) -> vector<4xf64>
    %16 = "vector.broadcast"(%0) : (f64) -> vector<6xf64>
    %17 = "vector.insert"(%1, %16) <{static_position = array<i64: 1>}> : (f64, vector<6xf64>) -> vector<6xf64>
    %18 = "vector.insert"(%2, %17) <{static_position = array<i64: 2>}> : (f64, vector<6xf64>) -> vector<6xf64>
    %19 = "vector.insert"(%3, %18) <{static_position = array<i64: 3>}> : (f64, vector<6xf64>) -> vector<6xf64>
    %20 = "vector.insert"(%4, %19) <{static_position = array<i64: 4>}> : (f64, vector<6xf64>) -> vector<6xf64>
    %21 = "vector.insert"(%5, %20) <{static_position = array<i64: 5>}> : (f64, vector<6xf64>) -> vector<6xf64>
    "vector.print"(%11) <{punctuation = #vector.punctuation<newline>}> : (vector<4xf64>) -> ()
    "vector.print"(%15) <{punctuation = #vector.punctuation<newline>}> : (vector<4xf64>) -> ()
    "vector.print"(%21) <{punctuation = #vector.punctuation<newline>}> : (vector<6xf64>) -> ()
    %22 = "llvm.intr.matrix.transpose"(%11) <{columns = 2 : i32, rows = 2 : i32}> : (vector<4xf64>) -> vector<4xf64>
    %23 = "llvm.intr.matrix.transpose"(%15) <{columns = 2 : i32, rows = 2 : i32}> : (vector<4xf64>) -> vector<4xf64>
    %24 = "llvm.intr.matrix.transpose"(%21) <{columns = 3 : i32, rows = 2 : i32}> : (vector<6xf64>) -> vector<6xf64>
    %25 = "llvm.intr.matrix.transpose"(%21) <{columns = 2 : i32, rows = 3 : i32}> : (vector<6xf64>) -> vector<6xf64>
    "vector.print"(%22) <{punctuation = #vector.punctuation<newline>}> : (vector<4xf64>) -> ()
    "vector.print"(%23) <{punctuation = #vector.punctuation<newline>}> : (vector<4xf64>) -> ()
    "vector.print"(%24) <{punctuation = #vector.punctuation<newline>}> : (vector<6xf64>) -> ()
    "vector.print"(%25) <{punctuation = #vector.punctuation<newline>}> : (vector<6xf64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_39 {
            input: r#"llvm.func @vector_predication_intrinsics(%A: vector<8xi32>, %B: vector<8xi32>,
                                         %C: vector<8xf32>, %D: vector<8xf32>,
                                         %E: vector<8xi64>, %F: vector<8xf64>,
                                         %G: vector<8 x !llvm.ptr>,
                                         %i: i32, %f: f32,
                                         %iptr : !llvm.ptr,
                                         %fptr : !llvm.ptr,
                                         %mask: vector<8xi1>, %evl: i32) {
  "llvm.intr.vp.add" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.sub" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.mul" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.sdiv" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.udiv" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.srem" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.urem" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.ashr" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.lshr" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.shl" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.or" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.and" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.xor" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.smax" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.smin" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.umax" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.umin" (%A, %B, %mask, %evl) :
         (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>

  "llvm.intr.vp.fadd" (%C, %D, %mask, %evl) :
         (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
  "llvm.intr.vp.fsub" (%C, %D, %mask, %evl) :
         (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
  "llvm.intr.vp.fmul" (%C, %D, %mask, %evl) :
         (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
  "llvm.intr.vp.fdiv" (%C, %D, %mask, %evl) :
         (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
  "llvm.intr.vp.frem" (%C, %D, %mask, %evl) :
         (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
  "llvm.intr.vp.fneg" (%C, %mask, %evl) :
         (vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
  "llvm.intr.vp.fma" (%C, %D, %D, %mask, %evl) :
         (vector<8xf32>, vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
  "llvm.intr.vp.fmuladd" (%C, %D, %D, %mask, %evl) :
         (vector<8xf32>, vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>

  "llvm.intr.vp.reduce.add" (%i, %A, %mask, %evl) :
         (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
  "llvm.intr.vp.reduce.mul" (%i, %A, %mask, %evl) :
         (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
  "llvm.intr.vp.reduce.and" (%i, %A, %mask, %evl) :
         (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
  "llvm.intr.vp.reduce.or" (%i, %A, %mask, %evl) :
         (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
  "llvm.intr.vp.reduce.xor" (%i, %A, %mask, %evl) :
         (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
  "llvm.intr.vp.reduce.smax" (%i, %A, %mask, %evl) :
         (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
  "llvm.intr.vp.reduce.smin" (%i, %A, %mask, %evl) :
         (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
  "llvm.intr.vp.reduce.umax" (%i, %A, %mask, %evl) :
         (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
  "llvm.intr.vp.reduce.umin" (%i, %A, %mask, %evl) :
         (i32, vector<8xi32>, vector<8xi1>, i32) -> i32

  "llvm.intr.vp.reduce.fadd" (%f, %C, %mask, %evl) :
         (f32, vector<8xf32>, vector<8xi1>, i32) -> f32
  "llvm.intr.vp.reduce.fmul" (%f, %C, %mask, %evl) :
         (f32, vector<8xf32>, vector<8xi1>, i32) -> f32
  "llvm.intr.vp.reduce.fmax" (%f, %C, %mask, %evl) :
         (f32, vector<8xf32>, vector<8xi1>, i32) -> f32
  "llvm.intr.vp.reduce.fmin" (%f, %C, %mask, %evl) :
         (f32, vector<8xf32>, vector<8xi1>, i32) -> f32

  "llvm.intr.vp.select" (%mask, %A, %B, %evl) :
         (vector<8xi1>, vector<8xi32>, vector<8xi32>, i32) -> vector<8xi32>
  "llvm.intr.vp.merge" (%mask, %A, %B, %evl) :
         (vector<8xi1>, vector<8xi32>, vector<8xi32>, i32) -> vector<8xi32>

  "llvm.intr.vp.store" (%A, %iptr, %mask, %evl) :
         (vector<8xi32>, !llvm.ptr, vector<8xi1>, i32) -> ()
  "llvm.intr.vp.load" (%iptr, %mask, %evl) :
         (!llvm.ptr, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.experimental.vp.strided.store" (%A, %iptr, %i, %mask, %evl) :
         (vector<8xi32>, !llvm.ptr, i32, vector<8xi1>, i32) -> ()
  "llvm.intr.experimental.vp.strided.load" (%iptr, %i, %mask, %evl) :
         (!llvm.ptr, i32, vector<8xi1>, i32) -> vector<8xi32>

  "llvm.intr.vp.trunc" (%E, %mask, %evl) :
         (vector<8xi64>, vector<8xi1>, i32) -> vector<8xi32>
  "llvm.intr.vp.zext" (%A, %mask, %evl) :
         (vector<8xi32>, vector<8xi1>, i32) -> vector<8xi64>
  "llvm.intr.vp.sext" (%A, %mask, %evl) :
         (vector<8xi32>, vector<8xi1>, i32) -> vector<8xi64>

  "llvm.intr.vp.fptrunc" (%F, %mask, %evl) :
         (vector<8xf64>, vector<8xi1>, i32) -> vector<8xf32>
  "llvm.intr.vp.fpext" (%C, %mask, %evl) :
         (vector<8xf32>, vector<8xi1>, i32) -> vector<8xf64>

  "llvm.intr.vp.fptoui" (%F, %mask, %evl) :
         (vector<8xf64>, vector<8xi1>, i32) -> vector<8xi64>
  "llvm.intr.vp.fptosi" (%F, %mask, %evl) :
         (vector<8xf64>, vector<8xi1>, i32) -> vector<8xi64>

  "llvm.intr.vp.ptrtoint" (%G, %mask, %evl) :
         (vector<8 x !llvm.ptr>, vector<8xi1>, i32) -> vector<8xi64>
  "llvm.intr.vp.inttoptr" (%E, %mask, %evl) :
         (vector<8xi64>, vector<8xi1>, i32) -> vector<8 x !llvm.ptr>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @vector_predication_intrinsics(%arg0: vector<8xi32>, %arg1: vector<8xi32>, %arg2: vector<8xf32>, %arg3: vector<8xf32>, %arg4: vector<8xi64>, %arg5: vector<8xf64>, %arg6: vector<8x!llvm.ptr>, %arg7: i32, %arg8: f32, %arg9: !llvm.ptr, %arg10: !llvm.ptr, %arg11: vector<8xi1>, %arg12: i32) {
    %0 = "llvm.intr.vp.add"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %1 = "llvm.intr.vp.sub"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %2 = "llvm.intr.vp.mul"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %3 = "llvm.intr.vp.sdiv"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %4 = "llvm.intr.vp.udiv"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %5 = "llvm.intr.vp.srem"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %6 = "llvm.intr.vp.urem"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %7 = "llvm.intr.vp.ashr"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %8 = "llvm.intr.vp.lshr"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %9 = "llvm.intr.vp.shl"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %10 = "llvm.intr.vp.or"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %11 = "llvm.intr.vp.and"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %12 = "llvm.intr.vp.xor"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %13 = "llvm.intr.vp.smax"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %14 = "llvm.intr.vp.smin"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %15 = "llvm.intr.vp.umax"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %16 = "llvm.intr.vp.umin"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %17 = "llvm.intr.vp.fadd"(%arg2, %arg3, %arg11, %arg12) : (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %18 = "llvm.intr.vp.fsub"(%arg2, %arg3, %arg11, %arg12) : (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %19 = "llvm.intr.vp.fmul"(%arg2, %arg3, %arg11, %arg12) : (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %20 = "llvm.intr.vp.fdiv"(%arg2, %arg3, %arg11, %arg12) : (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %21 = "llvm.intr.vp.frem"(%arg2, %arg3, %arg11, %arg12) : (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %22 = "llvm.intr.vp.fneg"(%arg2, %arg11, %arg12) : (vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %23 = "llvm.intr.vp.fma"(%arg2, %arg3, %arg3, %arg11, %arg12) : (vector<8xf32>, vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %24 = "llvm.intr.vp.fmuladd"(%arg2, %arg3, %arg3, %arg11, %arg12) : (vector<8xf32>, vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %25 = "llvm.intr.vp.reduce.add"(%arg7, %arg0, %arg11, %arg12) : (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
    %26 = "llvm.intr.vp.reduce.mul"(%arg7, %arg0, %arg11, %arg12) : (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
    %27 = "llvm.intr.vp.reduce.and"(%arg7, %arg0, %arg11, %arg12) : (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
    %28 = "llvm.intr.vp.reduce.or"(%arg7, %arg0, %arg11, %arg12) : (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
    %29 = "llvm.intr.vp.reduce.xor"(%arg7, %arg0, %arg11, %arg12) : (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
    %30 = "llvm.intr.vp.reduce.smax"(%arg7, %arg0, %arg11, %arg12) : (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
    %31 = "llvm.intr.vp.reduce.smin"(%arg7, %arg0, %arg11, %arg12) : (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
    %32 = "llvm.intr.vp.reduce.umax"(%arg7, %arg0, %arg11, %arg12) : (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
    %33 = "llvm.intr.vp.reduce.umin"(%arg7, %arg0, %arg11, %arg12) : (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
    %34 = "llvm.intr.vp.reduce.fadd"(%arg8, %arg2, %arg11, %arg12) : (f32, vector<8xf32>, vector<8xi1>, i32) -> f32
    %35 = "llvm.intr.vp.reduce.fmul"(%arg8, %arg2, %arg11, %arg12) : (f32, vector<8xf32>, vector<8xi1>, i32) -> f32
    %36 = "llvm.intr.vp.reduce.fmax"(%arg8, %arg2, %arg11, %arg12) : (f32, vector<8xf32>, vector<8xi1>, i32) -> f32
    %37 = "llvm.intr.vp.reduce.fmin"(%arg8, %arg2, %arg11, %arg12) : (f32, vector<8xf32>, vector<8xi1>, i32) -> f32
    %38 = "llvm.intr.vp.select"(%arg11, %arg0, %arg1, %arg12) : (vector<8xi1>, vector<8xi32>, vector<8xi32>, i32) -> vector<8xi32>
    %39 = "llvm.intr.vp.merge"(%arg11, %arg0, %arg1, %arg12) : (vector<8xi1>, vector<8xi32>, vector<8xi32>, i32) -> vector<8xi32>
    "llvm.intr.vp.store"(%arg0, %arg9, %arg11, %arg12) : (vector<8xi32>, !llvm.ptr, vector<8xi1>, i32) -> ()
    %40 = "llvm.intr.vp.load"(%arg9, %arg11, %arg12) : (!llvm.ptr, vector<8xi1>, i32) -> vector<8xi32>
    "llvm.intr.experimental.vp.strided.store"(%arg0, %arg9, %arg7, %arg11, %arg12) : (vector<8xi32>, !llvm.ptr, i32, vector<8xi1>, i32) -> ()
    %41 = "llvm.intr.experimental.vp.strided.load"(%arg9, %arg7, %arg11, %arg12) : (!llvm.ptr, i32, vector<8xi1>, i32) -> vector<8xi32>
    %42 = "llvm.intr.vp.trunc"(%arg4, %arg11, %arg12) : (vector<8xi64>, vector<8xi1>, i32) -> vector<8xi32>
    %43 = "llvm.intr.vp.zext"(%arg0, %arg11, %arg12) : (vector<8xi32>, vector<8xi1>, i32) -> vector<8xi64>
    %44 = "llvm.intr.vp.sext"(%arg0, %arg11, %arg12) : (vector<8xi32>, vector<8xi1>, i32) -> vector<8xi64>
    %45 = "llvm.intr.vp.fptrunc"(%arg5, %arg11, %arg12) : (vector<8xf64>, vector<8xi1>, i32) -> vector<8xf32>
    %46 = "llvm.intr.vp.fpext"(%arg2, %arg11, %arg12) : (vector<8xf32>, vector<8xi1>, i32) -> vector<8xf64>
    %47 = "llvm.intr.vp.fptoui"(%arg5, %arg11, %arg12) : (vector<8xf64>, vector<8xi1>, i32) -> vector<8xi64>
    %48 = "llvm.intr.vp.fptosi"(%arg5, %arg11, %arg12) : (vector<8xf64>, vector<8xi1>, i32) -> vector<8xi64>
    %49 = "llvm.intr.vp.ptrtoint"(%arg6, %arg11, %arg12) : (vector<8x!llvm.ptr>, vector<8xi1>, i32) -> vector<8xi64>
    %50 = "llvm.intr.vp.inttoptr"(%arg4, %arg11, %arg12) : (vector<8xi64>, vector<8xi1>, i32) -> vector<8x!llvm.ptr>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<8xi32>, vector<8xi32>, vector<8xf32>, vector<8xf32>, vector<8xi64>, vector<8xf64>, vector<8x!llvm.ptr>, i32, f32, ptr, ptr, vector<8xi1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "vector_predication_intrinsics", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<8xi32>, %arg1: vector<8xi32>, %arg2: vector<8xf32>, %arg3: vector<8xf32>, %arg4: vector<8xi64>, %arg5: vector<8xf64>, %arg6: vector<8x!llvm.ptr>, %arg7: i32, %arg8: f32, %arg9: !llvm.ptr, %arg10: !llvm.ptr, %arg11: vector<8xi1>, %arg12: i32):
    %0 = "llvm.intr.vp.add"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %1 = "llvm.intr.vp.sub"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %2 = "llvm.intr.vp.mul"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %3 = "llvm.intr.vp.sdiv"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %4 = "llvm.intr.vp.udiv"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %5 = "llvm.intr.vp.srem"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %6 = "llvm.intr.vp.urem"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %7 = "llvm.intr.vp.ashr"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %8 = "llvm.intr.vp.lshr"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %9 = "llvm.intr.vp.shl"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %10 = "llvm.intr.vp.or"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %11 = "llvm.intr.vp.and"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %12 = "llvm.intr.vp.xor"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %13 = "llvm.intr.vp.smax"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %14 = "llvm.intr.vp.smin"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %15 = "llvm.intr.vp.umax"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %16 = "llvm.intr.vp.umin"(%arg0, %arg1, %arg11, %arg12) : (vector<8xi32>, vector<8xi32>, vector<8xi1>, i32) -> vector<8xi32>
    %17 = "llvm.intr.vp.fadd"(%arg2, %arg3, %arg11, %arg12) : (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %18 = "llvm.intr.vp.fsub"(%arg2, %arg3, %arg11, %arg12) : (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %19 = "llvm.intr.vp.fmul"(%arg2, %arg3, %arg11, %arg12) : (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %20 = "llvm.intr.vp.fdiv"(%arg2, %arg3, %arg11, %arg12) : (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %21 = "llvm.intr.vp.frem"(%arg2, %arg3, %arg11, %arg12) : (vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %22 = "llvm.intr.vp.fneg"(%arg2, %arg11, %arg12) : (vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %23 = "llvm.intr.vp.fma"(%arg2, %arg3, %arg3, %arg11, %arg12) : (vector<8xf32>, vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %24 = "llvm.intr.vp.fmuladd"(%arg2, %arg3, %arg3, %arg11, %arg12) : (vector<8xf32>, vector<8xf32>, vector<8xf32>, vector<8xi1>, i32) -> vector<8xf32>
    %25 = "llvm.intr.vp.reduce.add"(%arg7, %arg0, %arg11, %arg12) : (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
    %26 = "llvm.intr.vp.reduce.mul"(%arg7, %arg0, %arg11, %arg12) : (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
    %27 = "llvm.intr.vp.reduce.and"(%arg7, %arg0, %arg11, %arg12) : (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
    %28 = "llvm.intr.vp.reduce.or"(%arg7, %arg0, %arg11, %arg12) : (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
    %29 = "llvm.intr.vp.reduce.xor"(%arg7, %arg0, %arg11, %arg12) : (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
    %30 = "llvm.intr.vp.reduce.smax"(%arg7, %arg0, %arg11, %arg12) : (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
    %31 = "llvm.intr.vp.reduce.smin"(%arg7, %arg0, %arg11, %arg12) : (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
    %32 = "llvm.intr.vp.reduce.umax"(%arg7, %arg0, %arg11, %arg12) : (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
    %33 = "llvm.intr.vp.reduce.umin"(%arg7, %arg0, %arg11, %arg12) : (i32, vector<8xi32>, vector<8xi1>, i32) -> i32
    %34 = "llvm.intr.vp.reduce.fadd"(%arg8, %arg2, %arg11, %arg12) : (f32, vector<8xf32>, vector<8xi1>, i32) -> f32
    %35 = "llvm.intr.vp.reduce.fmul"(%arg8, %arg2, %arg11, %arg12) : (f32, vector<8xf32>, vector<8xi1>, i32) -> f32
    %36 = "llvm.intr.vp.reduce.fmax"(%arg8, %arg2, %arg11, %arg12) : (f32, vector<8xf32>, vector<8xi1>, i32) -> f32
    %37 = "llvm.intr.vp.reduce.fmin"(%arg8, %arg2, %arg11, %arg12) : (f32, vector<8xf32>, vector<8xi1>, i32) -> f32
    %38 = "llvm.intr.vp.select"(%arg11, %arg0, %arg1, %arg12) : (vector<8xi1>, vector<8xi32>, vector<8xi32>, i32) -> vector<8xi32>
    %39 = "llvm.intr.vp.merge"(%arg11, %arg0, %arg1, %arg12) : (vector<8xi1>, vector<8xi32>, vector<8xi32>, i32) -> vector<8xi32>
    "llvm.intr.vp.store"(%arg0, %arg9, %arg11, %arg12) : (vector<8xi32>, !llvm.ptr, vector<8xi1>, i32) -> ()
    %40 = "llvm.intr.vp.load"(%arg9, %arg11, %arg12) : (!llvm.ptr, vector<8xi1>, i32) -> vector<8xi32>
    "llvm.intr.experimental.vp.strided.store"(%arg0, %arg9, %arg7, %arg11, %arg12) : (vector<8xi32>, !llvm.ptr, i32, vector<8xi1>, i32) -> ()
    %41 = "llvm.intr.experimental.vp.strided.load"(%arg9, %arg7, %arg11, %arg12) : (!llvm.ptr, i32, vector<8xi1>, i32) -> vector<8xi32>
    %42 = "llvm.intr.vp.trunc"(%arg4, %arg11, %arg12) : (vector<8xi64>, vector<8xi1>, i32) -> vector<8xi32>
    %43 = "llvm.intr.vp.zext"(%arg0, %arg11, %arg12) : (vector<8xi32>, vector<8xi1>, i32) -> vector<8xi64>
    %44 = "llvm.intr.vp.sext"(%arg0, %arg11, %arg12) : (vector<8xi32>, vector<8xi1>, i32) -> vector<8xi64>
    %45 = "llvm.intr.vp.fptrunc"(%arg5, %arg11, %arg12) : (vector<8xf64>, vector<8xi1>, i32) -> vector<8xf32>
    %46 = "llvm.intr.vp.fpext"(%arg2, %arg11, %arg12) : (vector<8xf32>, vector<8xi1>, i32) -> vector<8xf64>
    %47 = "llvm.intr.vp.fptoui"(%arg5, %arg11, %arg12) : (vector<8xf64>, vector<8xi1>, i32) -> vector<8xi64>
    %48 = "llvm.intr.vp.fptosi"(%arg5, %arg11, %arg12) : (vector<8xf64>, vector<8xi1>, i32) -> vector<8xi64>
    %49 = "llvm.intr.vp.ptrtoint"(%arg6, %arg11, %arg12) : (vector<8x!llvm.ptr>, vector<8xi1>, i32) -> vector<8xi64>
    %50 = "llvm.intr.vp.inttoptr"(%arg4, %arg11, %arg12) : (vector<8xi64>, vector<8xi1>, i32) -> vector<8x!llvm.ptr>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_40 {
            input: r#"#alias_scope_domain = #llvm.alias_scope_domain<id = distinct[0]<>, description = "The domain">
#alias_scope = #llvm.alias_scope<id = distinct[0]<>, domain = #alias_scope_domain, description = "The domain">
#alias_scope_domain2 = #llvm.alias_scope_domain<id = "domainid", description = "The domain">
#alias_scope2 = #llvm.alias_scope<id = "stringid", domain = #alias_scope_domain2, description = "The domain">

llvm.func @ops(%arg0: f32, %arg1: f32, %arg2: i32, %arg3: i32) -> !llvm.struct<(f32, i32)> {
  %0 = llvm.fsub %arg0, %arg1 : f32
  %1 = llvm.sub %arg2, %arg3 : i32
  %2 = llvm.icmp "slt" %arg2, %1 : i32
  %3 = llvm.select %2, %arg2, %1 : i1, i32
  %4 = llvm.sdiv %arg2, %arg3 : i32
  %5 = llvm.udiv %arg2, %arg3 : i32
  %6 = llvm.srem %arg2, %arg3 : i32
  %7 = llvm.urem %arg2, %arg3 : i32

  %8 = llvm.mlir.undef : !llvm.struct<(f32, i32)>
  %9 = llvm.insertvalue %0, %8[0] : !llvm.struct<(f32, i32)>
  %10 = llvm.insertvalue %3, %9[1] : !llvm.struct<(f32, i32)>

  %11 = llvm.fdiv %arg0, %arg1 : f32
  %12 = llvm.frem %arg0, %arg1 : f32

  %13 = llvm.and %arg2, %arg3 : i32
  %14 = llvm.or %arg2, %arg3 : i32
  %15 = llvm.xor %arg2, %arg3 : i32
  %16 = llvm.shl %arg2, %arg3 : i32
  %17 = llvm.lshr %arg2, %arg3 : i32
  %18 = llvm.ashr %arg2, %arg3 : i32

  %19 = llvm.fneg %arg0 : f32

  llvm.return %10 : !llvm.struct<(f32, i32)>
}

func.func @casts(%arg0: i32, %arg1: i64, %arg2: vector<4xi32>,
            %arg3: vector<4xi64>, %arg4: !llvm.ptr) {
  %0 = llvm.sext %arg0 : i32 to i56
  %1 = llvm.zext %arg0 : i32 to i64
  %2 = llvm.trunc %arg1 : i64 to i56
  %3 = llvm.sext %arg2 : vector<4xi32> to vector<4xi56>
  %4 = llvm.zext %arg2 : vector<4xi32> to vector<4xi64>
  %5 = llvm.trunc %arg3 : vector<4xi64> to vector<4xi56>
  %6 = llvm.sitofp %arg0 : i32 to f32
  %7 = llvm.uitofp %arg0 : i32 to f32
  %8 = llvm.fptosi %7 : f32 to i32
  %9 = llvm.fptoui %7 : f32 to i32
  %10 = llvm.addrspacecast %arg4 : !llvm.ptr to !llvm.ptr<2>
  %11 = llvm.bitcast %arg1 : i64 to f64
  %12 = llvm.bitcast %arg1 : i64 to !llvm.byte<64>
  %13 = llvm.bitcast %12 : !llvm.byte<64> to i64
  %14 = llvm.bitcast %arg1 : i64 to !llvm.byte<8>
  %15 = llvm.bitcast %12 : !llvm.byte<64> to i32
  %16 = llvm.bitcast %12 : !llvm.byte<64> to !llvm.byte<8>
  %17 = llvm.bitcast %12 : !llvm.byte<64> to !llvm.ptr
  %18 = llvm.bitcast %arg4 : !llvm.ptr to !llvm.byte<8>
  llvm.return
}

llvm.func @hyperbolic_trig_test(%arg0: f32, %arg1: vector<8xf32>) {
  llvm.intr.sinh(%arg0) : (f32) -> f32
  llvm.intr.sinh(%arg1) : (vector<8xf32>) -> vector<8xf32>

  llvm.intr.cosh(%arg0) : (f32) -> f32
  llvm.intr.cosh(%arg1) : (vector<8xf32>) -> vector<8xf32>

  llvm.intr.tanh(%arg0) : (f32) -> f32
  llvm.intr.tanh(%arg1) : (vector<8xf32>) -> vector<8xf32>
  llvm.return
}

llvm.func @expect_with_probability(%arg0: i16) {
  %0 = llvm.mlir.constant(42 : i16) : i16
  %1 = llvm.intr.expect.with.probability %arg0, %0, 5.000000e-01 : i16
  llvm.return
}

llvm.func @coro_suspend(%arg0 : i1) {
  %zero = llvm.mlir.constant(0 : i32) : i32
  %null = llvm.mlir.zero : !llvm.ptr
  %token = llvm.intr.coro.id %zero, %null, %null, %null : (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> token
  %0 = llvm.intr.coro.suspend %token, %arg0 : i8
  llvm.return
}

llvm.func @coro_begin(%arg0: !llvm.ptr) {
  %zero = llvm.mlir.constant(0 : i32) : i32
  %null = llvm.mlir.zero : !llvm.ptr
  %token = llvm.intr.coro.id %zero, %null, %null, %null : (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> token
  llvm.intr.coro.begin %token, %arg0 : (token, !llvm.ptr) -> !llvm.ptr
  llvm.return
}

llvm.func @coro_free(%arg0 : !llvm.ptr) {
  %zero = llvm.mlir.constant(0 : i32) : i32
  %null = llvm.mlir.zero : !llvm.ptr
  %token = llvm.intr.coro.id %zero, %null, %null, %null : (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> token
  %0 = llvm.intr.coro.free %token, %arg0 : (token, !llvm.ptr) -> !llvm.ptr
  llvm.return
}

llvm.func @trig_test(%arg0: f32, %arg1: vector<8xf32>) {
  llvm.intr.sin(%arg0) : (f32) -> f32
  llvm.intr.sin(%arg1) : (vector<8xf32>) -> vector<8xf32>

  llvm.intr.cos(%arg0) : (f32) -> f32
  llvm.intr.cos(%arg1) : (vector<8xf32>) -> vector<8xf32>

  llvm.intr.tan(%arg0) : (f32) -> f32
  llvm.intr.tan(%arg1) : (vector<8xf32>) -> vector<8xf32>

  llvm.intr.sincos(%arg0) : (f32) -> !llvm.struct<(f32, f32)>
  llvm.intr.sincos(%arg1) : (vector<8xf32>) -> !llvm.struct<(vector<8xf32>, vector<8xf32>)>
  llvm.return
}

llvm.func @expect(%arg0: i32) {
  %0 = llvm.mlir.constant(42 : i32) : i32
  %1 = llvm.intr.expect %arg0, %0 : i32
  llvm.return
}

llvm.func @trap_intrinsics() {
  "llvm.intr.trap"() : () -> ()
  "llvm.intr.debugtrap"() : () -> ()
  "llvm.intr.ubsantrap"() {failureKind = 1 : i8} : () -> ()

  llvm.intr.trap
  llvm.intr.debugtrap
  llvm.intr.ubsantrap <{failureKind = 1 : i8}>
  llvm.return
}

llvm.func @experimental_constrained_fmuladd(%s: f32, %v: vector<4 x f32>) {
  %0 = llvm.intr.experimental.constrained.fmuladd %s, %s, %s towardzero ignore : f32
  %1 = llvm.intr.experimental.constrained.fmuladd %v, %v, %v towardzero ignore : vector<4 x f32>
  llvm.return
}

llvm.mlir.global external thread_local @tls_var(0 : i32) {addr_space = 0 : i32, alignment = 4 : i64, dso_local} : i32
llvm.func @threadlocal_test() {
  %0 = llvm.mlir.addressof @tls_var : !llvm.ptr
  "llvm.intr.threadlocal.address"(%0) : (!llvm.ptr) -> !llvm.ptr
  llvm.return
}

llvm.func @vect(%arg0: vector<4xf32>, %arg1: i32, %arg2: f32) {
  %0 = llvm.extractelement %arg0[%arg1 : i32] : vector<4xf32>
  %1 = llvm.insertelement %arg2, %arg0[%arg1 : i32] : vector<4xf32>
  %2 = llvm.shufflevector %arg0, %arg0 [0, 0, 0, 0, 7] : vector<4xf32>
  llvm.return
}

llvm.func @inv_trig_test(%arg0: f32, %arg1: vector<8xf32>) {
  llvm.intr.asin(%arg0) : (f32) -> f32
  llvm.intr.asin(%arg1) : (vector<8xf32>) -> vector<8xf32>

  llvm.intr.acos(%arg0) : (f32) -> f32
  llvm.intr.acos(%arg1) : (vector<8xf32>) -> vector<8xf32>

  llvm.intr.atan(%arg0) : (f32) -> f32
  llvm.intr.atan(%arg1) : (vector<8xf32>) -> vector<8xf32>

  llvm.return
}

llvm.func @intrinsics(%arg0: f32, %arg1: f32, %arg2: vector<8xf32>, %arg3: !llvm.ptr) {
  "llvm.intr.fmuladd"(%arg0, %arg1, %arg0) : (f32, f32, f32) -> f32
  "llvm.intr.fmuladd"(%arg2, %arg2, %arg2) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
  "llvm.intr.fma"(%arg0, %arg1, %arg0) : (f32, f32, f32) -> f32
  "llvm.intr.fma"(%arg2, %arg2, %arg2) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
  "llvm.intr.prefetch"(%arg3) <{cache = 1 : i32, hint = 3 : i32, rw = 0 : i32}> : (!llvm.ptr) -> ()
  llvm.return
}

llvm.func @annotate_intrinsics(%var: !llvm.ptr, %int: i16, %ptr: !llvm.ptr, %annotation: !llvm.ptr, %fileName: !llvm.ptr, %line: i32, %attr: !llvm.ptr) {
  "llvm.intr.var.annotation"(%var, %annotation, %fileName, %line, %attr) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, i32, !llvm.ptr) -> ()
  %res0 = "llvm.intr.ptr.annotation"(%ptr, %annotation, %fileName, %line, %attr) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, i32, !llvm.ptr) -> (!llvm.ptr)
  %res1 = "llvm.intr.annotation"(%int, %annotation, %fileName, %line) : (i16, !llvm.ptr, !llvm.ptr, i32) -> (i16)
  llvm.return
}

llvm.func @exp2_test(%arg0: f32, %arg1: vector<8xf32>) {
  "llvm.intr.exp2"(%arg0) : (f32) -> f32
  "llvm.intr.exp2"(%arg1) : (vector<8xf32>) -> vector<8xf32>
  llvm.return
}

llvm.func @log2_test(%arg0: f32, %arg1: vector<8xf32>) {
  "llvm.intr.log2"(%arg0) : (f32) -> f32
  "llvm.intr.log2"(%arg1) : (vector<8xf32>) -> vector<8xf32>
  llvm.return
}

llvm.func @exp10_test(%arg0: f32, %arg1: vector<8xf32>) {
  "llvm.intr.exp10"(%arg0) : (f32) -> f32
  "llvm.intr.exp10"(%arg1) : (vector<8xf32>) -> vector<8xf32>
  llvm.return
}

llvm.func @log10_test(%arg0: f32, %arg1: vector<8xf32>) {
  "llvm.intr.log10"(%arg0) : (f32) -> f32
  "llvm.intr.log10"(%arg1) : (vector<8xf32>) -> vector<8xf32>
  llvm.return
}

llvm.func @coro_end(%arg0: !llvm.ptr, %arg1 : i1) {
  %none = llvm.mlir.none : token
  llvm.intr.coro.end %arg0, %arg1, %none : (!llvm.ptr, i1, token) -> !llvm.void
  llvm.return
}

llvm.func @atan2_test(%arg0: f32, %arg1: f32, %arg2: vector<8xf32>, %arg3: vector<8xf32>) {
  "llvm.intr.atan2"(%arg0, %arg1) : (f32, f32) -> f32
  "llvm.intr.atan2"(%arg2, %arg3) : (vector<8xf32>, vector<8xf32>) -> vector<8xf32>
  llvm.return
}

llvm.func @experimental_constrained_fadd(%s: f32, %v: vector<4 x f32>) {
  %0 = llvm.intr.experimental.constrained.fadd %s, %s towardzero ignore : f32
  %1 = llvm.intr.experimental.constrained.fadd %v, %v towardzero ignore : vector<4 x f32>
  llvm.return
}

llvm.func @experimental_constrained_fsub(%s: f32, %v: vector<4 x f32>) {
  %0 = llvm.intr.experimental.constrained.fsub %s, %s towardzero ignore : f32
  %1 = llvm.intr.experimental.constrained.fsub %v, %v towardzero ignore : vector<4 x f32>
  llvm.return
}

llvm.func @experimental_constrained_fmul(%s: f32, %v: vector<4 x f32>) {
  %0 = llvm.intr.experimental.constrained.fmul %s, %s towardzero ignore : f32
  %1 = llvm.intr.experimental.constrained.fmul %v, %v towardzero ignore : vector<4 x f32>
  llvm.return
}

llvm.func @experimental_constrained_fdiv(%s: f32, %v: vector<4 x f32>) {
  %0 = llvm.intr.experimental.constrained.fdiv %s, %s towardzero ignore : f32
  %1 = llvm.intr.experimental.constrained.fdiv %v, %v towardzero ignore : vector<4 x f32>
  llvm.return
}

llvm.func @experimental_constrained_frem(%s: f32, %v: vector<4 x f32>) {
  %0 = llvm.intr.experimental.constrained.frem %s, %s towardzero ignore : f32
  %1 = llvm.intr.experimental.constrained.frem %v, %v towardzero ignore : vector<4 x f32>
  llvm.return
}

llvm.func @experimental_constrained_fma(%s: f32, %v: vector<4 x f32>) {
  %0 = llvm.intr.experimental.constrained.fma %s, %s, %s towardzero ignore : f32
  %1 = llvm.intr.experimental.constrained.fma %v, %v, %v towardzero ignore : vector<4 x f32>
  llvm.return
}

llvm.func @masked_expand_compress_intrinsics(%ptr: !llvm.ptr, %mask: vector<7xi1>, %passthru: vector<7xf32>) {
  %0 = "llvm.intr.masked.expandload"(%ptr, %mask, %passthru)
    : (!llvm.ptr, vector<7xi1>, vector<7xf32>) -> (vector<7xf32>)
  "llvm.intr.masked.compressstore"(%0, %ptr, %mask)
    : (vector<7xf32>, !llvm.ptr, vector<7xi1>) -> ()
  llvm.return
}

llvm.func @experimental_constrained_fpext(%s: f32, %v: vector<4xf32>) {
  %0 = llvm.intr.experimental.constrained.fpext %s ignore : f32 to f64
  %1 = llvm.intr.experimental.constrained.fpext %s maytrap : f32 to f64
  %2 = llvm.intr.experimental.constrained.fpext %s strict : f32 to f64
  %5 = llvm.intr.experimental.constrained.fpext %v strict : vector<4xf32> to vector<4xf64>
  llvm.return
}

llvm.func @masked_gather_scatter_intrinsics(%M: vector<7 x !llvm.ptr>, %mask: vector<7xi1>) {
  %a = llvm.intr.masked.gather %M, %mask { alignment = 1: i32} :
      (vector<7 x !llvm.ptr>, vector<7xi1>) -> vector<7xf32>
  %b = llvm.intr.masked.gather %M, %mask, %a { alignment = 1: i32} :
      (vector<7 x !llvm.ptr>, vector<7xi1>, vector<7xf32>) -> vector<7xf32>
  llvm.intr.masked.scatter %b, %M, %mask { alignment = 1: i32} :
      vector<7xf32>, vector<7xi1> into vector<7 x !llvm.ptr>
  llvm.return
}

llvm.func @experimental_constrained_uitofp(%s: i32, %v: vector<4 x i32>) {
  %0 = llvm.intr.experimental.constrained.uitofp %s towardzero ignore : i32 to f32
  %1 = llvm.intr.experimental.constrained.uitofp %s tonearest maytrap : i32 to f32
  %2 = llvm.intr.experimental.constrained.uitofp %s upward strict : i32 to f32
  %3 = llvm.intr.experimental.constrained.uitofp %s downward ignore : i32 to f32
  %4 = llvm.intr.experimental.constrained.uitofp %s tonearestaway ignore : i32 to f32
  %5 = llvm.intr.experimental.constrained.uitofp %v upward strict : vector<4 x i32> to vector<4 x f32>
  llvm.return
}

llvm.func @experimental_constrained_sitofp(%s: i32, %v: vector<4 x i32>) {
  %0 = llvm.intr.experimental.constrained.sitofp %s towardzero ignore : i32 to f32
  %1 = llvm.intr.experimental.constrained.sitofp %s tonearest maytrap : i32 to f32
  %2 = llvm.intr.experimental.constrained.sitofp %s upward strict : i32 to f32
  %3 = llvm.intr.experimental.constrained.sitofp %s downward ignore : i32 to f32
  %4 = llvm.intr.experimental.constrained.sitofp %s tonearestaway ignore : i32 to f32
  %5 = llvm.intr.experimental.constrained.sitofp %v upward strict : vector<4 x i32> to vector<4 x f32>
  llvm.return
}

llvm.func @experimental_constrained_fptrunc(%s: f64, %v: vector<4xf32>) {
  %0 = llvm.intr.experimental.constrained.fptrunc %s towardzero ignore : f64 to f32
  %1 = llvm.intr.experimental.constrained.fptrunc %s tonearest maytrap : f64 to f32
  %2 = llvm.intr.experimental.constrained.fptrunc %s upward strict : f64 to f32
  %3 = llvm.intr.experimental.constrained.fptrunc %s downward ignore : f64 to f32
  %4 = llvm.intr.experimental.constrained.fptrunc %s tonearestaway ignore : f64 to f32
  %5 = llvm.intr.experimental.constrained.fptrunc %v upward strict : vector<4xf32> to vector<4xf16>
  llvm.return
}

llvm.func @masked_load_store_intrinsics(%A: !llvm.ptr, %mask: vector<7xi1>) {
  %a = llvm.intr.masked.load %A, %mask { alignment = 1: i32} :
    (!llvm.ptr, vector<7xi1>) -> vector<7xf32>
  %b = llvm.intr.masked.load %A, %mask { alignment = 1: i32, nontemporal} :
    (!llvm.ptr, vector<7xi1>) -> vector<7xf32>
  %c = llvm.intr.masked.load %A, %mask, %a { alignment = 1: i32} :
    (!llvm.ptr, vector<7xi1>, vector<7xf32>) -> vector<7xf32>
  llvm.intr.masked.store %b, %A, %mask { alignment = 1: i32} :
    vector<7xf32>, vector<7xi1> into !llvm.ptr
  llvm.intr.masked.store %b, %A, %mask { alignment = 1: i32, nontemporal} :
    vector<7xf32>, vector<7xi1> into !llvm.ptr
  llvm.return
}

llvm.func @vector_insert_extract(%f256: vector<8xi32>, %f128: vector<4xi32>,
                                 %sv: vector<[4]xi32>) {
  %0 = llvm.intr.vector.insert %f256, %sv[0] :
              vector<8xi32> into vector<[4]xi32>
  %1 = llvm.intr.vector.insert %f128, %sv[0] :
              vector<4xi32> into vector<[4]xi32>
  %2 = llvm.intr.vector.insert %f128, %1[4] :
              vector<4xi32> into vector<[4]xi32>
  %3 = llvm.intr.vector.insert %f128, %f256[4] :
              vector<4xi32> into vector<8xi32>
  %4 = llvm.intr.vector.extract %2[0] :
              vector<8xi32> from vector<[4]xi32>
  %5 = llvm.intr.vector.extract %2[0] :
              vector<4xi32> from vector<[4]xi32>
  %6 = llvm.intr.vector.extract %f256[6] :
              vector<2xi32> from vector<8xi32>
  llvm.return
}

llvm.func @coro_resume(%arg0: !llvm.ptr) {
  llvm.intr.coro.resume %arg0 : !llvm.ptr
  llvm.return
}

llvm.func @ssa_copy(%arg: f32) -> f32 {
  %0 = llvm.intr.ssa.copy %arg : f32
  llvm.return %0 : f32
}

llvm.func @is_constant(%arg0: i32) {
  %0 = "llvm.intr.is.constant"(%arg0) : (i32) -> i1
  llvm.return
}

llvm.func @coro_size() {
  %0 = llvm.intr.coro.size : i64
  %1 = llvm.intr.coro.size : i32
  llvm.return
}

llvm.func @coro_align() {
  %0 = llvm.intr.coro.align : i64
  %1 = llvm.intr.coro.align : i32
  llvm.return
}

llvm.func @coro_save(%arg0: !llvm.ptr) {
  %0 = llvm.intr.coro.save %arg0 : (!llvm.ptr) -> token
  llvm.return
}

llvm.func @ucmp(%a: i32, %b: i32) -> i2 {
  %r = llvm.intr.ucmp(%a, %b) : (i32, i32) -> i2
  llvm.return %r : i2
}

llvm.func @scmp(%a: i32, %b: i32) -> i2 {
  %r = llvm.intr.scmp(%a, %b) : (i32, i32) -> i2
  llvm.return %r : i2
}

llvm.func @fpclass_test(%arg0: f32) -> i1 {
  %0 = "llvm.intr.is.fpclass"(%arg0) <{bit = 0 : i32 }>: (f32) -> i1
  llvm.return %0 : i1
}

llvm.func @addrpointerconversion_scalar(%arg0 : !llvm.ptr) -> i64 {
  %1 = llvm.ptrtoaddr %arg0 : !llvm.ptr to i64
  llvm.return %1 : i64
}

llvm.func @llround_test(%arg0 : f32, %arg1 : f64) {
  "llvm.intr.llround"(%arg0) : (f32) -> i64
  "llvm.intr.llround"(%arg1) : (f64) -> i64
  llvm.return
}

llvm.func @ptrmask(%p: !llvm.ptr, %mask: i64) -> !llvm.ptr {
  %0 = llvm.intr.ptrmask %p, %mask : (!llvm.ptr, i64) -> !llvm.ptr
  llvm.return %0 : !llvm.ptr
}

llvm.func @coro_promise(%arg0: !llvm.ptr, %arg1 : i32, %arg2 : i1) {
  %0 = llvm.intr.coro.promise %arg0, %arg1, %arg2 : (!llvm.ptr, i32, i1) -> !llvm.ptr
  llvm.return
}

llvm.func @exp_test(%arg0: f32, %arg1: vector<8xf32>) {
  "llvm.intr.exp"(%arg0) : (f32) -> f32
  "llvm.intr.exp"(%arg1) : (vector<8xf32>) -> vector<8xf32>
  llvm.return
}

llvm.func @log_test(%arg0: f32, %arg1: vector<8xf32>) {
  "llvm.intr.log"(%arg0) : (f32) -> f32
  "llvm.intr.log"(%arg1) : (vector<8xf32>) -> vector<8xf32>
  llvm.return
}

llvm.func @fabs_test(%arg0: f32, %arg1: vector<8xf32>) {
  "llvm.intr.fabs"(%arg0) : (f32) -> f32
  "llvm.intr.fabs"(%arg1) : (vector<8xf32>) -> vector<8xf32>
  llvm.return
}

llvm.func @sqrt_test(%arg0: f32, %arg1: vector<8xf32>) {
  "llvm.intr.sqrt"(%arg0) : (f32) -> f32
  "llvm.intr.sqrt"(%arg1) : (vector<8xf32>) -> vector<8xf32>
  llvm.return
}

llvm.func @ceil_test(%arg0: f32, %arg1: vector<8xf32>) {
  "llvm.intr.ceil"(%arg0) : (f32) -> f32
  "llvm.intr.ceil"(%arg1) : (vector<8xf32>) -> vector<8xf32>
  llvm.return
}

llvm.func @floor_test(%arg0: f32, %arg1: vector<8xf32>) {
  "llvm.intr.floor"(%arg0) : (f32) -> f32
  "llvm.intr.floor"(%arg1) : (vector<8xf32>) -> vector<8xf32>
  llvm.return
}

llvm.func @ctpop_test(%arg0: i32, %arg1: vector<8xi32>) {
  "llvm.intr.ctpop"(%arg0) : (i32) -> i32
  "llvm.intr.ctpop"(%arg1) : (vector<8xi32>) -> vector<8xi32>
  llvm.return
}

llvm.func @byteswap_test(%arg0: i32, %arg1: vector<8xi32>) {
  "llvm.intr.bswap"(%arg0) : (i32) -> i32
  "llvm.intr.bswap"(%arg1) : (vector<8xi32>) -> vector<8xi32>
  llvm.return
}

llvm.func @get_active_lane_mask(%base: i64, %n: i64) -> (vector<7xi1>) {
  %0 = llvm.intr.get.active.lane.mask %base, %n : i64, i64 to vector<7xi1>
  llvm.return %0 : vector<7xi1>
}

llvm.func @fake_use(%arg0: i32, %arg1: !llvm.ptr) {
  llvm.intr.fake.use %arg0 : i32
  llvm.intr.fake.use %arg1 : !llvm.ptr
  llvm.intr.fake.use %arg0, %arg1 : i32, !llvm.ptr
  llvm.return
}

llvm.func @bitreverse_test(%arg0: i32, %arg1: vector<8xi32>) {
  "llvm.intr.bitreverse"(%arg0) : (i32) -> i32
  "llvm.intr.bitreverse"(%arg1) : (vector<8xi32>) -> vector<8xi32>
  llvm.return
}

llvm.func @arithmetic_fence_test(%arg0: f32, %arg1: vector<8xf32>) {
  "llvm.intr.arithmetic.fence"(%arg0) : (f32) -> f32
  "llvm.intr.arithmetic.fence"(%arg1) : (vector<8xf32>) -> vector<8xf32>
  llvm.return
}

llvm.func @ldexp_test(%arg0: f32, %arg1: vector<8xf32>, %arg2: i32) {
  "llvm.intr.ldexp"(%arg0, %arg2) : (f32, i32) -> f32
  "llvm.intr.ldexp"(%arg1, %arg2) : (vector<8xf32>, i32) -> vector<8xf32>
  llvm.return
}

llvm.func @frexp_test(%arg0: f32, %arg1: vector<8xf32>) {
  llvm.intr.frexp(%arg0) : (f32) -> !llvm.struct<(f32, i32)>
  llvm.intr.frexp(%arg1) : (vector<8xf32>) -> !llvm.struct<(vector<8xf32>, i32)>
  llvm.return
}

llvm.func @ctlz_test(%arg0: i32, %arg1: vector<8xi32>) {
  "llvm.intr.ctlz"(%arg0) <{is_zero_poison = 0 : i1}> : (i32) -> i32
  "llvm.intr.ctlz"(%arg1) <{is_zero_poison = 1 : i1}> : (vector<8xi32>) -> vector<8xi32>
  llvm.return
}

llvm.func @cttz_test(%arg0: i32, %arg1: vector<8xi32>) {
  "llvm.intr.cttz"(%arg0) <{is_zero_poison = 0 : i1}> : (i32) -> i32
  "llvm.intr.cttz"(%arg1) <{is_zero_poison = 1 : i1}> : (vector<8xi32>) -> vector<8xi32>
  llvm.return
}

llvm.func @abs_test(%arg0: i32, %arg1: vector<8xi32>) {
  "llvm.intr.abs"(%arg0) <{is_int_min_poison = 0 : i1}> : (i32) -> i32
  "llvm.intr.abs"(%arg1) <{is_int_min_poison = 1 : i1}> : (vector<8xi32>) -> vector<8xi32>
  llvm.return
}

llvm.func @pow_test(%arg0: f32, %arg1: f32, %arg2: vector<8xf32>, %arg3: vector<8xf32>) {
  "llvm.intr.pow"(%arg0, %arg1) : (f32, f32) -> f32
  "llvm.intr.pow"(%arg2, %arg3) : (vector<8xf32>, vector<8xf32>) -> vector<8xf32>
  llvm.return
}

llvm.func @minnum_test(%arg0: f32, %arg1: f32, %arg2: vector<8xf32>, %arg3: vector<8xf32>) {
  "llvm.intr.minnum"(%arg0, %arg1) : (f32, f32) -> f32
  "llvm.intr.minnum"(%arg2, %arg3) : (vector<8xf32>, vector<8xf32>) -> vector<8xf32>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @ops(%arg0: f32, %arg1: f32, %arg2: i32, %arg3: i32) -> !llvm.struct<(f32, i32)> {
    %0 = llvm.fsub %arg0, %arg1 : f32
    %1 = llvm.sub %arg2, %arg3 : i32
    %2 = llvm.icmp "slt" %arg2, %1 : i32
    %3 = llvm.select %2, %arg2, %1 : i1, i32
    %4 = llvm.sdiv %arg2, %arg3 : i32
    %5 = llvm.udiv %arg2, %arg3 : i32
    %6 = llvm.srem %arg2, %arg3 : i32
    %7 = llvm.urem %arg2, %arg3 : i32
    %8 = llvm.mlir.undef : !llvm.struct<(f32, i32)>
    %9 = llvm.insertvalue %0, %8[0] : !llvm.struct<(f32, i32)> 
    %10 = llvm.insertvalue %3, %9[1] : !llvm.struct<(f32, i32)> 
    %11 = llvm.fdiv %arg0, %arg1 : f32
    %12 = llvm.frem %arg0, %arg1 : f32
    %13 = llvm.and %arg2, %arg3 : i32
    %14 = llvm.or %arg2, %arg3 : i32
    %15 = llvm.xor %arg2, %arg3 : i32
    %16 = llvm.shl %arg2, %arg3 : i32
    %17 = llvm.lshr %arg2, %arg3 : i32
    %18 = llvm.ashr %arg2, %arg3 : i32
    %19 = llvm.fneg %arg0 : f32
    llvm.return %10 : !llvm.struct<(f32, i32)>
  }
  func.func @casts(%arg0: i32, %arg1: i64, %arg2: vector<4xi32>, %arg3: vector<4xi64>, %arg4: !llvm.ptr) {
    %0 = llvm.sext %arg0 : i32 to i56
    %1 = llvm.zext %arg0 : i32 to i64
    %2 = llvm.trunc %arg1 : i64 to i56
    %3 = llvm.sext %arg2 : vector<4xi32> to vector<4xi56>
    %4 = llvm.zext %arg2 : vector<4xi32> to vector<4xi64>
    %5 = llvm.trunc %arg3 : vector<4xi64> to vector<4xi56>
    %6 = llvm.sitofp %arg0 : i32 to f32
    %7 = llvm.uitofp %arg0 : i32 to f32
    %8 = llvm.fptosi %7 : f32 to i32
    %9 = llvm.fptoui %7 : f32 to i32
    %10 = llvm.addrspacecast %arg4 : !llvm.ptr to !llvm.ptr<2>
    %11 = llvm.bitcast %arg1 : i64 to f64
    %12 = llvm.bitcast %arg1 : i64 to !llvm.byte<64>
    %13 = llvm.bitcast %12 : !llvm.byte<64> to i64
    %14 = llvm.bitcast %arg1 : i64 to !llvm.byte<8>
    %15 = llvm.bitcast %12 : !llvm.byte<64> to i32
    %16 = llvm.bitcast %12 : !llvm.byte<64> to !llvm.byte<8>
    %17 = llvm.bitcast %12 : !llvm.byte<64> to !llvm.ptr
    %18 = llvm.bitcast %arg4 : !llvm.ptr to !llvm.byte<8>
    llvm.return
  }
  llvm.func @hyperbolic_trig_test(%arg0: f32, %arg1: vector<8xf32>) {
    %0 = llvm.intr.sinh(%arg0) : (f32) -> f32
    %1 = llvm.intr.sinh(%arg1) : (vector<8xf32>) -> vector<8xf32>
    %2 = llvm.intr.cosh(%arg0) : (f32) -> f32
    %3 = llvm.intr.cosh(%arg1) : (vector<8xf32>) -> vector<8xf32>
    %4 = llvm.intr.tanh(%arg0) : (f32) -> f32
    %5 = llvm.intr.tanh(%arg1) : (vector<8xf32>) -> vector<8xf32>
    llvm.return
  }
  llvm.func @expect_with_probability(%arg0: i16) {
    %0 = llvm.mlir.constant(42 : i16) : i16
    %1 = llvm.intr.expect.with.probability %arg0, %0, 5.000000e-01 : i16
    llvm.return
  }
  llvm.func @coro_suspend(%arg0: i1) {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = llvm.mlir.zero : !llvm.ptr
    %2 = llvm.intr.coro.id %0, %1, %1, %1 : (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> token
    %3 = llvm.intr.coro.suspend %2, %arg0 : i8
    llvm.return
  }
  llvm.func @coro_begin(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = llvm.mlir.zero : !llvm.ptr
    %2 = llvm.intr.coro.id %0, %1, %1, %1 : (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> token
    %3 = llvm.intr.coro.begin %2, %arg0 : (token, !llvm.ptr) -> !llvm.ptr
    llvm.return
  }
  llvm.func @coro_free(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = llvm.mlir.zero : !llvm.ptr
    %2 = llvm.intr.coro.id %0, %1, %1, %1 : (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> token
    %3 = llvm.intr.coro.free %2, %arg0 : (token, !llvm.ptr) -> !llvm.ptr
    llvm.return
  }
  llvm.func @trig_test(%arg0: f32, %arg1: vector<8xf32>) {
    %0 = llvm.intr.sin(%arg0) : (f32) -> f32
    %1 = llvm.intr.sin(%arg1) : (vector<8xf32>) -> vector<8xf32>
    %2 = llvm.intr.cos(%arg0) : (f32) -> f32
    %3 = llvm.intr.cos(%arg1) : (vector<8xf32>) -> vector<8xf32>
    %4 = llvm.intr.tan(%arg0) : (f32) -> f32
    %5 = llvm.intr.tan(%arg1) : (vector<8xf32>) -> vector<8xf32>
    %6 = llvm.intr.sincos(%arg0) : (f32) -> !llvm.struct<(f32, f32)>
    %7 = llvm.intr.sincos(%arg1) : (vector<8xf32>) -> !llvm.struct<(vector<8xf32>, vector<8xf32>)>
    llvm.return
  }
  llvm.func @expect(%arg0: i32) {
    %0 = llvm.mlir.constant(42 : i32) : i32
    %1 = llvm.intr.expect %arg0, %0 : i32
    llvm.return
  }
  llvm.func @trap_intrinsics() {
    llvm.intr.trap
    llvm.intr.debugtrap
    llvm.intr.ubsantrap <{failureKind = 1 : i8}>
    llvm.intr.trap
    llvm.intr.debugtrap
    llvm.intr.ubsantrap <{failureKind = 1 : i8}>
    llvm.return
  }
  llvm.func @experimental_constrained_fmuladd(%arg0: f32, %arg1: vector<4xf32>) {
    %0 = llvm.intr.experimental.constrained.fmuladd %arg0, %arg0, %arg0 towardzero ignore : f32
    %1 = llvm.intr.experimental.constrained.fmuladd %arg1, %arg1, %arg1 towardzero ignore : vector<4xf32>
    llvm.return
  }
  llvm.mlir.global external thread_local @tls_var(0 : i32) {addr_space = 0 : i32, alignment = 4 : i64, dso_local} : i32
  llvm.func @threadlocal_test() {
    %0 = llvm.mlir.addressof @tls_var : !llvm.ptr
    %1 = "llvm.intr.threadlocal.address"(%0) : (!llvm.ptr) -> !llvm.ptr
    llvm.return
  }
  llvm.func @vect(%arg0: vector<4xf32>, %arg1: i32, %arg2: f32) {
    %0 = llvm.extractelement %arg0[%arg1 : i32] : vector<4xf32>
    %1 = llvm.insertelement %arg2, %arg0[%arg1 : i32] : vector<4xf32>
    %2 = llvm.shufflevector %arg0, %arg0 [0, 0, 0, 0, 7] : vector<4xf32> 
    llvm.return
  }
  llvm.func @inv_trig_test(%arg0: f32, %arg1: vector<8xf32>) {
    %0 = llvm.intr.asin(%arg0) : (f32) -> f32
    %1 = llvm.intr.asin(%arg1) : (vector<8xf32>) -> vector<8xf32>
    %2 = llvm.intr.acos(%arg0) : (f32) -> f32
    %3 = llvm.intr.acos(%arg1) : (vector<8xf32>) -> vector<8xf32>
    %4 = llvm.intr.atan(%arg0) : (f32) -> f32
    %5 = llvm.intr.atan(%arg1) : (vector<8xf32>) -> vector<8xf32>
    llvm.return
  }
  llvm.func @intrinsics(%arg0: f32, %arg1: f32, %arg2: vector<8xf32>, %arg3: !llvm.ptr) {
    %0 = llvm.intr.fmuladd(%arg0, %arg1, %arg0) : (f32, f32, f32) -> f32
    %1 = llvm.intr.fmuladd(%arg2, %arg2, %arg2) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %2 = llvm.intr.fma(%arg0, %arg1, %arg0) : (f32, f32, f32) -> f32
    %3 = llvm.intr.fma(%arg2, %arg2, %arg2) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    "llvm.intr.prefetch"(%arg3) <{cache = 1 : i32, hint = 3 : i32, rw = 0 : i32}> : (!llvm.ptr) -> ()
    llvm.return
  }
  llvm.func @annotate_intrinsics(%arg0: !llvm.ptr, %arg1: i16, %arg2: !llvm.ptr, %arg3: !llvm.ptr, %arg4: !llvm.ptr, %arg5: i32, %arg6: !llvm.ptr) {
    "llvm.intr.var.annotation"(%arg0, %arg3, %arg4, %arg5, %arg6) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, i32, !llvm.ptr) -> ()
    %0 = "llvm.intr.ptr.annotation"(%arg2, %arg3, %arg4, %arg5, %arg6) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, i32, !llvm.ptr) -> !llvm.ptr
    %1 = "llvm.intr.annotation"(%arg1, %arg3, %arg4, %arg5) : (i16, !llvm.ptr, !llvm.ptr, i32) -> i16
    llvm.return
  }
  llvm.func @exp2_test(%arg0: f32, %arg1: vector<8xf32>) {
    %0 = llvm.intr.exp2(%arg0) : (f32) -> f32
    %1 = llvm.intr.exp2(%arg1) : (vector<8xf32>) -> vector<8xf32>
    llvm.return
  }
  llvm.func @log2_test(%arg0: f32, %arg1: vector<8xf32>) {
    %0 = llvm.intr.log2(%arg0) : (f32) -> f32
    %1 = llvm.intr.log2(%arg1) : (vector<8xf32>) -> vector<8xf32>
    llvm.return
  }
  llvm.func @exp10_test(%arg0: f32, %arg1: vector<8xf32>) {
    %0 = llvm.intr.exp10(%arg0) : (f32) -> f32
    %1 = llvm.intr.exp10(%arg1) : (vector<8xf32>) -> vector<8xf32>
    llvm.return
  }
  llvm.func @log10_test(%arg0: f32, %arg1: vector<8xf32>) {
    %0 = llvm.intr.log10(%arg0) : (f32) -> f32
    %1 = llvm.intr.log10(%arg1) : (vector<8xf32>) -> vector<8xf32>
    llvm.return
  }
  llvm.func @coro_end(%arg0: !llvm.ptr, %arg1: i1) {
    %0 = llvm.mlir.none : token
    %1 = llvm.intr.coro.end %arg0, %arg1, %0 : (!llvm.ptr, i1, token) -> !llvm.void
    llvm.return
  }
  llvm.func @atan2_test(%arg0: f32, %arg1: f32, %arg2: vector<8xf32>, %arg3: vector<8xf32>) {
    %0 = llvm.intr.atan2(%arg0, %arg1) : (f32, f32) -> f32
    %1 = llvm.intr.atan2(%arg2, %arg3) : (vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    llvm.return
  }
  llvm.func @experimental_constrained_fadd(%arg0: f32, %arg1: vector<4xf32>) {
    %0 = llvm.intr.experimental.constrained.fadd %arg0, %arg0 towardzero ignore : f32
    %1 = llvm.intr.experimental.constrained.fadd %arg1, %arg1 towardzero ignore : vector<4xf32>
    llvm.return
  }
  llvm.func @experimental_constrained_fsub(%arg0: f32, %arg1: vector<4xf32>) {
    %0 = llvm.intr.experimental.constrained.fsub %arg0, %arg0 towardzero ignore : f32
    %1 = llvm.intr.experimental.constrained.fsub %arg1, %arg1 towardzero ignore : vector<4xf32>
    llvm.return
  }
  llvm.func @experimental_constrained_fmul(%arg0: f32, %arg1: vector<4xf32>) {
    %0 = llvm.intr.experimental.constrained.fmul %arg0, %arg0 towardzero ignore : f32
    %1 = llvm.intr.experimental.constrained.fmul %arg1, %arg1 towardzero ignore : vector<4xf32>
    llvm.return
  }
  llvm.func @experimental_constrained_fdiv(%arg0: f32, %arg1: vector<4xf32>) {
    %0 = llvm.intr.experimental.constrained.fdiv %arg0, %arg0 towardzero ignore : f32
    %1 = llvm.intr.experimental.constrained.fdiv %arg1, %arg1 towardzero ignore : vector<4xf32>
    llvm.return
  }
  llvm.func @experimental_constrained_frem(%arg0: f32, %arg1: vector<4xf32>) {
    %0 = llvm.intr.experimental.constrained.frem %arg0, %arg0 towardzero ignore : f32
    %1 = llvm.intr.experimental.constrained.frem %arg1, %arg1 towardzero ignore : vector<4xf32>
    llvm.return
  }
  llvm.func @experimental_constrained_fma(%arg0: f32, %arg1: vector<4xf32>) {
    %0 = llvm.intr.experimental.constrained.fma %arg0, %arg0, %arg0 towardzero ignore : f32
    %1 = llvm.intr.experimental.constrained.fma %arg1, %arg1, %arg1 towardzero ignore : vector<4xf32>
    llvm.return
  }
  llvm.func @masked_expand_compress_intrinsics(%arg0: !llvm.ptr, %arg1: vector<7xi1>, %arg2: vector<7xf32>) {
    %0 = "llvm.intr.masked.expandload"(%arg0, %arg1, %arg2) : (!llvm.ptr, vector<7xi1>, vector<7xf32>) -> vector<7xf32>
    "llvm.intr.masked.compressstore"(%0, %arg0, %arg1) : (vector<7xf32>, !llvm.ptr, vector<7xi1>) -> ()
    llvm.return
  }
  llvm.func @experimental_constrained_fpext(%arg0: f32, %arg1: vector<4xf32>) {
    %0 = llvm.intr.experimental.constrained.fpext %arg0 ignore : f32 to f64
    %1 = llvm.intr.experimental.constrained.fpext %arg0 maytrap : f32 to f64
    %2 = llvm.intr.experimental.constrained.fpext %arg0 strict : f32 to f64
    %3 = llvm.intr.experimental.constrained.fpext %arg1 strict : vector<4xf32> to vector<4xf64>
    llvm.return
  }
  llvm.func @masked_gather_scatter_intrinsics(%arg0: vector<7x!llvm.ptr>, %arg1: vector<7xi1>) {
    %0 = llvm.intr.masked.gather %arg0, %arg1 {alignment = 1 : i32} : (vector<7x!llvm.ptr>, vector<7xi1>) -> vector<7xf32>
    %1 = llvm.intr.masked.gather %arg0, %arg1, %0 {alignment = 1 : i32} : (vector<7x!llvm.ptr>, vector<7xi1>, vector<7xf32>) -> vector<7xf32>
    llvm.intr.masked.scatter %1, %arg0, %arg1 {alignment = 1 : i32} : vector<7xf32>, vector<7xi1> into vector<7x!llvm.ptr>
    llvm.return
  }
  llvm.func @experimental_constrained_uitofp(%arg0: i32, %arg1: vector<4xi32>) {
    %0 = llvm.intr.experimental.constrained.uitofp %arg0 towardzero ignore : i32 to f32
    %1 = llvm.intr.experimental.constrained.uitofp %arg0 tonearest maytrap : i32 to f32
    %2 = llvm.intr.experimental.constrained.uitofp %arg0 upward strict : i32 to f32
    %3 = llvm.intr.experimental.constrained.uitofp %arg0 downward ignore : i32 to f32
    %4 = llvm.intr.experimental.constrained.uitofp %arg0 tonearestaway ignore : i32 to f32
    %5 = llvm.intr.experimental.constrained.uitofp %arg1 upward strict : vector<4xi32> to vector<4xf32>
    llvm.return
  }
  llvm.func @experimental_constrained_sitofp(%arg0: i32, %arg1: vector<4xi32>) {
    %0 = llvm.intr.experimental.constrained.sitofp %arg0 towardzero ignore : i32 to f32
    %1 = llvm.intr.experimental.constrained.sitofp %arg0 tonearest maytrap : i32 to f32
    %2 = llvm.intr.experimental.constrained.sitofp %arg0 upward strict : i32 to f32
    %3 = llvm.intr.experimental.constrained.sitofp %arg0 downward ignore : i32 to f32
    %4 = llvm.intr.experimental.constrained.sitofp %arg0 tonearestaway ignore : i32 to f32
    %5 = llvm.intr.experimental.constrained.sitofp %arg1 upward strict : vector<4xi32> to vector<4xf32>
    llvm.return
  }
  llvm.func @experimental_constrained_fptrunc(%arg0: f64, %arg1: vector<4xf32>) {
    %0 = llvm.intr.experimental.constrained.fptrunc %arg0 towardzero ignore : f64 to f32
    %1 = llvm.intr.experimental.constrained.fptrunc %arg0 tonearest maytrap : f64 to f32
    %2 = llvm.intr.experimental.constrained.fptrunc %arg0 upward strict : f64 to f32
    %3 = llvm.intr.experimental.constrained.fptrunc %arg0 downward ignore : f64 to f32
    %4 = llvm.intr.experimental.constrained.fptrunc %arg0 tonearestaway ignore : f64 to f32
    %5 = llvm.intr.experimental.constrained.fptrunc %arg1 upward strict : vector<4xf32> to vector<4xf16>
    llvm.return
  }
  llvm.func @masked_load_store_intrinsics(%arg0: !llvm.ptr, %arg1: vector<7xi1>) {
    %0 = llvm.intr.masked.load %arg0, %arg1 {alignment = 1 : i32} : (!llvm.ptr, vector<7xi1>) -> vector<7xf32>
    %1 = llvm.intr.masked.load %arg0, %arg1 {alignment = 1 : i32, nontemporal} : (!llvm.ptr, vector<7xi1>) -> vector<7xf32>
    %2 = llvm.intr.masked.load %arg0, %arg1, %0 {alignment = 1 : i32} : (!llvm.ptr, vector<7xi1>, vector<7xf32>) -> vector<7xf32>
    llvm.intr.masked.store %1, %arg0, %arg1 {alignment = 1 : i32} : vector<7xf32>, vector<7xi1> into !llvm.ptr
    llvm.intr.masked.store %1, %arg0, %arg1 {alignment = 1 : i32, nontemporal} : vector<7xf32>, vector<7xi1> into !llvm.ptr
    llvm.return
  }
  llvm.func @vector_insert_extract(%arg0: vector<8xi32>, %arg1: vector<4xi32>, %arg2: vector<[4]xi32>) {
    %0 = llvm.intr.vector.insert %arg0, %arg2[0] : vector<8xi32> into vector<[4]xi32>
    %1 = llvm.intr.vector.insert %arg1, %arg2[0] : vector<4xi32> into vector<[4]xi32>
    %2 = llvm.intr.vector.insert %arg1, %1[4] : vector<4xi32> into vector<[4]xi32>
    %3 = llvm.intr.vector.insert %arg1, %arg0[4] : vector<4xi32> into vector<8xi32>
    %4 = llvm.intr.vector.extract %2[0] : vector<8xi32> from vector<[4]xi32>
    %5 = llvm.intr.vector.extract %2[0] : vector<4xi32> from vector<[4]xi32>
    %6 = llvm.intr.vector.extract %arg0[6] : vector<2xi32> from vector<8xi32>
    llvm.return
  }
  llvm.func @coro_resume(%arg0: !llvm.ptr) {
    llvm.intr.coro.resume %arg0 : !llvm.ptr
    llvm.return
  }
  llvm.func @ssa_copy(%arg0: f32) -> f32 {
    %0 = llvm.intr.ssa.copy %arg0 : f32
    llvm.return %0 : f32
  }
  llvm.func @is_constant(%arg0: i32) {
    %0 = "llvm.intr.is.constant"(%arg0) : (i32) -> i1
    llvm.return
  }
  llvm.func @coro_size() {
    %0 = llvm.intr.coro.size : i64
    %1 = llvm.intr.coro.size : i32
    llvm.return
  }
  llvm.func @coro_align() {
    %0 = llvm.intr.coro.align : i64
    %1 = llvm.intr.coro.align : i32
    llvm.return
  }
  llvm.func @coro_save(%arg0: !llvm.ptr) {
    %0 = llvm.intr.coro.save %arg0 : (!llvm.ptr) -> token
    llvm.return
  }
  llvm.func @ucmp(%arg0: i32, %arg1: i32) -> i2 {
    %0 = llvm.intr.ucmp(%arg0, %arg1) : (i32, i32) -> i2
    llvm.return %0 : i2
  }
  llvm.func @scmp(%arg0: i32, %arg1: i32) -> i2 {
    %0 = llvm.intr.scmp(%arg0, %arg1) : (i32, i32) -> i2
    llvm.return %0 : i2
  }
  llvm.func @fpclass_test(%arg0: f32) -> i1 {
    %0 = "llvm.intr.is.fpclass"(%arg0) <{bit = 0 : i32}> : (f32) -> i1
    llvm.return %0 : i1
  }
  llvm.func @addrpointerconversion_scalar(%arg0: !llvm.ptr) -> i64 {
    %0 = llvm.ptrtoaddr %arg0 : !llvm.ptr to i64
    llvm.return %0 : i64
  }
  llvm.func @llround_test(%arg0: f32, %arg1: f64) {
    %0 = llvm.intr.llround(%arg0) : (f32) -> i64
    %1 = llvm.intr.llround(%arg1) : (f64) -> i64
    llvm.return
  }
  llvm.func @ptrmask(%arg0: !llvm.ptr, %arg1: i64) -> !llvm.ptr {
    %0 = llvm.intr.ptrmask %arg0, %arg1 : (!llvm.ptr, i64) -> !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
  llvm.func @coro_promise(%arg0: !llvm.ptr, %arg1: i32, %arg2: i1) {
    %0 = llvm.intr.coro.promise %arg0, %arg1, %arg2 : (!llvm.ptr, i32, i1) -> !llvm.ptr
    llvm.return
  }
  llvm.func @exp_test(%arg0: f32, %arg1: vector<8xf32>) {
    %0 = llvm.intr.exp(%arg0) : (f32) -> f32
    %1 = llvm.intr.exp(%arg1) : (vector<8xf32>) -> vector<8xf32>
    llvm.return
  }
  llvm.func @log_test(%arg0: f32, %arg1: vector<8xf32>) {
    %0 = llvm.intr.log(%arg0) : (f32) -> f32
    %1 = llvm.intr.log(%arg1) : (vector<8xf32>) -> vector<8xf32>
    llvm.return
  }
  llvm.func @fabs_test(%arg0: f32, %arg1: vector<8xf32>) {
    %0 = llvm.intr.fabs(%arg0) : (f32) -> f32
    %1 = llvm.intr.fabs(%arg1) : (vector<8xf32>) -> vector<8xf32>
    llvm.return
  }
  llvm.func @sqrt_test(%arg0: f32, %arg1: vector<8xf32>) {
    %0 = llvm.intr.sqrt(%arg0) : (f32) -> f32
    %1 = llvm.intr.sqrt(%arg1) : (vector<8xf32>) -> vector<8xf32>
    llvm.return
  }
  llvm.func @ceil_test(%arg0: f32, %arg1: vector<8xf32>) {
    %0 = llvm.intr.ceil(%arg0) : (f32) -> f32
    %1 = llvm.intr.ceil(%arg1) : (vector<8xf32>) -> vector<8xf32>
    llvm.return
  }
  llvm.func @floor_test(%arg0: f32, %arg1: vector<8xf32>) {
    %0 = llvm.intr.floor(%arg0) : (f32) -> f32
    %1 = llvm.intr.floor(%arg1) : (vector<8xf32>) -> vector<8xf32>
    llvm.return
  }
  llvm.func @ctpop_test(%arg0: i32, %arg1: vector<8xi32>) {
    %0 = llvm.intr.ctpop(%arg0) : (i32) -> i32
    %1 = llvm.intr.ctpop(%arg1) : (vector<8xi32>) -> vector<8xi32>
    llvm.return
  }
  llvm.func @byteswap_test(%arg0: i32, %arg1: vector<8xi32>) {
    %0 = llvm.intr.bswap(%arg0) : (i32) -> i32
    %1 = llvm.intr.bswap(%arg1) : (vector<8xi32>) -> vector<8xi32>
    llvm.return
  }
  llvm.func @get_active_lane_mask(%arg0: i64, %arg1: i64) -> vector<7xi1> {
    %0 = llvm.intr.get.active.lane.mask %arg0, %arg1 : i64, i64 to vector<7xi1>
    llvm.return %0 : vector<7xi1>
  }
  llvm.func @fake_use(%arg0: i32, %arg1: !llvm.ptr) {
    llvm.intr.fake.use %arg0 : i32
    llvm.intr.fake.use %arg1 : !llvm.ptr
    llvm.intr.fake.use %arg0, %arg1 : i32, !llvm.ptr
    llvm.return
  }
  llvm.func @bitreverse_test(%arg0: i32, %arg1: vector<8xi32>) {
    %0 = llvm.intr.bitreverse(%arg0) : (i32) -> i32
    %1 = llvm.intr.bitreverse(%arg1) : (vector<8xi32>) -> vector<8xi32>
    llvm.return
  }
  llvm.func @arithmetic_fence_test(%arg0: f32, %arg1: vector<8xf32>) {
    %0 = llvm.intr.arithmetic.fence(%arg0) : (f32) -> f32
    %1 = llvm.intr.arithmetic.fence(%arg1) : (vector<8xf32>) -> vector<8xf32>
    llvm.return
  }
  llvm.func @ldexp_test(%arg0: f32, %arg1: vector<8xf32>, %arg2: i32) {
    %0 = llvm.intr.ldexp(%arg0, %arg2) : (f32, i32) -> f32
    %1 = llvm.intr.ldexp(%arg1, %arg2) : (vector<8xf32>, i32) -> vector<8xf32>
    llvm.return
  }
  llvm.func @frexp_test(%arg0: f32, %arg1: vector<8xf32>) {
    %0 = llvm.intr.frexp(%arg0) : (f32) -> !llvm.struct<(f32, i32)>
    %1 = llvm.intr.frexp(%arg1) : (vector<8xf32>) -> !llvm.struct<(vector<8xf32>, i32)>
    llvm.return
  }
  llvm.func @ctlz_test(%arg0: i32, %arg1: vector<8xi32>) {
    %0 = "llvm.intr.ctlz"(%arg0) <{is_zero_poison = false}> : (i32) -> i32
    %1 = "llvm.intr.ctlz"(%arg1) <{is_zero_poison = true}> : (vector<8xi32>) -> vector<8xi32>
    llvm.return
  }
  llvm.func @cttz_test(%arg0: i32, %arg1: vector<8xi32>) {
    %0 = "llvm.intr.cttz"(%arg0) <{is_zero_poison = false}> : (i32) -> i32
    %1 = "llvm.intr.cttz"(%arg1) <{is_zero_poison = true}> : (vector<8xi32>) -> vector<8xi32>
    llvm.return
  }
  llvm.func @abs_test(%arg0: i32, %arg1: vector<8xi32>) {
    %0 = "llvm.intr.abs"(%arg0) <{is_int_min_poison = false}> : (i32) -> i32
    %1 = "llvm.intr.abs"(%arg1) <{is_int_min_poison = true}> : (vector<8xi32>) -> vector<8xi32>
    llvm.return
  }
  llvm.func @pow_test(%arg0: f32, %arg1: f32, %arg2: vector<8xf32>, %arg3: vector<8xf32>) {
    %0 = llvm.intr.pow(%arg0, %arg1) : (f32, f32) -> f32
    %1 = llvm.intr.pow(%arg2, %arg3) : (vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    llvm.return
  }
  llvm.func @minnum_test(%arg0: f32, %arg1: f32, %arg2: vector<8xf32>, %arg3: vector<8xf32>) {
    %0 = llvm.intr.minnum(%arg0, %arg1) : (f32, f32) -> f32
    %1 = llvm.intr.minnum(%arg2, %arg3) : (vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, i32)> (f32, f32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "ops", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg136: f32, %arg137: f32, %arg138: i32, %arg139: i32):
    %177 = "llvm.fsub"(%arg136, %arg137) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    %178 = "llvm.sub"(%arg138, %arg139) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    %179 = "llvm.icmp"(%arg138, %178) <{predicate = 2 : i64}> : (i32, i32) -> i1
    %180 = "llvm.select"(%179, %arg138, %178) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, i32, i32) -> i32
    %181 = "llvm.sdiv"(%arg138, %arg139) : (i32, i32) -> i32
    %182 = "llvm.udiv"(%arg138, %arg139) : (i32, i32) -> i32
    %183 = "llvm.srem"(%arg138, %arg139) : (i32, i32) -> i32
    %184 = "llvm.urem"(%arg138, %arg139) : (i32, i32) -> i32
    %185 = "llvm.mlir.undef"() : () -> !llvm.struct<(f32, i32)>
    %186 = "llvm.insertvalue"(%185, %177) <{position = array<i64: 0>}> : (!llvm.struct<(f32, i32)>, f32) -> !llvm.struct<(f32, i32)>
    %187 = "llvm.insertvalue"(%186, %180) <{position = array<i64: 1>}> : (!llvm.struct<(f32, i32)>, i32) -> !llvm.struct<(f32, i32)>
    %188 = "llvm.fdiv"(%arg136, %arg137) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    %189 = "llvm.frem"(%arg136, %arg137) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    %190 = "llvm.and"(%arg138, %arg139) : (i32, i32) -> i32
    %191 = "llvm.or"(%arg138, %arg139) : (i32, i32) -> i32
    %192 = "llvm.xor"(%arg138, %arg139) : (i32, i32) -> i32
    %193 = "llvm.shl"(%arg138, %arg139) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    %194 = "llvm.lshr"(%arg138, %arg139) : (i32, i32) -> i32
    %195 = "llvm.ashr"(%arg138, %arg139) : (i32, i32) -> i32
    %196 = "llvm.fneg"(%arg136) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    "llvm.return"(%187) : (!llvm.struct<(f32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i64, vector<4xi32>, vector<4xi64>, !llvm.ptr) -> (), sym_name = "casts"}> ({
  ^bb0(%arg131: i32, %arg132: i64, %arg133: vector<4xi32>, %arg134: vector<4xi64>, %arg135: !llvm.ptr):
    %158 = "llvm.sext"(%arg131) : (i32) -> i56
    %159 = "llvm.zext"(%arg131) : (i32) -> i64
    %160 = "llvm.trunc"(%arg132) <{overflowFlags = 0 : i32}> : (i64) -> i56
    %161 = "llvm.sext"(%arg133) : (vector<4xi32>) -> vector<4xi56>
    %162 = "llvm.zext"(%arg133) : (vector<4xi32>) -> vector<4xi64>
    %163 = "llvm.trunc"(%arg134) <{overflowFlags = 0 : i32}> : (vector<4xi64>) -> vector<4xi56>
    %164 = "llvm.sitofp"(%arg131) : (i32) -> f32
    %165 = "llvm.uitofp"(%arg131) : (i32) -> f32
    %166 = "llvm.fptosi"(%165) : (f32) -> i32
    %167 = "llvm.fptoui"(%165) : (f32) -> i32
    %168 = "llvm.addrspacecast"(%arg135) : (!llvm.ptr) -> !llvm.ptr<2>
    %169 = "llvm.bitcast"(%arg132) : (i64) -> f64
    %170 = "llvm.bitcast"(%arg132) : (i64) -> !llvm.byte<64>
    %171 = "llvm.bitcast"(%170) : (!llvm.byte<64>) -> i64
    %172 = "llvm.bitcast"(%arg132) : (i64) -> !llvm.byte<8>
    %173 = "llvm.bitcast"(%170) : (!llvm.byte<64>) -> i32
    %174 = "llvm.bitcast"(%170) : (!llvm.byte<64>) -> !llvm.byte<8>
    %175 = "llvm.bitcast"(%170) : (!llvm.byte<64>) -> !llvm.ptr
    %176 = "llvm.bitcast"(%arg135) : (!llvm.ptr) -> !llvm.byte<8>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "hyperbolic_trig_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg129: f32, %arg130: vector<8xf32>):
    %152 = "llvm.intr.sinh"(%arg129) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %153 = "llvm.intr.sinh"(%arg130) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    %154 = "llvm.intr.cosh"(%arg129) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %155 = "llvm.intr.cosh"(%arg130) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    %156 = "llvm.intr.tanh"(%arg129) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %157 = "llvm.intr.tanh"(%arg130) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i16)>, linkage = #llvm.linkage<external>, sym_name = "expect_with_probability", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg128: i16):
    %150 = "llvm.mlir.constant"() <{value = 42 : i16}> : () -> i16
    %151 = "llvm.intr.expect.with.probability"(%arg128, %150) <{prob = 5.000000e-01 : f64}> : (i16, i16) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1)>, linkage = #llvm.linkage<external>, sym_name = "coro_suspend", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg127: i1):
    %146 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %147 = "llvm.mlir.zero"() : () -> !llvm.ptr
    %148 = "llvm.intr.coro.id"(%146, %147, %147, %147) : (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> token
    %149 = "llvm.intr.coro.suspend"(%148, %arg127) : (token, i1) -> i8
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "coro_begin", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg126: !llvm.ptr):
    %142 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %143 = "llvm.mlir.zero"() : () -> !llvm.ptr
    %144 = "llvm.intr.coro.id"(%142, %143, %143, %143) : (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> token
    %145 = "llvm.intr.coro.begin"(%144, %arg126) : (token, !llvm.ptr) -> !llvm.ptr
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "coro_free", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg125: !llvm.ptr):
    %138 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %139 = "llvm.mlir.zero"() : () -> !llvm.ptr
    %140 = "llvm.intr.coro.id"(%138, %139, %139, %139) : (i32, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> token
    %141 = "llvm.intr.coro.free"(%140, %arg125) : (token, !llvm.ptr) -> !llvm.ptr
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "trig_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg123: f32, %arg124: vector<8xf32>):
    %130 = "llvm.intr.sin"(%arg123) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %131 = "llvm.intr.sin"(%arg124) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    %132 = "llvm.intr.cos"(%arg123) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %133 = "llvm.intr.cos"(%arg124) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    %134 = "llvm.intr.tan"(%arg123) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %135 = "llvm.intr.tan"(%arg124) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    %136 = "llvm.intr.sincos"(%arg123) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> !llvm.struct<(f32, f32)>
    %137 = "llvm.intr.sincos"(%arg124) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> !llvm.struct<(vector<8xf32>, vector<8xf32>)>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "expect", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg122: i32):
    %128 = "llvm.mlir.constant"() <{value = 42 : i32}> : () -> i32
    %129 = "llvm.intr.expect"(%arg122, %128) : (i32, i32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "trap_intrinsics", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.intr.trap"() : () -> ()
    "llvm.intr.debugtrap"() : () -> ()
    "llvm.intr.ubsantrap"() <{failureKind = 1 : i8}> : () -> ()
    "llvm.intr.trap"() : () -> ()
    "llvm.intr.debugtrap"() : () -> ()
    "llvm.intr.ubsantrap"() <{failureKind = 1 : i8}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<4xf32>)>, linkage = #llvm.linkage<external>, sym_name = "experimental_constrained_fmuladd", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg120: f32, %arg121: vector<4xf32>):
    %126 = "llvm.intr.experimental.constrained.fmuladd"(%arg120, %arg120, %arg120) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (f32, f32, f32) -> f32
    %127 = "llvm.intr.experimental.constrained.fmuladd"(%arg121, %arg121, %arg121) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (vector<4xf32>, vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, alignment = 4 : i64, dso_local, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "tls_var", thread_local_, unnamed_addr = 0 : i64, value = 0 : i32, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "threadlocal_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %124 = "llvm.mlir.addressof"() <{global_name = @tls_var}> : () -> !llvm.ptr
    %125 = "llvm.intr.threadlocal.address"(%124) : (!llvm.ptr) -> !llvm.ptr
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<4xf32>, i32, f32)>, linkage = #llvm.linkage<external>, sym_name = "vect", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg117: vector<4xf32>, %arg118: i32, %arg119: f32):
    %121 = "llvm.extractelement"(%arg117, %arg118) : (vector<4xf32>, i32) -> f32
    %122 = "llvm.insertelement"(%arg117, %arg119, %arg118) : (vector<4xf32>, f32, i32) -> vector<4xf32>
    %123 = "llvm.shufflevector"(%arg117, %arg117) <{mask = array<i32: 0, 0, 0, 0, 7>}> : (vector<4xf32>, vector<4xf32>) -> vector<5xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "inv_trig_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg115: f32, %arg116: vector<8xf32>):
    %115 = "llvm.intr.asin"(%arg115) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %116 = "llvm.intr.asin"(%arg116) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    %117 = "llvm.intr.acos"(%arg115) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %118 = "llvm.intr.acos"(%arg116) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    %119 = "llvm.intr.atan"(%arg115) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %120 = "llvm.intr.atan"(%arg116) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f32, vector<8xf32>, ptr)>, linkage = #llvm.linkage<external>, sym_name = "intrinsics", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg111: f32, %arg112: f32, %arg113: vector<8xf32>, %arg114: !llvm.ptr):
    %111 = "llvm.intr.fmuladd"(%arg111, %arg112, %arg111) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32, f32) -> f32
    %112 = "llvm.intr.fmuladd"(%arg113, %arg113, %arg113) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %113 = "llvm.intr.fma"(%arg111, %arg112, %arg111) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32, f32) -> f32
    %114 = "llvm.intr.fma"(%arg113, %arg113, %arg113) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    "llvm.intr.prefetch"(%arg114) <{cache = 1 : i32, hint = 3 : i32, rw = 0 : i32}> : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i16, ptr, ptr, ptr, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "annotate_intrinsics", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg104: !llvm.ptr, %arg105: i16, %arg106: !llvm.ptr, %arg107: !llvm.ptr, %arg108: !llvm.ptr, %arg109: i32, %arg110: !llvm.ptr):
    "llvm.intr.var.annotation"(%arg104, %arg107, %arg108, %arg109, %arg110) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, i32, !llvm.ptr) -> ()
    %109 = "llvm.intr.ptr.annotation"(%arg106, %arg107, %arg108, %arg109, %arg110) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, i32, !llvm.ptr) -> !llvm.ptr
    %110 = "llvm.intr.annotation"(%arg105, %arg107, %arg108, %arg109) : (i16, !llvm.ptr, !llvm.ptr, i32) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "exp2_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg102: f32, %arg103: vector<8xf32>):
    %107 = "llvm.intr.exp2"(%arg102) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %108 = "llvm.intr.exp2"(%arg103) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "log2_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg100: f32, %arg101: vector<8xf32>):
    %105 = "llvm.intr.log2"(%arg100) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %106 = "llvm.intr.log2"(%arg101) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "exp10_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg98: f32, %arg99: vector<8xf32>):
    %103 = "llvm.intr.exp10"(%arg98) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %104 = "llvm.intr.exp10"(%arg99) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "log10_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg96: f32, %arg97: vector<8xf32>):
    %101 = "llvm.intr.log10"(%arg96) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %102 = "llvm.intr.log10"(%arg97) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i1)>, linkage = #llvm.linkage<external>, sym_name = "coro_end", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg94: !llvm.ptr, %arg95: i1):
    %99 = "llvm.mlir.none"() : () -> token
    %100 = "llvm.intr.coro.end"(%arg94, %arg95, %99) : (!llvm.ptr, i1, token) -> !llvm.void
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f32, vector<8xf32>, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "atan2_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg90: f32, %arg91: f32, %arg92: vector<8xf32>, %arg93: vector<8xf32>):
    %97 = "llvm.intr.atan2"(%arg90, %arg91) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    %98 = "llvm.intr.atan2"(%arg92, %arg93) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<4xf32>)>, linkage = #llvm.linkage<external>, sym_name = "experimental_constrained_fadd", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg88: f32, %arg89: vector<4xf32>):
    %95 = "llvm.intr.experimental.constrained.fadd"(%arg88, %arg88) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (f32, f32) -> f32
    %96 = "llvm.intr.experimental.constrained.fadd"(%arg89, %arg89) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<4xf32>)>, linkage = #llvm.linkage<external>, sym_name = "experimental_constrained_fsub", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg86: f32, %arg87: vector<4xf32>):
    %93 = "llvm.intr.experimental.constrained.fsub"(%arg86, %arg86) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (f32, f32) -> f32
    %94 = "llvm.intr.experimental.constrained.fsub"(%arg87, %arg87) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<4xf32>)>, linkage = #llvm.linkage<external>, sym_name = "experimental_constrained_fmul", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg84: f32, %arg85: vector<4xf32>):
    %91 = "llvm.intr.experimental.constrained.fmul"(%arg84, %arg84) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (f32, f32) -> f32
    %92 = "llvm.intr.experimental.constrained.fmul"(%arg85, %arg85) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<4xf32>)>, linkage = #llvm.linkage<external>, sym_name = "experimental_constrained_fdiv", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg82: f32, %arg83: vector<4xf32>):
    %89 = "llvm.intr.experimental.constrained.fdiv"(%arg82, %arg82) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (f32, f32) -> f32
    %90 = "llvm.intr.experimental.constrained.fdiv"(%arg83, %arg83) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<4xf32>)>, linkage = #llvm.linkage<external>, sym_name = "experimental_constrained_frem", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg80: f32, %arg81: vector<4xf32>):
    %87 = "llvm.intr.experimental.constrained.frem"(%arg80, %arg80) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (f32, f32) -> f32
    %88 = "llvm.intr.experimental.constrained.frem"(%arg81, %arg81) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<4xf32>)>, linkage = #llvm.linkage<external>, sym_name = "experimental_constrained_fma", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg78: f32, %arg79: vector<4xf32>):
    %85 = "llvm.intr.experimental.constrained.fma"(%arg78, %arg78, %arg78) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (f32, f32, f32) -> f32
    %86 = "llvm.intr.experimental.constrained.fma"(%arg79, %arg79, %arg79) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (vector<4xf32>, vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, vector<7xi1>, vector<7xf32>)>, linkage = #llvm.linkage<external>, sym_name = "masked_expand_compress_intrinsics", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg75: !llvm.ptr, %arg76: vector<7xi1>, %arg77: vector<7xf32>):
    %84 = "llvm.intr.masked.expandload"(%arg75, %arg76, %arg77) : (!llvm.ptr, vector<7xi1>, vector<7xf32>) -> vector<7xf32>
    "llvm.intr.masked.compressstore"(%84, %arg75, %arg76) : (vector<7xf32>, !llvm.ptr, vector<7xi1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<4xf32>)>, linkage = #llvm.linkage<external>, sym_name = "experimental_constrained_fpext", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg73: f32, %arg74: vector<4xf32>):
    %80 = "llvm.intr.experimental.constrained.fpext"(%arg73) <{fpExceptionBehavior = 0 : i64}> : (f32) -> f64
    %81 = "llvm.intr.experimental.constrained.fpext"(%arg73) <{fpExceptionBehavior = 1 : i64}> : (f32) -> f64
    %82 = "llvm.intr.experimental.constrained.fpext"(%arg73) <{fpExceptionBehavior = 2 : i64}> : (f32) -> f64
    %83 = "llvm.intr.experimental.constrained.fpext"(%arg74) <{fpExceptionBehavior = 2 : i64}> : (vector<4xf32>) -> vector<4xf64>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<7x!llvm.ptr>, vector<7xi1>)>, linkage = #llvm.linkage<external>, sym_name = "masked_gather_scatter_intrinsics", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg71: vector<7x!llvm.ptr>, %arg72: vector<7xi1>):
    %78 = "llvm.intr.masked.gather"(%arg71, %arg72) <{alignment = 1 : i32}> : (vector<7x!llvm.ptr>, vector<7xi1>) -> vector<7xf32>
    %79 = "llvm.intr.masked.gather"(%arg71, %arg72, %78) <{alignment = 1 : i32}> : (vector<7x!llvm.ptr>, vector<7xi1>, vector<7xf32>) -> vector<7xf32>
    "llvm.intr.masked.scatter"(%79, %arg71, %arg72) <{alignment = 1 : i32}> : (vector<7xf32>, vector<7x!llvm.ptr>, vector<7xi1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<4xi32>)>, linkage = #llvm.linkage<external>, sym_name = "experimental_constrained_uitofp", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg69: i32, %arg70: vector<4xi32>):
    %72 = "llvm.intr.experimental.constrained.uitofp"(%arg69) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (i32) -> f32
    %73 = "llvm.intr.experimental.constrained.uitofp"(%arg69) <{fpExceptionBehavior = 1 : i64, roundingmode = 1 : i64}> : (i32) -> f32
    %74 = "llvm.intr.experimental.constrained.uitofp"(%arg69) <{fpExceptionBehavior = 2 : i64, roundingmode = 2 : i64}> : (i32) -> f32
    %75 = "llvm.intr.experimental.constrained.uitofp"(%arg69) <{fpExceptionBehavior = 0 : i64, roundingmode = 3 : i64}> : (i32) -> f32
    %76 = "llvm.intr.experimental.constrained.uitofp"(%arg69) <{fpExceptionBehavior = 0 : i64, roundingmode = 4 : i64}> : (i32) -> f32
    %77 = "llvm.intr.experimental.constrained.uitofp"(%arg70) <{fpExceptionBehavior = 2 : i64, roundingmode = 2 : i64}> : (vector<4xi32>) -> vector<4xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<4xi32>)>, linkage = #llvm.linkage<external>, sym_name = "experimental_constrained_sitofp", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg67: i32, %arg68: vector<4xi32>):
    %66 = "llvm.intr.experimental.constrained.sitofp"(%arg67) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (i32) -> f32
    %67 = "llvm.intr.experimental.constrained.sitofp"(%arg67) <{fpExceptionBehavior = 1 : i64, roundingmode = 1 : i64}> : (i32) -> f32
    %68 = "llvm.intr.experimental.constrained.sitofp"(%arg67) <{fpExceptionBehavior = 2 : i64, roundingmode = 2 : i64}> : (i32) -> f32
    %69 = "llvm.intr.experimental.constrained.sitofp"(%arg67) <{fpExceptionBehavior = 0 : i64, roundingmode = 3 : i64}> : (i32) -> f32
    %70 = "llvm.intr.experimental.constrained.sitofp"(%arg67) <{fpExceptionBehavior = 0 : i64, roundingmode = 4 : i64}> : (i32) -> f32
    %71 = "llvm.intr.experimental.constrained.sitofp"(%arg68) <{fpExceptionBehavior = 2 : i64, roundingmode = 2 : i64}> : (vector<4xi32>) -> vector<4xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f64, vector<4xf32>)>, linkage = #llvm.linkage<external>, sym_name = "experimental_constrained_fptrunc", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg65: f64, %arg66: vector<4xf32>):
    %60 = "llvm.intr.experimental.constrained.fptrunc"(%arg65) <{fpExceptionBehavior = 0 : i64, roundingmode = 0 : i64}> : (f64) -> f32
    %61 = "llvm.intr.experimental.constrained.fptrunc"(%arg65) <{fpExceptionBehavior = 1 : i64, roundingmode = 1 : i64}> : (f64) -> f32
    %62 = "llvm.intr.experimental.constrained.fptrunc"(%arg65) <{fpExceptionBehavior = 2 : i64, roundingmode = 2 : i64}> : (f64) -> f32
    %63 = "llvm.intr.experimental.constrained.fptrunc"(%arg65) <{fpExceptionBehavior = 0 : i64, roundingmode = 3 : i64}> : (f64) -> f32
    %64 = "llvm.intr.experimental.constrained.fptrunc"(%arg65) <{fpExceptionBehavior = 0 : i64, roundingmode = 4 : i64}> : (f64) -> f32
    %65 = "llvm.intr.experimental.constrained.fptrunc"(%arg66) <{fpExceptionBehavior = 2 : i64, roundingmode = 2 : i64}> : (vector<4xf32>) -> vector<4xf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, vector<7xi1>)>, linkage = #llvm.linkage<external>, sym_name = "masked_load_store_intrinsics", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg63: !llvm.ptr, %arg64: vector<7xi1>):
    %57 = "llvm.intr.masked.load"(%arg63, %arg64) <{alignment = 1 : i32}> : (!llvm.ptr, vector<7xi1>) -> vector<7xf32>
    %58 = "llvm.intr.masked.load"(%arg63, %arg64) <{alignment = 1 : i32, nontemporal}> : (!llvm.ptr, vector<7xi1>) -> vector<7xf32>
    %59 = "llvm.intr.masked.load"(%arg63, %arg64, %57) <{alignment = 1 : i32}> : (!llvm.ptr, vector<7xi1>, vector<7xf32>) -> vector<7xf32>
    "llvm.intr.masked.store"(%58, %arg63, %arg64) <{alignment = 1 : i32}> : (vector<7xf32>, !llvm.ptr, vector<7xi1>) -> ()
    "llvm.intr.masked.store"(%58, %arg63, %arg64) <{alignment = 1 : i32, nontemporal}> : (vector<7xf32>, !llvm.ptr, vector<7xi1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<8xi32>, vector<4xi32>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "vector_insert_extract", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg60: vector<8xi32>, %arg61: vector<4xi32>, %arg62: vector<[4]xi32>):
    %50 = "llvm.intr.vector.insert"(%arg62, %arg60) <{pos = 0 : i64}> : (vector<[4]xi32>, vector<8xi32>) -> vector<[4]xi32>
    %51 = "llvm.intr.vector.insert"(%arg62, %arg61) <{pos = 0 : i64}> : (vector<[4]xi32>, vector<4xi32>) -> vector<[4]xi32>
    %52 = "llvm.intr.vector.insert"(%51, %arg61) <{pos = 4 : i64}> : (vector<[4]xi32>, vector<4xi32>) -> vector<[4]xi32>
    %53 = "llvm.intr.vector.insert"(%arg60, %arg61) <{pos = 4 : i64}> : (vector<8xi32>, vector<4xi32>) -> vector<8xi32>
    %54 = "llvm.intr.vector.extract"(%52) <{pos = 0 : i64}> : (vector<[4]xi32>) -> vector<8xi32>
    %55 = "llvm.intr.vector.extract"(%52) <{pos = 0 : i64}> : (vector<[4]xi32>) -> vector<4xi32>
    %56 = "llvm.intr.vector.extract"(%arg60) <{pos = 6 : i64}> : (vector<8xi32>) -> vector<2xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "coro_resume", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg59: !llvm.ptr):
    "llvm.intr.coro.resume"(%arg59) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "ssa_copy", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg58: f32):
    %49 = "llvm.intr.ssa.copy"(%arg58) : (f32) -> f32
    "llvm.return"(%49) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "is_constant", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg57: i32):
    %48 = "llvm.intr.is.constant"(%arg57) : (i32) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "coro_size", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %46 = "llvm.intr.coro.size"() : () -> i64
    %47 = "llvm.intr.coro.size"() : () -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "coro_align", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %44 = "llvm.intr.coro.align"() : () -> i64
    %45 = "llvm.intr.coro.align"() : () -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "coro_save", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg56: !llvm.ptr):
    %43 = "llvm.intr.coro.save"(%arg56) : (!llvm.ptr) -> token
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i2 (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "ucmp", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg54: i32, %arg55: i32):
    %42 = "llvm.intr.ucmp"(%arg54, %arg55) : (i32, i32) -> i2
    "llvm.return"(%42) : (i2) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i2 (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "scmp", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg52: i32, %arg53: i32):
    %41 = "llvm.intr.scmp"(%arg52, %arg53) : (i32, i32) -> i2
    "llvm.return"(%41) : (i2) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i1 (f32)>, linkage = #llvm.linkage<external>, sym_name = "fpclass_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg51: f32):
    %40 = "llvm.intr.is.fpclass"(%arg51) <{bit = 0 : i32}> : (f32) -> i1
    "llvm.return"(%40) : (i1) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 (ptr)>, linkage = #llvm.linkage<external>, sym_name = "addrpointerconversion_scalar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg50: !llvm.ptr):
    %39 = "llvm.ptrtoaddr"(%arg50) : (!llvm.ptr) -> i64
    "llvm.return"(%39) : (i64) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f64)>, linkage = #llvm.linkage<external>, sym_name = "llround_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg48: f32, %arg49: f64):
    %37 = "llvm.intr.llround"(%arg48) : (f32) -> i64
    %38 = "llvm.intr.llround"(%arg49) : (f64) -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr (ptr, i64)>, linkage = #llvm.linkage<external>, sym_name = "ptrmask", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg46: !llvm.ptr, %arg47: i64):
    %36 = "llvm.intr.ptrmask"(%arg46, %arg47) : (!llvm.ptr, i64) -> !llvm.ptr
    "llvm.return"(%36) : (!llvm.ptr) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "coro_promise", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg43: !llvm.ptr, %arg44: i32, %arg45: i1):
    %35 = "llvm.intr.coro.promise"(%arg43, %arg44, %arg45) : (!llvm.ptr, i32, i1) -> !llvm.ptr
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "exp_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg41: f32, %arg42: vector<8xf32>):
    %33 = "llvm.intr.exp"(%arg41) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %34 = "llvm.intr.exp"(%arg42) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "log_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg39: f32, %arg40: vector<8xf32>):
    %31 = "llvm.intr.log"(%arg39) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %32 = "llvm.intr.log"(%arg40) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "fabs_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg37: f32, %arg38: vector<8xf32>):
    %29 = "llvm.intr.fabs"(%arg37) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %30 = "llvm.intr.fabs"(%arg38) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "sqrt_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg35: f32, %arg36: vector<8xf32>):
    %27 = "llvm.intr.sqrt"(%arg35) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %28 = "llvm.intr.sqrt"(%arg36) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "ceil_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg33: f32, %arg34: vector<8xf32>):
    %25 = "llvm.intr.ceil"(%arg33) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %26 = "llvm.intr.ceil"(%arg34) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "floor_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg31: f32, %arg32: vector<8xf32>):
    %23 = "llvm.intr.floor"(%arg31) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %24 = "llvm.intr.floor"(%arg32) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "ctpop_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg29: i32, %arg30: vector<8xi32>):
    %21 = "llvm.intr.ctpop"(%arg29) : (i32) -> i32
    %22 = "llvm.intr.ctpop"(%arg30) : (vector<8xi32>) -> vector<8xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "byteswap_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg27: i32, %arg28: vector<8xi32>):
    %19 = "llvm.intr.bswap"(%arg27) : (i32) -> i32
    %20 = "llvm.intr.bswap"(%arg28) : (vector<8xi32>) -> vector<8xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<7xi1> (i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "get_active_lane_mask", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg25: i64, %arg26: i64):
    %18 = "llvm.intr.get.active.lane.mask"(%arg25, %arg26) : (i64, i64) -> vector<7xi1>
    "llvm.return"(%18) : (vector<7xi1>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "fake_use", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg23: i32, %arg24: !llvm.ptr):
    "llvm.intr.fake.use"(%arg23) : (i32) -> ()
    "llvm.intr.fake.use"(%arg24) : (!llvm.ptr) -> ()
    "llvm.intr.fake.use"(%arg23, %arg24) : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "bitreverse_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg21: i32, %arg22: vector<8xi32>):
    %16 = "llvm.intr.bitreverse"(%arg21) : (i32) -> i32
    %17 = "llvm.intr.bitreverse"(%arg22) : (vector<8xi32>) -> vector<8xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "arithmetic_fence_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg19: f32, %arg20: vector<8xf32>):
    %14 = "llvm.intr.arithmetic.fence"(%arg19) : (f32) -> f32
    %15 = "llvm.intr.arithmetic.fence"(%arg20) : (vector<8xf32>) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<8xf32>, i32)>, linkage = #llvm.linkage<external>, sym_name = "ldexp_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg16: f32, %arg17: vector<8xf32>, %arg18: i32):
    %12 = "llvm.intr.ldexp"(%arg16, %arg18) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, i32) -> f32
    %13 = "llvm.intr.ldexp"(%arg17, %arg18) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>, i32) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "frexp_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg14: f32, %arg15: vector<8xf32>):
    %10 = "llvm.intr.frexp"(%arg14) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> !llvm.struct<(f32, i32)>
    %11 = "llvm.intr.frexp"(%arg15) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> !llvm.struct<(vector<8xf32>, i32)>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "ctlz_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg12: i32, %arg13: vector<8xi32>):
    %8 = "llvm.intr.ctlz"(%arg12) <{is_zero_poison = false}> : (i32) -> i32
    %9 = "llvm.intr.ctlz"(%arg13) <{is_zero_poison = true}> : (vector<8xi32>) -> vector<8xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "cttz_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg10: i32, %arg11: vector<8xi32>):
    %6 = "llvm.intr.cttz"(%arg10) <{is_zero_poison = false}> : (i32) -> i32
    %7 = "llvm.intr.cttz"(%arg11) <{is_zero_poison = true}> : (vector<8xi32>) -> vector<8xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "abs_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg8: i32, %arg9: vector<8xi32>):
    %4 = "llvm.intr.abs"(%arg8) <{is_int_min_poison = false}> : (i32) -> i32
    %5 = "llvm.intr.abs"(%arg9) <{is_int_min_poison = true}> : (vector<8xi32>) -> vector<8xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f32, vector<8xf32>, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "pow_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: f32, %arg5: f32, %arg6: vector<8xf32>, %arg7: vector<8xf32>):
    %2 = "llvm.intr.pow"(%arg4, %arg5) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    %3 = "llvm.intr.pow"(%arg6, %arg7) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f32, vector<8xf32>, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "minnum_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: vector<8xf32>, %arg3: vector<8xf32>):
    %0 = "llvm.intr.minnum"(%arg0, %arg1) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    %1 = "llvm.intr.minnum"(%arg2, %arg3) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_41 {
            input: r#"#alias_scope_domain = #llvm.alias_scope_domain<id = distinct[0]<>, description = "The domain">
#alias_scope = #llvm.alias_scope<id = distinct[0]<>, domain = #alias_scope_domain, description = "The domain">
#alias_scope_domain2 = #llvm.alias_scope_domain<id = "domainid", description = "The domain">
#alias_scope2 = #llvm.alias_scope<id = "stringid", domain = #alias_scope_domain2, description = "The domain">

llvm.func @maximum_test(%arg0: f32, %arg1: f32, %arg2: vector<8xf32>, %arg3: vector<8xf32>) {
  "llvm.intr.maximum"(%arg0, %arg1) : (f32, f32) -> f32
  "llvm.intr.maximum"(%arg2, %arg3) : (vector<8xf32>, vector<8xf32>) -> vector<8xf32>
  llvm.return
}

llvm.func @minimum_test(%arg0: f32, %arg1: f32, %arg2: vector<8xf32>, %arg3: vector<8xf32>) {
  "llvm.intr.minimum"(%arg0, %arg1) : (f32, f32) -> f32
  "llvm.intr.minimum"(%arg2, %arg3) : (vector<8xf32>, vector<8xf32>) -> vector<8xf32>
  llvm.return
}

llvm.func @sadd_sat_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
  "llvm.intr.sadd.sat"(%arg0, %arg1) : (i32, i32) -> i32
  "llvm.intr.sadd.sat"(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> vector<8xi32>
  llvm.return
}

llvm.func @uadd_sat_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
  "llvm.intr.uadd.sat"(%arg0, %arg1) : (i32, i32) -> i32
  "llvm.intr.uadd.sat"(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> vector<8xi32>
  llvm.return
}

llvm.func @ssub_sat_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
  "llvm.intr.ssub.sat"(%arg0, %arg1) : (i32, i32) -> i32
  "llvm.intr.ssub.sat"(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> vector<8xi32>
  llvm.return
}

llvm.func @usub_sat_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
  "llvm.intr.usub.sat"(%arg0, %arg1) : (i32, i32) -> i32
  "llvm.intr.usub.sat"(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> vector<8xi32>
  llvm.return
}

llvm.func @sshl_sat_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
  "llvm.intr.sshl.sat"(%arg0, %arg1) : (i32, i32) -> i32
  "llvm.intr.sshl.sat"(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> vector<8xi32>
  llvm.return
}

llvm.func @ushl_sat_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
  "llvm.intr.ushl.sat"(%arg0, %arg1) : (i32, i32) -> i32
  "llvm.intr.ushl.sat"(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> vector<8xi32>
  llvm.return
}

llvm.func @fshl_test(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: vector<8xi32>, %arg4: vector<8xi32>, %arg5: vector<8xi32>) {
  "llvm.intr.fshl"(%arg0, %arg1, %arg2) : (i32, i32, i32) -> i32
  "llvm.intr.fshl"(%arg3, %arg4, %arg5) : (vector<8xi32>, vector<8xi32>, vector<8xi32>) -> vector<8xi32>
  llvm.return
}

llvm.func @fshr_test(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: vector<8xi32>, %arg4: vector<8xi32>, %arg5: vector<8xi32>) {
  "llvm.intr.fshr"(%arg0, %arg1, %arg2) : (i32, i32, i32) -> i32
  "llvm.intr.fshr"(%arg3, %arg4, %arg5) : (vector<8xi32>, vector<8xi32>, vector<8xi32>) -> vector<8xi32>
  llvm.return
}

llvm.func @rint_test(%arg0 : f32, %arg1 : f64, %arg2 : vector<8xf32>, %arg3 : vector<8xf64>) {
  "llvm.intr.rint"(%arg0) : (f32) -> f32
  "llvm.intr.rint"(%arg1) : (f64) -> f64
  "llvm.intr.rint"(%arg2) : (vector<8xf32>) -> vector<8xf32>
  "llvm.intr.rint"(%arg3) : (vector<8xf64>) -> vector<8xf64>
  llvm.return
}

llvm.func @sadd_with_overflow_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
  "llvm.intr.sadd.with.overflow"(%arg0, %arg1) : (i32, i32) -> !llvm.struct<(i32, i1)>
  "llvm.intr.sadd.with.overflow"(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> !llvm.struct<(vector<8xi32>, vector<8xi1>)>
  llvm.return
}

llvm.func @uadd_with_overflow_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
  "llvm.intr.uadd.with.overflow"(%arg0, %arg1) : (i32, i32) -> !llvm.struct<(i32, i1)>
  "llvm.intr.uadd.with.overflow"(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> !llvm.struct<(vector<8xi32>, vector<8xi1>)>
  llvm.return
}

llvm.func @ssub_with_overflow_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
  "llvm.intr.ssub.with.overflow"(%arg0, %arg1) : (i32, i32) -> !llvm.struct<(i32, i1)>
  "llvm.intr.ssub.with.overflow"(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> !llvm.struct<(vector<8xi32>, vector<8xi1>)>
  llvm.return
}

llvm.func @usub_with_overflow_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
  "llvm.intr.usub.with.overflow"(%arg0, %arg1) : (i32, i32) -> !llvm.struct<(i32, i1)>
  "llvm.intr.usub.with.overflow"(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> !llvm.struct<(vector<8xi32>, vector<8xi1>)>
  llvm.return
}

llvm.func @smul_with_overflow_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
  "llvm.intr.smul.with.overflow"(%arg0, %arg1) : (i32, i32) -> !llvm.struct<(i32, i1)>
  "llvm.intr.smul.with.overflow"(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> !llvm.struct<(vector<8xi32>, vector<8xi1>)>
  llvm.return
}

llvm.func @umul_with_overflow_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
  "llvm.intr.umul.with.overflow"(%arg0, %arg1) : (i32, i32) -> !llvm.struct<(i32, i1)>
  "llvm.intr.umul.with.overflow"(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> !llvm.struct<(vector<8xi32>, vector<8xi1>)>
  llvm.return
}

llvm.func @nearbyint_test(%arg0 : f32, %arg1 : f64, %arg2 : vector<8xf32>, %arg3 : vector<8xf64>) {
  "llvm.intr.nearbyint"(%arg0) : (f32) -> f32
  "llvm.intr.nearbyint"(%arg1) : (f64) -> f64
  "llvm.intr.nearbyint"(%arg2) : (vector<8xf32>) -> vector<8xf32>
  "llvm.intr.nearbyint"(%arg3) : (vector<8xf64>) -> vector<8xf64>
  llvm.return
}

llvm.func @llrint_test(%arg0 : f32, %arg1 : f64,
                       %arg2 : vector<2xf32>, %arg3 : vector<2xf64>) {
  "llvm.intr.llrint"(%arg0) : (f32) -> i64
  "llvm.intr.llrint"(%arg1) : (f64) -> i64
  "llvm.intr.llrint"(%arg2) : (vector<2xf32>) -> vector<2xi64>
  "llvm.intr.llrint"(%arg3) : (vector<2xf64>) -> vector<2xi64>
  llvm.return
}

llvm.func @vector_deinterleave2(%vec1: vector<4xf64>, %vec2: vector<[8]xi32>) {
  %0 = "llvm.intr.vector.deinterleave2" (%vec1) :
              (vector<4xf64>) -> !llvm.struct<(vector<2xf64>, vector<2xf64>)>
  %1 = "llvm.intr.vector.deinterleave2" (%vec2) :
              (vector<[8]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>)>
  llvm.return
}

llvm.func @lrint_test(%arg0 : f32, %arg1 : f64,
                      %arg2 : vector<2xf32>, %arg3 : vector<2xf64>) {
  "llvm.intr.lrint"(%arg0) : (f32) -> i32
  "llvm.intr.lrint"(%arg0) : (f32) -> i64
  "llvm.intr.lrint"(%arg1) : (f64) -> i32
  "llvm.intr.lrint"(%arg1) : (f64) -> i64
  "llvm.intr.lrint"(%arg2) : (vector<2xf32>) -> vector<2xi32>
  "llvm.intr.lrint"(%arg3) : (vector<2xf64>) -> vector<2xi32>
  "llvm.intr.lrint"(%arg2) : (vector<2xf32>) -> vector<2xi64>
  "llvm.intr.lrint"(%arg3) : (vector<2xf64>) -> vector<2xi64>
  llvm.return
}

llvm.func @lround_test(%arg0 : f32, %arg1 : f64,
                       %arg2 : vector<2xf32>, %arg3 : vector<2xf64>) {
  "llvm.intr.lround"(%arg0) : (f32) -> i32
  "llvm.intr.lround"(%arg0) : (f32) -> i64
  "llvm.intr.lround"(%arg1) : (f64) -> i32
  "llvm.intr.lround"(%arg1) : (f64) -> i64
  "llvm.intr.lround"(%arg2) : (vector<2xf32>) -> vector<2xi32>
  "llvm.intr.lround"(%arg3) : (vector<2xf64>) -> vector<2xi32>
  "llvm.intr.lround"(%arg2) : (vector<2xf32>) -> vector<2xi64>
  "llvm.intr.lround"(%arg3) : (vector<2xf64>) -> vector<2xi64>
  llvm.return
}

func.func @vector_interleave2(%vec1: vector<[4]xf16>, %vec2 : vector<[4]xf16>) {
  %0 = "llvm.intr.vector.interleave2"(%vec1, %vec2) : (vector<[4]xf16>, vector<[4]xf16>) -> vector<[8]xf16>
  return
}
"#,
            custom: r#"module {
  llvm.func @maximum_test(%arg0: f32, %arg1: f32, %arg2: vector<8xf32>, %arg3: vector<8xf32>) {
    %0 = llvm.intr.maximum(%arg0, %arg1) : (f32, f32) -> f32
    %1 = llvm.intr.maximum(%arg2, %arg3) : (vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    llvm.return
  }
  llvm.func @minimum_test(%arg0: f32, %arg1: f32, %arg2: vector<8xf32>, %arg3: vector<8xf32>) {
    %0 = llvm.intr.minimum(%arg0, %arg1) : (f32, f32) -> f32
    %1 = llvm.intr.minimum(%arg2, %arg3) : (vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    llvm.return
  }
  llvm.func @sadd_sat_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
    %0 = llvm.intr.sadd.sat(%arg0, %arg1) : (i32, i32) -> i32
    %1 = llvm.intr.sadd.sat(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> vector<8xi32>
    llvm.return
  }
  llvm.func @uadd_sat_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
    %0 = llvm.intr.uadd.sat(%arg0, %arg1) : (i32, i32) -> i32
    %1 = llvm.intr.uadd.sat(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> vector<8xi32>
    llvm.return
  }
  llvm.func @ssub_sat_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
    %0 = llvm.intr.ssub.sat(%arg0, %arg1) : (i32, i32) -> i32
    %1 = llvm.intr.ssub.sat(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> vector<8xi32>
    llvm.return
  }
  llvm.func @usub_sat_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
    %0 = llvm.intr.usub.sat(%arg0, %arg1) : (i32, i32) -> i32
    %1 = llvm.intr.usub.sat(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> vector<8xi32>
    llvm.return
  }
  llvm.func @sshl_sat_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
    %0 = llvm.intr.sshl.sat(%arg0, %arg1) : (i32, i32) -> i32
    %1 = llvm.intr.sshl.sat(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> vector<8xi32>
    llvm.return
  }
  llvm.func @ushl_sat_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
    %0 = llvm.intr.ushl.sat(%arg0, %arg1) : (i32, i32) -> i32
    %1 = llvm.intr.ushl.sat(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> vector<8xi32>
    llvm.return
  }
  llvm.func @fshl_test(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: vector<8xi32>, %arg4: vector<8xi32>, %arg5: vector<8xi32>) {
    %0 = llvm.intr.fshl(%arg0, %arg1, %arg2) : (i32, i32, i32) -> i32
    %1 = llvm.intr.fshl(%arg3, %arg4, %arg5) : (vector<8xi32>, vector<8xi32>, vector<8xi32>) -> vector<8xi32>
    llvm.return
  }
  llvm.func @fshr_test(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: vector<8xi32>, %arg4: vector<8xi32>, %arg5: vector<8xi32>) {
    %0 = llvm.intr.fshr(%arg0, %arg1, %arg2) : (i32, i32, i32) -> i32
    %1 = llvm.intr.fshr(%arg3, %arg4, %arg5) : (vector<8xi32>, vector<8xi32>, vector<8xi32>) -> vector<8xi32>
    llvm.return
  }
  llvm.func @rint_test(%arg0: f32, %arg1: f64, %arg2: vector<8xf32>, %arg3: vector<8xf64>) {
    %0 = llvm.intr.rint(%arg0) : (f32) -> f32
    %1 = llvm.intr.rint(%arg1) : (f64) -> f64
    %2 = llvm.intr.rint(%arg2) : (vector<8xf32>) -> vector<8xf32>
    %3 = llvm.intr.rint(%arg3) : (vector<8xf64>) -> vector<8xf64>
    llvm.return
  }
  llvm.func @sadd_with_overflow_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
    %0 = "llvm.intr.sadd.with.overflow"(%arg0, %arg1) : (i32, i32) -> !llvm.struct<(i32, i1)>
    %1 = "llvm.intr.sadd.with.overflow"(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> !llvm.struct<(vector<8xi32>, vector<8xi1>)>
    llvm.return
  }
  llvm.func @uadd_with_overflow_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
    %0 = "llvm.intr.uadd.with.overflow"(%arg0, %arg1) : (i32, i32) -> !llvm.struct<(i32, i1)>
    %1 = "llvm.intr.uadd.with.overflow"(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> !llvm.struct<(vector<8xi32>, vector<8xi1>)>
    llvm.return
  }
  llvm.func @ssub_with_overflow_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
    %0 = "llvm.intr.ssub.with.overflow"(%arg0, %arg1) : (i32, i32) -> !llvm.struct<(i32, i1)>
    %1 = "llvm.intr.ssub.with.overflow"(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> !llvm.struct<(vector<8xi32>, vector<8xi1>)>
    llvm.return
  }
  llvm.func @usub_with_overflow_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
    %0 = "llvm.intr.usub.with.overflow"(%arg0, %arg1) : (i32, i32) -> !llvm.struct<(i32, i1)>
    %1 = "llvm.intr.usub.with.overflow"(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> !llvm.struct<(vector<8xi32>, vector<8xi1>)>
    llvm.return
  }
  llvm.func @smul_with_overflow_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
    %0 = "llvm.intr.smul.with.overflow"(%arg0, %arg1) : (i32, i32) -> !llvm.struct<(i32, i1)>
    %1 = "llvm.intr.smul.with.overflow"(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> !llvm.struct<(vector<8xi32>, vector<8xi1>)>
    llvm.return
  }
  llvm.func @umul_with_overflow_test(%arg0: i32, %arg1: i32, %arg2: vector<8xi32>, %arg3: vector<8xi32>) {
    %0 = "llvm.intr.umul.with.overflow"(%arg0, %arg1) : (i32, i32) -> !llvm.struct<(i32, i1)>
    %1 = "llvm.intr.umul.with.overflow"(%arg2, %arg3) : (vector<8xi32>, vector<8xi32>) -> !llvm.struct<(vector<8xi32>, vector<8xi1>)>
    llvm.return
  }
  llvm.func @nearbyint_test(%arg0: f32, %arg1: f64, %arg2: vector<8xf32>, %arg3: vector<8xf64>) {
    %0 = llvm.intr.nearbyint(%arg0) : (f32) -> f32
    %1 = llvm.intr.nearbyint(%arg1) : (f64) -> f64
    %2 = llvm.intr.nearbyint(%arg2) : (vector<8xf32>) -> vector<8xf32>
    %3 = llvm.intr.nearbyint(%arg3) : (vector<8xf64>) -> vector<8xf64>
    llvm.return
  }
  llvm.func @llrint_test(%arg0: f32, %arg1: f64, %arg2: vector<2xf32>, %arg3: vector<2xf64>) {
    %0 = llvm.intr.llrint(%arg0) : (f32) -> i64
    %1 = llvm.intr.llrint(%arg1) : (f64) -> i64
    %2 = llvm.intr.llrint(%arg2) : (vector<2xf32>) -> vector<2xi64>
    %3 = llvm.intr.llrint(%arg3) : (vector<2xf64>) -> vector<2xi64>
    llvm.return
  }
  llvm.func @vector_deinterleave2(%arg0: vector<4xf64>, %arg1: vector<[8]xi32>) {
    %0 = "llvm.intr.vector.deinterleave2"(%arg0) : (vector<4xf64>) -> !llvm.struct<(vector<2xf64>, vector<2xf64>)>
    %1 = "llvm.intr.vector.deinterleave2"(%arg1) : (vector<[8]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>)>
    llvm.return
  }
  llvm.func @lrint_test(%arg0: f32, %arg1: f64, %arg2: vector<2xf32>, %arg3: vector<2xf64>) {
    %0 = llvm.intr.lrint(%arg0) : (f32) -> i32
    %1 = llvm.intr.lrint(%arg0) : (f32) -> i64
    %2 = llvm.intr.lrint(%arg1) : (f64) -> i32
    %3 = llvm.intr.lrint(%arg1) : (f64) -> i64
    %4 = llvm.intr.lrint(%arg2) : (vector<2xf32>) -> vector<2xi32>
    %5 = llvm.intr.lrint(%arg3) : (vector<2xf64>) -> vector<2xi32>
    %6 = llvm.intr.lrint(%arg2) : (vector<2xf32>) -> vector<2xi64>
    %7 = llvm.intr.lrint(%arg3) : (vector<2xf64>) -> vector<2xi64>
    llvm.return
  }
  llvm.func @lround_test(%arg0: f32, %arg1: f64, %arg2: vector<2xf32>, %arg3: vector<2xf64>) {
    %0 = llvm.intr.lround(%arg0) : (f32) -> i32
    %1 = llvm.intr.lround(%arg0) : (f32) -> i64
    %2 = llvm.intr.lround(%arg1) : (f64) -> i32
    %3 = llvm.intr.lround(%arg1) : (f64) -> i64
    %4 = llvm.intr.lround(%arg2) : (vector<2xf32>) -> vector<2xi32>
    %5 = llvm.intr.lround(%arg3) : (vector<2xf64>) -> vector<2xi32>
    %6 = llvm.intr.lround(%arg2) : (vector<2xf32>) -> vector<2xi64>
    %7 = llvm.intr.lround(%arg3) : (vector<2xf64>) -> vector<2xi64>
    llvm.return
  }
  func.func @vector_interleave2(%arg0: vector<[4]xf16>, %arg1: vector<[4]xf16>) {
    %0 = "llvm.intr.vector.interleave2"(%arg0, %arg1) : (vector<[4]xf16>, vector<[4]xf16>) -> vector<[8]xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f32, vector<8xf32>, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "maximum_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg88: f32, %arg89: f32, %arg90: vector<8xf32>, %arg91: vector<8xf32>):
    %61 = "llvm.intr.maximum"(%arg88, %arg89) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    %62 = "llvm.intr.maximum"(%arg90, %arg91) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f32, vector<8xf32>, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "minimum_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg84: f32, %arg85: f32, %arg86: vector<8xf32>, %arg87: vector<8xf32>):
    %59 = "llvm.intr.minimum"(%arg84, %arg85) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    %60 = "llvm.intr.minimum"(%arg86, %arg87) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, vector<8xi32>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "sadd_sat_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg80: i32, %arg81: i32, %arg82: vector<8xi32>, %arg83: vector<8xi32>):
    %57 = "llvm.intr.sadd.sat"(%arg80, %arg81) : (i32, i32) -> i32
    %58 = "llvm.intr.sadd.sat"(%arg82, %arg83) : (vector<8xi32>, vector<8xi32>) -> vector<8xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, vector<8xi32>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "uadd_sat_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg76: i32, %arg77: i32, %arg78: vector<8xi32>, %arg79: vector<8xi32>):
    %55 = "llvm.intr.uadd.sat"(%arg76, %arg77) : (i32, i32) -> i32
    %56 = "llvm.intr.uadd.sat"(%arg78, %arg79) : (vector<8xi32>, vector<8xi32>) -> vector<8xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, vector<8xi32>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "ssub_sat_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg72: i32, %arg73: i32, %arg74: vector<8xi32>, %arg75: vector<8xi32>):
    %53 = "llvm.intr.ssub.sat"(%arg72, %arg73) : (i32, i32) -> i32
    %54 = "llvm.intr.ssub.sat"(%arg74, %arg75) : (vector<8xi32>, vector<8xi32>) -> vector<8xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, vector<8xi32>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "usub_sat_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg68: i32, %arg69: i32, %arg70: vector<8xi32>, %arg71: vector<8xi32>):
    %51 = "llvm.intr.usub.sat"(%arg68, %arg69) : (i32, i32) -> i32
    %52 = "llvm.intr.usub.sat"(%arg70, %arg71) : (vector<8xi32>, vector<8xi32>) -> vector<8xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, vector<8xi32>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "sshl_sat_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg64: i32, %arg65: i32, %arg66: vector<8xi32>, %arg67: vector<8xi32>):
    %49 = "llvm.intr.sshl.sat"(%arg64, %arg65) : (i32, i32) -> i32
    %50 = "llvm.intr.sshl.sat"(%arg66, %arg67) : (vector<8xi32>, vector<8xi32>) -> vector<8xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, vector<8xi32>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "ushl_sat_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg60: i32, %arg61: i32, %arg62: vector<8xi32>, %arg63: vector<8xi32>):
    %47 = "llvm.intr.ushl.sat"(%arg60, %arg61) : (i32, i32) -> i32
    %48 = "llvm.intr.ushl.sat"(%arg62, %arg63) : (vector<8xi32>, vector<8xi32>) -> vector<8xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, vector<8xi32>, vector<8xi32>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "fshl_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg54: i32, %arg55: i32, %arg56: i32, %arg57: vector<8xi32>, %arg58: vector<8xi32>, %arg59: vector<8xi32>):
    %45 = "llvm.intr.fshl"(%arg54, %arg55, %arg56) : (i32, i32, i32) -> i32
    %46 = "llvm.intr.fshl"(%arg57, %arg58, %arg59) : (vector<8xi32>, vector<8xi32>, vector<8xi32>) -> vector<8xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, vector<8xi32>, vector<8xi32>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "fshr_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg48: i32, %arg49: i32, %arg50: i32, %arg51: vector<8xi32>, %arg52: vector<8xi32>, %arg53: vector<8xi32>):
    %43 = "llvm.intr.fshr"(%arg48, %arg49, %arg50) : (i32, i32, i32) -> i32
    %44 = "llvm.intr.fshr"(%arg51, %arg52, %arg53) : (vector<8xi32>, vector<8xi32>, vector<8xi32>) -> vector<8xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f64, vector<8xf32>, vector<8xf64>)>, linkage = #llvm.linkage<external>, sym_name = "rint_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg44: f32, %arg45: f64, %arg46: vector<8xf32>, %arg47: vector<8xf64>):
    %39 = "llvm.intr.rint"(%arg44) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %40 = "llvm.intr.rint"(%arg45) <{fastmathFlags = #llvm.fastmath<none>}> : (f64) -> f64
    %41 = "llvm.intr.rint"(%arg46) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    %42 = "llvm.intr.rint"(%arg47) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf64>) -> vector<8xf64>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, vector<8xi32>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "sadd_with_overflow_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg40: i32, %arg41: i32, %arg42: vector<8xi32>, %arg43: vector<8xi32>):
    %37 = "llvm.intr.sadd.with.overflow"(%arg40, %arg41) : (i32, i32) -> !llvm.struct<(i32, i1)>
    %38 = "llvm.intr.sadd.with.overflow"(%arg42, %arg43) : (vector<8xi32>, vector<8xi32>) -> !llvm.struct<(vector<8xi32>, vector<8xi1>)>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, vector<8xi32>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "uadd_with_overflow_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg36: i32, %arg37: i32, %arg38: vector<8xi32>, %arg39: vector<8xi32>):
    %35 = "llvm.intr.uadd.with.overflow"(%arg36, %arg37) : (i32, i32) -> !llvm.struct<(i32, i1)>
    %36 = "llvm.intr.uadd.with.overflow"(%arg38, %arg39) : (vector<8xi32>, vector<8xi32>) -> !llvm.struct<(vector<8xi32>, vector<8xi1>)>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, vector<8xi32>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "ssub_with_overflow_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg32: i32, %arg33: i32, %arg34: vector<8xi32>, %arg35: vector<8xi32>):
    %33 = "llvm.intr.ssub.with.overflow"(%arg32, %arg33) : (i32, i32) -> !llvm.struct<(i32, i1)>
    %34 = "llvm.intr.ssub.with.overflow"(%arg34, %arg35) : (vector<8xi32>, vector<8xi32>) -> !llvm.struct<(vector<8xi32>, vector<8xi1>)>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, vector<8xi32>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "usub_with_overflow_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg28: i32, %arg29: i32, %arg30: vector<8xi32>, %arg31: vector<8xi32>):
    %31 = "llvm.intr.usub.with.overflow"(%arg28, %arg29) : (i32, i32) -> !llvm.struct<(i32, i1)>
    %32 = "llvm.intr.usub.with.overflow"(%arg30, %arg31) : (vector<8xi32>, vector<8xi32>) -> !llvm.struct<(vector<8xi32>, vector<8xi1>)>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, vector<8xi32>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "smul_with_overflow_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg24: i32, %arg25: i32, %arg26: vector<8xi32>, %arg27: vector<8xi32>):
    %29 = "llvm.intr.smul.with.overflow"(%arg24, %arg25) : (i32, i32) -> !llvm.struct<(i32, i1)>
    %30 = "llvm.intr.smul.with.overflow"(%arg26, %arg27) : (vector<8xi32>, vector<8xi32>) -> !llvm.struct<(vector<8xi32>, vector<8xi1>)>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, vector<8xi32>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "umul_with_overflow_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg20: i32, %arg21: i32, %arg22: vector<8xi32>, %arg23: vector<8xi32>):
    %27 = "llvm.intr.umul.with.overflow"(%arg20, %arg21) : (i32, i32) -> !llvm.struct<(i32, i1)>
    %28 = "llvm.intr.umul.with.overflow"(%arg22, %arg23) : (vector<8xi32>, vector<8xi32>) -> !llvm.struct<(vector<8xi32>, vector<8xi1>)>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f64, vector<8xf32>, vector<8xf64>)>, linkage = #llvm.linkage<external>, sym_name = "nearbyint_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg16: f32, %arg17: f64, %arg18: vector<8xf32>, %arg19: vector<8xf64>):
    %23 = "llvm.intr.nearbyint"(%arg16) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    %24 = "llvm.intr.nearbyint"(%arg17) <{fastmathFlags = #llvm.fastmath<none>}> : (f64) -> f64
    %25 = "llvm.intr.nearbyint"(%arg18) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf32>) -> vector<8xf32>
    %26 = "llvm.intr.nearbyint"(%arg19) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<8xf64>) -> vector<8xf64>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f64, vector<2xf32>, vector<2xf64>)>, linkage = #llvm.linkage<external>, sym_name = "llrint_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg12: f32, %arg13: f64, %arg14: vector<2xf32>, %arg15: vector<2xf64>):
    %19 = "llvm.intr.llrint"(%arg12) : (f32) -> i64
    %20 = "llvm.intr.llrint"(%arg13) : (f64) -> i64
    %21 = "llvm.intr.llrint"(%arg14) : (vector<2xf32>) -> vector<2xi64>
    %22 = "llvm.intr.llrint"(%arg15) : (vector<2xf64>) -> vector<2xi64>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<4xf64>, vector<[8]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "vector_deinterleave2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg10: vector<4xf64>, %arg11: vector<[8]xi32>):
    %17 = "llvm.intr.vector.deinterleave2"(%arg10) : (vector<4xf64>) -> !llvm.struct<(vector<2xf64>, vector<2xf64>)>
    %18 = "llvm.intr.vector.deinterleave2"(%arg11) : (vector<[8]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>)>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f64, vector<2xf32>, vector<2xf64>)>, linkage = #llvm.linkage<external>, sym_name = "lrint_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: f32, %arg7: f64, %arg8: vector<2xf32>, %arg9: vector<2xf64>):
    %9 = "llvm.intr.lrint"(%arg6) : (f32) -> i32
    %10 = "llvm.intr.lrint"(%arg6) : (f32) -> i64
    %11 = "llvm.intr.lrint"(%arg7) : (f64) -> i32
    %12 = "llvm.intr.lrint"(%arg7) : (f64) -> i64
    %13 = "llvm.intr.lrint"(%arg8) : (vector<2xf32>) -> vector<2xi32>
    %14 = "llvm.intr.lrint"(%arg9) : (vector<2xf64>) -> vector<2xi32>
    %15 = "llvm.intr.lrint"(%arg8) : (vector<2xf32>) -> vector<2xi64>
    %16 = "llvm.intr.lrint"(%arg9) : (vector<2xf64>) -> vector<2xi64>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f64, vector<2xf32>, vector<2xf64>)>, linkage = #llvm.linkage<external>, sym_name = "lround_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: f32, %arg3: f64, %arg4: vector<2xf32>, %arg5: vector<2xf64>):
    %1 = "llvm.intr.lround"(%arg2) : (f32) -> i32
    %2 = "llvm.intr.lround"(%arg2) : (f32) -> i64
    %3 = "llvm.intr.lround"(%arg3) : (f64) -> i32
    %4 = "llvm.intr.lround"(%arg3) : (f64) -> i64
    %5 = "llvm.intr.lround"(%arg4) : (vector<2xf32>) -> vector<2xi32>
    %6 = "llvm.intr.lround"(%arg5) : (vector<2xf64>) -> vector<2xi32>
    %7 = "llvm.intr.lround"(%arg4) : (vector<2xf32>) -> vector<2xi64>
    %8 = "llvm.intr.lround"(%arg5) : (vector<2xf64>) -> vector<2xi64>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<[4]xf16>, vector<[4]xf16>) -> (), sym_name = "vector_interleave2"}> ({
  ^bb0(%arg0: vector<[4]xf16>, %arg1: vector<[4]xf16>):
    %0 = "llvm.intr.vector.interleave2"(%arg0, %arg1) : (vector<[4]xf16>, vector<[4]xf16>) -> vector<[8]xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_42 {
            input: r#"func.func @f(%a0: f32) {
  %r = "llvm.intr.round"(%a0) : (f32) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32) {
    %0 = llvm.intr.round(%arg0) : (f32) -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32):
    %0 = "llvm.intr.round"(%arg0) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_43 {
            input: r#"func.func @f(%a0: f32) {
  %r = "llvm.intr.roundeven"(%a0) : (f32) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32) {
    %0 = llvm.intr.roundeven(%arg0) : (f32) -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32):
    %0 = "llvm.intr.roundeven"(%arg0) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_44 {
            input: r#"func.func @f(%a0: f32) {
  %r = "llvm.intr.trunc"(%a0) : (f32) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32) {
    %0 = llvm.intr.trunc(%arg0) : (f32) -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32):
    %0 = "llvm.intr.trunc"(%arg0) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_45 {
            input: r#"llvm.func @f(%i: i32, %f: f32, %A: vector<8xi32>, %B: vector<8xi32>, %F: vector<8xf32>, %G: vector<8xf32>, %mask: vector<8xi1>, %evl: i32) {
  %r = "llvm.intr.vp.sitofp"(%A, %mask, %evl) : (vector<8xi32>, vector<8xi1>, i32) -> vector<8xf32>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @f(%arg0: i32, %arg1: f32, %arg2: vector<8xi32>, %arg3: vector<8xi32>, %arg4: vector<8xf32>, %arg5: vector<8xf32>, %arg6: vector<8xi1>, %arg7: i32) {
    %0 = "llvm.intr.vp.sitofp"(%arg2, %arg6, %arg7) : (vector<8xi32>, vector<8xi1>, i32) -> vector<8xf32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, f32, vector<8xi32>, vector<8xi32>, vector<8xf32>, vector<8xf32>, vector<8xi1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "f", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: f32, %arg2: vector<8xi32>, %arg3: vector<8xi32>, %arg4: vector<8xf32>, %arg5: vector<8xf32>, %arg6: vector<8xi1>, %arg7: i32):
    %0 = "llvm.intr.vp.sitofp"(%arg2, %arg6, %arg7) : (vector<8xi32>, vector<8xi1>, i32) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_dialect_cover_46 {
            input: r#"llvm.func @f(%i: i32, %f: f32, %A: vector<8xi32>, %B: vector<8xi32>, %F: vector<8xf32>, %G: vector<8xf32>, %mask: vector<8xi1>, %evl: i32) {
  %r = "llvm.intr.vp.uitofp"(%A, %mask, %evl) : (vector<8xi32>, vector<8xi1>, i32) -> vector<8xf32>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @f(%arg0: i32, %arg1: f32, %arg2: vector<8xi32>, %arg3: vector<8xi32>, %arg4: vector<8xf32>, %arg5: vector<8xf32>, %arg6: vector<8xi1>, %arg7: i32) {
    %0 = "llvm.intr.vp.uitofp"(%arg2, %arg6, %arg7) : (vector<8xi32>, vector<8xi1>, i32) -> vector<8xf32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, f32, vector<8xi32>, vector<8xi32>, vector<8xf32>, vector<8xf32>, vector<8xi1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "f", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: f32, %arg2: vector<8xi32>, %arg3: vector<8xi32>, %arg4: vector<8xf32>, %arg5: vector<8xf32>, %arg6: vector<8xi1>, %arg7: i32):
    %0 = "llvm.intr.vp.uitofp"(%arg2, %arg6, %arg7) : (vector<8xi32>, vector<8xi1>, i32) -> vector<8xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify llvm_rule_cover_0 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QQmain", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
    %1 = "llvm.mlir.constant"() <{value = 5 : index}> : () -> i64
    %2 = "llvm.mlir.constant"() <{value = 1 : index}> : () -> i64
    %3 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %4 = "llvm.alloca"(%3) <{elem_type = i32}> : (i64) -> !llvm.ptr
    "omp.taskgroup"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> ({
      %5 = "llvm.trunc"(%2) <{overflowFlags = 0 : i32}> : (i64) -> i32
      "llvm.br"(%5, %1)[^bb1] : (i32, i64) -> ()
    ^bb1(%6: i32, %7: i64):  // 2 preds: ^bb0, ^bb2
      %8 = "llvm.icmp"(%7, %0) <{predicate = 4 : i64}> : (i64, i64) -> i1
      "llvm.cond_br"(%8)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb2:  // pred: ^bb1
      "llvm.store"(%6, %4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.task"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        "llvm.call"(%4) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_QFPdo_work, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      %9 = "llvm.load"(%4) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %10 = "llvm.add"(%9, %5) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      %11 = "llvm.sub"(%7, %2) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      "llvm.br"(%10, %11)[^bb1] : (i32, i64) -> ()
    ^bb3:  // pred: ^bb1
      "llvm.store"(%6, %4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{fir.bindc_name = "i"}], function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QFPdo_work", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has "#,
        }
        reject_verify llvm_rule_cover_1 {
            input: r#"#di_file = #llvm.di_file<"foo.mlir" in "/foo/">
#di_label = #llvm.di_label<scope = #di_file>
#di_local_variable = #llvm.di_local_variable<scope = #di_file>
"builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> i32, sym_name = "inner_func_inlinable"}> ({
  ^bb0(%arg1: !llvm.ptr):
    %1 = "llvm.mlir.constant"() <{value = 42 : i32}> : () -> i32
    %2 = "llvm.intr.stacksave"() : () -> !llvm.ptr
    "llvm.store"(%1, %arg1) <{alignment = 8 : i64, ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %3 = "llvm.load"(%arg1) <{alignment = 8 : i64, ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.intr.dbg.value"(%1) <{locationExpr = #llvm.di_expression<>, varInfo = #di_local_variable}> : (i32) -> ()
    "llvm.intr.dbg.declare"(%arg1) <{locationExpr = #llvm.di_expression<>, varInfo = #di_local_variable}> : (!llvm.ptr) -> ()
    "llvm.intr.dbg.label"() <{label = #di_label}> : () -> ()
    %4 = "llvm.mlir.constant"() <{value = 43 : i8}> : () -> i8
    %5 = "llvm.mlir.constant"() <{value = true}> : () -> i1
    "llvm.intr.memset"(%arg1, %4, %1) <{isVolatile = true}> : (!llvm.ptr, i8, i32) -> ()
    "llvm.intr.memmove"(%arg1, %arg1, %1) <{isVolatile = true}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    "llvm.intr.memcpy"(%arg1, %arg1, %1) <{isVolatile = true}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    "llvm.intr.assume"(%5) <{op_bundle_sizes = array<i32>}> : (i1) -> ()
    "llvm.fence"() <{ordering = 5 : i64}> : () -> ()
    %6 = "llvm.atomicrmw"(%arg1, %1) <{bin_op = 1 : i64, ordering = 2 : i64}> : (!llvm.ptr, i32) -> i32
    %7 = "llvm.cmpxchg"(%arg1, %1, %3) <{failure_ordering = 2 : i64, success_ordering = 6 : i64}> : (!llvm.ptr, i32, i32) -> !llvm.struct<(i32, i1)>
    "llvm.inline_asm"() <{asm_string = "foo", constraints = "bar", has_side_effects, tail_call_kind = #llvm.tailcallkind<none>}> : () -> ()
    "llvm.cond_br"(%5)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
  ^bb2:  // pred: ^bb0
    "llvm.intr.stackrestore"(%2) : (!llvm.ptr) -> ()
    %8 = "llvm.call_intrinsic"() <{fastmathFlags = #llvm.fastmath<none>, intrin = "llvm.x86.sse41.round.ss", op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> vector<8xf32>
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr) -> i32, sym_name = "test_inline"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "func.call"(%arg0) <{callee = @inner_func_inlinable}> : (!llvm.ptr) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"empty block: expect at least a terminator"#,
        }
        reject_verify llvm_rule_cover_2 {
            input: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, constant, global_type = !llvm.ptr, linkage = #llvm.linkage<external>, sym_name = "_ZTIi", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(i32, f64, i32)> (i32)>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "bar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (...)>, linkage = #llvm.linkage<external>, sym_name = "__gxx_personality_v0", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, personality = @__gxx_personality_v0, sym_name = "invokeLandingpad", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 3 : i32}> : () -> i32
    %2 = "llvm.mlir.constant"() <{value = "\01"}> : () -> !llvm.array<1 x i8>
    %3 = "llvm.mlir.zero"() : () -> !llvm.ptr
    %4 = "llvm.mlir.zero"() : () -> !llvm.ptr
    %5 = "llvm.mlir.addressof"() <{global_name = @_ZTIi}> : () -> !llvm.ptr
    %6 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %7 = "llvm.alloca"(%6) <{elem_type = i8}> : (i32) -> !llvm.ptr
    %8 = "llvm.invoke"(%6)[^bb2, ^bb1] <{CConv = #llvm.cconv<ccc>, callee = @foo, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0, 0, 0>}> : (i32) -> !llvm.struct<(i32, f64, i32)>
  ^bb1:  // 2 preds: ^bb0, ^bb3
    %9 = "llvm.landingpad"(%3, %5, %2) <{cleanup}> : (!llvm.ptr, !llvm.ptr, !llvm.array<1 x i8>) -> !llvm.struct<(ptr, i32)>
    %10 = "llvm.intr.eh.typeid.for"(%5) : (!llvm.ptr) -> i32
  ^bb2:  // 2 preds: ^bb0, ^bb3
    "llvm.return"(%6) : (i32) -> ()
  ^bb3:  // no predecessors
    "llvm.invoke"(%7, %5, %4)[^bb2, ^bb1] <{CConv = #llvm.cconv<ccc>, callee = @bar, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 3, 0, 0, 0>}> : (!llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
  ^bb4:  // no predecessors
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) {test.name = "Invoke call"} : () -> ()

"#,
            error: r#"block with no terminator, has %10 = "llvm.intr.eh.typeid.for"(%5) : (!llvm.ptr) -> i32"#,
        }
        reject_verify llvm_rule_cover_3 {
            input: r#""builtin.module"() ({
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QQmain", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %0 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
    %1 = "llvm.mlir.constant"() <{value = 5 : index}> : () -> i64
    %2 = "llvm.mlir.constant"() <{value = 1 : index}> : () -> i64
    %3 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %4 = "llvm.alloca"(%3) <{elem_type = i32}> : (i64) -> !llvm.ptr
    "omp.taskgroup"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> ({
      %5 = "llvm.trunc"(%2) <{overflowFlags = 0 : i32}> : (i64) -> i32
      "llvm.br"(%5, %1)[^bb1] : (i32, i64) -> ()
    ^bb1(%6: i32, %7: i64):  // 2 preds: ^bb0, ^bb2
      %8 = "llvm.icmp"(%7, %0) <{predicate = 4 : i64}> : (i64, i64) -> i1
      "llvm.cond_br"(%8)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb2:  // pred: ^bb1
      "llvm.store"(%6, %4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.task"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        "llvm.call"(%4) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_QFPdo_work, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      %9 = "llvm.load"(%4) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %10 = "llvm.add"(%9, %5) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      %11 = "llvm.sub"(%7, %2) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      "llvm.br"(%10, %11)[^bb1] : (i32, i64) -> ()
    ^bb3:  // pred: ^bb1
      "llvm.store"(%6, %4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{fir.bindc_name = "i"}], function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QFPdo_work", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        reject_verify llvm_rule_cover_4 {
            input: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "simple_var.privatizer", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "target_map_single_private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %72 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %73 = "llvm.alloca"(%72) <{elem_type = i32}> {bindc_name = "simple_var"} : (i64) -> !llvm.ptr
    %74 = "llvm.alloca"(%72) <{elem_type = i32}> {bindc_name = "a"} : (i64) -> !llvm.ptr
    %75 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
    "llvm.store"(%75, %74) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %76 = "omp.map.info"(%74) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, name = "a", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%76, %73) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0>, private_maps = array<i64: -1>, private_syms = [@simple_var.privatizer]}> ({
    ^bb0(%arg21: !llvm.ptr, %arg22: !llvm.ptr):
      %77 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
      %78 = "llvm.load"(%arg21) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %79 = "llvm.add"(%78, %77) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%79, %arg22) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {fir.internal_name = "_QPtarget_map_single_private"} : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "n.privatizer", type = f32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "target_map_2_privates", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %59 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %60 = "llvm.alloca"(%59) <{elem_type = i32}> {bindc_name = "simple_var"} : (i64) -> !llvm.ptr
    %61 = "llvm.alloca"(%59) <{elem_type = f32}> {bindc_name = "n"} : (i64) -> !llvm.ptr
    %62 = "llvm.alloca"(%59) <{elem_type = i32}> {bindc_name = "a"} : (i64) -> !llvm.ptr
    %63 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
    "llvm.store"(%63, %62) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %64 = "omp.map.info"(%62) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, name = "a", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%64, %60, %61) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 2, 0>, private_maps = array<i64: -1, -1>, private_syms = [@simple_var.privatizer, @n.privatizer]}> ({
    ^bb0(%arg18: !llvm.ptr, %arg19: !llvm.ptr, %arg20: !llvm.ptr):
      %65 = "llvm.mlir.constant"() <{value = 1.100000e+01 : f32}> : () -> f32
      %66 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
      %67 = "llvm.load"(%arg18) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %68 = "llvm.add"(%67, %66) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%68, %arg19) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      %69 = "llvm.load"(%arg19) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %70 = "llvm.sitofp"(%69) : (i32) -> f32
      %71 = "llvm.fadd"(%70, %65) <{fastmathFlags = #llvm.fastmath<contract>}> : (f32, f32) -> f32
      "llvm.store"(%71, %arg20) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {fir.internal_name = "_QPtarget_map_2_privates"} : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "multi_block.privatizer", type = f32}> ({
  ^bb0(%arg16: !llvm.ptr, %arg17: !llvm.ptr):
    "llvm.br"()[^bb1] : () -> ()
  ^bb1:  // pred: ^bb0
    "omp.yield"(%arg17) : (!llvm.ptr) -> ()
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "target_op_private_multi_block", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg14: !llvm.ptr):
    "omp.target"(%arg14) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0>, private_maps = array<i64: -1>, private_syms = [@multi_block.privatizer]}> ({
    ^bb0(%arg15: !llvm.ptr):
      %58 = "llvm.load"(%arg15) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFtarget_boxcharEchar_var_private_boxchar_c8xU", type = !llvm.struct<(ptr, i64)>}> ({
  ^bb0(%arg12: !llvm.struct<(ptr, i64)>, %arg13: !llvm.struct<(ptr, i64)>):
    %51 = "llvm.extractvalue"(%arg12) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i64)>) -> !llvm.ptr
    %52 = "llvm.extractvalue"(%arg12) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, i64)>) -> i64
    %53 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %54 = "llvm.alloca"(%52) <{elem_type = i8}> {bindc_name = "char_var", pinned} : (i64) -> !llvm.ptr
    %55 = "llvm.mlir.undef"() : () -> !llvm.struct<(ptr, i64)>
    %56 = "llvm.insertvalue"(%55, %54) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i64)>, !llvm.ptr) -> !llvm.struct<(ptr, i64)>
    %57 = "llvm.insertvalue"(%56, %52) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, i64)>, i64) -> !llvm.struct<(ptr, i64)>
    "omp.yield"(%57) : (!llvm.struct<(ptr, i64)>) -> ()
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{fir.bindc_name = "l"}], function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "target_boxchar_", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg8: !llvm.ptr):
    %16 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %17 = "llvm.alloca"(%16) <{elem_type = i32}> {bindc_name = "mapped_var"} : (i64) -> !llvm.ptr
    %18 = "llvm.alloca"(%16) <{elem_type = !llvm.struct<(ptr, i64)>}> : (i64) -> !llvm.ptr
    %19 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    %20 = "llvm.load"(%arg8) <{ordering = 0 : i64}> : (!llvm.ptr) -> i64
    %21 = "llvm.icmp"(%20, %19) <{predicate = 4 : i64}> : (i64, i64) -> i1
    %22 = "llvm.select"(%21, %20, %19) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, i64, i64) -> i64
    %23 = "llvm.alloca"(%22) <{elem_type = i8}> {bindc_name = "char_var"} : (i64) -> !llvm.ptr
    %24 = "llvm.mlir.undef"() : () -> !llvm.struct<(ptr, i64)>
    %25 = "llvm.insertvalue"(%24, %23) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i64)>, !llvm.ptr) -> !llvm.struct<(ptr, i64)>
    %26 = "llvm.insertvalue"(%25, %22) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, i64)>, i64) -> !llvm.struct<(ptr, i64)>
    %27 = "omp.map.info"(%17) <{map_capture_type = #omp<variable_capture_kind(ByCopy)>, map_type = #omp<clause_map_flags implicit>, name = "mapped_var", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "llvm.store"(%26, %18) <{ordering = 0 : i64}> : (!llvm.struct<(ptr, i64)>, !llvm.ptr) -> ()
    %28 = "omp.map.info"(%18) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = !llvm.struct<(ptr, i64)>}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%27, %28, %26) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 1, 0>, private_maps = array<i64: 1>, private_syms = [@_QFtarget_boxcharEchar_var_private_boxchar_c8xU]}> ({
    ^bb0(%arg9: !llvm.ptr, %arg10: !llvm.ptr, %arg11: !llvm.struct<(ptr, i64)>):
      %29 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
      %30 = "llvm.mlir.constant"() <{value = 32 : i8}> : () -> i8
      %31 = "llvm.mlir.constant"() <{value = 1 : index}> : () -> i64
      %32 = "llvm.mlir.constant"() <{value = false}> : () -> i1
      %33 = "llvm.mlir.constant"() <{value = 5 : index}> : () -> i64
      %34 = "llvm.mlir.constant"() <{value = 5 : i32}> : () -> i32
      %35 = "llvm.extractvalue"(%arg11) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i64)>) -> !llvm.ptr
      %36 = "llvm.extractvalue"(%arg11) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, i64)>) -> i64
      "llvm.store"(%34, %arg9) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      %37 = "llvm.mlir.addressof"() <{global_name = @_QQclX68656C6C6F}> : () -> !llvm.ptr
      %38 = "llvm.icmp"(%36, %33) <{predicate = 2 : i64}> : (i64, i64) -> i1
      %39 = "llvm.select"(%38, %36, %33) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, i64, i64) -> i64
      "llvm.call"(%35, %37, %39, %32) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @llvm.memmove.p0.p0.i64, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 4, 0>}> : (!llvm.ptr, !llvm.ptr, i64, i1) -> ()
      %40 = "llvm.sub"(%36, %31) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      %41 = "llvm.mlir.undef"() : () -> !llvm.array<1 x i8>
      %42 = "llvm.insertvalue"(%41, %30) <{position = array<i64: 0>}> : (!llvm.array<1 x i8>, i8) -> !llvm.array<1 x i8>
      %43 = "llvm.sub"(%40, %39) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      %44 = "llvm.add"(%43, %31) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      "llvm.br"(%39, %44)[^bb1] : (i64, i64) -> ()
    ^bb1(%45: i64, %46: i64):  // 2 preds: ^bb0, ^bb2
      %47 = "llvm.icmp"(%46, %29) <{predicate = 4 : i64}> : (i64, i64) -> i1
      "llvm.cond_br"(%47)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb2:  // pred: ^bb1
      %48 = "llvm.getelementptr"(%35, %45) <{elem_type = !llvm.array<1 x i8>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
      "llvm.store"(%42, %48) <{ordering = 0 : i64}> : (!llvm.array<1 x i8>, !llvm.ptr) -> ()
      %49 = "llvm.add"(%45, %31) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      %50 = "llvm.sub"(%46, %31) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      "llvm.br"(%49, %50)[^bb1] : (i64, i64) -> ()
    ^bb3:  // pred: ^bb1
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr, !llvm.struct<(ptr, i64)>) -> ()
    "llvm.return"() : () -> ()
  }) {fir.internal_name = "_QPtarget_boxchar"} : () -> ()
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "llvm.mlir.global"() <{addr_space = 0 : i32, comdat = @__llvm_comdat::@_QQclX68656C6C6F, constant, global_type = !llvm.array<5 x i8>, linkage = #llvm.linkage<linkonce>, sym_name = "_QQclX68656C6C6F", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %15 = "llvm.mlir.constant"() <{value = "hello"}> : () -> !llvm.array<5 x i8>
    "llvm.return"(%15) : (!llvm.array<5 x i8>) -> ()
  }) : () -> ()
  "llvm.comdat"() <{sym_name = "__llvm_comdat"}> ({
    "llvm.comdat_selector"() <{comdat = 0 : i64, sym_name = "_QQclX68656C6C6F"}> : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr, i64, i1)>, linkage = #llvm.linkage<external>, sym_name = "llvm.memmove.p0.p0.i64", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "sf.firstprivate", type = f32}> ({
  }, {
  ^bb0(%arg6: !llvm.ptr, %arg7: !llvm.ptr):
    %14 = "llvm.load"(%arg6) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
    "llvm.store"(%14, %arg7) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
    "omp.yield"(%arg7) : (!llvm.ptr) -> ()
  }, {
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "sv.firstprivate", type = i32}> ({
  }, {
  ^bb0(%arg4: !llvm.ptr, %arg5: !llvm.ptr):
    %13 = "llvm.load"(%arg4) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.store"(%13, %arg5) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.yield"(%arg5) : (!llvm.ptr) -> ()
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "target_firstprivate_", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = i32}> {bindc_name = "sv"} : (i64) -> !llvm.ptr
    %2 = "llvm.alloca"(%0) <{elem_type = f32}> {bindc_name = "sf"} : (i64) -> !llvm.ptr
    %3 = "omp.map.info"(%1) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %4 = "omp.map.info"(%2) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = f32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%3, %4, %1, %2) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 2, 0>, private_maps = array<i64: 0, 1>, private_syms = [@sv.firstprivate, @sf.firstprivate]}> ({
    ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr, %arg3: !llvm.ptr):
      %5 = "llvm.mlir.constant"() <{value = 2.000000e+00 : f64}> : () -> f64
      %6 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
      %7 = "llvm.load"(%arg2) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %8 = "llvm.add"(%7, %6) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%8, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      %9 = "llvm.load"(%arg3) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
      %10 = "llvm.fpext"(%9) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f64
      %11 = "llvm.fadd"(%10, %5) <{fastmathFlags = #llvm.fastmath<contract>}> : (f64, f64) -> f64
      %12 = "llvm.fptrunc"(%11) <{fastmathFlags = #llvm.fastmath<none>}> : (f64) -> f32
      "llvm.store"(%12, %arg3) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {fir.internal_name = "_QPtarget_firstprivate"} : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        reject_verify llvm_rule_cover_5 {
            input: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, constant, global_type = !llvm.array<32 x i32>, linkage = #llvm.linkage<private>, sym_name = "glob.private", unnamed_addr = 0 : i64, value = dense<0> : tensor<32xi32>, visibility_ = 0 : i64}> ({
  }) : () -> ()
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "llvm.mlir.alias"() <{alias_type = !llvm.array<32 x i32>, dso_local, linkage = #llvm.linkage<linkonce_odr>, sym_name = "glob", unnamed_addr = 0 : i64, visibility_ = 1 : i64}> ({
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %0 = "llvm.mlir.constant"() <{value = 1234 : i64}> : () -> i64
    %1 = "llvm.mlir.addressof"() <{global_name = @glob.private}> : () -> !llvm.ptr
    %2 = "llvm.ptrtoint"(%1) : (!llvm.ptr) -> i64
    %3 = "llvm.add"(%2, %0) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
    %4 = "llvm.inttoptr"(%3) : (i64) -> !llvm.ptr
    "llvm.return"(%4) : (!llvm.ptr) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        accept llvm_types_cover_0 {
            input: r#"llvm.func @atomicrmw(
    %f32_ptr : !llvm.ptr, %f32 : f32,
    %i32_ptr : !llvm.ptr, %i32 : i32,
    %f16_vec_ptr : !llvm.ptr, %f16_vec : vector<2xf16>) {
  %0 = llvm.atomicrmw fadd %f32_ptr, %f32 monotonic : !llvm.ptr, f32
  %1 = llvm.atomicrmw fsub %f32_ptr, %f32 monotonic : !llvm.ptr, f32
  %2 = llvm.atomicrmw fmax %f32_ptr, %f32 monotonic : !llvm.ptr, f32
  %3 = llvm.atomicrmw fmin %f32_ptr, %f32 monotonic : !llvm.ptr, f32
  %4 = llvm.atomicrmw xchg %f32_ptr, %f32 monotonic : !llvm.ptr, f32
  %5 = llvm.atomicrmw add %i32_ptr, %i32 acquire : !llvm.ptr, i32
  %6 = llvm.atomicrmw sub %i32_ptr, %i32 release : !llvm.ptr, i32
  %7 = llvm.atomicrmw _and %i32_ptr, %i32 acq_rel : !llvm.ptr, i32
  %8 = llvm.atomicrmw nand %i32_ptr, %i32 seq_cst : !llvm.ptr, i32
  %9 = llvm.atomicrmw _or %i32_ptr, %i32 monotonic : !llvm.ptr, i32
  %10 = llvm.atomicrmw _xor %i32_ptr, %i32 monotonic : !llvm.ptr, i32
  %11 = llvm.atomicrmw max %i32_ptr, %i32 monotonic : !llvm.ptr, i32
  %12 = llvm.atomicrmw min %i32_ptr, %i32 monotonic : !llvm.ptr, i32
  %13 = llvm.atomicrmw umax %i32_ptr, %i32 monotonic : !llvm.ptr, i32
  %14 = llvm.atomicrmw umin %i32_ptr, %i32 monotonic : !llvm.ptr, i32
  %15 = llvm.atomicrmw uinc_wrap %i32_ptr, %i32 monotonic : !llvm.ptr, i32
  %16 = llvm.atomicrmw udec_wrap %i32_ptr, %i32 monotonic : !llvm.ptr, i32
  %17 = llvm.atomicrmw usub_cond %i32_ptr, %i32 monotonic : !llvm.ptr, i32
  %18 = llvm.atomicrmw usub_sat %i32_ptr, %i32 monotonic : !llvm.ptr, i32
  %19 = llvm.atomicrmw fadd %f16_vec_ptr, %f16_vec monotonic : !llvm.ptr, vector<2xf16>
  %20 = llvm.atomicrmw fsub %f16_vec_ptr, %f16_vec monotonic : !llvm.ptr, vector<2xf16>
  %21 = llvm.atomicrmw fmax %f16_vec_ptr, %f16_vec monotonic : !llvm.ptr, vector<2xf16>
  %22 = llvm.atomicrmw fmin %f16_vec_ptr, %f16_vec monotonic : !llvm.ptr, vector<2xf16>
  %23 = llvm.atomicrmw fmaximum %f32_ptr, %f32 monotonic : !llvm.ptr, f32
  %24 = llvm.atomicrmw fminimum %f32_ptr, %f32 monotonic : !llvm.ptr, f32
  %25 = llvm.atomicrmw fmaximum %f16_vec_ptr, %f16_vec monotonic : !llvm.ptr, vector<2xf16>
  %26 = llvm.atomicrmw fminimum %f16_vec_ptr, %f16_vec monotonic : !llvm.ptr, vector<2xf16>

  %27 = llvm.atomicrmw volatile udec_wrap %i32_ptr, %i32 syncscope("singlethread") monotonic {alignment = 8 : i64} : !llvm.ptr, i32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @atomicrmw(%arg0: !llvm.ptr, %arg1: f32, %arg2: !llvm.ptr, %arg3: i32, %arg4: !llvm.ptr, %arg5: vector<2xf16>) {
    %0 = llvm.atomicrmw fadd %arg0, %arg1 monotonic : !llvm.ptr, f32
    %1 = llvm.atomicrmw fsub %arg0, %arg1 monotonic : !llvm.ptr, f32
    %2 = llvm.atomicrmw fmax %arg0, %arg1 monotonic : !llvm.ptr, f32
    %3 = llvm.atomicrmw fmin %arg0, %arg1 monotonic : !llvm.ptr, f32
    %4 = llvm.atomicrmw xchg %arg0, %arg1 monotonic : !llvm.ptr, f32
    %5 = llvm.atomicrmw add %arg2, %arg3 acquire : !llvm.ptr, i32
    %6 = llvm.atomicrmw sub %arg2, %arg3 release : !llvm.ptr, i32
    %7 = llvm.atomicrmw _and %arg2, %arg3 acq_rel : !llvm.ptr, i32
    %8 = llvm.atomicrmw nand %arg2, %arg3 seq_cst : !llvm.ptr, i32
    %9 = llvm.atomicrmw _or %arg2, %arg3 monotonic : !llvm.ptr, i32
    %10 = llvm.atomicrmw _xor %arg2, %arg3 monotonic : !llvm.ptr, i32
    %11 = llvm.atomicrmw max %arg2, %arg3 monotonic : !llvm.ptr, i32
    %12 = llvm.atomicrmw min %arg2, %arg3 monotonic : !llvm.ptr, i32
    %13 = llvm.atomicrmw umax %arg2, %arg3 monotonic : !llvm.ptr, i32
    %14 = llvm.atomicrmw umin %arg2, %arg3 monotonic : !llvm.ptr, i32
    %15 = llvm.atomicrmw uinc_wrap %arg2, %arg3 monotonic : !llvm.ptr, i32
    %16 = llvm.atomicrmw udec_wrap %arg2, %arg3 monotonic : !llvm.ptr, i32
    %17 = llvm.atomicrmw usub_cond %arg2, %arg3 monotonic : !llvm.ptr, i32
    %18 = llvm.atomicrmw usub_sat %arg2, %arg3 monotonic : !llvm.ptr, i32
    %19 = llvm.atomicrmw fadd %arg4, %arg5 monotonic : !llvm.ptr, vector<2xf16>
    %20 = llvm.atomicrmw fsub %arg4, %arg5 monotonic : !llvm.ptr, vector<2xf16>
    %21 = llvm.atomicrmw fmax %arg4, %arg5 monotonic : !llvm.ptr, vector<2xf16>
    %22 = llvm.atomicrmw fmin %arg4, %arg5 monotonic : !llvm.ptr, vector<2xf16>
    %23 = llvm.atomicrmw fmaximum %arg0, %arg1 monotonic : !llvm.ptr, f32
    %24 = llvm.atomicrmw fminimum %arg0, %arg1 monotonic : !llvm.ptr, f32
    %25 = llvm.atomicrmw fmaximum %arg4, %arg5 monotonic : !llvm.ptr, vector<2xf16>
    %26 = llvm.atomicrmw fminimum %arg4, %arg5 monotonic : !llvm.ptr, vector<2xf16>
    %27 = llvm.atomicrmw volatile udec_wrap %arg2, %arg3 syncscope("singlethread") monotonic {alignment = 8 : i64} : !llvm.ptr, i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, f32, ptr, i32, ptr, vector<2xf16>)>, linkage = #llvm.linkage<external>, sym_name = "atomicrmw", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: f32, %arg2: !llvm.ptr, %arg3: i32, %arg4: !llvm.ptr, %arg5: vector<2xf16>):
    %0 = "llvm.atomicrmw"(%arg0, %arg1) <{bin_op = 11 : i64, ordering = 2 : i64}> : (!llvm.ptr, f32) -> f32
    %1 = "llvm.atomicrmw"(%arg0, %arg1) <{bin_op = 12 : i64, ordering = 2 : i64}> : (!llvm.ptr, f32) -> f32
    %2 = "llvm.atomicrmw"(%arg0, %arg1) <{bin_op = 13 : i64, ordering = 2 : i64}> : (!llvm.ptr, f32) -> f32
    %3 = "llvm.atomicrmw"(%arg0, %arg1) <{bin_op = 14 : i64, ordering = 2 : i64}> : (!llvm.ptr, f32) -> f32
    %4 = "llvm.atomicrmw"(%arg0, %arg1) <{bin_op = 0 : i64, ordering = 2 : i64}> : (!llvm.ptr, f32) -> f32
    %5 = "llvm.atomicrmw"(%arg2, %arg3) <{bin_op = 1 : i64, ordering = 4 : i64}> : (!llvm.ptr, i32) -> i32
    %6 = "llvm.atomicrmw"(%arg2, %arg3) <{bin_op = 2 : i64, ordering = 5 : i64}> : (!llvm.ptr, i32) -> i32
    %7 = "llvm.atomicrmw"(%arg2, %arg3) <{bin_op = 3 : i64, ordering = 6 : i64}> : (!llvm.ptr, i32) -> i32
    %8 = "llvm.atomicrmw"(%arg2, %arg3) <{bin_op = 4 : i64, ordering = 7 : i64}> : (!llvm.ptr, i32) -> i32
    %9 = "llvm.atomicrmw"(%arg2, %arg3) <{bin_op = 5 : i64, ordering = 2 : i64}> : (!llvm.ptr, i32) -> i32
    %10 = "llvm.atomicrmw"(%arg2, %arg3) <{bin_op = 6 : i64, ordering = 2 : i64}> : (!llvm.ptr, i32) -> i32
    %11 = "llvm.atomicrmw"(%arg2, %arg3) <{bin_op = 7 : i64, ordering = 2 : i64}> : (!llvm.ptr, i32) -> i32
    %12 = "llvm.atomicrmw"(%arg2, %arg3) <{bin_op = 8 : i64, ordering = 2 : i64}> : (!llvm.ptr, i32) -> i32
    %13 = "llvm.atomicrmw"(%arg2, %arg3) <{bin_op = 9 : i64, ordering = 2 : i64}> : (!llvm.ptr, i32) -> i32
    %14 = "llvm.atomicrmw"(%arg2, %arg3) <{bin_op = 10 : i64, ordering = 2 : i64}> : (!llvm.ptr, i32) -> i32
    %15 = "llvm.atomicrmw"(%arg2, %arg3) <{bin_op = 15 : i64, ordering = 2 : i64}> : (!llvm.ptr, i32) -> i32
    %16 = "llvm.atomicrmw"(%arg2, %arg3) <{bin_op = 16 : i64, ordering = 2 : i64}> : (!llvm.ptr, i32) -> i32
    %17 = "llvm.atomicrmw"(%arg2, %arg3) <{bin_op = 17 : i64, ordering = 2 : i64}> : (!llvm.ptr, i32) -> i32
    %18 = "llvm.atomicrmw"(%arg2, %arg3) <{bin_op = 18 : i64, ordering = 2 : i64}> : (!llvm.ptr, i32) -> i32
    %19 = "llvm.atomicrmw"(%arg4, %arg5) <{bin_op = 11 : i64, ordering = 2 : i64}> : (!llvm.ptr, vector<2xf16>) -> vector<2xf16>
    %20 = "llvm.atomicrmw"(%arg4, %arg5) <{bin_op = 12 : i64, ordering = 2 : i64}> : (!llvm.ptr, vector<2xf16>) -> vector<2xf16>
    %21 = "llvm.atomicrmw"(%arg4, %arg5) <{bin_op = 13 : i64, ordering = 2 : i64}> : (!llvm.ptr, vector<2xf16>) -> vector<2xf16>
    %22 = "llvm.atomicrmw"(%arg4, %arg5) <{bin_op = 14 : i64, ordering = 2 : i64}> : (!llvm.ptr, vector<2xf16>) -> vector<2xf16>
    %23 = "llvm.atomicrmw"(%arg0, %arg1) <{bin_op = 19 : i64, ordering = 2 : i64}> : (!llvm.ptr, f32) -> f32
    %24 = "llvm.atomicrmw"(%arg0, %arg1) <{bin_op = 20 : i64, ordering = 2 : i64}> : (!llvm.ptr, f32) -> f32
    %25 = "llvm.atomicrmw"(%arg4, %arg5) <{bin_op = 19 : i64, ordering = 2 : i64}> : (!llvm.ptr, vector<2xf16>) -> vector<2xf16>
    %26 = "llvm.atomicrmw"(%arg4, %arg5) <{bin_op = 20 : i64, ordering = 2 : i64}> : (!llvm.ptr, vector<2xf16>) -> vector<2xf16>
    %27 = "llvm.atomicrmw"(%arg2, %arg3) <{alignment = 8 : i64, bin_op = 16 : i64, ordering = 2 : i64, syncscope = "singlethread", volatile_}> : (!llvm.ptr, i32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_types_cover_1 {
            input: r#"llvm.func @fcmp(%arg0: f32, %arg1: f32) {
  %0 = llvm.fcmp "oeq" %arg0, %arg1 : f32
  %1 = llvm.fcmp "ogt" %arg0, %arg1 : f32
  %2 = llvm.fcmp "oge" %arg0, %arg1 : f32
  %3 = llvm.fcmp "olt" %arg0, %arg1 : f32
  %4 = llvm.fcmp "ole" %arg0, %arg1 : f32
  %5 = llvm.fcmp "one" %arg0, %arg1 : f32
  %6 = llvm.fcmp "ord" %arg0, %arg1 : f32
  %7 = llvm.fcmp "ueq" %arg0, %arg1 : f32
  %8 = llvm.fcmp "ugt" %arg0, %arg1 : f32
  %9 = llvm.fcmp "uge" %arg0, %arg1 : f32
  %10 = llvm.fcmp "ult" %arg0, %arg1 : f32
  %11 = llvm.fcmp "ule" %arg0, %arg1 : f32
  %12 = llvm.fcmp "une" %arg0, %arg1 : f32
  %13 = llvm.fcmp "uno" %arg0, %arg1 : f32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @fcmp(%arg0: f32, %arg1: f32) {
    %0 = llvm.fcmp "oeq" %arg0, %arg1 : f32
    %1 = llvm.fcmp "ogt" %arg0, %arg1 : f32
    %2 = llvm.fcmp "oge" %arg0, %arg1 : f32
    %3 = llvm.fcmp "olt" %arg0, %arg1 : f32
    %4 = llvm.fcmp "ole" %arg0, %arg1 : f32
    %5 = llvm.fcmp "one" %arg0, %arg1 : f32
    %6 = llvm.fcmp "ord" %arg0, %arg1 : f32
    %7 = llvm.fcmp "ueq" %arg0, %arg1 : f32
    %8 = llvm.fcmp "ugt" %arg0, %arg1 : f32
    %9 = llvm.fcmp "uge" %arg0, %arg1 : f32
    %10 = llvm.fcmp "ult" %arg0, %arg1 : f32
    %11 = llvm.fcmp "ule" %arg0, %arg1 : f32
    %12 = llvm.fcmp "une" %arg0, %arg1 : f32
    %13 = llvm.fcmp "uno" %arg0, %arg1 : f32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "fcmp", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "llvm.fcmp"(%arg0, %arg1) <{fastmathFlags = #llvm.fastmath<none>, predicate = 1 : i64}> : (f32, f32) -> i1
    %1 = "llvm.fcmp"(%arg0, %arg1) <{fastmathFlags = #llvm.fastmath<none>, predicate = 2 : i64}> : (f32, f32) -> i1
    %2 = "llvm.fcmp"(%arg0, %arg1) <{fastmathFlags = #llvm.fastmath<none>, predicate = 3 : i64}> : (f32, f32) -> i1
    %3 = "llvm.fcmp"(%arg0, %arg1) <{fastmathFlags = #llvm.fastmath<none>, predicate = 4 : i64}> : (f32, f32) -> i1
    %4 = "llvm.fcmp"(%arg0, %arg1) <{fastmathFlags = #llvm.fastmath<none>, predicate = 5 : i64}> : (f32, f32) -> i1
    %5 = "llvm.fcmp"(%arg0, %arg1) <{fastmathFlags = #llvm.fastmath<none>, predicate = 6 : i64}> : (f32, f32) -> i1
    %6 = "llvm.fcmp"(%arg0, %arg1) <{fastmathFlags = #llvm.fastmath<none>, predicate = 7 : i64}> : (f32, f32) -> i1
    %7 = "llvm.fcmp"(%arg0, %arg1) <{fastmathFlags = #llvm.fastmath<none>, predicate = 8 : i64}> : (f32, f32) -> i1
    %8 = "llvm.fcmp"(%arg0, %arg1) <{fastmathFlags = #llvm.fastmath<none>, predicate = 9 : i64}> : (f32, f32) -> i1
    %9 = "llvm.fcmp"(%arg0, %arg1) <{fastmathFlags = #llvm.fastmath<none>, predicate = 10 : i64}> : (f32, f32) -> i1
    %10 = "llvm.fcmp"(%arg0, %arg1) <{fastmathFlags = #llvm.fastmath<none>, predicate = 11 : i64}> : (f32, f32) -> i1
    %11 = "llvm.fcmp"(%arg0, %arg1) <{fastmathFlags = #llvm.fastmath<none>, predicate = 12 : i64}> : (f32, f32) -> i1
    %12 = "llvm.fcmp"(%arg0, %arg1) <{fastmathFlags = #llvm.fastmath<none>, predicate = 13 : i64}> : (f32, f32) -> i1
    %13 = "llvm.fcmp"(%arg0, %arg1) <{fastmathFlags = #llvm.fastmath<none>, predicate = 14 : i64}> : (f32, f32) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_types_cover_2 {
            input: r#"llvm.func @nvvm_redux_sync(%value: i32, %offset: i32) {
  %0 = nvvm.redux.sync add %value, %offset: i32 -> i32
  %1 = nvvm.redux.sync umax %value, %offset: i32 -> i32
  %2 = nvvm.redux.sync umin %value, %offset: i32 -> i32
  %3 = nvvm.redux.sync and %value, %offset: i32 -> i32
  %4 = nvvm.redux.sync or %value, %offset: i32 -> i32
  %5 = nvvm.redux.sync xor %value, %offset: i32 -> i32
  %6 = nvvm.redux.sync max %value, %offset: i32 -> i32
  %7 = nvvm.redux.sync min %value, %offset: i32 -> i32
  llvm.return
}

llvm.func @nvvm_redux_sync_f32(%value: f32, %offset: i32) {
  %0 = nvvm.redux.sync fmin %value, %offset: f32 -> f32
  %1 = nvvm.redux.sync fmin %value, %offset {abs = true}: f32 -> f32
  %2 = nvvm.redux.sync fmin %value, %offset {nan = true}: f32 -> f32
  %3 = nvvm.redux.sync fmin %value, %offset {abs = true, nan = true}: f32 -> f32
  %4 = nvvm.redux.sync fmax %value, %offset: f32 -> f32
  %5 = nvvm.redux.sync fmax %value, %offset {abs = true}: f32 -> f32
  %6 = nvvm.redux.sync fmax %value, %offset {nan = true}: f32 -> f32
  %7 = nvvm.redux.sync fmax %value, %offset {abs = true, nan = true}: f32 -> f32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_redux_sync(%arg0: i32, %arg1: i32) {
    %0 = nvvm.redux.sync add %arg0, %arg1 : i32 -> i32
    %1 = nvvm.redux.sync umax %arg0, %arg1 : i32 -> i32
    %2 = nvvm.redux.sync umin %arg0, %arg1 : i32 -> i32
    %3 = nvvm.redux.sync and %arg0, %arg1 : i32 -> i32
    %4 = nvvm.redux.sync or %arg0, %arg1 : i32 -> i32
    %5 = nvvm.redux.sync xor %arg0, %arg1 : i32 -> i32
    %6 = nvvm.redux.sync max %arg0, %arg1 : i32 -> i32
    %7 = nvvm.redux.sync min %arg0, %arg1 : i32 -> i32
    llvm.return
  }
  llvm.func @nvvm_redux_sync_f32(%arg0: f32, %arg1: i32) {
    %0 = nvvm.redux.sync fmin %arg0, %arg1 : f32 -> f32
    %1 = nvvm.redux.sync fmin %arg0, %arg1 {abs = true} : f32 -> f32
    %2 = nvvm.redux.sync fmin %arg0, %arg1 {nan = true} : f32 -> f32
    %3 = nvvm.redux.sync fmin %arg0, %arg1 {abs = true, nan = true} : f32 -> f32
    %4 = nvvm.redux.sync fmax %arg0, %arg1 : f32 -> f32
    %5 = nvvm.redux.sync fmax %arg0, %arg1 {abs = true} : f32 -> f32
    %6 = nvvm.redux.sync fmax %arg0, %arg1 {nan = true} : f32 -> f32
    %7 = nvvm.redux.sync fmax %arg0, %arg1 {abs = true, nan = true} : f32 -> f32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_redux_sync", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: i32, %arg3: i32):
    %8 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind add>, nan = false}> : (i32, i32) -> i32
    %9 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind umax>, nan = false}> : (i32, i32) -> i32
    %10 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind umin>, nan = false}> : (i32, i32) -> i32
    %11 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind and>, nan = false}> : (i32, i32) -> i32
    %12 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind or>, nan = false}> : (i32, i32) -> i32
    %13 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind xor>, nan = false}> : (i32, i32) -> i32
    %14 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind max>, nan = false}> : (i32, i32) -> i32
    %15 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind min>, nan = false}> : (i32, i32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_redux_sync_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: i32):
    %0 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = false, kind = #nvvm<reduction_kind fmin>, nan = false}> : (f32, i32) -> f32
    %1 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = true, kind = #nvvm<reduction_kind fmin>, nan = false}> : (f32, i32) -> f32
    %2 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = false, kind = #nvvm<reduction_kind fmin>, nan = true}> : (f32, i32) -> f32
    %3 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = true, kind = #nvvm<reduction_kind fmin>, nan = true}> : (f32, i32) -> f32
    %4 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = false, kind = #nvvm<reduction_kind fmax>, nan = false}> : (f32, i32) -> f32
    %5 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = true, kind = #nvvm<reduction_kind fmax>, nan = false}> : (f32, i32) -> f32
    %6 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = false, kind = #nvvm<reduction_kind fmax>, nan = true}> : (f32, i32) -> f32
    %7 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = true, kind = #nvvm<reduction_kind fmax>, nan = true}> : (f32, i32) -> f32
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_types_cover_3 {
            input: r#"llvm.func @omp_atomic_compare(
  %x : !llvm.ptr, %e : i32, %d : i32,
  %xf : !llvm.ptr, %ef : f32, %df : f32,
  %xc : !llvm.ptr, %ec : !llvm.struct<(f32, f32)>, %dc : !llvm.struct<(f32, f32)>,
  %xp : !llvm.ptr, %ep : !llvm.ptr, %dp : !llvm.ptr) {

  // Integer equality  →  cmpxchg
  omp.atomic.compare %x : !llvm.ptr {
  ^bb0(%xval : i32):
    %cmp0 = llvm.icmp "eq" %xval, %e : i32
    %sel0 = llvm.select %cmp0, %d, %xval : i1, i32
    omp.yield(%sel0 : i32)
  }

  // Float equality  →  NaN guard + ±0.0 guard + cmpxchg.
  // IEEE 754: NaN != NaN but same-bit-pattern NaN would match in cmpxchg;
  // -0.0 == +0.0 but different bit patterns would mismatch.
  // NaN check: skip cmpxchg if either E or X is NaN.
  // NaNBB: NaN == anything is always false; skip cmpxchg.
  // NotNaNBB: check ±0.0.
  // ZeroBB: cmpxchg with x's bit-pattern; goto end.
  // NormalBB: original cmpxchg; goto end.
  // ExitBB: phi merge (3-way: NaN, Zero, Normal).
  omp.atomic.compare %xf : !llvm.ptr {
  ^bb0(%xval : f32):
    %cmp1 = llvm.fcmp "oeq" %xval, %ef : f32
    %sel1 = llvm.select %cmp1, %df, %xval : i1, f32
    omp.yield(%sel1 : f32)
  }

  // Complex equality  →  bitcasted integer cmpxchg with consistent alignment
  omp.atomic.compare %xc : !llvm.ptr {
  ^bb0(%xval : !llvm.struct<(f32, f32)>):
    %re_x = llvm.extractvalue %xval[0] : !llvm.struct<(f32, f32)>
    %re_e = llvm.extractvalue %ec[0] : !llvm.struct<(f32, f32)>
    %cmp_re = llvm.fcmp "oeq" %re_x, %re_e : f32
    %im_x = llvm.extractvalue %xval[1] : !llvm.struct<(f32, f32)>
    %im_e = llvm.extractvalue %ec[1] : !llvm.struct<(f32, f32)>
    %cmp_im = llvm.fcmp "oeq" %im_x, %im_e : f32
    %cmp = llvm.and %cmp_re, %cmp_im : i1
    %sel = llvm.select %cmp, %dc, %xval : i1, !llvm.struct<(f32, f32)>
    omp.yield(%sel : !llvm.struct<(f32, f32)>)
  }

  // Integer x < e  →  atomicrmw max (signed)
  omp.atomic.compare %x : !llvm.ptr {
  ^bb0(%xval : i32):
    %cmp2 = llvm.icmp "slt" %xval, %e : i32
    %sel2 = llvm.select %cmp2, %e, %xval : i1, i32
    omp.yield(%sel2 : i32)
  }

  // Integer x > e  →  atomicrmw min (signed)
  omp.atomic.compare %x : !llvm.ptr {
  ^bb0(%xval : i32):
    %cmp3 = llvm.icmp "sgt" %xval, %e : i32
    %sel3 = llvm.select %cmp3, %e, %xval : i1, i32
    omp.yield(%sel3 : i32)
  }

  // Float x < e  →  atomicrmw fmax (reversed)
  omp.atomic.compare %xf : !llvm.ptr {
  ^bb0(%xval : f32):
    %cmp4 = llvm.fcmp "olt" %xval, %ef : f32
    %sel4 = llvm.select %cmp4, %ef, %xval : i1, f32
    omp.yield(%sel4 : f32)
  }

  // Float x > e  →  atomicrmw fmin (reversed)
  omp.atomic.compare %xf : !llvm.ptr {
  ^bb0(%xval : f32):
    %cmp5 = llvm.fcmp "ogt" %xval, %ef : f32
    %sel5 = llvm.select %cmp5, %ef, %xval : i1, f32
    omp.yield(%sel5 : f32)
  }

  // Integer equality with seq_cst  →  cmpxchg + flush
  omp.atomic.compare memory_order(seq_cst) %x : !llvm.ptr {
  ^bb0(%xval6 : i32):
    %cmp6 = llvm.icmp "eq" %xval6, %e : i32
    %sel6 = llvm.select %cmp6, %d, %xval6 : i1, i32
    omp.yield(%sel6 : i32)
  }

  // Complex equality with seq_cst  →  cmpxchg + flush
  omp.atomic.compare memory_order(seq_cst) %xc : !llvm.ptr {
  ^bb0(%xval7 : !llvm.struct<(f32, f32)>):
    %re_x7 = llvm.extractvalue %xval7[0] : !llvm.struct<(f32, f32)>
    %re_e7 = llvm.extractvalue %ec[0] : !llvm.struct<(f32, f32)>
    %cmp_re7 = llvm.fcmp "oeq" %re_x7, %re_e7 : f32
    %im_x7 = llvm.extractvalue %xval7[1] : !llvm.struct<(f32, f32)>
    %im_e7 = llvm.extractvalue %ec[1] : !llvm.struct<(f32, f32)>
    %cmp_im7 = llvm.fcmp "oeq" %im_x7, %im_e7 : f32
    %cmp7 = llvm.and %cmp_re7, %cmp_im7 : i1
    %sel7 = llvm.select %cmp7, %dc, %xval7 : i1, !llvm.struct<(f32, f32)>
    omp.yield(%sel7 : !llvm.struct<(f32, f32)>)
  }

  // pointer-associated integer target:
  %eval = llvm.load %ep : !llvm.ptr -> i32
  %dval = llvm.load %dp : !llvm.ptr -> i32
  omp.atomic.compare %xp : !llvm.ptr {
  ^bb0(%xval : i32):
    %cmp = llvm.icmp "eq" %xval, %eval : i32
    %sel = llvm.select %cmp, %dval, %xval : i1, i32
    omp.yield(%sel : i32)
  }

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_atomic_compare(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32, %arg3: !llvm.ptr, %arg4: f32, %arg5: f32, %arg6: !llvm.ptr, %arg7: !llvm.struct<(f32, f32)>, %arg8: !llvm.struct<(f32, f32)>, %arg9: !llvm.ptr, %arg10: !llvm.ptr, %arg11: !llvm.ptr) {
    omp.atomic.compare %arg0 : !llvm.ptr {
    ^bb0(%arg12: i32):
      %2 = llvm.icmp "eq" %arg12, %arg1 : i32
      %3 = llvm.select %2, %arg2, %arg12 : i1, i32
      omp.yield(%3 : i32)
    }
    omp.atomic.compare %arg3 : !llvm.ptr {
    ^bb0(%arg12: f32):
      %2 = llvm.fcmp "oeq" %arg12, %arg4 : f32
      %3 = llvm.select %2, %arg5, %arg12 : i1, f32
      omp.yield(%3 : f32)
    }
    omp.atomic.compare %arg6 : !llvm.ptr {
    ^bb0(%arg12: !llvm.struct<(f32, f32)>):
      %2 = llvm.extractvalue %arg12[0] : !llvm.struct<(f32, f32)> 
      %3 = llvm.extractvalue %arg7[0] : !llvm.struct<(f32, f32)> 
      %4 = llvm.fcmp "oeq" %2, %3 : f32
      %5 = llvm.extractvalue %arg12[1] : !llvm.struct<(f32, f32)> 
      %6 = llvm.extractvalue %arg7[1] : !llvm.struct<(f32, f32)> 
      %7 = llvm.fcmp "oeq" %5, %6 : f32
      %8 = llvm.and %4, %7 : i1
      %9 = llvm.select %8, %arg8, %arg12 : i1, !llvm.struct<(f32, f32)>
      omp.yield(%9 : !llvm.struct<(f32, f32)>)
    }
    omp.atomic.compare %arg0 : !llvm.ptr {
    ^bb0(%arg12: i32):
      %2 = llvm.icmp "slt" %arg12, %arg1 : i32
      %3 = llvm.select %2, %arg1, %arg12 : i1, i32
      omp.yield(%3 : i32)
    }
    omp.atomic.compare %arg0 : !llvm.ptr {
    ^bb0(%arg12: i32):
      %2 = llvm.icmp "sgt" %arg12, %arg1 : i32
      %3 = llvm.select %2, %arg1, %arg12 : i1, i32
      omp.yield(%3 : i32)
    }
    omp.atomic.compare %arg3 : !llvm.ptr {
    ^bb0(%arg12: f32):
      %2 = llvm.fcmp "olt" %arg12, %arg4 : f32
      %3 = llvm.select %2, %arg4, %arg12 : i1, f32
      omp.yield(%3 : f32)
    }
    omp.atomic.compare %arg3 : !llvm.ptr {
    ^bb0(%arg12: f32):
      %2 = llvm.fcmp "ogt" %arg12, %arg4 : f32
      %3 = llvm.select %2, %arg4, %arg12 : i1, f32
      omp.yield(%3 : f32)
    }
    omp.atomic.compare memory_order(seq_cst) %arg0 : !llvm.ptr {
    ^bb0(%arg12: i32):
      %2 = llvm.icmp "eq" %arg12, %arg1 : i32
      %3 = llvm.select %2, %arg2, %arg12 : i1, i32
      omp.yield(%3 : i32)
    }
    omp.atomic.compare memory_order(seq_cst) %arg6 : !llvm.ptr {
    ^bb0(%arg12: !llvm.struct<(f32, f32)>):
      %2 = llvm.extractvalue %arg12[0] : !llvm.struct<(f32, f32)> 
      %3 = llvm.extractvalue %arg7[0] : !llvm.struct<(f32, f32)> 
      %4 = llvm.fcmp "oeq" %2, %3 : f32
      %5 = llvm.extractvalue %arg12[1] : !llvm.struct<(f32, f32)> 
      %6 = llvm.extractvalue %arg7[1] : !llvm.struct<(f32, f32)> 
      %7 = llvm.fcmp "oeq" %5, %6 : f32
      %8 = llvm.and %4, %7 : i1
      %9 = llvm.select %8, %arg8, %arg12 : i1, !llvm.struct<(f32, f32)>
      omp.yield(%9 : !llvm.struct<(f32, f32)>)
    }
    %0 = llvm.load %arg10 : !llvm.ptr -> i32
    %1 = llvm.load %arg11 : !llvm.ptr -> i32
    omp.atomic.compare %arg9 : !llvm.ptr {
    ^bb0(%arg12: i32):
      %2 = llvm.icmp "eq" %arg12, %0 : i32
      %3 = llvm.select %2, %1, %arg12 : i1, i32
      omp.yield(%3 : i32)
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32, ptr, f32, f32, ptr, struct<(f32, f32)>, struct<(f32, f32)>, ptr, ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_compare", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32, %arg3: !llvm.ptr, %arg4: f32, %arg5: f32, %arg6: !llvm.ptr, %arg7: !llvm.struct<(f32, f32)>, %arg8: !llvm.struct<(f32, f32)>, %arg9: !llvm.ptr, %arg10: !llvm.ptr, %arg11: !llvm.ptr):
    "omp.atomic.compare"(%arg0) ({
    ^bb0(%arg21: i32):
      %32 = "llvm.icmp"(%arg21, %arg1) <{predicate = 0 : i64}> : (i32, i32) -> i1
      %33 = "llvm.select"(%32, %arg2, %arg21) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, i32, i32) -> i32
      "omp.yield"(%33) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "omp.atomic.compare"(%arg3) ({
    ^bb0(%arg20: f32):
      %30 = "llvm.fcmp"(%arg20, %arg4) <{fastmathFlags = #llvm.fastmath<none>, predicate = 1 : i64}> : (f32, f32) -> i1
      %31 = "llvm.select"(%30, %arg5, %arg20) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, f32, f32) -> f32
      "omp.yield"(%31) : (f32) -> ()
    }) : (!llvm.ptr) -> ()
    "omp.atomic.compare"(%arg6) ({
    ^bb0(%arg19: !llvm.struct<(f32, f32)>):
      %22 = "llvm.extractvalue"(%arg19) <{position = array<i64: 0>}> : (!llvm.struct<(f32, f32)>) -> f32
      %23 = "llvm.extractvalue"(%arg7) <{position = array<i64: 0>}> : (!llvm.struct<(f32, f32)>) -> f32
      %24 = "llvm.fcmp"(%22, %23) <{fastmathFlags = #llvm.fastmath<none>, predicate = 1 : i64}> : (f32, f32) -> i1
      %25 = "llvm.extractvalue"(%arg19) <{position = array<i64: 1>}> : (!llvm.struct<(f32, f32)>) -> f32
      %26 = "llvm.extractvalue"(%arg7) <{position = array<i64: 1>}> : (!llvm.struct<(f32, f32)>) -> f32
      %27 = "llvm.fcmp"(%25, %26) <{fastmathFlags = #llvm.fastmath<none>, predicate = 1 : i64}> : (f32, f32) -> i1
      %28 = "llvm.and"(%24, %27) : (i1, i1) -> i1
      %29 = "llvm.select"(%28, %arg8, %arg19) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, !llvm.struct<(f32, f32)>, !llvm.struct<(f32, f32)>) -> !llvm.struct<(f32, f32)>
      "omp.yield"(%29) : (!llvm.struct<(f32, f32)>) -> ()
    }) : (!llvm.ptr) -> ()
    "omp.atomic.compare"(%arg0) ({
    ^bb0(%arg18: i32):
      %20 = "llvm.icmp"(%arg18, %arg1) <{predicate = 2 : i64}> : (i32, i32) -> i1
      %21 = "llvm.select"(%20, %arg1, %arg18) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, i32, i32) -> i32
      "omp.yield"(%21) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "omp.atomic.compare"(%arg0) ({
    ^bb0(%arg17: i32):
      %18 = "llvm.icmp"(%arg17, %arg1) <{predicate = 4 : i64}> : (i32, i32) -> i1
      %19 = "llvm.select"(%18, %arg1, %arg17) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, i32, i32) -> i32
      "omp.yield"(%19) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "omp.atomic.compare"(%arg3) ({
    ^bb0(%arg16: f32):
      %16 = "llvm.fcmp"(%arg16, %arg4) <{fastmathFlags = #llvm.fastmath<none>, predicate = 4 : i64}> : (f32, f32) -> i1
      %17 = "llvm.select"(%16, %arg4, %arg16) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, f32, f32) -> f32
      "omp.yield"(%17) : (f32) -> ()
    }) : (!llvm.ptr) -> ()
    "omp.atomic.compare"(%arg3) ({
    ^bb0(%arg15: f32):
      %14 = "llvm.fcmp"(%arg15, %arg4) <{fastmathFlags = #llvm.fastmath<none>, predicate = 2 : i64}> : (f32, f32) -> i1
      %15 = "llvm.select"(%14, %arg4, %arg15) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, f32, f32) -> f32
      "omp.yield"(%15) : (f32) -> ()
    }) : (!llvm.ptr) -> ()
    "omp.atomic.compare"(%arg0) <{memory_order = #omp<memoryorderkind seq_cst>}> ({
    ^bb0(%arg14: i32):
      %12 = "llvm.icmp"(%arg14, %arg1) <{predicate = 0 : i64}> : (i32, i32) -> i1
      %13 = "llvm.select"(%12, %arg2, %arg14) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, i32, i32) -> i32
      "omp.yield"(%13) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "omp.atomic.compare"(%arg6) <{memory_order = #omp<memoryorderkind seq_cst>}> ({
    ^bb0(%arg13: !llvm.struct<(f32, f32)>):
      %4 = "llvm.extractvalue"(%arg13) <{position = array<i64: 0>}> : (!llvm.struct<(f32, f32)>) -> f32
      %5 = "llvm.extractvalue"(%arg7) <{position = array<i64: 0>}> : (!llvm.struct<(f32, f32)>) -> f32
      %6 = "llvm.fcmp"(%4, %5) <{fastmathFlags = #llvm.fastmath<none>, predicate = 1 : i64}> : (f32, f32) -> i1
      %7 = "llvm.extractvalue"(%arg13) <{position = array<i64: 1>}> : (!llvm.struct<(f32, f32)>) -> f32
      %8 = "llvm.extractvalue"(%arg7) <{position = array<i64: 1>}> : (!llvm.struct<(f32, f32)>) -> f32
      %9 = "llvm.fcmp"(%7, %8) <{fastmathFlags = #llvm.fastmath<none>, predicate = 1 : i64}> : (f32, f32) -> i1
      %10 = "llvm.and"(%6, %9) : (i1, i1) -> i1
      %11 = "llvm.select"(%10, %arg8, %arg13) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, !llvm.struct<(f32, f32)>, !llvm.struct<(f32, f32)>) -> !llvm.struct<(f32, f32)>
      "omp.yield"(%11) : (!llvm.struct<(f32, f32)>) -> ()
    }) : (!llvm.ptr) -> ()
    %0 = "llvm.load"(%arg10) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    %1 = "llvm.load"(%arg11) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "omp.atomic.compare"(%arg9) ({
    ^bb0(%arg12: i32):
      %2 = "llvm.icmp"(%arg12, %0) <{predicate = 0 : i64}> : (i32, i32) -> i1
      %3 = "llvm.select"(%2, %1, %arg12) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, i32, i32) -> i32
      "omp.yield"(%3) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_types_cover_4 {
            input: r#"llvm.comdat @__llvm_comdat {
  llvm.comdat_selector @any_comdat any
  llvm.comdat_selector @exactmatch_comdat exactmatch
  llvm.comdat_selector @largest_comdat largest
  llvm.comdat_selector @nodeduplicate_comdat nodeduplicate
  llvm.comdat_selector @samesize_comdat samesize
}
"#,
            custom: r#"module {
  llvm.comdat @__llvm_comdat {
    llvm.comdat_selector @any_comdat any
    llvm.comdat_selector @exactmatch_comdat exactmatch
    llvm.comdat_selector @largest_comdat largest
    llvm.comdat_selector @nodeduplicate_comdat nodeduplicate
    llvm.comdat_selector @samesize_comdat samesize
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.comdat"() <{sym_name = "__llvm_comdat"}> ({
    "llvm.comdat_selector"() <{comdat = 0 : i64, sym_name = "any_comdat"}> : () -> ()
    "llvm.comdat_selector"() <{comdat = 1 : i64, sym_name = "exactmatch_comdat"}> : () -> ()
    "llvm.comdat_selector"() <{comdat = 2 : i64, sym_name = "largest_comdat"}> : () -> ()
    "llvm.comdat_selector"() <{comdat = 3 : i64, sym_name = "nodeduplicate_comdat"}> : () -> ()
    "llvm.comdat_selector"() <{comdat = 4 : i64, sym_name = "samesize_comdat"}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_types_cover_5 {
            input: r#"#alias_scope_domain = #llvm.alias_scope_domain<id = distinct[0]<>, description = "The domain">
#alias_scope = #llvm.alias_scope<id = distinct[0]<>, domain = #alias_scope_domain, description = "The domain">
#alias_scope_domain2 = #llvm.alias_scope_domain<id = "domainid", description = "The domain">
#alias_scope2 = #llvm.alias_scope<id = "stringid", domain = #alias_scope_domain2, description = "The domain">
func.func @atomicrmw(%ptr : !llvm.ptr, %f32 : f32, %f16_vec : vector<2xf16>) {
  %0 = llvm.atomicrmw fadd %ptr, %f32 monotonic : !llvm.ptr, f32
  %1 = llvm.atomicrmw volatile fsub %ptr, %f32 syncscope("singlethread") monotonic {alignment = 16 : i64} : !llvm.ptr, f32
  %2 = llvm.atomicrmw fmin %ptr, %f16_vec monotonic : !llvm.ptr, vector<2xf16>
  %3 = llvm.atomicrmw fminimumnum %ptr, %f32 monotonic : !llvm.ptr, f32
  llvm.return
}
"#,
            custom: r#"module {
  func.func @atomicrmw(%arg0: !llvm.ptr, %arg1: f32, %arg2: vector<2xf16>) {
    %0 = llvm.atomicrmw fadd %arg0, %arg1 monotonic : !llvm.ptr, f32
    %1 = llvm.atomicrmw volatile fsub %arg0, %arg1 syncscope("singlethread") monotonic {alignment = 16 : i64} : !llvm.ptr, f32
    %2 = llvm.atomicrmw fmin %arg0, %arg2 monotonic : !llvm.ptr, vector<2xf16>
    %3 = llvm.atomicrmw fminimumnum %arg0, %arg1 monotonic : !llvm.ptr, f32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr, f32, vector<2xf16>) -> (), sym_name = "atomicrmw"}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: f32, %arg2: vector<2xf16>):
    %0 = "llvm.atomicrmw"(%arg0, %arg1) <{bin_op = 11 : i64, ordering = 2 : i64}> : (!llvm.ptr, f32) -> f32
    %1 = "llvm.atomicrmw"(%arg0, %arg1) <{alignment = 16 : i64, bin_op = 12 : i64, ordering = 2 : i64, syncscope = "singlethread", volatile_}> : (!llvm.ptr, f32) -> f32
    %2 = "llvm.atomicrmw"(%arg0, %arg2) <{bin_op = 14 : i64, ordering = 2 : i64}> : (!llvm.ptr, vector<2xf16>) -> vector<2xf16>
    %3 = "llvm.atomicrmw"(%arg0, %arg1) <{bin_op = 22 : i64, ordering = 2 : i64}> : (!llvm.ptr, f32) -> f32
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_types_cover_6 {
            input: r#"func.func @ops(f32, f32, i32, i32, f64) -> (f32, i32) {
^bb0(%arg0: f32, %arg1: f32, %arg2: i32, %arg3: i32, %arg4: f64):
  %0 = arith.subf %arg0, %arg1: f32
  %1 = arith.subi %arg2, %arg3: i32
  %2 = arith.cmpi slt, %arg2, %1 : i32
  %3 = arith.cmpi sle, %arg2, %1 : i32
  %4 = arith.cmpi sgt, %arg2, %1 : i32
  %5 = arith.cmpi ult, %arg2, %1 : i32
  %6 = arith.cmpi ule, %arg2, %1 : i32
  %7 = arith.cmpi ugt, %arg2, %1 : i32
  %8 = arith.cmpi eq, %arg2, %1 : i32
  %9 = arith.divsi %arg2, %arg3 : i32
  %10 = arith.divui %arg2, %arg3 : i32
  %11 = arith.remsi %arg2, %arg3 : i32
  %12 = arith.remui %arg2, %arg3 : i32
  %13 = arith.divf %arg0, %arg1 : f32
  %14 = arith.remf %arg0, %arg1 : f32
  %15 = arith.andi %arg2, %arg3 : i32
  %16 = arith.ori %arg2, %arg3 : i32
  %17 = arith.xori %arg2, %arg3 : i32
  %18 = arith.constant 7.9e-01 : f64
  %19 = arith.shli %arg2, %arg3 : i32
  %20 = arith.shrsi %arg2, %arg3 : i32
  %21 = arith.shrui %arg2, %arg3 : i32
  // There is no type conversion rule for tf32.
  %22 = arith.constant 2.0 : tf32
  return %0, %10 : f32, i32
}
"#,
            custom: r#"module {
  func.func @ops(%arg0: f32, %arg1: f32, %arg2: i32, %arg3: i32, %arg4: f64) -> (f32, i32) {
    %0 = arith.subf %arg0, %arg1 : f32
    %1 = arith.subi %arg2, %arg3 : i32
    %2 = arith.cmpi slt, %arg2, %1 : i32
    %3 = arith.cmpi sle, %arg2, %1 : i32
    %4 = arith.cmpi sgt, %arg2, %1 : i32
    %5 = arith.cmpi ult, %arg2, %1 : i32
    %6 = arith.cmpi ule, %arg2, %1 : i32
    %7 = arith.cmpi ugt, %arg2, %1 : i32
    %8 = arith.cmpi eq, %arg2, %1 : i32
    %9 = arith.divsi %arg2, %arg3 : i32
    %10 = arith.divui %arg2, %arg3 : i32
    %11 = arith.remsi %arg2, %arg3 : i32
    %12 = arith.remui %arg2, %arg3 : i32
    %13 = arith.divf %arg0, %arg1 : f32
    %14 = arith.remf %arg0, %arg1 : f32
    %15 = arith.andi %arg2, %arg3 : i32
    %16 = arith.ori %arg2, %arg3 : i32
    %17 = arith.xori %arg2, %arg3 : i32
    %cst = arith.constant 7.900000e-01 : f64
    %18 = arith.shli %arg2, %arg3 : i32
    %19 = arith.shrsi %arg2, %arg3 : i32
    %20 = arith.shrui %arg2, %arg3 : i32
    %cst_0 = arith.constant 2.000000e+00 : tf32
    return %0, %10 : f32, i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32, i32, i32, f64) -> (f32, i32), sym_name = "ops"}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: i32, %arg3: i32, %arg4: f64):
    %0 = "arith.subf"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %1 = "arith.subi"(%arg2, %arg3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %2 = "arith.cmpi"(%arg2, %1) <{predicate = 2 : i64}> : (i32, i32) -> i1
    %3 = "arith.cmpi"(%arg2, %1) <{predicate = 3 : i64}> : (i32, i32) -> i1
    %4 = "arith.cmpi"(%arg2, %1) <{predicate = 4 : i64}> : (i32, i32) -> i1
    %5 = "arith.cmpi"(%arg2, %1) <{predicate = 6 : i64}> : (i32, i32) -> i1
    %6 = "arith.cmpi"(%arg2, %1) <{predicate = 7 : i64}> : (i32, i32) -> i1
    %7 = "arith.cmpi"(%arg2, %1) <{predicate = 8 : i64}> : (i32, i32) -> i1
    %8 = "arith.cmpi"(%arg2, %1) <{predicate = 0 : i64}> : (i32, i32) -> i1
    %9 = "arith.divsi"(%arg2, %arg3) : (i32, i32) -> i32
    %10 = "arith.divui"(%arg2, %arg3) : (i32, i32) -> i32
    %11 = "arith.remsi"(%arg2, %arg3) : (i32, i32) -> i32
    %12 = "arith.remui"(%arg2, %arg3) : (i32, i32) -> i32
    %13 = "arith.divf"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %14 = "arith.remf"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %15 = "arith.andi"(%arg2, %arg3) : (i32, i32) -> i32
    %16 = "arith.ori"(%arg2, %arg3) : (i32, i32) -> i32
    %17 = "arith.xori"(%arg2, %arg3) : (i32, i32) -> i32
    %18 = "arith.constant"() <{value = 7.900000e-01 : f64}> : () -> f64
    %19 = "arith.shli"(%arg2, %arg3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %20 = "arith.shrsi"(%arg2, %arg3) : (i32, i32) -> i32
    %21 = "arith.shrui"(%arg2, %arg3) : (i32, i32) -> i32
    %22 = "arith.constant"() <{value = 2.000000e+00 : tf32}> : () -> tf32
    "func.return"(%0, %10) : (f32, i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_types_cover_7 {
            input: r#"// Tests different variants of ptr_add operation with various attributes
// (regular, nusw, nuw, inbounds)
func.func @test_ptr_add(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: index) -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) {
  %0 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, index
  %1 = ptr.ptr_add nusw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, index
  %2 = ptr.ptr_add nuw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, index
  %3 = ptr.ptr_add inbounds %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, index
  return %0, %1, %2, %3 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>
}

// Tests type_offset operation which returns the size of different types
func.func @test_type_offset() -> (index, index, index) {
  %0 = ptr.type_offset f32 : index
  %1 = ptr.type_offset i64 : index
  %2 = ptr.type_offset !llvm.struct<(i32, f64)> : index
  return %0, %1, %2 : index, index, index
}

// Tests converting a memref to a pointer using to_ptr
func.func @test_to_ptr(%arg0: memref<10xf32, #ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space> {
  %0 = ptr.to_ptr %arg0 : memref<10xf32, #ptr.generic_space> -> <#ptr.generic_space>
  return %0 : !ptr.ptr<#ptr.generic_space>
}

// Tests extracting metadata from a static-sized memref
func.func @test_get_metadata_static(%arg0: memref<10x20xf32, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>> {
  %0 = ptr.get_metadata %arg0 : memref<10x20xf32, #ptr.generic_space>
  return %0 : !ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>>
}

// Tests extracting metadata from a dynamically-sized memref
func.func @test_get_metadata_dynamic(%arg0: memref<?x?xf32, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<?x?xf32, #ptr.generic_space>> {
  %0 = ptr.get_metadata %arg0 : memref<?x?xf32, #ptr.generic_space>
  return %0 : !ptr.ptr_metadata<memref<?x?xf32, #ptr.generic_space>>
}

// Tests reconstructing a static-sized memref from a pointer and metadata
func.func @test_from_ptr_static(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: !ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>>) -> memref<10x20xf32, #ptr.generic_space> {
  %0 = ptr.from_ptr %arg0 metadata %arg1 : <#ptr.generic_space> -> memref<10x20xf32, #ptr.generic_space>
  return %0 : memref<10x20xf32, #ptr.generic_space>
}

// Tests reconstructing a dynamically-sized memref from a pointer and metadata
func.func @test_from_ptr_dynamic(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: !ptr.ptr_metadata<memref<?x?xf32, #ptr.generic_space>>) -> memref<?x?xf32, #ptr.generic_space> {
  %0 = ptr.from_ptr %arg0 metadata %arg1 : <#ptr.generic_space> -> memref<?x?xf32, #ptr.generic_space>
  return %0 : memref<?x?xf32, #ptr.generic_space>
}

// Tests a round-trip conversion of a memref with mixed static/dynamic dimensions
func.func @test_memref_mixed(%arg0: memref<10x?x30xf32, #ptr.generic_space>) -> memref<10x?x30xf32, #ptr.generic_space> {
  %0 = ptr.to_ptr %arg0 : memref<10x?x30xf32, #ptr.generic_space> -> <#ptr.generic_space>
  %1 = ptr.get_metadata %arg0 : memref<10x?x30xf32, #ptr.generic_space>
  %2 = ptr.from_ptr %0 metadata %1 : <#ptr.generic_space> -> memref<10x?x30xf32, #ptr.generic_space>
  return %2 : memref<10x?x30xf32, #ptr.generic_space>
}

// Tests a round-trip conversion of a strided memref with explicit offset
func.func @test_memref_strided(%arg0: memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space>) -> memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space> {
  %0 = ptr.to_ptr %arg0 : memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space> -> <#ptr.generic_space>
  %1 = ptr.get_metadata %arg0 : memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space>
  %2 = ptr.from_ptr %0 metadata %1 : <#ptr.generic_space> -> memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space>
  return %2 : memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space>
}

// Tests a comprehensive scenario with fully dynamic memref, including pointer arithmetic
func.func @test_comprehensive_dynamic(%arg0: memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space>) -> memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space> {
  %0 = ptr.to_ptr %arg0 : memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space> -> <#ptr.generic_space>
  %1 = ptr.get_metadata %arg0 : memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space>
  %2 = ptr.type_offset f32 : index
  %3 = ptr.ptr_add inbounds %0, %2 : !ptr.ptr<#ptr.generic_space>, index
  %4 = ptr.from_ptr %3 metadata %1 : <#ptr.generic_space> -> memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space>
  return %4 : memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space>
}

// Tests a round-trip conversion of a 0D (scalar) memref
func.func @test_memref_0d(%arg0: memref<f32, #ptr.generic_space>) -> memref<f32, #ptr.generic_space> {
  %0 = ptr.to_ptr %arg0 : memref<f32, #ptr.generic_space> -> <#ptr.generic_space>
  %1 = ptr.get_metadata %arg0 : memref<f32, #ptr.generic_space>
  %2 = ptr.from_ptr %0 metadata %1 : <#ptr.generic_space> -> memref<f32, #ptr.generic_space>
  return %2 : memref<f32, #ptr.generic_space>
}

// Tests ptr indexing with a pointer coming from a memref.
func.func @test_memref_ptradd_indexing(%arg0: memref<10x?x30xf32, #ptr.generic_space>, %arg1: index) -> !ptr.ptr<#ptr.generic_space> {
  %0 = ptr.to_ptr %arg0 : memref<10x?x30xf32, #ptr.generic_space> -> <#ptr.generic_space>
  %1 = ptr.type_offset f32 : index
  %2 = arith.muli %1, %arg1 : index
  %3 = ptr.ptr_add %0, %2 : !ptr.ptr<#ptr.generic_space>, index
  return %3 : !ptr.ptr<#ptr.generic_space>
}

func.func @test_constant_address_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) {
  %addr_0 = ptr.constant #ptr.address<0> : !ptr.ptr<#ptr.generic_space>
  %null = ptr.constant #ptr.null : !ptr.ptr<#ptr.generic_space> 
  return %addr_0, %null : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>
}
"#,
            custom: r#"module {
  func.func @test_ptr_add(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: index) -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) {
    %0 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, index
    %1 = ptr.ptr_add nusw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, index
    %2 = ptr.ptr_add nuw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, index
    %3 = ptr.ptr_add inbounds %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, index
    return %0, %1, %2, %3 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>
  }
  func.func @test_type_offset() -> (index, index, index) {
    %0 = ptr.type_offset f32 : index
    %1 = ptr.type_offset i64 : index
    %2 = ptr.type_offset !llvm.struct<(i32, f64)> : index
    return %0, %1, %2 : index, index, index
  }
  func.func @test_to_ptr(%arg0: memref<10xf32, #ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space> {
    %0 = ptr.to_ptr %arg0 : memref<10xf32, #ptr.generic_space> -> <#ptr.generic_space>
    return %0 : !ptr.ptr<#ptr.generic_space>
  }
  func.func @test_get_metadata_static(%arg0: memref<10x20xf32, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>> {
    %0 = ptr.get_metadata %arg0 : memref<10x20xf32, #ptr.generic_space>
    return %0 : !ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>>
  }
  func.func @test_get_metadata_dynamic(%arg0: memref<?x?xf32, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<?x?xf32, #ptr.generic_space>> {
    %0 = ptr.get_metadata %arg0 : memref<?x?xf32, #ptr.generic_space>
    return %0 : !ptr.ptr_metadata<memref<?x?xf32, #ptr.generic_space>>
  }
  func.func @test_from_ptr_static(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: !ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>>) -> memref<10x20xf32, #ptr.generic_space> {
    %0 = ptr.from_ptr %arg0 metadata %arg1 : <#ptr.generic_space> -> memref<10x20xf32, #ptr.generic_space>
    return %0 : memref<10x20xf32, #ptr.generic_space>
  }
  func.func @test_from_ptr_dynamic(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: !ptr.ptr_metadata<memref<?x?xf32, #ptr.generic_space>>) -> memref<?x?xf32, #ptr.generic_space> {
    %0 = ptr.from_ptr %arg0 metadata %arg1 : <#ptr.generic_space> -> memref<?x?xf32, #ptr.generic_space>
    return %0 : memref<?x?xf32, #ptr.generic_space>
  }
  func.func @test_memref_mixed(%arg0: memref<10x?x30xf32, #ptr.generic_space>) -> memref<10x?x30xf32, #ptr.generic_space> {
    %0 = ptr.to_ptr %arg0 : memref<10x?x30xf32, #ptr.generic_space> -> <#ptr.generic_space>
    %1 = ptr.get_metadata %arg0 : memref<10x?x30xf32, #ptr.generic_space>
    %2 = ptr.from_ptr %0 metadata %1 : <#ptr.generic_space> -> memref<10x?x30xf32, #ptr.generic_space>
    return %2 : memref<10x?x30xf32, #ptr.generic_space>
  }
  func.func @test_memref_strided(%arg0: memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space>) -> memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space> {
    %0 = ptr.to_ptr %arg0 : memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space> -> <#ptr.generic_space>
    %1 = ptr.get_metadata %arg0 : memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space>
    %2 = ptr.from_ptr %0 metadata %1 : <#ptr.generic_space> -> memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space>
    return %2 : memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space>
  }
  func.func @test_comprehensive_dynamic(%arg0: memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space>) -> memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space> {
    %0 = ptr.to_ptr %arg0 : memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space> -> <#ptr.generic_space>
    %1 = ptr.get_metadata %arg0 : memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space>
    %2 = ptr.type_offset f32 : index
    %3 = ptr.ptr_add inbounds %0, %2 : !ptr.ptr<#ptr.generic_space>, index
    %4 = ptr.from_ptr %3 metadata %1 : <#ptr.generic_space> -> memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space>
    return %4 : memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space>
  }
  func.func @test_memref_0d(%arg0: memref<f32, #ptr.generic_space>) -> memref<f32, #ptr.generic_space> {
    %0 = ptr.to_ptr %arg0 : memref<f32, #ptr.generic_space> -> <#ptr.generic_space>
    %1 = ptr.get_metadata %arg0 : memref<f32, #ptr.generic_space>
    %2 = ptr.from_ptr %0 metadata %1 : <#ptr.generic_space> -> memref<f32, #ptr.generic_space>
    return %2 : memref<f32, #ptr.generic_space>
  }
  func.func @test_memref_ptradd_indexing(%arg0: memref<10x?x30xf32, #ptr.generic_space>, %arg1: index) -> !ptr.ptr<#ptr.generic_space> {
    %0 = ptr.to_ptr %arg0 : memref<10x?x30xf32, #ptr.generic_space> -> <#ptr.generic_space>
    %1 = ptr.type_offset f32 : index
    %2 = arith.muli %1, %arg1 : index
    %3 = ptr.ptr_add %0, %2 : !ptr.ptr<#ptr.generic_space>, index
    return %3 : !ptr.ptr<#ptr.generic_space>
  }
  func.func @test_constant_address_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) {
    %0 = ptr.constant #ptr.address<0> : !ptr.ptr<#ptr.generic_space>
    %1 = ptr.constant #ptr.null : !ptr.ptr<#ptr.generic_space>
    return %0, %1 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, index) -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>), sym_name = "test_ptr_add"}> ({
  ^bb0(%arg13: !ptr.ptr<#ptr.generic_space>, %arg14: index):
    %28 = "ptr.ptr_add"(%arg13, %arg14) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %29 = "ptr.ptr_add"(%arg13, %arg14) <{flags = 1 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %30 = "ptr.ptr_add"(%arg13, %arg14) <{flags = 2 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %31 = "ptr.ptr_add"(%arg13, %arg14) <{flags = 3 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    "func.return"(%28, %29, %30, %31) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (index, index, index), sym_name = "test_type_offset"}> ({
    %25 = "ptr.type_offset"() <{elementType = f32}> : () -> index
    %26 = "ptr.type_offset"() <{elementType = i64}> : () -> index
    %27 = "ptr.type_offset"() <{elementType = !llvm.struct<(i32, f64)>}> : () -> index
    "func.return"(%25, %26, %27) : (index, index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32, #ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space>, sym_name = "test_to_ptr"}> ({
  ^bb0(%arg12: memref<10xf32, #ptr.generic_space>):
    %24 = "ptr.to_ptr"(%arg12) : (memref<10xf32, #ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space>
    "func.return"(%24) : (!ptr.ptr<#ptr.generic_space>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10x20xf32, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>>, sym_name = "test_get_metadata_static"}> ({
  ^bb0(%arg11: memref<10x20xf32, #ptr.generic_space>):
    %23 = "ptr.get_metadata"(%arg11) : (memref<10x20xf32, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>>
    "func.return"(%23) : (!ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xf32, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<?x?xf32, #ptr.generic_space>>, sym_name = "test_get_metadata_dynamic"}> ({
  ^bb0(%arg10: memref<?x?xf32, #ptr.generic_space>):
    %22 = "ptr.get_metadata"(%arg10) : (memref<?x?xf32, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<?x?xf32, #ptr.generic_space>>
    "func.return"(%22) : (!ptr.ptr_metadata<memref<?x?xf32, #ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, !ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>>) -> memref<10x20xf32, #ptr.generic_space>, sym_name = "test_from_ptr_static"}> ({
  ^bb0(%arg8: !ptr.ptr<#ptr.generic_space>, %arg9: !ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>>):
    %21 = "ptr.from_ptr"(%arg8, %arg9) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr_metadata<memref<10x20xf32, #ptr.generic_space>>) -> memref<10x20xf32, #ptr.generic_space>
    "func.return"(%21) : (memref<10x20xf32, #ptr.generic_space>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, !ptr.ptr_metadata<memref<?x?xf32, #ptr.generic_space>>) -> memref<?x?xf32, #ptr.generic_space>, sym_name = "test_from_ptr_dynamic"}> ({
  ^bb0(%arg6: !ptr.ptr<#ptr.generic_space>, %arg7: !ptr.ptr_metadata<memref<?x?xf32, #ptr.generic_space>>):
    %20 = "ptr.from_ptr"(%arg6, %arg7) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr_metadata<memref<?x?xf32, #ptr.generic_space>>) -> memref<?x?xf32, #ptr.generic_space>
    "func.return"(%20) : (memref<?x?xf32, #ptr.generic_space>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10x?x30xf32, #ptr.generic_space>) -> memref<10x?x30xf32, #ptr.generic_space>, sym_name = "test_memref_mixed"}> ({
  ^bb0(%arg5: memref<10x?x30xf32, #ptr.generic_space>):
    %17 = "ptr.to_ptr"(%arg5) : (memref<10x?x30xf32, #ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space>
    %18 = "ptr.get_metadata"(%arg5) : (memref<10x?x30xf32, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<10x?x30xf32, #ptr.generic_space>>
    %19 = "ptr.from_ptr"(%17, %18) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr_metadata<memref<10x?x30xf32, #ptr.generic_space>>) -> memref<10x?x30xf32, #ptr.generic_space>
    "func.return"(%19) : (memref<10x?x30xf32, #ptr.generic_space>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space>) -> memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space>, sym_name = "test_memref_strided"}> ({
  ^bb0(%arg4: memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space>):
    %14 = "ptr.to_ptr"(%arg4) : (memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space>
    %15 = "ptr.get_metadata"(%arg4) : (memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space>>
    %16 = "ptr.from_ptr"(%14, %15) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr_metadata<memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space>>) -> memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space>
    "func.return"(%16) : (memref<10x20xf32, strided<[40, 2], offset: 5>, #ptr.generic_space>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space>) -> memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space>, sym_name = "test_comprehensive_dynamic"}> ({
  ^bb0(%arg3: memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space>):
    %9 = "ptr.to_ptr"(%arg3) : (memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space>
    %10 = "ptr.get_metadata"(%arg3) : (memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space>>
    %11 = "ptr.type_offset"() <{elementType = f32}> : () -> index
    %12 = "ptr.ptr_add"(%9, %11) <{flags = 3 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %13 = "ptr.from_ptr"(%12, %10) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr_metadata<memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space>>) -> memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space>
    "func.return"(%13) : (memref<?x?xf32, strided<[?, ?], offset: ?>, #ptr.generic_space>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<f32, #ptr.generic_space>) -> memref<f32, #ptr.generic_space>, sym_name = "test_memref_0d"}> ({
  ^bb0(%arg2: memref<f32, #ptr.generic_space>):
    %6 = "ptr.to_ptr"(%arg2) : (memref<f32, #ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space>
    %7 = "ptr.get_metadata"(%arg2) : (memref<f32, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<f32, #ptr.generic_space>>
    %8 = "ptr.from_ptr"(%6, %7) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr_metadata<memref<f32, #ptr.generic_space>>) -> memref<f32, #ptr.generic_space>
    "func.return"(%8) : (memref<f32, #ptr.generic_space>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10x?x30xf32, #ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>, sym_name = "test_memref_ptradd_indexing"}> ({
  ^bb0(%arg0: memref<10x?x30xf32, #ptr.generic_space>, %arg1: index):
    %2 = "ptr.to_ptr"(%arg0) : (memref<10x?x30xf32, #ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space>
    %3 = "ptr.type_offset"() <{elementType = f32}> : () -> index
    %4 = "arith.muli"(%3, %arg1) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %5 = "ptr.ptr_add"(%2, %4) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    "func.return"(%5) : (!ptr.ptr<#ptr.generic_space>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>), sym_name = "test_constant_address_ops"}> ({
    %0 = "ptr.constant"() <{value = #ptr.address<0> : !ptr.ptr<#ptr.generic_space>}> : () -> !ptr.ptr<#ptr.generic_space>
    %1 = "ptr.constant"() <{value = #ptr.null : !ptr.ptr<#ptr.generic_space>}> : () -> !ptr.ptr<#ptr.generic_space>
    "func.return"(%0, %1) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_types_cover_8 {
            input: r#"func.func @load_scalable(%memref : memref<200x100xf32>, %i : index, %j : index) -> vector<[8]xf32> {
  %0 = vector.load %memref[%i, %j] : memref<200x100xf32>, vector<[8]xf32>
  return %0 : vector<[8]xf32>
}

// ALL-LABEL: func @load_scalable
// ALL: %[[C100:.*]] = llvm.mlir.constant(100 : index) : i64
// ALL: %[[MUL:.*]] = llvm.mul %{{.*}}, %[[C100]]
// ALL: %[[ADD:.*]] = llvm.add %[[MUL]], %{{.*}}
// DEFAULT: %[[GEP:.*]] = llvm.getelementptr %{{.*}}[%[[ADD]]] : (!llvm.ptr, i64) -> !llvm.ptr, f32
// INBOUNDS: %[[GEP:.*]] = llvm.getelementptr inbounds|nuw %{{.*}}[%[[ADD]]] : (!llvm.ptr, i64) -> !llvm.ptr, f32
// ALL: llvm.load %[[GEP]] {alignment = 4 : i64} : !llvm.ptr -> vector<[8]xf32>
"#,
            custom: r#"module {
  func.func @load_scalable(%arg0: memref<200x100xf32>, %arg1: index, %arg2: index) -> vector<[8]xf32> {
    %0 = vector.load %arg0[%arg1, %arg2] : memref<200x100xf32>, vector<[8]xf32>
    return %0 : vector<[8]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<200x100xf32>, index, index) -> vector<[8]xf32>, sym_name = "load_scalable"}> ({
  ^bb0(%arg0: memref<200x100xf32>, %arg1: index, %arg2: index):
    %0 = "vector.load"(%arg0, %arg1, %arg2) : (memref<200x100xf32>, index, index) -> vector<[8]xf32>
    "func.return"(%0) : (vector<[8]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_types_cover_9 {
            input: r#"module @gemm attributes {gpu.container_module} {

  gpu.module @kernel {
    // - `cl_intel_subgroups` block load/store intrinsics operate at the *maximum* sub-group size,
    //     regardless of the active sub-group size. Make sure `clGetKernelSubGroupInfo` meets your expectations.
    // - The attribute `intel_reqd_sub_group_size` establishes the maximum sub-group size for a kernel.
    //
    // Note: launching 16 threads without explicit `intel_reqd_sub_group_size = 16` may still use
    //       the default sub-group size of 32.
    //
    // https://registry.khronos.org/OpenCL/extensions/intel/cl_intel_required_subgroup_size.html
    // https://registry.khronos.org/OpenCL/extensions/intel/cl_intel_subgroups.html

    gpu.func @block_load_store(%src: !llvm.ptr<1>, %dst: !llvm.ptr<1>) kernel  {
      %base_width = arith.constant 64 : i32 // bytewidth of the block
      %base_height = arith.constant 8 : i32 // number of rows
      %base_pitch = arith.constant 64 : i32 // bytewidth of the base row
      %x = arith.constant 0 : i32
      %y = arith.constant 0 : i32
      // If `intel_reqd_sub_group_size = 16` is not set, the default (32) is used and this `blockload2d`
      // would only load 4 elements into vector<8xi32>
      %loaded = xevm.blockload2d %src, %base_width, %base_height, %base_pitch, %x, %y
          <{elem_size_in_bits=32 : i32, tile_width=16 : i32, tile_height=8 : i32, v_blocks=1 : i32,
            transpose=false, pack_register=false, cache_control=#xevm.load_cache_control<L1c_L2c_L3c>}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi32>
      %loaded_f32 = vector.bitcast %loaded : vector<8xi32> to vector<8xf32>
      %c0 = arith.constant 0 : index
      %thread_x = gpu.thread_id x
      %thread_x_i64 = arith.index_cast %thread_x : index to i64
      %thread_x_i32 = llvm.trunc %thread_x_i64 : i64 to i32
      %thread_x_f32 = arith.sitofp %thread_x_i32 : i32 to f32
      %loaded_f32_modified = vector.insert %thread_x_f32, %loaded_f32[%c0] : f32 into vector<8xf32>
      %loaded_modified = vector.bitcast %loaded_f32_modified : vector<8xf32> to vector<8xi32>
      xevm.blockstore2d %dst, %base_width, %base_height, %base_pitch, %x, %y, %loaded_modified
          <{elem_size_in_bits=32 : i32, tile_width=16 : i32, tile_height=8 : i32, cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>}>
          : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>)
      gpu.return
    }
  }

  func.func @test(%src : memref<8x16xf32>) -> memref<8x16xf32> attributes {llvm.emit_c_interface} {
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index // Multiple of the *maximum sub-group size* (see `intel_reqd_sub_group_size`)
    %memref_src = gpu.alloc() : memref<8x16xf32>
    gpu.memcpy %memref_src, %src : memref<8x16xf32>, memref<8x16xf32>
    %src_ptr_as_idx = memref.extract_aligned_pointer_as_index %memref_src : memref<8x16xf32> -> index
    %src_ptr_as_i64 = arith.index_cast %src_ptr_as_idx : index to i64
    %src_ptr = llvm.inttoptr %src_ptr_as_i64 : i64 to !llvm.ptr
    %src_ptr_casted = llvm.addrspacecast %src_ptr : !llvm.ptr to !llvm.ptr<1>

    %memref_dst = gpu.alloc() : memref<8x16xf32>
    %dst_ptr_as_idx = memref.extract_aligned_pointer_as_index %memref_dst : memref<8x16xf32> -> index
    %dst_ptr_as_i64 = arith.index_cast %dst_ptr_as_idx : index to i64
    %dst_ptr = llvm.inttoptr %dst_ptr_as_i64 : i64 to !llvm.ptr
    %dst_ptr_casted = llvm.addrspacecast %dst_ptr : !llvm.ptr to !llvm.ptr<1>

    gpu.launch_func @kernel::@block_load_store blocks in (%c1, %c1, %c1) threads in (%c16, %c1, %c1)
        args(%src_ptr_casted : !llvm.ptr<1>, %dst_ptr_casted : !llvm.ptr<1>)
    gpu.dealloc %memref_src : memref<8x16xf32>
    %dst = memref.alloc() : memref<8x16xf32>
    gpu.memcpy %dst, %memref_dst : memref<8x16xf32>, memref<8x16xf32>
    gpu.dealloc %memref_dst : memref<8x16xf32>
    return %dst : memref<8x16xf32>
  }

  func.func @main() attributes {llvm.emit_c_interface} {
    %A = memref.alloc() : memref<8x16xf32>
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c16 = arith.constant 16 : index
    %c11_f32 = arith.constant 11.11 : f32
    scf.for %i = %c0 to %c8 step %c1 {
      scf.for %j = %c0 to %c16 step %c1 {
        memref.store %c11_f32, %A[%i, %j] : memref<8x16xf32>
      }
    }
    %B = call @test(%A) : (memref<8x16xf32>) -> memref<8x16xf32>
    %B_cast = memref.cast %B : memref<8x16xf32> to memref<*xf32>
    %A_cast = memref.cast %A : memref<8x16xf32> to memref<*xf32>
    call @printMemrefF32(%A_cast) : (memref<*xf32>) -> ()
    call @printMemrefF32(%B_cast) : (memref<*xf32>) -> ()



    memref.dealloc %A : memref<8x16xf32>
    memref.dealloc %B : memref<8x16xf32>
    return
  }
  func.func private @printMemrefF32(%ptr : memref<*xf32>)
}
"#,
            custom: r#"module @gemm attributes {gpu.container_module} {
  gpu.module @kernel {
    gpu.func @block_load_store(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<1>) kernel {
      %c64_i32 = arith.constant 64 : i32
      %c8_i32 = arith.constant 8 : i32
      %c64_i32_0 = arith.constant 64 : i32
      %c0_i32 = arith.constant 0 : i32
      %c0_i32_1 = arith.constant 0 : i32
      %0 = xevm.blockload2d %arg0, %c64_i32, %c8_i32, %c64_i32_0, %c0_i32, %c0_i32_1 <{cache_control = #xevm.load_cache_control<L1c_L2c_L3c>, elem_size_in_bits = 32 : i32, pack_register = false, tile_height = 8 : i32, tile_width = 16 : i32, transpose = false, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi32>
      %1 = vector.bitcast %0 : vector<8xi32> to vector<8xf32>
      %c0 = arith.constant 0 : index
      %thread_id_x = gpu.thread_id x
      %2 = arith.index_cast %thread_id_x : index to i64
      %3 = llvm.trunc %2 : i64 to i32
      %4 = arith.sitofp %3 : i32 to f32
      %5 = vector.insert %4, %1 [%c0] : f32 into vector<8xf32>
      %6 = vector.bitcast %5 : vector<8xf32> to vector<8xi32>
      xevm.blockstore2d %arg1, %c64_i32, %c8_i32, %c64_i32_0, %c0_i32, %c0_i32_1, %6 <{cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>, elem_size_in_bits = 32 : i32, tile_height = 8 : i32, tile_width = 16 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>)
      gpu.return
    }
  }
  func.func @test(%arg0: memref<8x16xf32>) -> memref<8x16xf32> attributes {llvm.emit_c_interface} {
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %memref = gpu.alloc  () : memref<8x16xf32>
    gpu.memcpy  %memref, %arg0 : memref<8x16xf32>, memref<8x16xf32>
    %intptr = memref.extract_aligned_pointer_as_index %memref : memref<8x16xf32> -> index
    %0 = arith.index_cast %intptr : index to i64
    %1 = llvm.inttoptr %0 : i64 to !llvm.ptr
    %2 = llvm.addrspacecast %1 : !llvm.ptr to !llvm.ptr<1>
    %memref_0 = gpu.alloc  () : memref<8x16xf32>
    %intptr_1 = memref.extract_aligned_pointer_as_index %memref_0 : memref<8x16xf32> -> index
    %3 = arith.index_cast %intptr_1 : index to i64
    %4 = llvm.inttoptr %3 : i64 to !llvm.ptr
    %5 = llvm.addrspacecast %4 : !llvm.ptr to !llvm.ptr<1>
    gpu.launch_func  @kernel::@block_load_store blocks in (%c1, %c1, %c1) threads in (%c16, %c1, %c1)  args(%2 : !llvm.ptr<1>, %5 : !llvm.ptr<1>)
    gpu.dealloc  %memref : memref<8x16xf32>
    %alloc = memref.alloc() : memref<8x16xf32>
    gpu.memcpy  %alloc, %memref_0 : memref<8x16xf32>, memref<8x16xf32>
    gpu.dealloc  %memref_0 : memref<8x16xf32>
    return %alloc : memref<8x16xf32>
  }
  func.func @main() attributes {llvm.emit_c_interface} {
    %alloc = memref.alloc() : memref<8x16xf32>
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c16 = arith.constant 16 : index
    %cst = arith.constant 1.111000e+01 : f32
    scf.for %arg0 = %c0 to %c8 step %c1 {
      scf.for %arg1 = %c0 to %c16 step %c1 {
        memref.store %cst, %alloc[%arg0, %arg1] : memref<8x16xf32>
      }
    }
    %0 = call @test(%alloc) : (memref<8x16xf32>) -> memref<8x16xf32>
    %cast = memref.cast %0 : memref<8x16xf32> to memref<*xf32>
    %cast_0 = memref.cast %alloc : memref<8x16xf32> to memref<*xf32>
    call @printMemrefF32(%cast_0) : (memref<*xf32>) -> ()
    call @printMemrefF32(%cast) : (memref<*xf32>) -> ()
    memref.dealloc %alloc : memref<8x16xf32>
    memref.dealloc %0 : memref<8x16xf32>
    return
  }
  func.func private @printMemrefF32(memref<*xf32>)
}

"#,
            generic: r#""builtin.module"() <{sym_name = "gemm"}> ({
  "gpu.module"() <{sym_name = "kernel"}> ({
    "gpu.func"() <{function_type = (!llvm.ptr<1>, !llvm.ptr<1>) -> (), kernel}> ({
    ^bb0(%arg3: !llvm.ptr<1>, %arg4: !llvm.ptr<1>):
      %22 = "arith.constant"() <{value = 64 : i32}> : () -> i32
      %23 = "arith.constant"() <{value = 8 : i32}> : () -> i32
      %24 = "arith.constant"() <{value = 64 : i32}> : () -> i32
      %25 = "arith.constant"() <{value = 0 : i32}> : () -> i32
      %26 = "arith.constant"() <{value = 0 : i32}> : () -> i32
      %27 = "xevm.blockload2d"(%arg3, %22, %23, %24, %25, %26) <{cache_control = #xevm.load_cache_control<L1c_L2c_L3c>, elem_size_in_bits = 32 : i32, pack_register = false, tile_height = 8 : i32, tile_width = 16 : i32, transpose = false, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi32>
      %28 = "vector.bitcast"(%27) : (vector<8xi32>) -> vector<8xf32>
      %29 = "arith.constant"() <{value = 0 : index}> : () -> index
      %30 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %31 = "arith.index_cast"(%30) : (index) -> i64
      %32 = "llvm.trunc"(%31) <{overflowFlags = 0 : i32}> : (i64) -> i32
      %33 = "arith.sitofp"(%32) : (i32) -> f32
      %34 = "vector.insert"(%33, %28, %29) <{static_position = array<i64: -9223372036854775808>}> : (f32, vector<8xf32>, index) -> vector<8xf32>
      %35 = "vector.bitcast"(%34) : (vector<8xf32>) -> vector<8xi32>
      "xevm.blockstore2d"(%arg4, %22, %23, %24, %25, %26, %35) <{cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>, elem_size_in_bits = 32 : i32, tile_height = 8 : i32, tile_width = 16 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "block_load_store"} : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<8x16xf32>) -> memref<8x16xf32>, sym_name = "test"}> ({
  ^bb0(%arg2: memref<8x16xf32>):
    %9 = "arith.constant"() <{value = 1 : index}> : () -> index
    %10 = "arith.constant"() <{value = 16 : index}> : () -> index
    %11 = "gpu.alloc"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> memref<8x16xf32>
    "gpu.memcpy"(%11, %arg2) : (memref<8x16xf32>, memref<8x16xf32>) -> ()
    %12 = "memref.extract_aligned_pointer_as_index"(%11) : (memref<8x16xf32>) -> index
    %13 = "arith.index_cast"(%12) : (index) -> i64
    %14 = "llvm.inttoptr"(%13) : (i64) -> !llvm.ptr
    %15 = "llvm.addrspacecast"(%14) : (!llvm.ptr) -> !llvm.ptr<1>
    %16 = "gpu.alloc"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> memref<8x16xf32>
    %17 = "memref.extract_aligned_pointer_as_index"(%16) : (memref<8x16xf32>) -> index
    %18 = "arith.index_cast"(%17) : (index) -> i64
    %19 = "llvm.inttoptr"(%18) : (i64) -> !llvm.ptr
    %20 = "llvm.addrspacecast"(%19) : (!llvm.ptr) -> !llvm.ptr<1>
    "gpu.launch_func"(%9, %9, %9, %10, %9, %9, %15, %20) <{kernel = @kernel::@block_load_store, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 2, 0>}> : (index, index, index, index, index, index, !llvm.ptr<1>, !llvm.ptr<1>) -> ()
    "gpu.dealloc"(%11) : (memref<8x16xf32>) -> ()
    %21 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<8x16xf32>
    "gpu.memcpy"(%21, %16) : (memref<8x16xf32>, memref<8x16xf32>) -> ()
    "gpu.dealloc"(%16) : (memref<8x16xf32>) -> ()
    "func.return"(%21) : (memref<8x16xf32>) -> ()
  }) {llvm.emit_c_interface} : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<8x16xf32>
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 8 : index}> : () -> index
    %4 = "arith.constant"() <{value = 16 : index}> : () -> index
    %5 = "arith.constant"() <{value = 1.111000e+01 : f32}> : () -> f32
    "scf.for"(%1, %3, %2) ({
    ^bb0(%arg0: index):
      "scf.for"(%1, %4, %2) ({
      ^bb0(%arg1: index):
        "memref.store"(%5, %0, %arg0, %arg1) : (f32, memref<8x16xf32>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %6 = "func.call"(%0) <{callee = @test}> : (memref<8x16xf32>) -> memref<8x16xf32>
    %7 = "memref.cast"(%6) : (memref<8x16xf32>) -> memref<*xf32>
    %8 = "memref.cast"(%0) : (memref<8x16xf32>) -> memref<*xf32>
    "func.call"(%8) <{callee = @printMemrefF32}> : (memref<*xf32>) -> ()
    "func.call"(%7) <{callee = @printMemrefF32}> : (memref<*xf32>) -> ()
    "memref.dealloc"(%0) : (memref<8x16xf32>) -> ()
    "memref.dealloc"(%6) : (memref<8x16xf32>) -> ()
    "func.return"() : () -> ()
  }) {llvm.emit_c_interface} : () -> ()
  "func.func"() <{function_type = (memref<*xf32>) -> (), sym_name = "printMemrefF32", sym_visibility = "private"}> ({
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept llvm_types_cover_10 {
            input: r#"llvm.func @volatile_load(%x : !llvm.ptr) {
  // A volatile load may have side-effects such as a write operation to arbitrary memory.
  // Make sure it is not removed.
  %0 = llvm.load volatile %x : !llvm.ptr -> i8
  // Same with monotonic atomics and any stricter modes.
  %2 = llvm.load %x atomic monotonic { alignment = 1 } : !llvm.ptr -> i8
  // But not unordered!
  %3 = llvm.load %x  atomic unordered { alignment = 1 } : !llvm.ptr -> i8
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @volatile_load(%arg0: !llvm.ptr) {
    %0 = llvm.load volatile %arg0 : !llvm.ptr -> i8
    %1 = llvm.load %arg0 atomic monotonic {alignment = 1 : i64} : !llvm.ptr -> i8
    %2 = llvm.load %arg0 atomic unordered {alignment = 1 : i64} : !llvm.ptr -> i8
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "volatile_load", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.load"(%arg0) <{ordering = 0 : i64, volatile_}> : (!llvm.ptr) -> i8
    %1 = "llvm.load"(%arg0) <{alignment = 1 : i64, ordering = 2 : i64}> : (!llvm.ptr) -> i8
    %2 = "llvm.load"(%arg0) <{alignment = 1 : i64, ordering = 1 : i64}> : (!llvm.ptr) -> i8
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_types_cover_11 {
            input: r#"func.func @lds_barrier() {
  // GFX908: llvm.inline_asm has_side_effects asm_dialect = att
  // GFX908-SAME: ";;;WARNING: BREAKS DEBUG WATCHES\0As_barrier"
  // GFX90A-NEXT: rocdl.s.barrier
  // GFX942-NEXT: rocdl.s.barrier
  // GFX10-NEXT: rocdl.s.barrier
  // GFX11-NEXT: rocdl.s.barrier
  // GFX12-NEXT: rocdl.s.barrier.signal id = -1
  // GFX12-NEXT: rocdl.s.barrier.wait id = -1
  // GFX1250-NEXT: rocdl.s.barrier.signal id = -1
  // GFX1250-NEXT: rocdl.s.barrier.wait id = -1
  amdgpu.lds_barrier
  func.return
}
"#,
            custom: r#"module {
  func.func @lds_barrier() {
    amdgpu.lds_barrier
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "lds_barrier"}> ({
    "amdgpu.lds_barrier"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_types_cover_12 {
            input: r#"omp.private {type = private} @simple_var.privatizer : i32

llvm.func @target_map_single_private() attributes {fir.internal_name = "_QPtarget_map_single_private"} {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %1 = llvm.alloca %0 x i32 {bindc_name = "simple_var"} : (i64) -> !llvm.ptr
  %3 = llvm.alloca %0 x i32 {bindc_name = "a"} : (i64) -> !llvm.ptr
  %4 = llvm.mlir.constant(2 : i32) : i32
  llvm.store %4, %3 : i32, !llvm.ptr
  %5 = omp.map.info var_ptr(%3 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr {name = "a"}
  omp.target kernel_type(generic) map_entries(%5 -> %arg0 : !llvm.ptr) private(@simple_var.privatizer %1 -> %arg1 : !llvm.ptr) {
    %6 = llvm.mlir.constant(10 : i32) : i32
    %7 = llvm.load %arg0 : !llvm.ptr -> i32
    %8 = llvm.add %7, %6 : i32
    llvm.store %8, %arg1 : i32, !llvm.ptr
    omp.terminator
  }
  llvm.return
}

omp.private {type = private} @n.privatizer : f32

llvm.func @target_map_2_privates() attributes {fir.internal_name = "_QPtarget_map_2_privates"} {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %1 = llvm.alloca %0 x i32 {bindc_name = "simple_var"} : (i64) -> !llvm.ptr
  %3 = llvm.alloca %0 x f32 {bindc_name = "n"} : (i64) -> !llvm.ptr
  %5 = llvm.alloca %0 x i32 {bindc_name = "a"} : (i64) -> !llvm.ptr
  %6 = llvm.mlir.constant(2 : i32) : i32
  llvm.store %6, %5 : i32, !llvm.ptr
  %7 = omp.map.info var_ptr(%5 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr {name = "a"}
  omp.target kernel_type(generic) map_entries(%7 -> %arg0 : !llvm.ptr) private(@simple_var.privatizer %1 -> %arg1, @n.privatizer %3 -> %arg2 : !llvm.ptr, !llvm.ptr) {
    %8 = llvm.mlir.constant(1.100000e+01 : f32) : f32
    %9 = llvm.mlir.constant(10 : i32) : i32
    %10 = llvm.load %arg0 : !llvm.ptr -> i32
    %11 = llvm.add %10, %9 : i32
    llvm.store %11, %arg1 : i32, !llvm.ptr
    %12 = llvm.load %arg1 : !llvm.ptr -> i32
    %13 = llvm.sitofp %12 : i32 to f32
    %14 = llvm.fadd %13, %8  {fastmathFlags = #llvm.fastmath<contract>} : f32
    llvm.store %14, %arg2 : f32, !llvm.ptr
    omp.terminator
  }
  llvm.return
}


// An entirely artifical privatizer that is meant to check multi-block
// privatizers. The idea here is to prove that we set the correct
// insertion points for the builder when generating, first, LLVM IR for the
// privatizer fmaximumnum then for the actual target region.
omp.private {type = private} @multi_block.privatizer : f32 init {
^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
  llvm.br ^bb1

^bb1:
  omp.yield(%arg1 : !llvm.ptr)
}

llvm.func @target_op_private_multi_block(%arg0: !llvm.ptr) {
  omp.target kernel_type(generic) private(@multi_block.privatizer %arg0 -> %arg2 : !llvm.ptr) {
    %0 = llvm.load %arg2 : !llvm.ptr -> f32
    omp.terminator
  }
  llvm.return
}

// Descriptors are needed for CHARACTER arrays and their type is
// !fir.boxchar<KIND>. When such arrays are used in the private construct, the
// privatizer takes a !fir.boxchar<KIND> as input. This type is lowered to
// !llvm.struct<(ptr, i64)>. This is unique because with other types of data,
// typically, the privatizer funtion takes a !llvm.ptr. Now, on the host side,
// we map the descriptor using the map clause of the omp.target op. Map clauses
// take only !llvm.ptr types. This means, we have a case where the descriptor is
// mapped by its pointer whereas the privatizer function expects the descriptor
// by value. So, we have this test to ensure that the compiler correctly loads
// from the mapped pointer before passing that to the privatizer function.
omp.private {type = private} @_QFtarget_boxcharEchar_var_private_boxchar_c8xU : !llvm.struct<(ptr, i64)> init {
^bb0(%arg0: !llvm.struct<(ptr, i64)>, %arg1: !llvm.struct<(ptr, i64)>):
  %0 = llvm.extractvalue %arg0[0] : !llvm.struct<(ptr, i64)>
  %1 = llvm.extractvalue %arg0[1] : !llvm.struct<(ptr, i64)>
  %2 = llvm.mlir.constant(1 : i64) : i64
  %3 = llvm.alloca %1 x i8 {bindc_name = "char_var", pinned} : (i64) -> !llvm.ptr
  %4 = llvm.mlir.undef : !llvm.struct<(ptr, i64)>
  %5 = llvm.insertvalue %3, %4[0] : !llvm.struct<(ptr, i64)>
  %6 = llvm.insertvalue %1, %5[1] : !llvm.struct<(ptr, i64)>
  omp.yield(%6 : !llvm.struct<(ptr, i64)>)
}
llvm.func @target_boxchar_(%arg0: !llvm.ptr {fir.bindc_name = "l"}) attributes {fir.internal_name = "_QPtarget_boxchar"} {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %1 = llvm.alloca %0 x i32 {bindc_name = "mapped_var"} : (i64) -> !llvm.ptr
  %3 = llvm.alloca %0 x !llvm.struct<(ptr, i64)> : (i64) -> !llvm.ptr
  %4 = llvm.mlir.constant(0 : i64) : i64
  %5 = llvm.load %arg0 : !llvm.ptr -> i64
  %6 = llvm.icmp "sgt" %5, %4 : i64
  %7 = llvm.select %6, %5, %4 : i1, i64
  %9 = llvm.alloca %7 x i8 {bindc_name = "char_var"} : (i64) -> !llvm.ptr
  %10 = llvm.mlir.undef : !llvm.struct<(ptr, i64)>
  %11 = llvm.insertvalue %9, %10[0] : !llvm.struct<(ptr, i64)>
  %12 = llvm.insertvalue %7, %11[1] : !llvm.struct<(ptr, i64)>
  %13 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(implicit, exit_release_or_enter_alloc) capture(ByCopy) -> !llvm.ptr {name = "mapped_var"}
  llvm.store %12, %3 : !llvm.struct<(ptr, i64)>, !llvm.ptr
  %14 = omp.map.info var_ptr(%3 : !llvm.ptr, !llvm.struct<(ptr, i64)>) map_clauses(to) capture(ByRef) -> !llvm.ptr
  omp.target kernel_type(generic) map_entries(%13 -> %arg1, %14 -> %arg2 : !llvm.ptr, !llvm.ptr) private(@_QFtarget_boxcharEchar_var_private_boxchar_c8xU %12 -> %arg3 [map_idx=1] : !llvm.struct<(ptr, i64)>) {
    %15 = llvm.mlir.constant(0 : index) : i64
    %16 = llvm.mlir.constant(32 : i8) : i8
    %17 = llvm.mlir.constant(1 : index) : i64
    %18 = llvm.mlir.constant(false) : i1
    %19 = llvm.mlir.constant(5 : index) : i64
    %20 = llvm.mlir.constant(5 : i32) : i32
    %21 = llvm.extractvalue %arg3[0] : !llvm.struct<(ptr, i64)>
    %22 = llvm.extractvalue %arg3[1] : !llvm.struct<(ptr, i64)>
    llvm.store %20, %arg1 : i32, !llvm.ptr
    %23 = llvm.mlir.addressof @_QQclX68656C6C6F : !llvm.ptr
    %24 = llvm.icmp "slt" %22, %19 : i64
    %25 = llvm.select %24, %22, %19 : i1, i64
    llvm.call @llvm.memmove.p0.p0.i64(%21, %23, %25, %18) : (!llvm.ptr, !llvm.ptr, i64, i1) -> ()
    %26 = llvm.sub %22, %17 : i64
    %27 = llvm.mlir.undef : !llvm.array<1 x i8>
    %28 = llvm.insertvalue %16, %27[0] : !llvm.array<1 x i8>
    %29 = llvm.sub %26, %25 : i64
    %30 = llvm.add %29, %17 : i64
    llvm.br ^bb1(%25, %30 : i64, i64)
  ^bb1(%31: i64, %32: i64):  // 2 preds: ^bb0, ^bb2
    %33 = llvm.icmp "sgt" %32, %15 : i64
    llvm.cond_br %33, ^bb2, ^bb3
  ^bb2:  // pred: ^bb1
    %34 = llvm.getelementptr %21[%31] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.array<1 x i8>
    llvm.store %28, %34 : !llvm.array<1 x i8>, !llvm.ptr
    %35 = llvm.add %31, %17 : i64
    %36 = llvm.sub %32, %17 : i64
    llvm.br ^bb1(%35, %36 : i64, i64)
  ^bb3:  // pred: ^bb1
    omp.terminator
  }
  llvm.return
}
llvm.mlir.global linkonce constant @_QQclX68656C6C6F() comdat(@__llvm_comdat::@_QQclX68656C6C6F) {addr_space = 0 : i32} : !llvm.array<5 x i8> {
  %0 = llvm.mlir.constant("hello") : !llvm.array<5 x i8>
  llvm.return %0 : !llvm.array<5 x i8>
}
llvm.comdat @__llvm_comdat {
  llvm.comdat_selector @_QQclX68656C6C6F any
}
llvm.func @llvm.memmove.p0.p0.i64(!llvm.ptr, !llvm.ptr, i64, i1) attributes {sym_visibility = "private"}



omp.private {type = firstprivate} @sf.firstprivate : f32 copy {
^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
  %0 = llvm.load %arg0 : !llvm.ptr -> f32
  llvm.store %0, %arg1 : f32, !llvm.ptr
  omp.yield(%arg1 : !llvm.ptr)
}
omp.private {type = firstprivate} @sv.firstprivate : i32 copy {
^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
  %0 = llvm.load %arg0 : !llvm.ptr -> i32
  llvm.store %0, %arg1 : i32, !llvm.ptr
  omp.yield(%arg1 : !llvm.ptr)
}
llvm.func @target_firstprivate_() attributes {fir.internal_name = "_QPtarget_firstprivate"} {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %sv = llvm.alloca %0 x i32 {bindc_name = "sv"} : (i64) -> !llvm.ptr
  %sf = llvm.alloca %0 x f32 {bindc_name = "sf"} : (i64) -> !llvm.ptr
  %6 = omp.map.info var_ptr(%sv : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr
  %7 = omp.map.info var_ptr(%sf : !llvm.ptr, f32) map_clauses(to) capture(ByRef) -> !llvm.ptr
  omp.target kernel_type(generic) map_entries(%6 -> %arg0, %7 -> %arg1 : !llvm.ptr, !llvm.ptr) private(@sv.firstprivate %sv -> %arg2 [map_idx=0], @sf.firstprivate %sf -> %arg3 [map_idx=1] : !llvm.ptr, !llvm.ptr) {
    %8 = llvm.mlir.constant(2.000000e+00 : f64) : f64
    %9 = llvm.mlir.constant(10 : i32) : i32
    %10 = llvm.load %arg2 : !llvm.ptr -> i32
    %11 = llvm.add %10, %9 : i32
    llvm.store %11, %arg2 : i32, !llvm.ptr
    %12 = llvm.load %arg3 : !llvm.ptr -> f32
    %13 = llvm.fpext %12 : f32 to f64
    %14 = llvm.fadd %13, %8 {fastmathFlags = #llvm.fastmath<contract>} : f64
    %15 = llvm.fptrunc %14 : f64 to f32
    llvm.store %15, %arg3 : f32, !llvm.ptr
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  omp.private {type = private} @simple_var.privatizer : i32
  llvm.func @target_map_single_private() attributes {fir.internal_name = "_QPtarget_map_single_private"} {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "simple_var"} : (i64) -> !llvm.ptr
    %2 = llvm.alloca %0 x i32 {bindc_name = "a"} : (i64) -> !llvm.ptr
    %3 = llvm.mlir.constant(2 : i32) : i32
    llvm.store %3, %2 : i32, !llvm.ptr
    %4 = omp.map.info var_ptr(%2 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr {name = "a"}
    omp.target kernel_type(generic) map_entries(%4 -> %arg0 : !llvm.ptr) private(@simple_var.privatizer %1 -> %arg1 : !llvm.ptr) {
      %5 = llvm.mlir.constant(10 : i32) : i32
      %6 = llvm.load %arg0 : !llvm.ptr -> i32
      %7 = llvm.add %6, %5 : i32
      llvm.store %7, %arg1 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
  omp.private {type = private} @n.privatizer : f32
  llvm.func @target_map_2_privates() attributes {fir.internal_name = "_QPtarget_map_2_privates"} {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "simple_var"} : (i64) -> !llvm.ptr
    %2 = llvm.alloca %0 x f32 {bindc_name = "n"} : (i64) -> !llvm.ptr
    %3 = llvm.alloca %0 x i32 {bindc_name = "a"} : (i64) -> !llvm.ptr
    %4 = llvm.mlir.constant(2 : i32) : i32
    llvm.store %4, %3 : i32, !llvm.ptr
    %5 = omp.map.info var_ptr(%3 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr {name = "a"}
    omp.target kernel_type(generic) map_entries(%5 -> %arg0 : !llvm.ptr) private(@simple_var.privatizer %1 -> %arg1, @n.privatizer %2 -> %arg2 : !llvm.ptr, !llvm.ptr) {
      %6 = llvm.mlir.constant(1.100000e+01 : f32) : f32
      %7 = llvm.mlir.constant(10 : i32) : i32
      %8 = llvm.load %arg0 : !llvm.ptr -> i32
      %9 = llvm.add %8, %7 : i32
      llvm.store %9, %arg1 : i32, !llvm.ptr
      %10 = llvm.load %arg1 : !llvm.ptr -> i32
      %11 = llvm.sitofp %10 : i32 to f32
      %12 = llvm.fadd %11, %6 {fastmathFlags = #llvm.fastmath<contract>} : f32
      llvm.store %12, %arg2 : f32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
  omp.private {type = private} @multi_block.privatizer : f32 init {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    llvm.br ^bb1
  ^bb1:  // pred: ^bb0
    omp.yield(%arg1 : !llvm.ptr)
  }
  llvm.func @target_op_private_multi_block(%arg0: !llvm.ptr) {
    omp.target kernel_type(generic) private(@multi_block.privatizer %arg0 -> %arg1 : !llvm.ptr) {
      %0 = llvm.load %arg1 : !llvm.ptr -> f32
      omp.terminator
    }
    llvm.return
  }
  omp.private {type = private} @_QFtarget_boxcharEchar_var_private_boxchar_c8xU : !llvm.struct<(ptr, i64)> init {
  ^bb0(%arg0: !llvm.struct<(ptr, i64)>, %arg1: !llvm.struct<(ptr, i64)>):
    %0 = llvm.extractvalue %arg0[0] : !llvm.struct<(ptr, i64)> 
    %1 = llvm.extractvalue %arg0[1] : !llvm.struct<(ptr, i64)> 
    %2 = llvm.mlir.constant(1 : i64) : i64
    %3 = llvm.alloca %1 x i8 {bindc_name = "char_var", pinned} : (i64) -> !llvm.ptr
    %4 = llvm.mlir.undef : !llvm.struct<(ptr, i64)>
    %5 = llvm.insertvalue %3, %4[0] : !llvm.struct<(ptr, i64)> 
    %6 = llvm.insertvalue %1, %5[1] : !llvm.struct<(ptr, i64)> 
    omp.yield(%6 : !llvm.struct<(ptr, i64)>)
  }
  llvm.func @target_boxchar_(%arg0: !llvm.ptr {fir.bindc_name = "l"}) attributes {fir.internal_name = "_QPtarget_boxchar"} {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "mapped_var"} : (i64) -> !llvm.ptr
    %2 = llvm.alloca %0 x !llvm.struct<(ptr, i64)> : (i64) -> !llvm.ptr
    %3 = llvm.mlir.constant(0 : i64) : i64
    %4 = llvm.load %arg0 : !llvm.ptr -> i64
    %5 = llvm.icmp "sgt" %4, %3 : i64
    %6 = llvm.select %5, %4, %3 : i1, i64
    %7 = llvm.alloca %6 x i8 {bindc_name = "char_var"} : (i64) -> !llvm.ptr
    %8 = llvm.mlir.undef : !llvm.struct<(ptr, i64)>
    %9 = llvm.insertvalue %7, %8[0] : !llvm.struct<(ptr, i64)> 
    %10 = llvm.insertvalue %6, %9[1] : !llvm.struct<(ptr, i64)> 
    %11 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(implicit) capture(ByCopy) -> !llvm.ptr {name = "mapped_var"}
    llvm.store %10, %2 : !llvm.struct<(ptr, i64)>, !llvm.ptr
    %12 = omp.map.info var_ptr(%2 : !llvm.ptr, !llvm.struct<(ptr, i64)>) map_clauses(to) capture(ByRef) -> !llvm.ptr
    omp.target kernel_type(generic) map_entries(%11 -> %arg1, %12 -> %arg2 : !llvm.ptr, !llvm.ptr) private(@_QFtarget_boxcharEchar_var_private_boxchar_c8xU %10 -> %arg3 [map_idx=1] : !llvm.struct<(ptr, i64)>) {
      %13 = llvm.mlir.constant(0 : index) : i64
      %14 = llvm.mlir.constant(32 : i8) : i8
      %15 = llvm.mlir.constant(1 : index) : i64
      %16 = llvm.mlir.constant(false) : i1
      %17 = llvm.mlir.constant(5 : index) : i64
      %18 = llvm.mlir.constant(5 : i32) : i32
      %19 = llvm.extractvalue %arg3[0] : !llvm.struct<(ptr, i64)> 
      %20 = llvm.extractvalue %arg3[1] : !llvm.struct<(ptr, i64)> 
      llvm.store %18, %arg1 : i32, !llvm.ptr
      %21 = llvm.mlir.addressof @_QQclX68656C6C6F : !llvm.ptr
      %22 = llvm.icmp "slt" %20, %17 : i64
      %23 = llvm.select %22, %20, %17 : i1, i64
      llvm.call @llvm.memmove.p0.p0.i64(%19, %21, %23, %16) : (!llvm.ptr, !llvm.ptr, i64, i1) -> ()
      %24 = llvm.sub %20, %15 : i64
      %25 = llvm.mlir.undef : !llvm.array<1 x i8>
      %26 = llvm.insertvalue %14, %25[0] : !llvm.array<1 x i8> 
      %27 = llvm.sub %24, %23 : i64
      %28 = llvm.add %27, %15 : i64
      llvm.br ^bb1(%23, %28 : i64, i64)
    ^bb1(%29: i64, %30: i64):  // 2 preds: ^bb0, ^bb2
      %31 = llvm.icmp "sgt" %30, %13 : i64
      llvm.cond_br %31, ^bb2, ^bb3
    ^bb2:  // pred: ^bb1
      %32 = llvm.getelementptr %19[%29] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.array<1 x i8>
      llvm.store %26, %32 : !llvm.array<1 x i8>, !llvm.ptr
      %33 = llvm.add %29, %15 : i64
      %34 = llvm.sub %30, %15 : i64
      llvm.br ^bb1(%33, %34 : i64, i64)
    ^bb3:  // pred: ^bb1
      omp.terminator
    }
    llvm.return
  }
  llvm.mlir.global linkonce constant @_QQclX68656C6C6F() comdat(@__llvm_comdat::@_QQclX68656C6C6F) {addr_space = 0 : i32} : !llvm.array<5 x i8> {
    %0 = llvm.mlir.constant("hello") : !llvm.array<5 x i8>
    llvm.return %0 : !llvm.array<5 x i8>
  }
  llvm.comdat @__llvm_comdat {
    llvm.comdat_selector @_QQclX68656C6C6F any
  }
  llvm.func @llvm.memmove.p0.p0.i64(!llvm.ptr, !llvm.ptr, i64, i1) attributes {sym_visibility = "private"}
  omp.private {type = firstprivate} @sf.firstprivate : f32 copy {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = llvm.load %arg0 : !llvm.ptr -> f32
    llvm.store %0, %arg1 : f32, !llvm.ptr
    omp.yield(%arg1 : !llvm.ptr)
  }
  omp.private {type = firstprivate} @sv.firstprivate : i32 copy {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = llvm.load %arg0 : !llvm.ptr -> i32
    llvm.store %0, %arg1 : i32, !llvm.ptr
    omp.yield(%arg1 : !llvm.ptr)
  }
  llvm.func @target_firstprivate_() attributes {fir.internal_name = "_QPtarget_firstprivate"} {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "sv"} : (i64) -> !llvm.ptr
    %2 = llvm.alloca %0 x f32 {bindc_name = "sf"} : (i64) -> !llvm.ptr
    %3 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr
    %4 = omp.map.info var_ptr(%2 : !llvm.ptr, f32) map_clauses(to) capture(ByRef) -> !llvm.ptr
    omp.target kernel_type(generic) map_entries(%3 -> %arg0, %4 -> %arg1 : !llvm.ptr, !llvm.ptr) private(@sv.firstprivate %1 -> %arg2 [map_idx=0], @sf.firstprivate %2 -> %arg3 [map_idx=1] : !llvm.ptr, !llvm.ptr) {
      %5 = llvm.mlir.constant(2.000000e+00 : f64) : f64
      %6 = llvm.mlir.constant(10 : i32) : i32
      %7 = llvm.load %arg2 : !llvm.ptr -> i32
      %8 = llvm.add %7, %6 : i32
      llvm.store %8, %arg2 : i32, !llvm.ptr
      %9 = llvm.load %arg3 : !llvm.ptr -> f32
      %10 = llvm.fpext %9 : f32 to f64
      %11 = llvm.fadd %10, %5 {fastmathFlags = #llvm.fastmath<contract>} : f64
      %12 = llvm.fptrunc %11 : f64 to f32
      llvm.store %12, %arg3 : f32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "simple_var.privatizer", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "target_map_single_private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %72 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %73 = "llvm.alloca"(%72) <{elem_type = i32}> {bindc_name = "simple_var"} : (i64) -> !llvm.ptr
    %74 = "llvm.alloca"(%72) <{elem_type = i32}> {bindc_name = "a"} : (i64) -> !llvm.ptr
    %75 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
    "llvm.store"(%75, %74) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %76 = "omp.map.info"(%74) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, name = "a", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%76, %73) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0>, private_maps = array<i64: -1>, private_syms = [@simple_var.privatizer]}> ({
    ^bb0(%arg21: !llvm.ptr, %arg22: !llvm.ptr):
      %77 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
      %78 = "llvm.load"(%arg21) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %79 = "llvm.add"(%78, %77) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%79, %arg22) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {fir.internal_name = "_QPtarget_map_single_private"} : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "n.privatizer", type = f32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "target_map_2_privates", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %59 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %60 = "llvm.alloca"(%59) <{elem_type = i32}> {bindc_name = "simple_var"} : (i64) -> !llvm.ptr
    %61 = "llvm.alloca"(%59) <{elem_type = f32}> {bindc_name = "n"} : (i64) -> !llvm.ptr
    %62 = "llvm.alloca"(%59) <{elem_type = i32}> {bindc_name = "a"} : (i64) -> !llvm.ptr
    %63 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
    "llvm.store"(%63, %62) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %64 = "omp.map.info"(%62) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, name = "a", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%64, %60, %61) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 2, 0>, private_maps = array<i64: -1, -1>, private_syms = [@simple_var.privatizer, @n.privatizer]}> ({
    ^bb0(%arg18: !llvm.ptr, %arg19: !llvm.ptr, %arg20: !llvm.ptr):
      %65 = "llvm.mlir.constant"() <{value = 1.100000e+01 : f32}> : () -> f32
      %66 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
      %67 = "llvm.load"(%arg18) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %68 = "llvm.add"(%67, %66) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%68, %arg19) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      %69 = "llvm.load"(%arg19) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %70 = "llvm.sitofp"(%69) : (i32) -> f32
      %71 = "llvm.fadd"(%70, %65) <{fastmathFlags = #llvm.fastmath<contract>}> : (f32, f32) -> f32
      "llvm.store"(%71, %arg20) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {fir.internal_name = "_QPtarget_map_2_privates"} : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "multi_block.privatizer", type = f32}> ({
  ^bb0(%arg16: !llvm.ptr, %arg17: !llvm.ptr):
    "llvm.br"()[^bb1] : () -> ()
  ^bb1:  // pred: ^bb0
    "omp.yield"(%arg17) : (!llvm.ptr) -> ()
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "target_op_private_multi_block", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg14: !llvm.ptr):
    "omp.target"(%arg14) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0>, private_maps = array<i64: -1>, private_syms = [@multi_block.privatizer]}> ({
    ^bb0(%arg15: !llvm.ptr):
      %58 = "llvm.load"(%arg15) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFtarget_boxcharEchar_var_private_boxchar_c8xU", type = !llvm.struct<(ptr, i64)>}> ({
  ^bb0(%arg12: !llvm.struct<(ptr, i64)>, %arg13: !llvm.struct<(ptr, i64)>):
    %51 = "llvm.extractvalue"(%arg12) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i64)>) -> !llvm.ptr
    %52 = "llvm.extractvalue"(%arg12) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, i64)>) -> i64
    %53 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %54 = "llvm.alloca"(%52) <{elem_type = i8}> {bindc_name = "char_var", pinned} : (i64) -> !llvm.ptr
    %55 = "llvm.mlir.undef"() : () -> !llvm.struct<(ptr, i64)>
    %56 = "llvm.insertvalue"(%55, %54) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i64)>, !llvm.ptr) -> !llvm.struct<(ptr, i64)>
    %57 = "llvm.insertvalue"(%56, %52) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, i64)>, i64) -> !llvm.struct<(ptr, i64)>
    "omp.yield"(%57) : (!llvm.struct<(ptr, i64)>) -> ()
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{fir.bindc_name = "l"}], function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "target_boxchar_", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg8: !llvm.ptr):
    %16 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %17 = "llvm.alloca"(%16) <{elem_type = i32}> {bindc_name = "mapped_var"} : (i64) -> !llvm.ptr
    %18 = "llvm.alloca"(%16) <{elem_type = !llvm.struct<(ptr, i64)>}> : (i64) -> !llvm.ptr
    %19 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    %20 = "llvm.load"(%arg8) <{ordering = 0 : i64}> : (!llvm.ptr) -> i64
    %21 = "llvm.icmp"(%20, %19) <{predicate = 4 : i64}> : (i64, i64) -> i1
    %22 = "llvm.select"(%21, %20, %19) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, i64, i64) -> i64
    %23 = "llvm.alloca"(%22) <{elem_type = i8}> {bindc_name = "char_var"} : (i64) -> !llvm.ptr
    %24 = "llvm.mlir.undef"() : () -> !llvm.struct<(ptr, i64)>
    %25 = "llvm.insertvalue"(%24, %23) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i64)>, !llvm.ptr) -> !llvm.struct<(ptr, i64)>
    %26 = "llvm.insertvalue"(%25, %22) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, i64)>, i64) -> !llvm.struct<(ptr, i64)>
    %27 = "omp.map.info"(%17) <{map_capture_type = #omp<variable_capture_kind(ByCopy)>, map_type = #omp<clause_map_flags implicit>, name = "mapped_var", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "llvm.store"(%26, %18) <{ordering = 0 : i64}> : (!llvm.struct<(ptr, i64)>, !llvm.ptr) -> ()
    %28 = "omp.map.info"(%18) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = !llvm.struct<(ptr, i64)>}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%27, %28, %26) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 1, 0>, private_maps = array<i64: 1>, private_syms = [@_QFtarget_boxcharEchar_var_private_boxchar_c8xU]}> ({
    ^bb0(%arg9: !llvm.ptr, %arg10: !llvm.ptr, %arg11: !llvm.struct<(ptr, i64)>):
      %29 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
      %30 = "llvm.mlir.constant"() <{value = 32 : i8}> : () -> i8
      %31 = "llvm.mlir.constant"() <{value = 1 : index}> : () -> i64
      %32 = "llvm.mlir.constant"() <{value = false}> : () -> i1
      %33 = "llvm.mlir.constant"() <{value = 5 : index}> : () -> i64
      %34 = "llvm.mlir.constant"() <{value = 5 : i32}> : () -> i32
      %35 = "llvm.extractvalue"(%arg11) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i64)>) -> !llvm.ptr
      %36 = "llvm.extractvalue"(%arg11) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, i64)>) -> i64
      "llvm.store"(%34, %arg9) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      %37 = "llvm.mlir.addressof"() <{global_name = @_QQclX68656C6C6F}> : () -> !llvm.ptr
      %38 = "llvm.icmp"(%36, %33) <{predicate = 2 : i64}> : (i64, i64) -> i1
      %39 = "llvm.select"(%38, %36, %33) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, i64, i64) -> i64
      "llvm.call"(%35, %37, %39, %32) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @llvm.memmove.p0.p0.i64, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 4, 0>}> : (!llvm.ptr, !llvm.ptr, i64, i1) -> ()
      %40 = "llvm.sub"(%36, %31) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      %41 = "llvm.mlir.undef"() : () -> !llvm.array<1 x i8>
      %42 = "llvm.insertvalue"(%41, %30) <{position = array<i64: 0>}> : (!llvm.array<1 x i8>, i8) -> !llvm.array<1 x i8>
      %43 = "llvm.sub"(%40, %39) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      %44 = "llvm.add"(%43, %31) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      "llvm.br"(%39, %44)[^bb1] : (i64, i64) -> ()
    ^bb1(%45: i64, %46: i64):  // 2 preds: ^bb0, ^bb2
      %47 = "llvm.icmp"(%46, %29) <{predicate = 4 : i64}> : (i64, i64) -> i1
      "llvm.cond_br"(%47)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb2:  // pred: ^bb1
      %48 = "llvm.getelementptr"(%35, %45) <{elem_type = !llvm.array<1 x i8>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
      "llvm.store"(%42, %48) <{ordering = 0 : i64}> : (!llvm.array<1 x i8>, !llvm.ptr) -> ()
      %49 = "llvm.add"(%45, %31) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      %50 = "llvm.sub"(%46, %31) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      "llvm.br"(%49, %50)[^bb1] : (i64, i64) -> ()
    ^bb3:  // pred: ^bb1
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr, !llvm.struct<(ptr, i64)>) -> ()
    "llvm.return"() : () -> ()
  }) {fir.internal_name = "_QPtarget_boxchar"} : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, comdat = @__llvm_comdat::@_QQclX68656C6C6F, constant, global_type = !llvm.array<5 x i8>, linkage = #llvm.linkage<linkonce>, sym_name = "_QQclX68656C6C6F", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %15 = "llvm.mlir.constant"() <{value = "hello"}> : () -> !llvm.array<5 x i8>
    "llvm.return"(%15) : (!llvm.array<5 x i8>) -> ()
  }) : () -> ()
  "llvm.comdat"() <{sym_name = "__llvm_comdat"}> ({
    "llvm.comdat_selector"() <{comdat = 0 : i64, sym_name = "_QQclX68656C6C6F"}> : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr, i64, i1)>, linkage = #llvm.linkage<external>, sym_name = "llvm.memmove.p0.p0.i64", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "sf.firstprivate", type = f32}> ({
  }, {
  ^bb0(%arg6: !llvm.ptr, %arg7: !llvm.ptr):
    %14 = "llvm.load"(%arg6) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
    "llvm.store"(%14, %arg7) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
    "omp.yield"(%arg7) : (!llvm.ptr) -> ()
  }, {
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "sv.firstprivate", type = i32}> ({
  }, {
  ^bb0(%arg4: !llvm.ptr, %arg5: !llvm.ptr):
    %13 = "llvm.load"(%arg4) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.store"(%13, %arg5) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.yield"(%arg5) : (!llvm.ptr) -> ()
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "target_firstprivate_", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = i32}> {bindc_name = "sv"} : (i64) -> !llvm.ptr
    %2 = "llvm.alloca"(%0) <{elem_type = f32}> {bindc_name = "sf"} : (i64) -> !llvm.ptr
    %3 = "omp.map.info"(%1) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %4 = "omp.map.info"(%2) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = f32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%3, %4, %1, %2) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 2, 0>, private_maps = array<i64: 0, 1>, private_syms = [@sv.firstprivate, @sf.firstprivate]}> ({
    ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr, %arg3: !llvm.ptr):
      %5 = "llvm.mlir.constant"() <{value = 2.000000e+00 : f64}> : () -> f64
      %6 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
      %7 = "llvm.load"(%arg2) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %8 = "llvm.add"(%7, %6) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%8, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      %9 = "llvm.load"(%arg3) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
      %10 = "llvm.fpext"(%9) <{fastmathFlags = #llvm.fastmath<none>}> : (f32) -> f64
      %11 = "llvm.fadd"(%10, %5) <{fastmathFlags = #llvm.fastmath<contract>}> : (f64, f64) -> f64
      %12 = "llvm.fptrunc"(%11) <{fastmathFlags = #llvm.fastmath<none>}> : (f64) -> f32
      "llvm.store"(%12, %arg3) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {fir.internal_name = "_QPtarget_firstprivate"} : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_types_cover_13 {
            input: r#"llvm.func @volatile_load(%x : !llvm.ptr) {
  // A volatile load may have side-effects such as a write operation to arbitrary memory.
  // Make sure it is not removed.
  %0 = llvm.load volatile %x : !llvm.ptr -> i8
  // Same with monotonic atomics and any stricter modes.
  %2 = llvm.load %x atomic monotonic { alignment = 1 } : !llvm.ptr -> i8
  // But not 3!
  %3 = llvm.load %x  atomic unordered { alignment = 1 } : !llvm.ptr -> i8
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @volatile_load(%arg0: !llvm.ptr) {
    %0 = llvm.load volatile %arg0 : !llvm.ptr -> i8
    %1 = llvm.load %arg0 atomic monotonic {alignment = 1 : i64} : !llvm.ptr -> i8
    %2 = llvm.load %arg0 atomic unordered {alignment = 1 : i64} : !llvm.ptr -> i8
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "volatile_load", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.load"(%arg0) <{ordering = 0 : i64, volatile_}> : (!llvm.ptr) -> i8
    %1 = "llvm.load"(%arg0) <{alignment = 1 : i64, ordering = 2 : i64}> : (!llvm.ptr) -> i8
    %2 = "llvm.load"(%arg0) <{alignment = 1 : i64, ordering = 1 : i64}> : (!llvm.ptr) -> i8
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_types_cover_14 {
            input: r#"llvm.func @volatile_load(%x : !llvm.ptr) {
  // A volatile load may have side-effects such as a write operation to arbitrary memory.
  // Make sure it is not removed.
  %0 = llvm.load volatile %x : !llvm.ptr -> i8
  // Same with monotonic atomics and any stricter modes.
  %2 = llvm.load %x atomic monotonic { alignment = 1 } : !llvm.ptr -> i8
  // But not not_atomic!
  %3 = llvm.load %x  atomic unordered { alignment = 1 } : !llvm.ptr -> i8
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @volatile_load(%arg0: !llvm.ptr) {
    %0 = llvm.load volatile %arg0 : !llvm.ptr -> i8
    %1 = llvm.load %arg0 atomic monotonic {alignment = 1 : i64} : !llvm.ptr -> i8
    %2 = llvm.load %arg0 atomic unordered {alignment = 1 : i64} : !llvm.ptr -> i8
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "volatile_load", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.load"(%arg0) <{ordering = 0 : i64, volatile_}> : (!llvm.ptr) -> i8
    %1 = "llvm.load"(%arg0) <{alignment = 1 : i64, ordering = 2 : i64}> : (!llvm.ptr) -> i8
    %2 = "llvm.load"(%arg0) <{alignment = 1 : i64, ordering = 1 : i64}> : (!llvm.ptr) -> i8
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_types_cover_15 {
            input: r#"llvm.func @arm_sve_sdot(%arg0: vector<[16]xi8>,
                        %arg1: vector<[16]xi8>,
                        %arg2: vector<[4]xi32>)
                        -> vector<[4]xi32> {
  %0 = "arm_sve.intr.sdot"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_smmla(%arg0: vector<[16]xi8>,
                         %arg1: vector<[16]xi8>,
                         %arg2: vector<[4]xi32>)
                         -> vector<[4]xi32> {
  %0 = "arm_sve.intr.smmla"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_udot(%arg0: vector<[16]xi8>,
                        %arg1: vector<[16]xi8>,
                        %arg2: vector<[4]xi32>)
                        -> vector<[4]xi32> {
  %0 = "arm_sve.intr.udot"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_ummla(%arg0: vector<[16]xi8>,
                         %arg1: vector<[16]xi8>,
                         %arg2: vector<[4]xi32>)
                         -> vector<[4]xi32> {
  %0 = "arm_sve.intr.ummla"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_usmmla(%arg0: vector<[16]xi8>,
                         %arg1: vector<[16]xi8>,
                         %arg2: vector<[4]xi32>)
                         -> vector<[4]xi32> {
  %0 = "arm_sve.intr.usmmla"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_bfmmla(%arg0: vector<[8]xbf16>,
                          %arg1: vector<[8]xbf16>,
                          %arg2: vector<[4]xf32>)
                          -> vector<[4]xf32> {
  %0 = "arm_sve.intr.bfmmla"(%arg2, %arg0, %arg1) :
    (vector<[4]xf32>, vector<[8]xbf16>, vector<[8]xbf16>)
        -> vector<[4]xf32>
  llvm.return %0 : vector<[4]xf32>
}

llvm.func @arm_sve_arithi(%arg0: vector<[4]xi32>,
                          %arg1: vector<[4]xi32>,
                          %arg2: vector<[4]xi32>)
                          -> vector<[4]xi32> {
  %0 = llvm.mul %arg0, %arg1 : vector<[4]xi32>
  %1 = llvm.add %0, %arg2 : vector<[4]xi32>
  llvm.return %1 : vector<[4]xi32>
}

llvm.func @arm_sve_arithf(%arg0: vector<[4]xf32>,
                          %arg1: vector<[4]xf32>,
                          %arg2: vector<[4]xf32>)
                          -> vector<[4]xf32> {
  %0 = llvm.fmul %arg0, %arg1 : vector<[4]xf32>
  %1 = llvm.fadd %0, %arg2 : vector<[4]xf32>
  llvm.return %1 : vector<[4]xf32>
}

llvm.func @arm_sve_arithi_masked(%arg0: vector<[4]xi32>,
                                 %arg1: vector<[4]xi32>,
                                 %arg2: vector<[4]xi32>,
                                 %arg3: vector<[4]xi32>,
                                 %arg4: vector<[4]xi32>,
                                 %arg5: vector<[4]xi1>)
                                 -> vector<[4]xi32> {
  %0 = "arm_sve.intr.add"(%arg5, %arg0, %arg1) : (vector<[4]xi1>,
                                                  vector<[4]xi32>,
                                                  vector<[4]xi32>)
                                                  -> vector<[4]xi32>
  %1 = "arm_sve.intr.sub"(%arg5, %0, %arg1) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %2 = "arm_sve.intr.mul"(%arg5, %1, %arg3) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %3 = "arm_sve.intr.sdiv"(%arg5, %2, %arg4) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %4 = "arm_sve.intr.udiv"(%arg5, %3, %arg4) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  llvm.return %4 : vector<[4]xi32>
}

llvm.func @arm_sve_arithf_masked(%arg0: vector<[4]xf32>,
                                 %arg1: vector<[4]xf32>,
                                 %arg2: vector<[4]xf32>,
                                 %arg3: vector<[4]xf32>,
                                 %arg4: vector<[4]xf32>,
                                 %arg5: vector<[4]xi1>)
                                 -> vector<[4]xf32> {
  %0 = "arm_sve.intr.fadd"(%arg5, %arg0, %arg1) : (vector<[4]xi1>,
                                                   vector<[4]xf32>,
                                                   vector<[4]xf32>)
                                                   -> vector<[4]xf32>
  %1 = "arm_sve.intr.fsub"(%arg5, %0, %arg2) : (vector<[4]xi1>,
                                                vector<[4]xf32>,
                                                vector<[4]xf32>)
                                                -> vector<[4]xf32>
  %2 = "arm_sve.intr.fmul"(%arg5, %1, %arg3) : (vector<[4]xi1>,
                                                vector<[4]xf32>,
                                                vector<[4]xf32>)
                                                -> vector<[4]xf32>
  %3 = "arm_sve.intr.fdiv"(%arg5, %2, %arg4) : (vector<[4]xi1>,
                                                vector<[4]xf32>,
                                                vector<[4]xf32>)
                                                -> vector<[4]xf32>
  llvm.return %3 : vector<[4]xf32>
}

llvm.func @arm_sve_mask_genf(%arg0: vector<[4]xf32>,
                             %arg1: vector<[4]xf32>)
                             -> vector<[4]xi1> {
  %0 = llvm.fcmp "oeq" %arg0, %arg1 : vector<[4]xf32>
  llvm.return %0 : vector<[4]xi1>
}

llvm.func @arm_sve_mask_geni(%arg0: vector<[4]xi32>,
                             %arg1: vector<[4]xi32>)
                             -> vector<[4]xi1> {
  %0 = llvm.icmp "uge" %arg0, %arg1 : vector<[4]xi32>
  llvm.return %0 : vector<[4]xi1>
}

llvm.func @arm_sve_abs_diff(%arg0: vector<[4]xi32>,
                            %arg1: vector<[4]xi32>)
                            -> vector<[4]xi32> {
  %0 = llvm.sub %arg0, %arg0  : vector<[4]xi32>
  %1 = llvm.icmp "sge" %arg0, %arg1 : vector<[4]xi32>
  %2 = llvm.icmp "slt" %arg0, %arg1 : vector<[4]xi32>
  %3 = "arm_sve.intr.sub"(%1, %arg0, %arg1) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %4 = "arm_sve.intr.sub"(%2, %arg1, %arg0) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %5 = "arm_sve.intr.add"(%1, %0, %3) : (vector<[4]xi1>,
                                         vector<[4]xi32>,
                                         vector<[4]xi32>)
                                         -> vector<[4]xi32>
  %6 = "arm_sve.intr.add"(%2, %5, %4) : (vector<[4]xi1>,
                                         vector<[4]xi32>,
                                         vector<[4]xi32>)
                                         -> vector<[4]xi32>
  llvm.return %6 : vector<[4]xi32>
}

llvm.func @memcopy(%arg0: !llvm.ptr, %arg1: !llvm.ptr,
                   %arg2: i64, %arg3: i64, %arg4: i64,
                   %arg5: !llvm.ptr, %arg6: !llvm.ptr,
                   %arg7: i64, %arg8: i64, %arg9: i64,
                   %arg10: i64) {
  %0 = llvm.mlir.undef : !llvm.struct<(ptr, ptr, i64,
                                       array<1 x i64>, array<1 x i64>)>
  %1 = llvm.insertvalue %arg0, %0[0] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %2 = llvm.insertvalue %arg1, %1[1] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %3 = llvm.insertvalue %arg2, %2[2] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %4 = llvm.insertvalue %arg3, %3[3, 0] : !llvm.struct<(ptr, ptr, i64,
                                                        array<1 x i64>,
                                                        array<1 x i64>)>
  %5 = llvm.insertvalue %arg4, %4[4, 0] : !llvm.struct<(ptr, ptr, i64,
                                                        array<1 x i64>,
                                                        array<1 x i64>)>
  %6 = llvm.mlir.undef : !llvm.struct<(ptr, ptr, i64,
                                       array<1 x i64>,
                                       array<1 x i64>)>
  %7 = llvm.insertvalue %arg5, %6[0] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %8 = llvm.insertvalue %arg6, %7[1] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %9 = llvm.insertvalue %arg7, %8[2] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %10 = llvm.insertvalue %arg8, %9[3, 0] : !llvm.struct<(ptr, ptr, i64,
                                                         array<1 x i64>,
                                                         array<1 x i64>)>
  %11 = llvm.insertvalue %arg9, %10[4, 0] : !llvm.struct<(ptr, ptr, i64,
                                                         array<1 x i64>,
                                                         array<1 x i64>)>
  %12 = llvm.mlir.constant(0 : index) : i64
  %13 = llvm.mlir.constant(4 : index) : i64
  %14 = "llvm.intr.vscale"() : () -> i64
  %15 = llvm.mul %14, %13  : i64
  llvm.br ^bb1(%12 : i64)
^bb1(%16: i64):
  %17 = llvm.icmp "slt" %16, %arg10 : i64
  llvm.cond_br %17, ^bb2, ^bb3
^bb2:
  %18 = llvm.extractvalue %5[1] : !llvm.struct<(ptr, ptr, i64,
                                                array<1 x i64>,
                                                array<1 x i64>)>
  %19 = llvm.getelementptr %18[%16] : (!llvm.ptr, i64) -> !llvm.ptr, f32
  %21 = llvm.load %19 : !llvm.ptr -> vector<[4]xf32>
  %22 = llvm.extractvalue %11[1] : !llvm.struct<(ptr, ptr, i64,
                                                 array<1 x i64>,
                                                 array<1 x i64>)>
  %23 = llvm.getelementptr %22[%16] : (!llvm.ptr, i64) -> !llvm.ptr, f32
  llvm.store %21, %23 : vector<[4]xf32>, !llvm.ptr
  %25 = llvm.add %16, %15  : i64
  llvm.br ^bb1(%25 : i64)
^bb3:
  llvm.return
}

llvm.func @get_vector_scale() -> i64 {
  %0 = "llvm.intr.vscale"() : () -> i64
  llvm.return %0 : i64
}

llvm.func @arm_sve_convert_from_svbool(%nxv16i1 : vector<[16]xi1>) {
  %res0 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[8]xi1>
  %res1 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[4]xi1>
  %res2 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[2]xi1>
  %res3 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[1]xi1>
  llvm.return
}

llvm.func @arm_sve_convert_to_svbool(
                                       %nxv8i1  : vector<[8]xi1>,
                                       %nxv4i1  : vector<[4]xi1>,
                                       %nxv2i1  : vector<[2]xi1>,
                                       %nxv1i1  : vector<[1]xi1>
) {
  %res0 = "arm_sve.intr.convert.to.svbool"(%nxv8i1)
    : (vector<[8]xi1>) -> vector<[16]xi1>
  %res1 = "arm_sve.intr.convert.to.svbool"(%nxv4i1)
    : (vector<[4]xi1>) -> vector<[16]xi1>
  %res2 = "arm_sve.intr.convert.to.svbool"(%nxv2i1)
    : (vector<[2]xi1>) -> vector<[16]xi1>
  %res3 = "arm_sve.intr.convert.to.svbool"(%nxv1i1)
    : (vector<[1]xi1>) -> vector<[16]xi1>
  llvm.return
}

llvm.func @arm_sve_zip_x2(%nxv16i8: vector<[16]xi8>, %nxv8i16: vector<[8]xi16>, %nxv4i32: vector<[4]xi32>, %nxv2i64: vector<[2]xi64>) {
  %0 = "arm_sve.intr.zip.x2"(%nxv16i8, %nxv16i8) : (vector<[16]xi8>, vector<[16]xi8>)
    -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>)>
  %1 = "arm_sve.intr.zip.x2"(%nxv8i16, %nxv8i16) : (vector<[8]xi16>, vector<[8]xi16>)
    -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>)>
  %2 = "arm_sve.intr.zip.x2"(%nxv4i32, %nxv4i32) : (vector<[4]xi32>, vector<[4]xi32>)
    -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>)>
  %3 = "arm_sve.intr.zip.x2"(%nxv2i64, %nxv2i64) : (vector<[2]xi64>, vector<[2]xi64>)
     -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>)>
  llvm.return
}

llvm.func @arm_sve_zip_x4(%nxv16i8: vector<[16]xi8>, %nxv8i16: vector<[8]xi16>, %nxv4i32: vector<[4]xi32>, %nxv2i64: vector<[2]xi64>) {
  %0 = "arm_sve.intr.zip.x4"(%nxv16i8, %nxv16i8, %nxv16i8, %nxv16i8) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)
    -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)>
  %1 = "arm_sve.intr.zip.x4"(%nxv8i16, %nxv8i16, %nxv8i16, %nxv8i16) : (vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)
    -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)>
  %2 = "arm_sve.intr.zip.x4"(%nxv4i32, %nxv4i32, %nxv4i32, %nxv4i32) : (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)
    -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>
  %3 = "arm_sve.intr.zip.x4"(%nxv2i64, %nxv2i64, %nxv2i64, %nxv2i64) : (vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)
     -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)>
  llvm.return
}

llvm.func @arm_sve_whilelt(%base: i64, %n: i64) {
  // call <vscale x 2 x i1> @llvm.aarch64.sve.whilelt.nxv2i1.i64(i64 %[[BASE]], i64 %[[N]])
  %1 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[2]xi1>
  // call <vscale x 4 x i1> @llvm.aarch64.sve.whilelt.nxv4i1.i64(i64 %[[BASE]], i64 %[[N]])
  %2 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[4]xi1>
  // call <vscale x 8 x i1> @llvm.aarch64.sve.whilelt.nxv8i1.i64(i64 %[[BASE]], i64 %[[N]])
  %3 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[8]xi1>
  // call <vscale x 16 x i1> @llvm.aarch64.sve.whilelt.nxv16i1.i64(i64 %[[BASE]], i64 %[[N]])
  %4 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[16]xi1>
  llvm.return
}

llvm.func @arm_sve_psel(%pn: vector<[16]xi1>, %p1: vector<[2]xi1>, %p2: vector<[4]xi1>, %p3: vector<[8]xi1>, %p4: vector<[16]xi1>, %index: i32) {
  "arm_sve.intr.psel"(%pn, %p1, %index) : (vector<[16]xi1>, vector<[2]xi1>, i32) -> vector<[16]xi1>
  "arm_sve.intr.psel"(%pn, %p2, %index) : (vector<[16]xi1>, vector<[4]xi1>, i32) -> vector<[16]xi1>
  "arm_sve.intr.psel"(%pn, %p3, %index) : (vector<[16]xi1>, vector<[8]xi1>, i32) -> vector<[16]xi1>
  "arm_sve.intr.psel"(%pn, %p4, %index) : (vector<[16]xi1>, vector<[16]xi1>, i32) -> vector<[16]xi1>
  llvm.return
}

llvm.func @arm_sve_dupq_lane(%nxv16i8: vector<[16]xi8>, %nxv8i16:  vector<[8]xi16>,
                             %nxv8f16: vector<[8]xf16>, %nxv8bf16: vector<[8]xbf16>,
                             %nxv4i32: vector<[4]xi32>, %nxv4f32:  vector<[4]xf32>,
                             %nxv2i64: vector<[2]xi64>, %nxv2f64:  vector<[2]xf64>) {
  %0 = "arm_sve.intr.dupq_lane"(%nxv16i8) <{lane = 0 : i64}> : (vector<[16]xi8>) -> vector<[16]xi8>
  %1 = "arm_sve.intr.dupq_lane"(%nxv8i16) <{lane = 1 : i64}> : (vector<[8]xi16>) -> vector<[8]xi16>
  %2 = "arm_sve.intr.dupq_lane"(%nxv8f16) <{lane = 2 : i64}> : (vector<[8]xf16>) -> vector<[8]xf16>
  %3 = "arm_sve.intr.dupq_lane"(%nxv8bf16) <{lane = 3 : i64}> : (vector<[8]xbf16>) -> vector<[8]xbf16>
  %4 = "arm_sve.intr.dupq_lane"(%nxv4i32) <{lane = 4 : i64}> : (vector<[4]xi32>) -> vector<[4]xi32>
  %5 = "arm_sve.intr.dupq_lane"(%nxv4f32) <{lane = 5 : i64}> : (vector<[4]xf32>) -> vector<[4]xf32>
  %6 = "arm_sve.intr.dupq_lane"(%nxv2i64) <{lane = 5 : i64}> : (vector<[2]xi64>) -> vector<[2]xi64>
  %7 = "arm_sve.intr.dupq_lane"(%nxv2f64) <{lane = 7 : i64}> : (vector<[2]xf64>) -> vector<[2]xf64>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sve_sdot(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.sdot"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_smmla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.smmla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_udot(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.udot"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_ummla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.ummla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_usmmla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.usmmla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_bfmmla(%arg0: vector<[8]xbf16>, %arg1: vector<[8]xbf16>, %arg2: vector<[4]xf32>) -> vector<[4]xf32> {
    %0 = arm_sve.intr.bfmmla %arg2, %arg0, %arg1 : vector<[8]xbf16> to vector<[4]xf32>
    llvm.return %0 : vector<[4]xf32>
  }
  llvm.func @arm_sve_arithi(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = llvm.mul %arg0, %arg1 : vector<[4]xi32>
    %1 = llvm.add %0, %arg2 : vector<[4]xi32>
    llvm.return %1 : vector<[4]xi32>
  }
  llvm.func @arm_sve_arithf(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>, %arg2: vector<[4]xf32>) -> vector<[4]xf32> {
    %0 = llvm.fmul %arg0, %arg1 : vector<[4]xf32>
    %1 = llvm.fadd %0, %arg2 : vector<[4]xf32>
    llvm.return %1 : vector<[4]xf32>
  }
  llvm.func @arm_sve_arithi_masked(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>, %arg2: vector<[4]xi32>, %arg3: vector<[4]xi32>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xi1>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.add"(%arg5, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %1 = "arm_sve.intr.sub"(%arg5, %0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %2 = "arm_sve.intr.mul"(%arg5, %1, %arg3) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %3 = "arm_sve.intr.sdiv"(%arg5, %2, %arg4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %4 = "arm_sve.intr.udiv"(%arg5, %3, %arg4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    llvm.return %4 : vector<[4]xi32>
  }
  llvm.func @arm_sve_arithf_masked(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>, %arg2: vector<[4]xf32>, %arg3: vector<[4]xf32>, %arg4: vector<[4]xf32>, %arg5: vector<[4]xi1>) -> vector<[4]xf32> {
    %0 = "arm_sve.intr.fadd"(%arg5, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %1 = "arm_sve.intr.fsub"(%arg5, %0, %arg2) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %2 = "arm_sve.intr.fmul"(%arg5, %1, %arg3) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %3 = "arm_sve.intr.fdiv"(%arg5, %2, %arg4) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    llvm.return %3 : vector<[4]xf32>
  }
  llvm.func @arm_sve_mask_genf(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>) -> vector<[4]xi1> {
    %0 = llvm.fcmp "oeq" %arg0, %arg1 : vector<[4]xf32>
    llvm.return %0 : vector<[4]xi1>
  }
  llvm.func @arm_sve_mask_geni(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>) -> vector<[4]xi1> {
    %0 = llvm.icmp "uge" %arg0, %arg1 : vector<[4]xi32>
    llvm.return %0 : vector<[4]xi1>
  }
  llvm.func @arm_sve_abs_diff(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = llvm.sub %arg0, %arg0 : vector<[4]xi32>
    %1 = llvm.icmp "sge" %arg0, %arg1 : vector<[4]xi32>
    %2 = llvm.icmp "slt" %arg0, %arg1 : vector<[4]xi32>
    %3 = "arm_sve.intr.sub"(%1, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %4 = "arm_sve.intr.sub"(%2, %arg1, %arg0) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %5 = "arm_sve.intr.add"(%1, %0, %3) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %6 = "arm_sve.intr.add"(%2, %5, %4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    llvm.return %6 : vector<[4]xi32>
  }
  llvm.func @memcopy(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: i64, %arg3: i64, %arg4: i64, %arg5: !llvm.ptr, %arg6: !llvm.ptr, %arg7: i64, %arg8: i64, %arg9: i64, %arg10: i64) {
    %0 = llvm.mlir.undef : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %1 = llvm.insertvalue %arg0, %0[0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %2 = llvm.insertvalue %arg1, %1[1] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %3 = llvm.insertvalue %arg2, %2[2] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %4 = llvm.insertvalue %arg3, %3[3, 0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %5 = llvm.insertvalue %arg4, %4[4, 0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %6 = llvm.mlir.undef : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %7 = llvm.insertvalue %arg5, %6[0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %8 = llvm.insertvalue %arg6, %7[1] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %9 = llvm.insertvalue %arg7, %8[2] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %10 = llvm.insertvalue %arg8, %9[3, 0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %11 = llvm.insertvalue %arg9, %10[4, 0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %12 = llvm.mlir.constant(0 : index) : i64
    %13 = llvm.mlir.constant(4 : index) : i64
    %14 = "llvm.intr.vscale"() : () -> i64
    %15 = llvm.mul %14, %13 : i64
    llvm.br ^bb1(%12 : i64)
  ^bb1(%16: i64):  // 2 preds: ^bb0, ^bb2
    %17 = llvm.icmp "slt" %16, %arg10 : i64
    llvm.cond_br %17, ^bb2, ^bb3
  ^bb2:  // pred: ^bb1
    %18 = llvm.extractvalue %5[1] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %19 = llvm.getelementptr %18[%16] : (!llvm.ptr, i64) -> !llvm.ptr, f32
    %20 = llvm.load %19 : !llvm.ptr -> vector<[4]xf32>
    %21 = llvm.extractvalue %11[1] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %22 = llvm.getelementptr %21[%16] : (!llvm.ptr, i64) -> !llvm.ptr, f32
    llvm.store %20, %22 : vector<[4]xf32>, !llvm.ptr
    %23 = llvm.add %16, %15 : i64
    llvm.br ^bb1(%23 : i64)
  ^bb3:  // pred: ^bb1
    llvm.return
  }
  llvm.func @get_vector_scale() -> i64 {
    %0 = "llvm.intr.vscale"() : () -> i64
    llvm.return %0 : i64
  }
  llvm.func @arm_sve_convert_from_svbool(%arg0: vector<[16]xi1>) {
    %0 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[8]xi1>
    %1 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[4]xi1>
    %2 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[2]xi1>
    %3 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[1]xi1>
    llvm.return
  }
  llvm.func @arm_sve_convert_to_svbool(%arg0: vector<[8]xi1>, %arg1: vector<[4]xi1>, %arg2: vector<[2]xi1>, %arg3: vector<[1]xi1>) {
    %0 = "arm_sve.intr.convert.to.svbool"(%arg0) : (vector<[8]xi1>) -> vector<[16]xi1>
    %1 = "arm_sve.intr.convert.to.svbool"(%arg1) : (vector<[4]xi1>) -> vector<[16]xi1>
    %2 = "arm_sve.intr.convert.to.svbool"(%arg2) : (vector<[2]xi1>) -> vector<[16]xi1>
    %3 = "arm_sve.intr.convert.to.svbool"(%arg3) : (vector<[1]xi1>) -> vector<[16]xi1>
    llvm.return
  }
  llvm.func @arm_sve_zip_x2(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[4]xi32>, %arg3: vector<[2]xi64>) {
    %0 = "arm_sve.intr.zip.x2"(%arg0, %arg0) : (vector<[16]xi8>, vector<[16]xi8>) -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>)>
    %1 = "arm_sve.intr.zip.x2"(%arg1, %arg1) : (vector<[8]xi16>, vector<[8]xi16>) -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>)>
    %2 = "arm_sve.intr.zip.x2"(%arg2, %arg2) : (vector<[4]xi32>, vector<[4]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>)>
    %3 = "arm_sve.intr.zip.x2"(%arg3, %arg3) : (vector<[2]xi64>, vector<[2]xi64>) -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>)>
    llvm.return
  }
  llvm.func @arm_sve_zip_x4(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[4]xi32>, %arg3: vector<[2]xi64>) {
    %0 = "arm_sve.intr.zip.x4"(%arg0, %arg0, %arg0, %arg0) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)>
    %1 = "arm_sve.intr.zip.x4"(%arg1, %arg1, %arg1, %arg1) : (vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>) -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)>
    %2 = "arm_sve.intr.zip.x4"(%arg2, %arg2, %arg2, %arg2) : (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>
    %3 = "arm_sve.intr.zip.x4"(%arg3, %arg3, %arg3, %arg3) : (vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>) -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)>
    llvm.return
  }
  llvm.func @arm_sve_whilelt(%arg0: i64, %arg1: i64) {
    %0 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[2]xi1>
    %1 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[4]xi1>
    %2 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[8]xi1>
    %3 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[16]xi1>
    llvm.return
  }
  llvm.func @arm_sve_psel(%arg0: vector<[16]xi1>, %arg1: vector<[2]xi1>, %arg2: vector<[4]xi1>, %arg3: vector<[8]xi1>, %arg4: vector<[16]xi1>, %arg5: i32) {
    %0 = "arm_sve.intr.psel"(%arg0, %arg1, %arg5) : (vector<[16]xi1>, vector<[2]xi1>, i32) -> vector<[16]xi1>
    %1 = "arm_sve.intr.psel"(%arg0, %arg2, %arg5) : (vector<[16]xi1>, vector<[4]xi1>, i32) -> vector<[16]xi1>
    %2 = "arm_sve.intr.psel"(%arg0, %arg3, %arg5) : (vector<[16]xi1>, vector<[8]xi1>, i32) -> vector<[16]xi1>
    %3 = "arm_sve.intr.psel"(%arg0, %arg4, %arg5) : (vector<[16]xi1>, vector<[16]xi1>, i32) -> vector<[16]xi1>
    llvm.return
  }
  llvm.func @arm_sve_dupq_lane(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[8]xf16>, %arg3: vector<[8]xbf16>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xf32>, %arg6: vector<[2]xi64>, %arg7: vector<[2]xf64>) {
    %0 = "arm_sve.intr.dupq_lane"(%arg0) <{lane = 0 : i64}> : (vector<[16]xi8>) -> vector<[16]xi8>
    %1 = "arm_sve.intr.dupq_lane"(%arg1) <{lane = 1 : i64}> : (vector<[8]xi16>) -> vector<[8]xi16>
    %2 = "arm_sve.intr.dupq_lane"(%arg2) <{lane = 2 : i64}> : (vector<[8]xf16>) -> vector<[8]xf16>
    %3 = "arm_sve.intr.dupq_lane"(%arg3) <{lane = 3 : i64}> : (vector<[8]xbf16>) -> vector<[8]xbf16>
    %4 = "arm_sve.intr.dupq_lane"(%arg4) <{lane = 4 : i64}> : (vector<[4]xi32>) -> vector<[4]xi32>
    %5 = "arm_sve.intr.dupq_lane"(%arg5) <{lane = 5 : i64}> : (vector<[4]xf32>) -> vector<[4]xf32>
    %6 = "arm_sve.intr.dupq_lane"(%arg6) <{lane = 5 : i64}> : (vector<[2]xi64>) -> vector<[2]xi64>
    %7 = "arm_sve.intr.dupq_lane"(%arg7) <{lane = 7 : i64}> : (vector<[2]xf64>) -> vector<[2]xf64>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_sdot", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg79: vector<[16]xi8>, %arg80: vector<[16]xi8>, %arg81: vector<[4]xi32>):
    %84 = "arm_sve.intr.sdot"(%arg81, %arg79, %arg80) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%84) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_smmla", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg76: vector<[16]xi8>, %arg77: vector<[16]xi8>, %arg78: vector<[4]xi32>):
    %83 = "arm_sve.intr.smmla"(%arg78, %arg76, %arg77) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%83) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_udot", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg73: vector<[16]xi8>, %arg74: vector<[16]xi8>, %arg75: vector<[4]xi32>):
    %82 = "arm_sve.intr.udot"(%arg75, %arg73, %arg74) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%82) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_ummla", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg70: vector<[16]xi8>, %arg71: vector<[16]xi8>, %arg72: vector<[4]xi32>):
    %81 = "arm_sve.intr.ummla"(%arg72, %arg70, %arg71) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%81) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_usmmla", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg67: vector<[16]xi8>, %arg68: vector<[16]xi8>, %arg69: vector<[4]xi32>):
    %80 = "arm_sve.intr.usmmla"(%arg69, %arg67, %arg68) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%80) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xf32> (vector<[8]xbf16>, vector<[8]xbf16>, vector<[4]xf32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_bfmmla", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg64: vector<[8]xbf16>, %arg65: vector<[8]xbf16>, %arg66: vector<[4]xf32>):
    %79 = "arm_sve.intr.bfmmla"(%arg66, %arg64, %arg65) : (vector<[4]xf32>, vector<[8]xbf16>, vector<[8]xbf16>) -> vector<[4]xf32>
    "llvm.return"(%79) : (vector<[4]xf32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_arithi", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg61: vector<[4]xi32>, %arg62: vector<[4]xi32>, %arg63: vector<[4]xi32>):
    %77 = "llvm.mul"(%arg61, %arg62) <{overflowFlags = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %78 = "llvm.add"(%77, %arg63) <{overflowFlags = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "llvm.return"(%78) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xf32> (vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_arithf", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg58: vector<[4]xf32>, %arg59: vector<[4]xf32>, %arg60: vector<[4]xf32>):
    %75 = "llvm.fmul"(%arg58, %arg59) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %76 = "llvm.fadd"(%75, %arg60) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    "llvm.return"(%76) : (vector<[4]xf32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_arithi_masked", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg52: vector<[4]xi32>, %arg53: vector<[4]xi32>, %arg54: vector<[4]xi32>, %arg55: vector<[4]xi32>, %arg56: vector<[4]xi32>, %arg57: vector<[4]xi1>):
    %70 = "arm_sve.intr.add"(%arg57, %arg52, %arg53) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %71 = "arm_sve.intr.sub"(%arg57, %70, %arg53) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %72 = "arm_sve.intr.mul"(%arg57, %71, %arg55) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %73 = "arm_sve.intr.sdiv"(%arg57, %72, %arg56) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %74 = "arm_sve.intr.udiv"(%arg57, %73, %arg56) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "llvm.return"(%74) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xf32> (vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_arithf_masked", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg46: vector<[4]xf32>, %arg47: vector<[4]xf32>, %arg48: vector<[4]xf32>, %arg49: vector<[4]xf32>, %arg50: vector<[4]xf32>, %arg51: vector<[4]xi1>):
    %66 = "arm_sve.intr.fadd"(%arg51, %arg46, %arg47) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %67 = "arm_sve.intr.fsub"(%arg51, %66, %arg48) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %68 = "arm_sve.intr.fmul"(%arg51, %67, %arg49) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %69 = "arm_sve.intr.fdiv"(%arg51, %68, %arg50) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    "llvm.return"(%69) : (vector<[4]xf32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi1> (vector<[4]xf32>, vector<[4]xf32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_mask_genf", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg44: vector<[4]xf32>, %arg45: vector<[4]xf32>):
    %65 = "llvm.fcmp"(%arg44, %arg45) <{fastmathFlags = #llvm.fastmath<none>, predicate = 1 : i64}> : (vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xi1>
    "llvm.return"(%65) : (vector<[4]xi1>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi1> (vector<[4]xi32>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_mask_geni", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg42: vector<[4]xi32>, %arg43: vector<[4]xi32>):
    %64 = "llvm.icmp"(%arg42, %arg43) <{predicate = 9 : i64}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi1>
    "llvm.return"(%64) : (vector<[4]xi1>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[4]xi32>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_abs_diff", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg40: vector<[4]xi32>, %arg41: vector<[4]xi32>):
    %57 = "llvm.sub"(%arg40, %arg40) <{overflowFlags = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %58 = "llvm.icmp"(%arg40, %arg41) <{predicate = 5 : i64}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi1>
    %59 = "llvm.icmp"(%arg40, %arg41) <{predicate = 2 : i64}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi1>
    %60 = "arm_sve.intr.sub"(%58, %arg40, %arg41) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %61 = "arm_sve.intr.sub"(%59, %arg41, %arg40) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %62 = "arm_sve.intr.add"(%58, %57, %60) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %63 = "arm_sve.intr.add"(%59, %62, %61) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "llvm.return"(%63) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr, i64, i64, i64, ptr, ptr, i64, i64, i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "memcopy", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg29: !llvm.ptr, %arg30: !llvm.ptr, %arg31: i64, %arg32: i64, %arg33: i64, %arg34: !llvm.ptr, %arg35: !llvm.ptr, %arg36: i64, %arg37: i64, %arg38: i64, %arg39: i64):
    %33 = "llvm.mlir.undef"() : () -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %34 = "llvm.insertvalue"(%33, %arg29) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, !llvm.ptr) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %35 = "llvm.insertvalue"(%34, %arg30) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, !llvm.ptr) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %36 = "llvm.insertvalue"(%35, %arg31) <{position = array<i64: 2>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %37 = "llvm.insertvalue"(%36, %arg32) <{position = array<i64: 3, 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %38 = "llvm.insertvalue"(%37, %arg33) <{position = array<i64: 4, 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %39 = "llvm.mlir.undef"() : () -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %40 = "llvm.insertvalue"(%39, %arg34) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, !llvm.ptr) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %41 = "llvm.insertvalue"(%40, %arg35) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, !llvm.ptr) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %42 = "llvm.insertvalue"(%41, %arg36) <{position = array<i64: 2>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %43 = "llvm.insertvalue"(%42, %arg37) <{position = array<i64: 3, 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %44 = "llvm.insertvalue"(%43, %arg38) <{position = array<i64: 4, 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %45 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
    %46 = "llvm.mlir.constant"() <{value = 4 : index}> : () -> i64
    %47 = "llvm.intr.vscale"() : () -> i64
    %48 = "llvm.mul"(%47, %46) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
    "llvm.br"(%45)[^bb1] : (i64) -> ()
  ^bb1(%49: i64):  // 2 preds: ^bb0, ^bb2
    %50 = "llvm.icmp"(%49, %arg39) <{predicate = 2 : i64}> : (i64, i64) -> i1
    "llvm.cond_br"(%50)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb2:  // pred: ^bb1
    %51 = "llvm.extractvalue"(%38) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>) -> !llvm.ptr
    %52 = "llvm.getelementptr"(%51, %49) <{elem_type = f32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
    %53 = "llvm.load"(%52) <{ordering = 0 : i64}> : (!llvm.ptr) -> vector<[4]xf32>
    %54 = "llvm.extractvalue"(%44) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>) -> !llvm.ptr
    %55 = "llvm.getelementptr"(%54, %49) <{elem_type = f32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
    "llvm.store"(%53, %55) <{ordering = 0 : i64}> : (vector<[4]xf32>, !llvm.ptr) -> ()
    %56 = "llvm.add"(%49, %48) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
    "llvm.br"(%56)[^bb1] : (i64) -> ()
  ^bb3:  // pred: ^bb1
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 ()>, linkage = #llvm.linkage<external>, sym_name = "get_vector_scale", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %32 = "llvm.intr.vscale"() : () -> i64
    "llvm.return"(%32) : (i64) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_convert_from_svbool", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg28: vector<[16]xi1>):
    %28 = "arm_sve.intr.convert.from.svbool"(%arg28) : (vector<[16]xi1>) -> vector<[8]xi1>
    %29 = "arm_sve.intr.convert.from.svbool"(%arg28) : (vector<[16]xi1>) -> vector<[4]xi1>
    %30 = "arm_sve.intr.convert.from.svbool"(%arg28) : (vector<[16]xi1>) -> vector<[2]xi1>
    %31 = "arm_sve.intr.convert.from.svbool"(%arg28) : (vector<[16]xi1>) -> vector<[1]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[8]xi1>, vector<[4]xi1>, vector<[2]xi1>, vector<[1]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_convert_to_svbool", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg24: vector<[8]xi1>, %arg25: vector<[4]xi1>, %arg26: vector<[2]xi1>, %arg27: vector<[1]xi1>):
    %24 = "arm_sve.intr.convert.to.svbool"(%arg24) : (vector<[8]xi1>) -> vector<[16]xi1>
    %25 = "arm_sve.intr.convert.to.svbool"(%arg25) : (vector<[4]xi1>) -> vector<[16]xi1>
    %26 = "arm_sve.intr.convert.to.svbool"(%arg26) : (vector<[2]xi1>) -> vector<[16]xi1>
    %27 = "arm_sve.intr.convert.to.svbool"(%arg27) : (vector<[1]xi1>) -> vector<[16]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi8>, vector<[8]xi16>, vector<[4]xi32>, vector<[2]xi64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_zip_x2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg20: vector<[16]xi8>, %arg21: vector<[8]xi16>, %arg22: vector<[4]xi32>, %arg23: vector<[2]xi64>):
    %20 = "arm_sve.intr.zip.x2"(%arg20, %arg20) : (vector<[16]xi8>, vector<[16]xi8>) -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>)>
    %21 = "arm_sve.intr.zip.x2"(%arg21, %arg21) : (vector<[8]xi16>, vector<[8]xi16>) -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>)>
    %22 = "arm_sve.intr.zip.x2"(%arg22, %arg22) : (vector<[4]xi32>, vector<[4]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>)>
    %23 = "arm_sve.intr.zip.x2"(%arg23, %arg23) : (vector<[2]xi64>, vector<[2]xi64>) -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>)>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi8>, vector<[8]xi16>, vector<[4]xi32>, vector<[2]xi64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_zip_x4", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg16: vector<[16]xi8>, %arg17: vector<[8]xi16>, %arg18: vector<[4]xi32>, %arg19: vector<[2]xi64>):
    %16 = "arm_sve.intr.zip.x4"(%arg16, %arg16, %arg16, %arg16) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)>
    %17 = "arm_sve.intr.zip.x4"(%arg17, %arg17, %arg17, %arg17) : (vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>) -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)>
    %18 = "arm_sve.intr.zip.x4"(%arg18, %arg18, %arg18, %arg18) : (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>
    %19 = "arm_sve.intr.zip.x4"(%arg19, %arg19, %arg19, %arg19) : (vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>) -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_whilelt", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg14: i64, %arg15: i64):
    %12 = "arm_sve.intr.whilelt"(%arg14, %arg15) : (i64, i64) -> vector<[2]xi1>
    %13 = "arm_sve.intr.whilelt"(%arg14, %arg15) : (i64, i64) -> vector<[4]xi1>
    %14 = "arm_sve.intr.whilelt"(%arg14, %arg15) : (i64, i64) -> vector<[8]xi1>
    %15 = "arm_sve.intr.whilelt"(%arg14, %arg15) : (i64, i64) -> vector<[16]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi1>, vector<[2]xi1>, vector<[4]xi1>, vector<[8]xi1>, vector<[16]xi1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_psel", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg8: vector<[16]xi1>, %arg9: vector<[2]xi1>, %arg10: vector<[4]xi1>, %arg11: vector<[8]xi1>, %arg12: vector<[16]xi1>, %arg13: i32):
    %8 = "arm_sve.intr.psel"(%arg8, %arg9, %arg13) : (vector<[16]xi1>, vector<[2]xi1>, i32) -> vector<[16]xi1>
    %9 = "arm_sve.intr.psel"(%arg8, %arg10, %arg13) : (vector<[16]xi1>, vector<[4]xi1>, i32) -> vector<[16]xi1>
    %10 = "arm_sve.intr.psel"(%arg8, %arg11, %arg13) : (vector<[16]xi1>, vector<[8]xi1>, i32) -> vector<[16]xi1>
    %11 = "arm_sve.intr.psel"(%arg8, %arg12, %arg13) : (vector<[16]xi1>, vector<[16]xi1>, i32) -> vector<[16]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi8>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xi32>, vector<[4]xf32>, vector<[2]xi64>, vector<[2]xf64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_dupq_lane", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[8]xf16>, %arg3: vector<[8]xbf16>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xf32>, %arg6: vector<[2]xi64>, %arg7: vector<[2]xf64>):
    %0 = "arm_sve.intr.dupq_lane"(%arg0) <{lane = 0 : i64}> : (vector<[16]xi8>) -> vector<[16]xi8>
    %1 = "arm_sve.intr.dupq_lane"(%arg1) <{lane = 1 : i64}> : (vector<[8]xi16>) -> vector<[8]xi16>
    %2 = "arm_sve.intr.dupq_lane"(%arg2) <{lane = 2 : i64}> : (vector<[8]xf16>) -> vector<[8]xf16>
    %3 = "arm_sve.intr.dupq_lane"(%arg3) <{lane = 3 : i64}> : (vector<[8]xbf16>) -> vector<[8]xbf16>
    %4 = "arm_sve.intr.dupq_lane"(%arg4) <{lane = 4 : i64}> : (vector<[4]xi32>) -> vector<[4]xi32>
    %5 = "arm_sve.intr.dupq_lane"(%arg5) <{lane = 5 : i64}> : (vector<[4]xf32>) -> vector<[4]xf32>
    %6 = "arm_sve.intr.dupq_lane"(%arg6) <{lane = 5 : i64}> : (vector<[2]xi64>) -> vector<[2]xi64>
    %7 = "arm_sve.intr.dupq_lane"(%arg7) <{lane = 7 : i64}> : (vector<[2]xf64>) -> vector<[2]xf64>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_types_cover_16 {
            input: r#"llvm.func @_QQmain() {
  %0 = llvm.mlir.constant(0 : index) : i64
  %1 = llvm.mlir.constant(6 : index) : i64
  %2 = llvm.mlir.constant(1 : index) : i64
  %3 = llvm.mlir.constant(1 : i64) : i64
  %4 = llvm.alloca %3 x i32 : (i64) -> !llvm.ptr
  omp.taskgroup   {
    %5 = llvm.trunc %2 : i64 to i32
    llvm.br ^bb1(%5, %1 : i32, i64)
  ^bb1(%6: i32, %7: i64):  // 2 preds: ^bb0, ^bb2
    %8 = llvm.icmp "sgt" %7, %0 : i64
    llvm.cond_br %8, ^bb2, ^bb3
  ^bb2:  // pred: ^bb1
    llvm.store %6, %4 : i32, !llvm.ptr
    omp.task   {
      llvm.call @_QFPdo_work(%4) : (!llvm.ptr) -> ()
      omp.terminator
    }
    %9 = llvm.load %4 : !llvm.ptr -> i32
    %10 = llvm.add %9, %5  : i32
    %11 = llvm.sub %7, %2  : i64
    llvm.br ^bb1(%10, %11 : i32, i64)
  ^bb3:  // pred: ^bb1
    llvm.store %6, %4 : i32, !llvm.ptr
    omp.terminator
  }
  llvm.return
}
llvm.func @_QFPdo_work(%arg0: !llvm.ptr {fir.bindc_name = "i"}) {
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @_QQmain() {
    %0 = llvm.mlir.constant(0 : index) : i64
    %1 = llvm.mlir.constant(6 : index) : i64
    %2 = llvm.mlir.constant(1 : index) : i64
    %3 = llvm.mlir.constant(1 : i64) : i64
    %4 = llvm.alloca %3 x i32 : (i64) -> !llvm.ptr
    omp.taskgroup {
      %5 = llvm.trunc %2 : i64 to i32
      llvm.br ^bb1(%5, %1 : i32, i64)
    ^bb1(%6: i32, %7: i64):  // 2 preds: ^bb0, ^bb2
      %8 = llvm.icmp "sgt" %7, %0 : i64
      llvm.cond_br %8, ^bb2, ^bb3
    ^bb2:  // pred: ^bb1
      llvm.store %6, %4 : i32, !llvm.ptr
      omp.task {
        llvm.call @_QFPdo_work(%4) : (!llvm.ptr) -> ()
        omp.terminator
      }
      %9 = llvm.load %4 : !llvm.ptr -> i32
      %10 = llvm.add %9, %5 : i32
      %11 = llvm.sub %7, %2 : i64
      llvm.br ^bb1(%10, %11 : i32, i64)
    ^bb3:  // pred: ^bb1
      llvm.store %6, %4 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
  llvm.func @_QFPdo_work(%arg0: !llvm.ptr {fir.bindc_name = "i"}) {
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QQmain", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
    %1 = "llvm.mlir.constant"() <{value = 6 : index}> : () -> i64
    %2 = "llvm.mlir.constant"() <{value = 1 : index}> : () -> i64
    %3 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %4 = "llvm.alloca"(%3) <{elem_type = i32}> : (i64) -> !llvm.ptr
    "omp.taskgroup"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> ({
      %5 = "llvm.trunc"(%2) <{overflowFlags = 0 : i32}> : (i64) -> i32
      "llvm.br"(%5, %1)[^bb1] : (i32, i64) -> ()
    ^bb1(%6: i32, %7: i64):  // 2 preds: ^bb0, ^bb2
      %8 = "llvm.icmp"(%7, %0) <{predicate = 4 : i64}> : (i64, i64) -> i1
      "llvm.cond_br"(%8)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb2:  // pred: ^bb1
      "llvm.store"(%6, %4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.task"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        "llvm.call"(%4) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_QFPdo_work, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      %9 = "llvm.load"(%4) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %10 = "llvm.add"(%9, %5) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      %11 = "llvm.sub"(%7, %2) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      "llvm.br"(%10, %11)[^bb1] : (i32, i64) -> ()
    ^bb3:  // pred: ^bb1
      "llvm.store"(%6, %4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{fir.bindc_name = "i"}], function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QFPdo_work", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_rule_cover_6 {
            input: r#"// Ensure the global function definitions and global values are changed to the specified visibility,
// and only when they have default visibility.

llvm.comdat @llvm_comdat {
  llvm.comdat_selector @any any
}

llvm.func @func() {
}

llvm.func @ifunc_resolver() -> !llvm.ptr {
  %0 = llvm.mlir.addressof @func : !llvm.ptr
  llvm.return %0 : !llvm.ptr
}

// Default visibility

llvm.func @func1() {
  llvm.return
}

llvm.mlir.global internal constant @global1(0 : i32) : i32

llvm.mlir.alias external @func1_alias {addr_space = 0 : i32} : !llvm.ptr {
  %0 = llvm.mlir.addressof @func1 : !llvm.ptr
  llvm.return %0 : !llvm.ptr
}

llvm.func @decl1()

llvm.mlir.global internal constant @comdat1(1 : i64) comdat(@llvm_comdat::@any) : i64

llvm.mlir.ifunc external @ifunc1: !llvm.func<void ()>, !llvm.ptr @ifunc_resolver

// Hidden visibility

llvm.func hidden @func2() {
  llvm.return
}

llvm.mlir.global internal hidden constant @global2(1 : i32) : i32

llvm.mlir.alias external hidden @func2_alias {addr_space = 0 : i32} : !llvm.ptr {
  %0 = llvm.mlir.addressof @func2 : !llvm.ptr
  llvm.return %0 : !llvm.ptr
}

llvm.func hidden @decl2()

llvm.mlir.global internal hidden constant @comdat2(1 : i64) comdat(@llvm_comdat::@any) : i64

llvm.mlir.ifunc external hidden @ifunc2: !llvm.func<void ()>, !llvm.ptr @ifunc_resolver

// Protected visibility

llvm.func protected @func3() {
  llvm.return
}

llvm.mlir.global internal protected constant @global3(2 : i32) : i32

llvm.mlir.alias external protected @func3_alias {addr_space = 0 : i32} : !llvm.ptr {
  %0 = llvm.mlir.addressof @func3 : !llvm.ptr
  llvm.return %0 : !llvm.ptr
}

llvm.func protected @decl3()

llvm.mlir.global internal protected constant @comdat3(1 : i64) comdat(@llvm_comdat::@any) : i64

llvm.mlir.ifunc external protected @ifunc3: !llvm.func<void ()>, !llvm.ptr @ifunc_resolver

// HIDDEN-LABEL:   llvm.comdat @llvm_comdat {
// HIDDEN:           llvm.comdat_selector @any any
// HIDDEN:         }

// HIDDEN-LABEL:   llvm.func hidden @func() {
// HIDDEN:           llvm.return
// HIDDEN:         }

// HIDDEN-LABEL:   llvm.func hidden @ifunc_resolver() -> !llvm.ptr {
// HIDDEN:           %[[MLIR_0:.*]] = llvm.mlir.addressof @func : !llvm.ptr
// HIDDEN:           llvm.return %[[MLIR_0]] : !llvm.ptr
// HIDDEN:         }

// HIDDEN-LABEL:   llvm.func hidden @func1() {
// HIDDEN:           llvm.return
// HIDDEN:         }
// HIDDEN:         llvm.mlir.global internal hidden constant @global1(0 : i32) {addr_space = 0 : i32} : i32

// HIDDEN-LABEL:   llvm.mlir.alias external hidden @func1_alias {addr_space = 0 : i32} : !llvm.ptr {
// HIDDEN:           %[[MLIR_0:.*]] = llvm.mlir.addressof @func1 : !llvm.ptr
// HIDDEN:           llvm.return %[[MLIR_0]] : !llvm.ptr
// HIDDEN:         }
// HIDDEN:         llvm.func hidden @decl1()
// HIDDEN:         llvm.mlir.global internal hidden constant @comdat1(1 : i64) comdat(@llvm_comdat::@any) {addr_space = 0 : i32} : i64
// HIDDEN:         llvm.mlir.ifunc external hidden @ifunc1 : !llvm.func<void ()>, !llvm.ptr @ifunc_resolver

// HIDDEN-LABEL:   llvm.func hidden @func2() {
// HIDDEN:           llvm.return
// HIDDEN:         }
// HIDDEN:         llvm.mlir.global internal hidden constant @global2(1 : i32) {addr_space = 0 : i32} : i32

// HIDDEN-LABEL:   llvm.mlir.alias external hidden @func2_alias {addr_space = 0 : i32} : !llvm.ptr {
// HIDDEN:           %[[MLIR_0:.*]] = llvm.mlir.addressof @func2 : !llvm.ptr
// HIDDEN:           llvm.return %[[MLIR_0]] : !llvm.ptr
// HIDDEN:         }
// HIDDEN:         llvm.func hidden @decl2()
// HIDDEN:         llvm.mlir.global internal hidden constant @comdat2(1 : i64) comdat(@llvm_comdat::@any) {addr_space = 0 : i32} : i64
// HIDDEN:         llvm.mlir.ifunc external hidden @ifunc2 : !llvm.func<void ()>, !llvm.ptr @ifunc_resolver

// HIDDEN-LABEL:   llvm.func protected @func3() {
// HIDDEN:           llvm.return
// HIDDEN:         }
// HIDDEN:         llvm.mlir.global internal protected constant @global3(2 : i32) {addr_space = 0 : i32} : i32

// HIDDEN-LABEL:   llvm.mlir.alias external protected @func3_alias {addr_space = 0 : i32} : !llvm.ptr {
// HIDDEN:           %[[MLIR_0:.*]] = llvm.mlir.addressof @func3 : !llvm.ptr
// HIDDEN:           llvm.return %[[MLIR_0]] : !llvm.ptr
// HIDDEN:         }
// HIDDEN:         llvm.func protected @decl3()
// HIDDEN:         llvm.mlir.global internal protected constant @comdat3(1 : i64) comdat(@llvm_comdat::@any) {addr_space = 0 : i32} : i64
// HIDDEN:         llvm.mlir.ifunc external protected @ifunc3 : !llvm.func<void ()>, !llvm.ptr @ifunc_resolver

// PROTECTED-LABEL:   llvm.comdat @llvm_comdat {
// PROTECTED:           llvm.comdat_selector @any any
// PROTECTED:         }

// PROTECTED-LABEL:   llvm.func protected @func() {
// PROTECTED:           llvm.return
// PROTECTED:         }

// PROTECTED-LABEL:   llvm.func protected @ifunc_resolver() -> !llvm.ptr {
// PROTECTED:           %[[MLIR_0:.*]] = llvm.mlir.addressof @func : !llvm.ptr
// PROTECTED:           llvm.return %[[MLIR_0]] : !llvm.ptr
// PROTECTED:         }

// PROTECTED-LABEL:   llvm.func protected @func1() {
// PROTECTED:           llvm.return
// PROTECTED:         }
// PROTECTED:         llvm.mlir.global internal protected constant @global1(0 : i32) {addr_space = 0 : i32} : i32

// PROTECTED-LABEL:   llvm.mlir.alias external protected @func1_alias {addr_space = 0 : i32} : !llvm.ptr {
// PROTECTED:           %[[MLIR_0:.*]] = llvm.mlir.addressof @func1 : !llvm.ptr
// PROTECTED:           llvm.return %[[MLIR_0]] : !llvm.ptr
// PROTECTED:         }
// PROTECTED:         llvm.func protected @decl1()
// PROTECTED:         llvm.mlir.global internal protected constant @comdat1(1 : i64) comdat(@llvm_comdat::@any) {addr_space = 0 : i32} : i64
// PROTECTED:         llvm.mlir.ifunc external protected @ifunc1 : !llvm.func<void ()>, !llvm.ptr @ifunc_resolver

// PROTECTED-LABEL:   llvm.func hidden @func2() {
// PROTECTED:           llvm.return
// PROTECTED:         }
// PROTECTED:         llvm.mlir.global internal hidden constant @global2(1 : i32) {addr_space = 0 : i32} : i32

// PROTECTED-LABEL:   llvm.mlir.alias external hidden @func2_alias {addr_space = 0 : i32} : !llvm.ptr {
// PROTECTED:           %[[MLIR_0:.*]] = llvm.mlir.addressof @func2 : !llvm.ptr
// PROTECTED:           llvm.return %[[MLIR_0]] : !llvm.ptr
// PROTECTED:         }
// PROTECTED:         llvm.func hidden @decl2()
// PROTECTED:         llvm.mlir.global internal hidden constant @comdat2(1 : i64) comdat(@llvm_comdat::@any) {addr_space = 0 : i32} : i64
// PROTECTED:         llvm.mlir.ifunc external hidden @ifunc2 : !llvm.func<void ()>, !llvm.ptr @ifunc_resolver

// PROTECTED-LABEL:   llvm.func protected @func3() {
// PROTECTED:           llvm.return
// PROTECTED:         }
// PROTECTED:         llvm.mlir.global internal protected constant @global3(2 : i32) {addr_space = 0 : i32} : i32

// PROTECTED-LABEL:   llvm.mlir.alias external protected @func3_alias {addr_space = 0 : i32} : !llvm.ptr {
// PROTECTED:           %[[MLIR_0:.*]] = llvm.mlir.addressof @func3 : !llvm.ptr
// PROTECTED:           llvm.return %[[MLIR_0]] : !llvm.ptr
// PROTECTED:         }
// PROTECTED:         llvm.func protected @decl3()
// PROTECTED:         llvm.mlir.global internal protected constant @comdat3(1 : i64) comdat(@llvm_comdat::@any) {addr_space = 0 : i32} : i64
// PROTECTED:         llvm.mlir.ifunc external protected @ifunc3 : !llvm.func<void ()>, !llvm.ptr @ifunc_resolver
"#,
            custom: r#"module {
  llvm.comdat @llvm_comdat {
    llvm.comdat_selector @any any
  }
  llvm.func @func()
  llvm.func @ifunc_resolver() -> !llvm.ptr {
    %0 = llvm.mlir.addressof @func : !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
  llvm.func @func1() {
    llvm.return
  }
  llvm.mlir.global internal constant @global1(0 : i32) {addr_space = 0 : i32} : i32
  llvm.mlir.alias external @func1_alias {addr_space = 0 : i32} : !llvm.ptr {
    %0 = llvm.mlir.addressof @func1 : !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
  llvm.func @decl1()
  llvm.mlir.global internal constant @comdat1(1 : i64) comdat(@llvm_comdat::@any) {addr_space = 0 : i32} : i64
  llvm.mlir.ifunc external @ifunc1 : !llvm.func<void ()>, !llvm.ptr @ifunc_resolver
  llvm.func hidden @func2() {
    llvm.return
  }
  llvm.mlir.global internal hidden constant @global2(1 : i32) {addr_space = 0 : i32} : i32
  llvm.mlir.alias external hidden @func2_alias {addr_space = 0 : i32} : !llvm.ptr {
    %0 = llvm.mlir.addressof @func2 : !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
  llvm.func hidden @decl2()
  llvm.mlir.global internal hidden constant @comdat2(1 : i64) comdat(@llvm_comdat::@any) {addr_space = 0 : i32} : i64
  llvm.mlir.ifunc external hidden @ifunc2 : !llvm.func<void ()>, !llvm.ptr @ifunc_resolver
  llvm.func protected @func3() {
    llvm.return
  }
  llvm.mlir.global internal protected constant @global3(2 : i32) {addr_space = 0 : i32} : i32
  llvm.mlir.alias external protected @func3_alias {addr_space = 0 : i32} : !llvm.ptr {
    %0 = llvm.mlir.addressof @func3 : !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
  llvm.func protected @decl3()
  llvm.mlir.global internal protected constant @comdat3(1 : i64) comdat(@llvm_comdat::@any) {addr_space = 0 : i32} : i64
  llvm.mlir.ifunc external protected @ifunc3 : !llvm.func<void ()>, !llvm.ptr @ifunc_resolver
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.comdat"() <{sym_name = "llvm_comdat"}> ({
    "llvm.comdat_selector"() <{comdat = 0 : i64, sym_name = "any"}> : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "func", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr ()>, linkage = #llvm.linkage<external>, sym_name = "ifunc_resolver", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %3 = "llvm.mlir.addressof"() <{global_name = @func}> : () -> !llvm.ptr
    "llvm.return"(%3) : (!llvm.ptr) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "func1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, constant, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "global1", unnamed_addr = 0 : i64, value = 0 : i32, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.alias"() <{alias_type = !llvm.ptr, linkage = #llvm.linkage<external>, sym_name = "func1_alias", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %2 = "llvm.mlir.addressof"() <{global_name = @func1}> : () -> !llvm.ptr
    "llvm.return"(%2) : (!llvm.ptr) -> ()
  }) {addr_space = 0 : i32} : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "decl1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, comdat = @llvm_comdat::@any, constant, global_type = i64, linkage = #llvm.linkage<internal>, sym_name = "comdat1", unnamed_addr = 0 : i64, value = 1 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.ifunc"() <{address_space = 0 : i32, i_func_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, resolver = @ifunc_resolver, resolver_type = !llvm.ptr, sym_name = "ifunc1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "func2", unnamed_addr = 0 : i64, visibility_ = 1 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, constant, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "global2", unnamed_addr = 0 : i64, value = 1 : i32, visibility_ = 1 : i64}> ({
  }) : () -> ()
  "llvm.mlir.alias"() <{alias_type = !llvm.ptr, linkage = #llvm.linkage<external>, sym_name = "func2_alias", unnamed_addr = 0 : i64, visibility_ = 1 : i64}> ({
    %1 = "llvm.mlir.addressof"() <{global_name = @func2}> : () -> !llvm.ptr
    "llvm.return"(%1) : (!llvm.ptr) -> ()
  }) {addr_space = 0 : i32} : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "decl2", unnamed_addr = 0 : i64, visibility_ = 1 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, comdat = @llvm_comdat::@any, constant, global_type = i64, linkage = #llvm.linkage<internal>, sym_name = "comdat2", unnamed_addr = 0 : i64, value = 1 : i64, visibility_ = 1 : i64}> ({
  }) : () -> ()
  "llvm.mlir.ifunc"() <{address_space = 0 : i32, i_func_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, resolver = @ifunc_resolver, resolver_type = !llvm.ptr, sym_name = "ifunc2", unnamed_addr = 0 : i64, visibility_ = 1 : i64}> : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "func3", unnamed_addr = 0 : i64, visibility_ = 2 : i64}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, constant, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "global3", unnamed_addr = 0 : i64, value = 2 : i32, visibility_ = 2 : i64}> ({
  }) : () -> ()
  "llvm.mlir.alias"() <{alias_type = !llvm.ptr, linkage = #llvm.linkage<external>, sym_name = "func3_alias", unnamed_addr = 0 : i64, visibility_ = 2 : i64}> ({
    %0 = "llvm.mlir.addressof"() <{global_name = @func3}> : () -> !llvm.ptr
    "llvm.return"(%0) : (!llvm.ptr) -> ()
  }) {addr_space = 0 : i32} : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "decl3", unnamed_addr = 0 : i64, visibility_ = 2 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, comdat = @llvm_comdat::@any, constant, global_type = i64, linkage = #llvm.linkage<internal>, sym_name = "comdat3", unnamed_addr = 0 : i64, value = 1 : i64, visibility_ = 2 : i64}> ({
  }) : () -> ()
  "llvm.mlir.ifunc"() <{address_space = 0 : i32, i_func_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, resolver = @ifunc_resolver, resolver_type = !llvm.ptr, sym_name = "ifunc3", unnamed_addr = 0 : i64, visibility_ = 2 : i64}> : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_types_cover_17 {
            input: r#"llvm.func @volatile_load(%x : !llvm.ptr) {
  // A volatile load may have side-effects such as a write operation to arbitrary memory.
  // Make sure it is not removed.
  %0 = llvm.load volatile %x : !llvm.ptr -> i8
  // Same with monotonic atomics and any stricter modes.
  %2 = llvm.load %x atomic monotonic { alignment = 1 } : !llvm.ptr -> i8
  // But not 3!
  %3 = llvm.load %x  atomic unordered { alignment = 1 } : !llvm.ptr -> i8
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @volatile_load(%arg0: !llvm.ptr) {
    %0 = llvm.load volatile %arg0 : !llvm.ptr -> i8
    %1 = llvm.load %arg0 atomic monotonic {alignment = 1 : i64} : !llvm.ptr -> i8
    %2 = llvm.load %arg0 atomic unordered {alignment = 1 : i64} : !llvm.ptr -> i8
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "volatile_load", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.load"(%arg0) <{ordering = 0 : i64, volatile_}> : (!llvm.ptr) -> i8
    %1 = "llvm.load"(%arg0) <{alignment = 1 : i64, ordering = 2 : i64}> : (!llvm.ptr) -> i8
    %2 = "llvm.load"(%arg0) <{alignment = 1 : i64, ordering = 1 : i64}> : (!llvm.ptr) -> i8
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_types_cover_18 {
            input: r#"llvm.func @arm_sve_sdot(%arg0: vector<[16]xi8>,
                        %arg1: vector<[16]xi8>,
                        %arg2: vector<[4]xi32>)
                        -> vector<[4]xi32> {
  %0 = "arm_sve.intr.sdot"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_smmla(%arg0: vector<[16]xi8>,
                         %arg1: vector<[16]xi8>,
                         %arg2: vector<[4]xi32>)
                         -> vector<[4]xi32> {
  %0 = "arm_sve.intr.smmla"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_udot(%arg0: vector<[16]xi8>,
                        %arg1: vector<[16]xi8>,
                        %arg2: vector<[4]xi32>)
                        -> vector<[4]xi32> {
  %0 = "arm_sve.intr.udot"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_ummla(%arg0: vector<[16]xi8>,
                         %arg1: vector<[16]xi8>,
                         %arg2: vector<[4]xi32>)
                         -> vector<[4]xi32> {
  %0 = "arm_sve.intr.ummla"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_usmmla(%arg0: vector<[16]xi8>,
                         %arg1: vector<[16]xi8>,
                         %arg2: vector<[4]xi32>)
                         -> vector<[4]xi32> {
  %0 = "arm_sve.intr.usmmla"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_bfmmla(%arg0: vector<[8]xbf16>,
                          %arg1: vector<[8]xbf16>,
                          %arg2: vector<[4]xf32>)
                          -> vector<[4]xf32> {
  %0 = "arm_sve.intr.bfmmla"(%arg2, %arg0, %arg1) :
    (vector<[4]xf32>, vector<[8]xbf16>, vector<[8]xbf16>)
        -> vector<[4]xf32>
  llvm.return %0 : vector<[4]xf32>
}

llvm.func @arm_sve_arithi(%arg0: vector<[4]xi32>,
                          %arg1: vector<[4]xi32>,
                          %arg2: vector<[4]xi32>)
                          -> vector<[4]xi32> {
  %0 = llvm.mul %arg0, %arg1 : vector<[4]xi32>
  %1 = llvm.add %0, %arg2 : vector<[4]xi32>
  llvm.return %1 : vector<[4]xi32>
}

llvm.func @arm_sve_arithf(%arg0: vector<[4]xf32>,
                          %arg1: vector<[4]xf32>,
                          %arg2: vector<[4]xf32>)
                          -> vector<[4]xf32> {
  %0 = llvm.fmul %arg0, %arg1 : vector<[4]xf32>
  %1 = llvm.fadd %0, %arg2 : vector<[4]xf32>
  llvm.return %1 : vector<[4]xf32>
}

llvm.func @arm_sve_arithi_masked(%arg0: vector<[4]xi32>,
                                 %arg1: vector<[4]xi32>,
                                 %arg2: vector<[4]xi32>,
                                 %arg3: vector<[4]xi32>,
                                 %arg4: vector<[4]xi32>,
                                 %arg5: vector<[4]xi1>)
                                 -> vector<[4]xi32> {
  %0 = "arm_sve.intr.add"(%arg5, %arg0, %arg1) : (vector<[4]xi1>,
                                                  vector<[4]xi32>,
                                                  vector<[4]xi32>)
                                                  -> vector<[4]xi32>
  %1 = "arm_sve.intr.sub"(%arg5, %0, %arg1) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %2 = "arm_sve.intr.mul"(%arg5, %1, %arg3) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %3 = "arm_sve.intr.sdiv"(%arg5, %2, %arg4) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %4 = "arm_sve.intr.udiv"(%arg5, %3, %arg4) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  llvm.return %4 : vector<[4]xi32>
}

llvm.func @arm_sve_arithf_masked(%arg0: vector<[4]xf32>,
                                 %arg1: vector<[4]xf32>,
                                 %arg2: vector<[4]xf32>,
                                 %arg3: vector<[4]xf32>,
                                 %arg4: vector<[4]xf32>,
                                 %arg5: vector<[4]xi1>)
                                 -> vector<[4]xf32> {
  %0 = "arm_sve.intr.fadd"(%arg5, %arg0, %arg1) : (vector<[4]xi1>,
                                                   vector<[4]xf32>,
                                                   vector<[4]xf32>)
                                                   -> vector<[4]xf32>
  %1 = "arm_sve.intr.fsub"(%arg5, %0, %arg2) : (vector<[4]xi1>,
                                                vector<[4]xf32>,
                                                vector<[4]xf32>)
                                                -> vector<[4]xf32>
  %2 = "arm_sve.intr.fmul"(%arg5, %1, %arg3) : (vector<[4]xi1>,
                                                vector<[4]xf32>,
                                                vector<[4]xf32>)
                                                -> vector<[4]xf32>
  %3 = "arm_sve.intr.fdiv"(%arg5, %2, %arg4) : (vector<[4]xi1>,
                                                vector<[4]xf32>,
                                                vector<[4]xf32>)
                                                -> vector<[4]xf32>
  llvm.return %3 : vector<[4]xf32>
}

llvm.func @arm_sve_mask_genf(%arg0: vector<[4]xf32>,
                             %arg1: vector<[4]xf32>)
                             -> vector<[4]xi1> {
  %0 = llvm.fcmp "oeq" %arg0, %arg1 : vector<[4]xf32>
  llvm.return %0 : vector<[4]xi1>
}

llvm.func @arm_sve_mask_geni(%arg0: vector<[4]xi32>,
                             %arg1: vector<[4]xi32>)
                             -> vector<[4]xi1> {
  %0 = llvm.icmp "uge" %arg0, %arg1 : vector<[4]xi32>
  llvm.return %0 : vector<[4]xi1>
}

llvm.func @arm_sve_abs_diff(%arg0: vector<[4]xi32>,
                            %arg1: vector<[4]xi32>)
                            -> vector<[4]xi32> {
  %0 = llvm.sub %arg0, %arg0  : vector<[4]xi32>
  %1 = llvm.icmp "sge" %arg0, %arg1 : vector<[4]xi32>
  %2 = llvm.icmp "slt" %arg0, %arg1 : vector<[4]xi32>
  %3 = "arm_sve.intr.sub"(%1, %arg0, %arg1) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %4 = "arm_sve.intr.sub"(%2, %arg1, %arg0) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %5 = "arm_sve.intr.add"(%1, %0, %3) : (vector<[4]xi1>,
                                         vector<[4]xi32>,
                                         vector<[4]xi32>)
                                         -> vector<[4]xi32>
  %6 = "arm_sve.intr.add"(%2, %5, %4) : (vector<[4]xi1>,
                                         vector<[4]xi32>,
                                         vector<[4]xi32>)
                                         -> vector<[4]xi32>
  llvm.return %6 : vector<[4]xi32>
}

llvm.func @memcopy(%arg0: !llvm.ptr, %arg1: !llvm.ptr,
                   %arg2: i64, %arg3: i64, %arg4: i64,
                   %arg5: !llvm.ptr, %arg6: !llvm.ptr,
                   %arg7: i64, %arg8: i64, %arg9: i64,
                   %arg10: i64) {
  %0 = llvm.mlir.undef : !llvm.struct<(ptr, ptr, i64,
                                       array<1 x i64>, array<1 x i64>)>
  %1 = llvm.insertvalue %arg0, %0[0] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %2 = llvm.insertvalue %arg1, %1[1] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %3 = llvm.insertvalue %arg2, %2[2] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %4 = llvm.insertvalue %arg3, %3[3, 0] : !llvm.struct<(ptr, ptr, i64,
                                                        array<1 x i64>,
                                                        array<1 x i64>)>
  %5 = llvm.insertvalue %arg4, %4[4, 0] : !llvm.struct<(ptr, ptr, i64,
                                                        array<1 x i64>,
                                                        array<1 x i64>)>
  %6 = llvm.mlir.undef : !llvm.struct<(ptr, ptr, i64,
                                       array<1 x i64>,
                                       array<1 x i64>)>
  %7 = llvm.insertvalue %arg5, %6[0] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %8 = llvm.insertvalue %arg6, %7[1] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %9 = llvm.insertvalue %arg7, %8[2] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %10 = llvm.insertvalue %arg8, %9[3, 0] : !llvm.struct<(ptr, ptr, i64,
                                                         array<1 x i64>,
                                                         array<1 x i64>)>
  %11 = llvm.insertvalue %arg9, %10[4, 0] : !llvm.struct<(ptr, ptr, i64,
                                                         array<1 x i64>,
                                                         array<1 x i64>)>
  %12 = llvm.mlir.constant(0 : index) : i64
  %13 = llvm.mlir.constant(4 : index) : i64
  %14 = "llvm.intr.vscale"() : () -> i64
  %15 = llvm.mul %14, %13  : i64
  llvm.br ^bb1(%12 : i64)
^bb1(%16: i64):
  %17 = llvm.icmp "slt" %16, %arg10 : i64
  llvm.cond_br %17, ^bb2, ^bb3
^bb2:
  %18 = llvm.extractvalue %5[1] : !llvm.struct<(ptr, ptr, i64,
                                                array<1 x i64>,
                                                array<1 x i64>)>
  %19 = llvm.getelementptr %18[%16] : (!llvm.ptr, i64) -> !llvm.ptr, f32
  %21 = llvm.load %19 : !llvm.ptr -> vector<[4]xf32>
  %22 = llvm.extractvalue %11[1] : !llvm.struct<(ptr, ptr, i64,
                                                 array<1 x i64>,
                                                 array<1 x i64>)>
  %23 = llvm.getelementptr %22[%16] : (!llvm.ptr, i64) -> !llvm.ptr, f32
  llvm.store %21, %23 : vector<[4]xf32>, !llvm.ptr
  %25 = llvm.add %16, %15  : i64
  llvm.br ^bb1(%25 : i64)
^bb3:
  llvm.return
}

llvm.func @get_vector_scale() -> i64 {
  %0 = "llvm.intr.vscale"() : () -> i64
  llvm.return %0 : i64
}

llvm.func @arm_sve_convert_from_svbool(%nxv16i1 : vector<[16]xi1>) {
  %res0 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[8]xi1>
  %res1 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[4]xi1>
  %res2 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[2]xi1>
  %res3 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[1]xi1>
  llvm.return
}

llvm.func @arm_sve_convert_to_svbool(
                                       %nxv8i1  : vector<[8]xi1>,
                                       %nxv4i1  : vector<[4]xi1>,
                                       %nxv2i1  : vector<[2]xi1>,
                                       %nxv1i1  : vector<[1]xi1>
) {
  %res0 = "arm_sve.intr.convert.to.svbool"(%nxv8i1)
    : (vector<[8]xi1>) -> vector<[16]xi1>
  %res1 = "arm_sve.intr.convert.to.svbool"(%nxv4i1)
    : (vector<[4]xi1>) -> vector<[16]xi1>
  %res2 = "arm_sve.intr.convert.to.svbool"(%nxv2i1)
    : (vector<[2]xi1>) -> vector<[16]xi1>
  %res3 = "arm_sve.intr.convert.to.svbool"(%nxv1i1)
    : (vector<[1]xi1>) -> vector<[16]xi1>
  llvm.return
}

llvm.func @arm_sve_zip_x2(%nxv16i8: vector<[16]xi8>, %nxv8i16: vector<[8]xi16>, %nxv4i32: vector<[4]xi32>, %nxv2i64: vector<[2]xi64>) {
  %0 = "arm_sve.intr.zip.x2"(%nxv16i8, %nxv16i8) : (vector<[16]xi8>, vector<[16]xi8>)
    -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>)>
  %1 = "arm_sve.intr.zip.x2"(%nxv8i16, %nxv8i16) : (vector<[8]xi16>, vector<[8]xi16>)
    -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>)>
  %2 = "arm_sve.intr.zip.x2"(%nxv4i32, %nxv4i32) : (vector<[4]xi32>, vector<[4]xi32>)
    -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>)>
  %3 = "arm_sve.intr.zip.x2"(%nxv2i64, %nxv2i64) : (vector<[2]xi64>, vector<[2]xi64>)
     -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>)>
  llvm.return
}

llvm.func @arm_sve_zip_x4(%nxv16i8: vector<[16]xi8>, %nxv8i16: vector<[8]xi16>, %nxv4i32: vector<[4]xi32>, %nxv2i64: vector<[2]xi64>) {
  %0 = "arm_sve.intr.zip.x4"(%nxv16i8, %nxv16i8, %nxv16i8, %nxv16i8) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)
    -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)>
  %1 = "arm_sve.intr.zip.x4"(%nxv8i16, %nxv8i16, %nxv8i16, %nxv8i16) : (vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)
    -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)>
  %2 = "arm_sve.intr.zip.x4"(%nxv4i32, %nxv4i32, %nxv4i32, %nxv4i32) : (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)
    -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>
  %3 = "arm_sve.intr.zip.x4"(%nxv2i64, %nxv2i64, %nxv2i64, %nxv2i64) : (vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)
     -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)>
  llvm.return
}

llvm.func @arm_sve_whilelt(%base: i64, %n: i64) {
  // call <vscale x 2 x i1> @llvm.aarch64.sve.whilelt.nxv2i1.i64(i64 %[[BASE]], i64 %[[N]])
  %1 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[2]xi1>
  // call <vscale x 4 x i1> @llvm.aarch64.sve.whilelt.nxv4i1.i64(i64 %[[BASE]], i64 %[[N]])
  %2 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[4]xi1>
  // call <vscale x 8 x i1> @llvm.aarch64.sve.whilelt.nxv8i1.i64(i64 %[[BASE]], i64 %[[N]])
  %3 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[8]xi1>
  // call <vscale x 16 x i1> @llvm.aarch64.sve.whilelt.nxv16i1.i64(i64 %[[BASE]], i64 %[[N]])
  %4 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[16]xi1>
  llvm.return
}

llvm.func @arm_sve_psel(%pn: vector<[16]xi1>, %p1: vector<[2]xi1>, %p2: vector<[4]xi1>, %p3: vector<[8]xi1>, %p4: vector<[16]xi1>, %index: i32) {
  "arm_sve.intr.psel"(%pn, %p1, %index) : (vector<[16]xi1>, vector<[2]xi1>, i32) -> vector<[16]xi1>
  "arm_sve.intr.psel"(%pn, %p2, %index) : (vector<[16]xi1>, vector<[4]xi1>, i32) -> vector<[16]xi1>
  "arm_sve.intr.psel"(%pn, %p3, %index) : (vector<[16]xi1>, vector<[8]xi1>, i32) -> vector<[16]xi1>
  "arm_sve.intr.psel"(%pn, %p4, %index) : (vector<[16]xi1>, vector<[16]xi1>, i32) -> vector<[16]xi1>
  llvm.return
}

llvm.func @arm_sve_dupq_lane(%nxv16i8: vector<[16]xi8>, %nxv8i16:  vector<[8]xi16>,
                             %nxv8f16: vector<[8]xf16>, %nxv8bf16: vector<[8]xbf16>,
                             %nxv4i32: vector<[4]xi32>, %nxv4f32:  vector<[4]xf32>,
                             %nxv2i64: vector<[2]xi64>, %nxv2f64:  vector<[2]xf64>) {
  %0 = "arm_sve.intr.dupq_lane"(%nxv16i8) <{lane = 0 : i64}> : (vector<[16]xi8>) -> vector<[16]xi8>
  %1 = "arm_sve.intr.dupq_lane"(%nxv8i16) <{lane = 1 : i64}> : (vector<[8]xi16>) -> vector<[8]xi16>
  %2 = "arm_sve.intr.dupq_lane"(%nxv8f16) <{lane = 2 : i64}> : (vector<[8]xf16>) -> vector<[8]xf16>
  %3 = "arm_sve.intr.dupq_lane"(%nxv8bf16) <{lane = 3 : i64}> : (vector<[8]xbf16>) -> vector<[8]xbf16>
  %4 = "arm_sve.intr.dupq_lane"(%nxv4i32) <{lane = 4 : i64}> : (vector<[4]xi32>) -> vector<[4]xi32>
  %5 = "arm_sve.intr.dupq_lane"(%nxv4f32) <{lane = 5 : i64}> : (vector<[4]xf32>) -> vector<[4]xf32>
  %6 = "arm_sve.intr.dupq_lane"(%nxv2i64) <{lane = 5 : i64}> : (vector<[2]xi64>) -> vector<[2]xi64>
  %7 = "arm_sve.intr.dupq_lane"(%nxv2f64) <{lane = 7 : i64}> : (vector<[2]xf64>) -> vector<[2]xf64>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sve_sdot(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.sdot"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_smmla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.smmla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_udot(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.udot"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_ummla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.ummla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_usmmla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.usmmla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_bfmmla(%arg0: vector<[8]xbf16>, %arg1: vector<[8]xbf16>, %arg2: vector<[4]xf32>) -> vector<[4]xf32> {
    %0 = arm_sve.intr.bfmmla %arg2, %arg0, %arg1 : vector<[8]xbf16> to vector<[4]xf32>
    llvm.return %0 : vector<[4]xf32>
  }
  llvm.func @arm_sve_arithi(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = llvm.mul %arg0, %arg1 : vector<[4]xi32>
    %1 = llvm.add %0, %arg2 : vector<[4]xi32>
    llvm.return %1 : vector<[4]xi32>
  }
  llvm.func @arm_sve_arithf(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>, %arg2: vector<[4]xf32>) -> vector<[4]xf32> {
    %0 = llvm.fmul %arg0, %arg1 : vector<[4]xf32>
    %1 = llvm.fadd %0, %arg2 : vector<[4]xf32>
    llvm.return %1 : vector<[4]xf32>
  }
  llvm.func @arm_sve_arithi_masked(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>, %arg2: vector<[4]xi32>, %arg3: vector<[4]xi32>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xi1>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.add"(%arg5, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %1 = "arm_sve.intr.sub"(%arg5, %0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %2 = "arm_sve.intr.mul"(%arg5, %1, %arg3) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %3 = "arm_sve.intr.sdiv"(%arg5, %2, %arg4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %4 = "arm_sve.intr.udiv"(%arg5, %3, %arg4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    llvm.return %4 : vector<[4]xi32>
  }
  llvm.func @arm_sve_arithf_masked(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>, %arg2: vector<[4]xf32>, %arg3: vector<[4]xf32>, %arg4: vector<[4]xf32>, %arg5: vector<[4]xi1>) -> vector<[4]xf32> {
    %0 = "arm_sve.intr.fadd"(%arg5, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %1 = "arm_sve.intr.fsub"(%arg5, %0, %arg2) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %2 = "arm_sve.intr.fmul"(%arg5, %1, %arg3) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %3 = "arm_sve.intr.fdiv"(%arg5, %2, %arg4) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    llvm.return %3 : vector<[4]xf32>
  }
  llvm.func @arm_sve_mask_genf(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>) -> vector<[4]xi1> {
    %0 = llvm.fcmp "oeq" %arg0, %arg1 : vector<[4]xf32>
    llvm.return %0 : vector<[4]xi1>
  }
  llvm.func @arm_sve_mask_geni(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>) -> vector<[4]xi1> {
    %0 = llvm.icmp "uge" %arg0, %arg1 : vector<[4]xi32>
    llvm.return %0 : vector<[4]xi1>
  }
  llvm.func @arm_sve_abs_diff(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = llvm.sub %arg0, %arg0 : vector<[4]xi32>
    %1 = llvm.icmp "sge" %arg0, %arg1 : vector<[4]xi32>
    %2 = llvm.icmp "slt" %arg0, %arg1 : vector<[4]xi32>
    %3 = "arm_sve.intr.sub"(%1, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %4 = "arm_sve.intr.sub"(%2, %arg1, %arg0) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %5 = "arm_sve.intr.add"(%1, %0, %3) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %6 = "arm_sve.intr.add"(%2, %5, %4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    llvm.return %6 : vector<[4]xi32>
  }
  llvm.func @memcopy(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: i64, %arg3: i64, %arg4: i64, %arg5: !llvm.ptr, %arg6: !llvm.ptr, %arg7: i64, %arg8: i64, %arg9: i64, %arg10: i64) {
    %0 = llvm.mlir.undef : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %1 = llvm.insertvalue %arg0, %0[0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %2 = llvm.insertvalue %arg1, %1[1] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %3 = llvm.insertvalue %arg2, %2[2] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %4 = llvm.insertvalue %arg3, %3[3, 0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %5 = llvm.insertvalue %arg4, %4[4, 0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %6 = llvm.mlir.undef : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %7 = llvm.insertvalue %arg5, %6[0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %8 = llvm.insertvalue %arg6, %7[1] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %9 = llvm.insertvalue %arg7, %8[2] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %10 = llvm.insertvalue %arg8, %9[3, 0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %11 = llvm.insertvalue %arg9, %10[4, 0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %12 = llvm.mlir.constant(0 : index) : i64
    %13 = llvm.mlir.constant(4 : index) : i64
    %14 = "llvm.intr.vscale"() : () -> i64
    %15 = llvm.mul %14, %13 : i64
    llvm.br ^bb1(%12 : i64)
  ^bb1(%16: i64):  // 2 preds: ^bb0, ^bb2
    %17 = llvm.icmp "slt" %16, %arg10 : i64
    llvm.cond_br %17, ^bb2, ^bb3
  ^bb2:  // pred: ^bb1
    %18 = llvm.extractvalue %5[1] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %19 = llvm.getelementptr %18[%16] : (!llvm.ptr, i64) -> !llvm.ptr, f32
    %20 = llvm.load %19 : !llvm.ptr -> vector<[4]xf32>
    %21 = llvm.extractvalue %11[1] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %22 = llvm.getelementptr %21[%16] : (!llvm.ptr, i64) -> !llvm.ptr, f32
    llvm.store %20, %22 : vector<[4]xf32>, !llvm.ptr
    %23 = llvm.add %16, %15 : i64
    llvm.br ^bb1(%23 : i64)
  ^bb3:  // pred: ^bb1
    llvm.return
  }
  llvm.func @get_vector_scale() -> i64 {
    %0 = "llvm.intr.vscale"() : () -> i64
    llvm.return %0 : i64
  }
  llvm.func @arm_sve_convert_from_svbool(%arg0: vector<[16]xi1>) {
    %0 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[8]xi1>
    %1 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[4]xi1>
    %2 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[2]xi1>
    %3 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[1]xi1>
    llvm.return
  }
  llvm.func @arm_sve_convert_to_svbool(%arg0: vector<[8]xi1>, %arg1: vector<[4]xi1>, %arg2: vector<[2]xi1>, %arg3: vector<[1]xi1>) {
    %0 = "arm_sve.intr.convert.to.svbool"(%arg0) : (vector<[8]xi1>) -> vector<[16]xi1>
    %1 = "arm_sve.intr.convert.to.svbool"(%arg1) : (vector<[4]xi1>) -> vector<[16]xi1>
    %2 = "arm_sve.intr.convert.to.svbool"(%arg2) : (vector<[2]xi1>) -> vector<[16]xi1>
    %3 = "arm_sve.intr.convert.to.svbool"(%arg3) : (vector<[1]xi1>) -> vector<[16]xi1>
    llvm.return
  }
  llvm.func @arm_sve_zip_x2(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[4]xi32>, %arg3: vector<[2]xi64>) {
    %0 = "arm_sve.intr.zip.x2"(%arg0, %arg0) : (vector<[16]xi8>, vector<[16]xi8>) -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>)>
    %1 = "arm_sve.intr.zip.x2"(%arg1, %arg1) : (vector<[8]xi16>, vector<[8]xi16>) -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>)>
    %2 = "arm_sve.intr.zip.x2"(%arg2, %arg2) : (vector<[4]xi32>, vector<[4]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>)>
    %3 = "arm_sve.intr.zip.x2"(%arg3, %arg3) : (vector<[2]xi64>, vector<[2]xi64>) -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>)>
    llvm.return
  }
  llvm.func @arm_sve_zip_x4(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[4]xi32>, %arg3: vector<[2]xi64>) {
    %0 = "arm_sve.intr.zip.x4"(%arg0, %arg0, %arg0, %arg0) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)>
    %1 = "arm_sve.intr.zip.x4"(%arg1, %arg1, %arg1, %arg1) : (vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>) -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)>
    %2 = "arm_sve.intr.zip.x4"(%arg2, %arg2, %arg2, %arg2) : (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>
    %3 = "arm_sve.intr.zip.x4"(%arg3, %arg3, %arg3, %arg3) : (vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>) -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)>
    llvm.return
  }
  llvm.func @arm_sve_whilelt(%arg0: i64, %arg1: i64) {
    %0 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[2]xi1>
    %1 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[4]xi1>
    %2 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[8]xi1>
    %3 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[16]xi1>
    llvm.return
  }
  llvm.func @arm_sve_psel(%arg0: vector<[16]xi1>, %arg1: vector<[2]xi1>, %arg2: vector<[4]xi1>, %arg3: vector<[8]xi1>, %arg4: vector<[16]xi1>, %arg5: i32) {
    %0 = "arm_sve.intr.psel"(%arg0, %arg1, %arg5) : (vector<[16]xi1>, vector<[2]xi1>, i32) -> vector<[16]xi1>
    %1 = "arm_sve.intr.psel"(%arg0, %arg2, %arg5) : (vector<[16]xi1>, vector<[4]xi1>, i32) -> vector<[16]xi1>
    %2 = "arm_sve.intr.psel"(%arg0, %arg3, %arg5) : (vector<[16]xi1>, vector<[8]xi1>, i32) -> vector<[16]xi1>
    %3 = "arm_sve.intr.psel"(%arg0, %arg4, %arg5) : (vector<[16]xi1>, vector<[16]xi1>, i32) -> vector<[16]xi1>
    llvm.return
  }
  llvm.func @arm_sve_dupq_lane(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[8]xf16>, %arg3: vector<[8]xbf16>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xf32>, %arg6: vector<[2]xi64>, %arg7: vector<[2]xf64>) {
    %0 = "arm_sve.intr.dupq_lane"(%arg0) <{lane = 0 : i64}> : (vector<[16]xi8>) -> vector<[16]xi8>
    %1 = "arm_sve.intr.dupq_lane"(%arg1) <{lane = 1 : i64}> : (vector<[8]xi16>) -> vector<[8]xi16>
    %2 = "arm_sve.intr.dupq_lane"(%arg2) <{lane = 2 : i64}> : (vector<[8]xf16>) -> vector<[8]xf16>
    %3 = "arm_sve.intr.dupq_lane"(%arg3) <{lane = 3 : i64}> : (vector<[8]xbf16>) -> vector<[8]xbf16>
    %4 = "arm_sve.intr.dupq_lane"(%arg4) <{lane = 4 : i64}> : (vector<[4]xi32>) -> vector<[4]xi32>
    %5 = "arm_sve.intr.dupq_lane"(%arg5) <{lane = 5 : i64}> : (vector<[4]xf32>) -> vector<[4]xf32>
    %6 = "arm_sve.intr.dupq_lane"(%arg6) <{lane = 5 : i64}> : (vector<[2]xi64>) -> vector<[2]xi64>
    %7 = "arm_sve.intr.dupq_lane"(%arg7) <{lane = 7 : i64}> : (vector<[2]xf64>) -> vector<[2]xf64>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_sdot", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg79: vector<[16]xi8>, %arg80: vector<[16]xi8>, %arg81: vector<[4]xi32>):
    %84 = "arm_sve.intr.sdot"(%arg81, %arg79, %arg80) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%84) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_smmla", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg76: vector<[16]xi8>, %arg77: vector<[16]xi8>, %arg78: vector<[4]xi32>):
    %83 = "arm_sve.intr.smmla"(%arg78, %arg76, %arg77) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%83) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_udot", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg73: vector<[16]xi8>, %arg74: vector<[16]xi8>, %arg75: vector<[4]xi32>):
    %82 = "arm_sve.intr.udot"(%arg75, %arg73, %arg74) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%82) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_ummla", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg70: vector<[16]xi8>, %arg71: vector<[16]xi8>, %arg72: vector<[4]xi32>):
    %81 = "arm_sve.intr.ummla"(%arg72, %arg70, %arg71) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%81) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_usmmla", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg67: vector<[16]xi8>, %arg68: vector<[16]xi8>, %arg69: vector<[4]xi32>):
    %80 = "arm_sve.intr.usmmla"(%arg69, %arg67, %arg68) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%80) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xf32> (vector<[8]xbf16>, vector<[8]xbf16>, vector<[4]xf32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_bfmmla", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg64: vector<[8]xbf16>, %arg65: vector<[8]xbf16>, %arg66: vector<[4]xf32>):
    %79 = "arm_sve.intr.bfmmla"(%arg66, %arg64, %arg65) : (vector<[4]xf32>, vector<[8]xbf16>, vector<[8]xbf16>) -> vector<[4]xf32>
    "llvm.return"(%79) : (vector<[4]xf32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_arithi", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg61: vector<[4]xi32>, %arg62: vector<[4]xi32>, %arg63: vector<[4]xi32>):
    %77 = "llvm.mul"(%arg61, %arg62) <{overflowFlags = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %78 = "llvm.add"(%77, %arg63) <{overflowFlags = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "llvm.return"(%78) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xf32> (vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_arithf", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg58: vector<[4]xf32>, %arg59: vector<[4]xf32>, %arg60: vector<[4]xf32>):
    %75 = "llvm.fmul"(%arg58, %arg59) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %76 = "llvm.fadd"(%75, %arg60) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    "llvm.return"(%76) : (vector<[4]xf32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_arithi_masked", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg52: vector<[4]xi32>, %arg53: vector<[4]xi32>, %arg54: vector<[4]xi32>, %arg55: vector<[4]xi32>, %arg56: vector<[4]xi32>, %arg57: vector<[4]xi1>):
    %70 = "arm_sve.intr.add"(%arg57, %arg52, %arg53) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %71 = "arm_sve.intr.sub"(%arg57, %70, %arg53) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %72 = "arm_sve.intr.mul"(%arg57, %71, %arg55) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %73 = "arm_sve.intr.sdiv"(%arg57, %72, %arg56) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %74 = "arm_sve.intr.udiv"(%arg57, %73, %arg56) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "llvm.return"(%74) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xf32> (vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_arithf_masked", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg46: vector<[4]xf32>, %arg47: vector<[4]xf32>, %arg48: vector<[4]xf32>, %arg49: vector<[4]xf32>, %arg50: vector<[4]xf32>, %arg51: vector<[4]xi1>):
    %66 = "arm_sve.intr.fadd"(%arg51, %arg46, %arg47) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %67 = "arm_sve.intr.fsub"(%arg51, %66, %arg48) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %68 = "arm_sve.intr.fmul"(%arg51, %67, %arg49) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %69 = "arm_sve.intr.fdiv"(%arg51, %68, %arg50) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    "llvm.return"(%69) : (vector<[4]xf32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi1> (vector<[4]xf32>, vector<[4]xf32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_mask_genf", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg44: vector<[4]xf32>, %arg45: vector<[4]xf32>):
    %65 = "llvm.fcmp"(%arg44, %arg45) <{fastmathFlags = #llvm.fastmath<none>, predicate = 1 : i64}> : (vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xi1>
    "llvm.return"(%65) : (vector<[4]xi1>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi1> (vector<[4]xi32>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_mask_geni", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg42: vector<[4]xi32>, %arg43: vector<[4]xi32>):
    %64 = "llvm.icmp"(%arg42, %arg43) <{predicate = 9 : i64}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi1>
    "llvm.return"(%64) : (vector<[4]xi1>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[4]xi32>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_abs_diff", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg40: vector<[4]xi32>, %arg41: vector<[4]xi32>):
    %57 = "llvm.sub"(%arg40, %arg40) <{overflowFlags = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %58 = "llvm.icmp"(%arg40, %arg41) <{predicate = 5 : i64}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi1>
    %59 = "llvm.icmp"(%arg40, %arg41) <{predicate = 2 : i64}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi1>
    %60 = "arm_sve.intr.sub"(%58, %arg40, %arg41) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %61 = "arm_sve.intr.sub"(%59, %arg41, %arg40) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %62 = "arm_sve.intr.add"(%58, %57, %60) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %63 = "arm_sve.intr.add"(%59, %62, %61) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "llvm.return"(%63) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr, i64, i64, i64, ptr, ptr, i64, i64, i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "memcopy", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg29: !llvm.ptr, %arg30: !llvm.ptr, %arg31: i64, %arg32: i64, %arg33: i64, %arg34: !llvm.ptr, %arg35: !llvm.ptr, %arg36: i64, %arg37: i64, %arg38: i64, %arg39: i64):
    %33 = "llvm.mlir.undef"() : () -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %34 = "llvm.insertvalue"(%33, %arg29) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, !llvm.ptr) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %35 = "llvm.insertvalue"(%34, %arg30) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, !llvm.ptr) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %36 = "llvm.insertvalue"(%35, %arg31) <{position = array<i64: 2>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %37 = "llvm.insertvalue"(%36, %arg32) <{position = array<i64: 3, 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %38 = "llvm.insertvalue"(%37, %arg33) <{position = array<i64: 4, 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %39 = "llvm.mlir.undef"() : () -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %40 = "llvm.insertvalue"(%39, %arg34) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, !llvm.ptr) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %41 = "llvm.insertvalue"(%40, %arg35) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, !llvm.ptr) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %42 = "llvm.insertvalue"(%41, %arg36) <{position = array<i64: 2>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %43 = "llvm.insertvalue"(%42, %arg37) <{position = array<i64: 3, 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %44 = "llvm.insertvalue"(%43, %arg38) <{position = array<i64: 4, 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %45 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
    %46 = "llvm.mlir.constant"() <{value = 4 : index}> : () -> i64
    %47 = "llvm.intr.vscale"() : () -> i64
    %48 = "llvm.mul"(%47, %46) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
    "llvm.br"(%45)[^bb1] : (i64) -> ()
  ^bb1(%49: i64):  // 2 preds: ^bb0, ^bb2
    %50 = "llvm.icmp"(%49, %arg39) <{predicate = 2 : i64}> : (i64, i64) -> i1
    "llvm.cond_br"(%50)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb2:  // pred: ^bb1
    %51 = "llvm.extractvalue"(%38) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>) -> !llvm.ptr
    %52 = "llvm.getelementptr"(%51, %49) <{elem_type = f32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
    %53 = "llvm.load"(%52) <{ordering = 0 : i64}> : (!llvm.ptr) -> vector<[4]xf32>
    %54 = "llvm.extractvalue"(%44) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>) -> !llvm.ptr
    %55 = "llvm.getelementptr"(%54, %49) <{elem_type = f32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
    "llvm.store"(%53, %55) <{ordering = 0 : i64}> : (vector<[4]xf32>, !llvm.ptr) -> ()
    %56 = "llvm.add"(%49, %48) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
    "llvm.br"(%56)[^bb1] : (i64) -> ()
  ^bb3:  // pred: ^bb1
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 ()>, linkage = #llvm.linkage<external>, sym_name = "get_vector_scale", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %32 = "llvm.intr.vscale"() : () -> i64
    "llvm.return"(%32) : (i64) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_convert_from_svbool", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg28: vector<[16]xi1>):
    %28 = "arm_sve.intr.convert.from.svbool"(%arg28) : (vector<[16]xi1>) -> vector<[8]xi1>
    %29 = "arm_sve.intr.convert.from.svbool"(%arg28) : (vector<[16]xi1>) -> vector<[4]xi1>
    %30 = "arm_sve.intr.convert.from.svbool"(%arg28) : (vector<[16]xi1>) -> vector<[2]xi1>
    %31 = "arm_sve.intr.convert.from.svbool"(%arg28) : (vector<[16]xi1>) -> vector<[1]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[8]xi1>, vector<[4]xi1>, vector<[2]xi1>, vector<[1]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_convert_to_svbool", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg24: vector<[8]xi1>, %arg25: vector<[4]xi1>, %arg26: vector<[2]xi1>, %arg27: vector<[1]xi1>):
    %24 = "arm_sve.intr.convert.to.svbool"(%arg24) : (vector<[8]xi1>) -> vector<[16]xi1>
    %25 = "arm_sve.intr.convert.to.svbool"(%arg25) : (vector<[4]xi1>) -> vector<[16]xi1>
    %26 = "arm_sve.intr.convert.to.svbool"(%arg26) : (vector<[2]xi1>) -> vector<[16]xi1>
    %27 = "arm_sve.intr.convert.to.svbool"(%arg27) : (vector<[1]xi1>) -> vector<[16]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi8>, vector<[8]xi16>, vector<[4]xi32>, vector<[2]xi64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_zip_x2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg20: vector<[16]xi8>, %arg21: vector<[8]xi16>, %arg22: vector<[4]xi32>, %arg23: vector<[2]xi64>):
    %20 = "arm_sve.intr.zip.x2"(%arg20, %arg20) : (vector<[16]xi8>, vector<[16]xi8>) -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>)>
    %21 = "arm_sve.intr.zip.x2"(%arg21, %arg21) : (vector<[8]xi16>, vector<[8]xi16>) -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>)>
    %22 = "arm_sve.intr.zip.x2"(%arg22, %arg22) : (vector<[4]xi32>, vector<[4]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>)>
    %23 = "arm_sve.intr.zip.x2"(%arg23, %arg23) : (vector<[2]xi64>, vector<[2]xi64>) -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>)>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi8>, vector<[8]xi16>, vector<[4]xi32>, vector<[2]xi64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_zip_x4", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg16: vector<[16]xi8>, %arg17: vector<[8]xi16>, %arg18: vector<[4]xi32>, %arg19: vector<[2]xi64>):
    %16 = "arm_sve.intr.zip.x4"(%arg16, %arg16, %arg16, %arg16) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)>
    %17 = "arm_sve.intr.zip.x4"(%arg17, %arg17, %arg17, %arg17) : (vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>) -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)>
    %18 = "arm_sve.intr.zip.x4"(%arg18, %arg18, %arg18, %arg18) : (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>
    %19 = "arm_sve.intr.zip.x4"(%arg19, %arg19, %arg19, %arg19) : (vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>) -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_whilelt", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg14: i64, %arg15: i64):
    %12 = "arm_sve.intr.whilelt"(%arg14, %arg15) : (i64, i64) -> vector<[2]xi1>
    %13 = "arm_sve.intr.whilelt"(%arg14, %arg15) : (i64, i64) -> vector<[4]xi1>
    %14 = "arm_sve.intr.whilelt"(%arg14, %arg15) : (i64, i64) -> vector<[8]xi1>
    %15 = "arm_sve.intr.whilelt"(%arg14, %arg15) : (i64, i64) -> vector<[16]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi1>, vector<[2]xi1>, vector<[4]xi1>, vector<[8]xi1>, vector<[16]xi1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_psel", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg8: vector<[16]xi1>, %arg9: vector<[2]xi1>, %arg10: vector<[4]xi1>, %arg11: vector<[8]xi1>, %arg12: vector<[16]xi1>, %arg13: i32):
    %8 = "arm_sve.intr.psel"(%arg8, %arg9, %arg13) : (vector<[16]xi1>, vector<[2]xi1>, i32) -> vector<[16]xi1>
    %9 = "arm_sve.intr.psel"(%arg8, %arg10, %arg13) : (vector<[16]xi1>, vector<[4]xi1>, i32) -> vector<[16]xi1>
    %10 = "arm_sve.intr.psel"(%arg8, %arg11, %arg13) : (vector<[16]xi1>, vector<[8]xi1>, i32) -> vector<[16]xi1>
    %11 = "arm_sve.intr.psel"(%arg8, %arg12, %arg13) : (vector<[16]xi1>, vector<[16]xi1>, i32) -> vector<[16]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi8>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xi32>, vector<[4]xf32>, vector<[2]xi64>, vector<[2]xf64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_dupq_lane", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[8]xf16>, %arg3: vector<[8]xbf16>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xf32>, %arg6: vector<[2]xi64>, %arg7: vector<[2]xf64>):
    %0 = "arm_sve.intr.dupq_lane"(%arg0) <{lane = 0 : i64}> : (vector<[16]xi8>) -> vector<[16]xi8>
    %1 = "arm_sve.intr.dupq_lane"(%arg1) <{lane = 1 : i64}> : (vector<[8]xi16>) -> vector<[8]xi16>
    %2 = "arm_sve.intr.dupq_lane"(%arg2) <{lane = 2 : i64}> : (vector<[8]xf16>) -> vector<[8]xf16>
    %3 = "arm_sve.intr.dupq_lane"(%arg3) <{lane = 3 : i64}> : (vector<[8]xbf16>) -> vector<[8]xbf16>
    %4 = "arm_sve.intr.dupq_lane"(%arg4) <{lane = 4 : i64}> : (vector<[4]xi32>) -> vector<[4]xi32>
    %5 = "arm_sve.intr.dupq_lane"(%arg5) <{lane = 5 : i64}> : (vector<[4]xf32>) -> vector<[4]xf32>
    %6 = "arm_sve.intr.dupq_lane"(%arg6) <{lane = 5 : i64}> : (vector<[2]xi64>) -> vector<[2]xi64>
    %7 = "arm_sve.intr.dupq_lane"(%arg7) <{lane = 7 : i64}> : (vector<[2]xf64>) -> vector<[2]xf64>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept llvm_types_cover_19 {
            input: r#"llvm.func @_QQmain() {
  %0 = llvm.mlir.constant(0 : index) : i64
  %1 = llvm.mlir.constant(6 : index) : i64
  %2 = llvm.mlir.constant(1 : index) : i64
  %3 = llvm.mlir.constant(1 : i64) : i64
  %4 = llvm.alloca %3 x i32 : (i64) -> !llvm.ptr
  omp.taskgroup   {
    %5 = llvm.trunc %2 : i64 to i32
    llvm.br ^bb1(%5, %1 : i32, i64)
  ^bb1(%6: i32, %7: i64):  // 2 preds: ^bb0, ^bb2
    %8 = llvm.icmp "sgt" %7, %0 : i64
    llvm.cond_br %8, ^bb2, ^bb3
  ^bb2:  // pred: ^bb1
    llvm.store %6, %4 : i32, !llvm.ptr
    omp.task   {
      llvm.call @_QFPdo_work(%4) : (!llvm.ptr) -> ()
      omp.terminator
    }
    %9 = llvm.load %4 : !llvm.ptr -> i32
    %10 = llvm.add %9, %5  : i32
    %11 = llvm.sub %7, %2  : i64
    llvm.br ^bb1(%10, %11 : i32, i64)
  ^bb3:  // pred: ^bb1
    llvm.store %6, %4 : i32, !llvm.ptr
    omp.terminator
  }
  llvm.return
}
llvm.func @_QFPdo_work(%arg0: !llvm.ptr {fir.bindc_name = "i"}) {
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @_QQmain() {
    %0 = llvm.mlir.constant(0 : index) : i64
    %1 = llvm.mlir.constant(6 : index) : i64
    %2 = llvm.mlir.constant(1 : index) : i64
    %3 = llvm.mlir.constant(1 : i64) : i64
    %4 = llvm.alloca %3 x i32 : (i64) -> !llvm.ptr
    omp.taskgroup {
      %5 = llvm.trunc %2 : i64 to i32
      llvm.br ^bb1(%5, %1 : i32, i64)
    ^bb1(%6: i32, %7: i64):  // 2 preds: ^bb0, ^bb2
      %8 = llvm.icmp "sgt" %7, %0 : i64
      llvm.cond_br %8, ^bb2, ^bb3
    ^bb2:  // pred: ^bb1
      llvm.store %6, %4 : i32, !llvm.ptr
      omp.task {
        llvm.call @_QFPdo_work(%4) : (!llvm.ptr) -> ()
        omp.terminator
      }
      %9 = llvm.load %4 : !llvm.ptr -> i32
      %10 = llvm.add %9, %5 : i32
      %11 = llvm.sub %7, %2 : i64
      llvm.br ^bb1(%10, %11 : i32, i64)
    ^bb3:  // pred: ^bb1
      llvm.store %6, %4 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
  llvm.func @_QFPdo_work(%arg0: !llvm.ptr {fir.bindc_name = "i"}) {
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QQmain", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
    %1 = "llvm.mlir.constant"() <{value = 6 : index}> : () -> i64
    %2 = "llvm.mlir.constant"() <{value = 1 : index}> : () -> i64
    %3 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %4 = "llvm.alloca"(%3) <{elem_type = i32}> : (i64) -> !llvm.ptr
    "omp.taskgroup"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> ({
      %5 = "llvm.trunc"(%2) <{overflowFlags = 0 : i32}> : (i64) -> i32
      "llvm.br"(%5, %1)[^bb1] : (i32, i64) -> ()
    ^bb1(%6: i32, %7: i64):  // 2 preds: ^bb0, ^bb2
      %8 = "llvm.icmp"(%7, %0) <{predicate = 4 : i64}> : (i64, i64) -> i1
      "llvm.cond_br"(%8)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb2:  // pred: ^bb1
      "llvm.store"(%6, %4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.task"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        "llvm.call"(%4) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_QFPdo_work, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      %9 = "llvm.load"(%4) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %10 = "llvm.add"(%9, %5) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      %11 = "llvm.sub"(%7, %2) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      "llvm.br"(%10, %11)[^bb1] : (i32, i64) -> ()
    ^bb3:  // pred: ^bb1
      "llvm.store"(%6, %4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{fir.bindc_name = "i"}], function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QFPdo_work", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
