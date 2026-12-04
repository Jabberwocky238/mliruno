//! The type converter builders and conversion pattern descriptors of the transform extensions
//! whose lowerings live in crates above this one (FuncToLLVM, ConvertToLLVM, VectorToLLVM,
//! GPUToNVVM, NVGPUToNVVM): this crate implements their interfaces, and runs what those crates
//! keep for each op in the [`TransformLowerings`] extension of the interfaces.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::any::TypeId;

use mlirformat::interfaces::transform_interfaces::{ConversionPatternDescriptorOpInterface, TypeConverterBuilderOpInterface};
use mlirformat::interfaces::Implementations;
use mlirformat::transform::{
    ApplyFuncToLLVMConversionPatternsOp, ApplyGPUSubgroupReduceToNVVMConversionPatternsOp, ApplyGPUToNVVMConversionPatternsOp, ApplyGPUWwmaToNVVMConversionPatternsOp, ApplyNVGPUToNVVMConversionPatternsOp,
    ApplyToLLVMConversionPatternsOp, ApplyVectorToLLVMConversionPatternsOp, MemrefToLLVMTypeConverterOp,
};
use mlirformat::{Error, Op, OpId};

use crate::{Body, BodyCx, ConversionPatterns, ConversionTarget, TypeConverter};

/// What a descriptor populates: its patterns, naming converter 0, and changes to that converter
pub type PopulateFn = for<'a> fn(&(dyn Op<'a> + 'a), &Body<'a>, &mut TypeConverter<'a>, &mut ConversionPatterns<'a>);
/// The converter a builder op makes
pub type BuildFn = for<'a> fn(&(dyn Op<'a> + 'a), &Body<'a>) -> Option<TypeConverter<'a>>;

struct Descriptor {
    op: TypeId,
    populate: PopulateFn,
    /// The kind of converter the patterns need (`getTypeConverterType` of the builder)
    converter: String,
}

struct Builder {
    op: TypeId,
    build: BuildFn,
    kind: String,
}

/// The lowerings crates above keep for the ops of this module
#[derive(Default)]
pub struct TransformLowerings {
    descriptors: Vec<Descriptor>,
    builders: Vec<Builder>,
}

impl TransformLowerings {
    /// What descriptor `op` populates, with a default converter of kind `converter`
    pub fn descriptor(&mut self, op: TypeId, converter: &str, populate: PopulateFn) -> &mut Self {
        self.descriptors.retain(|d| d.op != op);
        self.descriptors.push(Descriptor { op, populate, converter: String::from(converter) });
        self
    }

    /// The converter of kind `kind` builder `op` makes
    pub fn builder(&mut self, op: TypeId, kind: &str, build: BuildFn) -> &mut Self {
        self.builders.retain(|d| d.op != op);
        self.builders.push(Builder { op, build, kind: String::from(kind) });
        self
    }
}

fn lowerings<'a>(b: &Body<'a>) -> Option<&'a TransformLowerings> {
    b.ctx.interfaces.extension::<TransformLowerings>()
}

fn descriptor<'a>(b: &Body<'a>, op: OpId) -> Option<&'a Descriptor> {
    let key = b[op].op.type_key();
    lowerings(b)?.descriptors.iter().find(|d| d.op == key)
}

fn builder<'a>(b: &Body<'a>, op: OpId) -> Option<&'a Builder> {
    let key = b[op].op.type_key();
    lowerings(b)?.builders.iter().find(|d| d.op == key)
}

pub(super) fn implement(i: &mut Implementations) {
    mlirformat::implement!(i, BodyCx, MemrefToLLVMTypeConverterOp: TypeConverterBuilderOpInterface);
    mlirformat::implement!(i, BodyCx, ApplyToLLVMConversionPatternsOp: ConversionPatternDescriptorOpInterface);
    mlirformat::implement!(i, BodyCx, ApplyFuncToLLVMConversionPatternsOp: ConversionPatternDescriptorOpInterface);
    mlirformat::implement!(i, BodyCx, ApplyVectorToLLVMConversionPatternsOp: ConversionPatternDescriptorOpInterface);
    mlirformat::implement!(i, BodyCx, ApplyGPUToNVVMConversionPatternsOp: ConversionPatternDescriptorOpInterface);
    mlirformat::implement!(i, BodyCx, ApplyGPUWwmaToNVVMConversionPatternsOp: ConversionPatternDescriptorOpInterface);
    mlirformat::implement!(i, BodyCx, ApplyGPUSubgroupReduceToNVVMConversionPatternsOp: ConversionPatternDescriptorOpInterface);
    mlirformat::implement!(i, BodyCx, ApplyNVGPUToNVVMConversionPatternsOp: ConversionPatternDescriptorOpInterface);
}

/// `transform.apply_conversion_patterns.memref.memref_to_llvm_type_converter`
impl<'a> TypeConverterBuilderOpInterface<'a, BodyCx> for MemrefToLLVMTypeConverterOp<'a> {
    fn get_type_converter(&self, b: &Body<'a>, op: OpId) -> Option<Box<TypeConverter<'a>>> {
        builder(b, op).and_then(|d| (d.build)(self, b)).map(Box::new)
    }

    fn get_type_converter_type(&self, b: &Body<'a>, op: OpId) -> String {
        builder(b, op).map(|d| d.kind.clone()).unwrap_or_default()
    }

    fn populate_type_materializations(&self, _: &Body<'a>, _: OpId, _: &mut TypeConverter<'a>) {}
}

macro_rules! descriptors {
    ($($op:ident),+) => {$(
        impl<'a> ConversionPatternDescriptorOpInterface<'a, BodyCx> for $op<'a> {
            fn populate_patterns(&self, b: &Body<'a>, op: OpId, tc: &mut TypeConverter<'a>, patterns: &mut ConversionPatterns<'a>) {
                if let Some(d) = descriptor(b, op) {
                    (d.populate)(self, b, tc, patterns);
                }
            }

            fn populate_conversion_target_rules(&self, _: &Body<'a>, _: OpId, _: &TypeConverter<'a>, _: &mut ConversionTarget<'a>) {}

            fn get_type_converter(&self, _: &Body<'a>, _: OpId) -> Option<Box<TypeConverter<'a>>> {
                None
            }

            fn verify_type_converter(&self, b: &Body<'a>, op: OpId, builder: OpId) -> Result<(), Error> {
                let Some(d) = descriptor(b, op) else { return Err(Error(String::from("no lowering of this descriptor is registered"))) };
                let o = b[builder].op.clone_box();
                let kind = b.ctx.interfaces.implementations.cast::<super::ConverterIface>(&*o).map(|i| i.get_type_converter_type(b, builder));
                if kind.as_deref() == Some(&*d.converter) {
                    Ok(())
                } else {
                    Err(Error(alloc::format!("expected {}", d.converter)))
                }
            }
        }
    )+};
}

descriptors!(
    ApplyToLLVMConversionPatternsOp,
    ApplyFuncToLLVMConversionPatternsOp,
    ApplyVectorToLLVMConversionPatternsOp,
    ApplyGPUToNVVMConversionPatternsOp,
    ApplyGPUWwmaToNVVMConversionPatternsOp,
    ApplyGPUSubgroupReduceToNVVMConversionPatternsOp,
    ApplyNVGPUToNVVMConversionPatternsOp
);
