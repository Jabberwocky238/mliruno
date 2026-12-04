//! The lowerings of the transform extensions that lower into llvm (FuncToLLVM, ConvertToLLVM,
//! VectorToLLVM, GPUToNVVM, NVGPUToNVVM's TransformOps.cpp): the `LLVMTypeConverter` builder and
//! the conversion pattern descriptors `transform.apply_conversion_patterns` runs, kept in
//! mlirpass's `TransformLowerings`, which implements the ops' interfaces.
//!
//! The patterns name converter 0, the default converter of the enclosing op; the options the
//! converter was built with ride with it as its extension.

use mlirformat::transform::{ApplyToLLVMConversionPatternsOp, MemrefToLLVMTypeConverterOp};
use mlirformat::{Attribute, Op};

use crate::{Body, ConversionPatterns, DialectInterfaces, LlvmConverter, LlvmEnv, LlvmOptions, ToLlvmInterfaces, TransformLowerings, TypeConverter};

const LLVM: &str = "LLVMTypeConverter";

/// Keeps the lowerings of these ops in `i`, and the lowerings into llvm they run
pub fn implement(i: &mut crate::Interfaces<'_>) {
    i.extension_mut::<ToLlvmInterfaces>();
    let l = i.extension_mut::<TransformLowerings>();
    l.builder(mlirpass::op_key!(MemrefToLLVMTypeConverterOp), LLVM, memref_to_llvm_type_converter);
    l.descriptor(mlirpass::op_key!(ApplyToLLVMConversionPatternsOp), LLVM, dialect_to_llvm);
    #[cfg(feature = "dialect.func")]
    l.descriptor(mlirpass::op_key!(mlirformat::transform::ApplyFuncToLLVMConversionPatternsOp), LLVM, func_to_llvm);
    #[cfg(feature = "dialect.vector")]
    l.descriptor(mlirpass::op_key!(mlirformat::transform::ApplyVectorToLLVMConversionPatternsOp), LLVM, vector_to_llvm);
    #[cfg(all(feature = "dialect.gpu", feature = "dialect.nvvm"))]
    {
        l.descriptor(mlirpass::op_key!(mlirformat::transform::ApplyGPUToNVVMConversionPatternsOp), LLVM, gpu_to_nvvm);
        l.descriptor(mlirpass::op_key!(mlirformat::transform::ApplyGPUWwmaToNVVMConversionPatternsOp), LLVM, gpu_wmma_to_nvvm);
        l.descriptor(mlirpass::op_key!(mlirformat::transform::ApplyGPUSubgroupReduceToNVVMConversionPatternsOp), LLVM, gpu_subgroup_reduce_to_nvvm);
    }
    #[cfg(feature = "dialect.nvgpu")]
    l.descriptor(mlirpass::op_key!(mlirformat::transform::ApplyNVGPUToNVVMConversionPatternsOp), LLVM, nvgpu_to_nvvm);
}

/// A unit or boolean attribute, else `default`
fn flag(a: &Option<Attribute<'_>>, default: bool) -> bool {
    match a {
        Some(Attribute::Bool(b)) => *b,
        Some(Attribute::Unit) => true,
        _ => default,
    }
}

/// The options the converter was built with: those of an `LLVMTypeConverter`
fn options(tc: &TypeConverter<'_>) -> LlvmOptions {
    tc.extension::<LlvmOptions>().copied().unwrap_or_default()
}

/// `transform.apply_conversion_patterns.memref.memref_to_llvm_type_converter`
fn memref_to_llvm_type_converter<'a>(op: &(dyn Op<'a> + 'a), _: &Body<'a>) -> Option<TypeConverter<'a>> {
    let o = mlirformat::downcast_ref::<MemrefToLLVMTypeConverterOp<'a>>(op)?;
    let bits = o.index_bitwidth.as_ref().and_then(|a| a.int().ok()).unwrap_or(0) as u32;
    let llvm = LlvmOptions { index_bitwidth: if bits == 0 { 64 } else { bits }, bare_ptr: flag(&o.use_bare_ptr_call_conv, false), ..LlvmOptions::default() };
    let mut tc = LlvmConverter::build(llvm);
    tc.set_extension(llvm);
    Some(tc)
}

/// `transform.apply_conversion_patterns.dialect_to_llvm`: the dialect's `ConvertToLLVMPatternInterface`
fn dialect_to_llvm<'a>(op: &(dyn Op<'a> + 'a), b: &Body<'a>, tc: &mut TypeConverter<'a>, p: &mut ConversionPatterns<'a>) {
    let Some(o) = mlirformat::downcast_ref::<ApplyToLLVMConversionPatternsOp<'a>>(op) else { return };
    let Attribute::Str { lit, .. } = &o.dialect_name else { return };
    let Some(to_llvm) = b.ctx.interfaces.extension::<ToLlvmInterfaces>() else { return };
    to_llvm.populate(lit, p, 0, &LlvmEnv { llvm: options(tc), counter: &to_llvm.counter });
}

#[cfg(feature = "dialect.func")]
fn func_to_llvm<'a>(_: &(dyn Op<'a> + 'a), _: &Body<'a>, tc: &mut TypeConverter<'a>, p: &mut ConversionPatterns<'a>) {
    crate::FuncToLlvm::populate(p, 0, options(tc));
}

#[cfg(feature = "dialect.vector")]
fn vector_to_llvm<'a>(op: &(dyn Op<'a> + 'a), b: &Body<'a>, tc: &mut TypeConverter<'a>, p: &mut ConversionPatterns<'a>) {
    let Some(o) = mlirformat::downcast_ref::<mlirformat::transform::ApplyVectorToLLVMConversionPatternsOp<'a>>(op) else { return };
    let Some(to_llvm) = b.ctx.interfaces.extension::<ToLlvmInterfaces>() else { return };
    let vo = crate::VectorOptions {
        llvm: options(tc),
        reassociate_fp_reductions: flag(&o.reassociate_fp_reductions, false),
        force_32bit_indices: flag(&o.force_32bit_vector_indices, true),
        use_vector_alignment: flag(&o.use_vector_alignment, false),
        gep_inbounds_nuw: false,
        counter: &to_llvm.counter,
    };
    crate::VectorToLlvm::populate(p, 0, vo);
}

#[cfg(all(feature = "dialect.gpu", feature = "dialect.nvvm"))]
fn gpu_to_nvvm<'a>(_: &(dyn Op<'a> + 'a), _: &Body<'a>, tc: &mut TypeConverter<'a>, p: &mut ConversionPatterns<'a>) {
    let llvm = options(tc);
    crate::nvvm_types(tc, llvm);
    crate::nvvm_patterns(p, 0, options(tc));
}

#[cfg(all(feature = "dialect.gpu", feature = "dialect.nvvm"))]
fn gpu_wmma_to_nvvm<'a>(_: &(dyn Op<'a> + 'a), _: &Body<'a>, tc: &mut TypeConverter<'a>, p: &mut ConversionPatterns<'a>) {
    crate::convert_mma_types(tc);
    crate::WmmaToNvvm::populate(p, 0, options(tc));
}

#[cfg(all(feature = "dialect.gpu", feature = "dialect.nvvm"))]
fn gpu_subgroup_reduce_to_nvvm<'a>(_: &(dyn Op<'a> + 'a), _: &Body<'a>, _: &mut TypeConverter<'a>, p: &mut ConversionPatterns<'a>) {
    crate::GpuReduxToNvvm::populate(p, 0);
}

#[cfg(feature = "dialect.nvgpu")]
fn nvgpu_to_nvvm<'a>(_: &(dyn Op<'a> + 'a), b: &Body<'a>, tc: &mut TypeConverter<'a>, p: &mut ConversionPatterns<'a>) {
    // `populateGpuMemorySpaceAttributeConversions` with the NVVM spaces
    let llvm = LlvmOptions { gpu_spaces: Some(crate::NVVM_GPU_SPACES), ..options(tc) };
    tc.absorb(LlvmConverter::build(llvm));
    tc.set_extension(llvm);
    crate::NvgpuType::convert(tc, llvm, b.ctx.opt);
    crate::NvgpuToNvvm::populate(p, 0, llvm);
}

/// The interfaces of the crates below this one and what this crate adds to them
pub fn interfaces<'i>() -> crate::Interfaces<'i> {
    let mut i = crate::Interfaces::upstream();
    implement(&mut i);
    i
}
