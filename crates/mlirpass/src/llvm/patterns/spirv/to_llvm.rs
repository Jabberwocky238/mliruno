//! SPIRVToLLVM.cpp: spirv ops as llvm dialect ops, spirv types as llvm types
//! (`populateSPIRVToLLVMTypeConversion`), and `encodeBindAttribute`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::any::TypeId;

use mlirbytecode::EnumSpec;
use mlirformat::llvm_types::LlvmType;
use mlirformat::spirv_types::SpirvType;
use mlirformat::{builtin, llvm, spirv, ApFloat, ApInt, Attribute, Const, Scalar, ShapedKind, Type};

use crate::patterns;
use crate::prelude::*;
use crate::{map_to_llvm, ConversionRewriter, LlvmAttrs, LlvmOptions, MapFlags, OpId, TypeConverter, ValueId};

/// What the spirv lowerings need: the llvm options of function signatures, and whether the client
/// API is OpenCL (the one whose storage classes have address spaces)
#[derive(Clone, Copy)]
pub struct SpirvToLlvmOptions {
    pub llvm: LlvmOptions,
    pub opencl: bool,
}

/// `INT32_MIN`, a GEP index given as an operand
const DYNAMIC_INDEX: i64 = i32::MIN as i64;

fn is_vector(t: &Type<'_>) -> bool {
    matches!(t, Type::Shaped(s) if s.kind == ShapedKind::Vector)
}

/// `getBitWidth`, `getLLVMTypeBitWidth`: the width of a scalar or of a vector's elements
fn width(t: &Type<'_>) -> u32 {
    t.element_type().bit_width().unwrap_or(0)
}

/// A string attribute's text
fn string(a: &Attribute<'_>) -> Option<String> {
    match a {
        Attribute::Str { lit, .. } => Some(String::from(&**lit)),
        _ => None,
    }
}

/// The text inside an enum attribute's `<...>`
fn case(a: &Attribute<'_>) -> Option<String> {
    let s = format!("{a}");
    let (_, rest) = s.split_once('<')?;
    Some(String::from(rest.strip_suffix('>')?.trim()))
}

/// The value of the case(s) an enum attribute of the SPIR-V class `class` names
fn enum_value(class: &str, a: &Attribute<'_>) -> Option<i64> {
    Some(i64::from(EnumSpec::of(class)?.value(&case(a)?)?))
}

/// `storageClassToAddressSpace`
fn address_space(opencl: bool, storage: &str) -> u32 {
    if !opencl {
        return 0;
    }
    match storage {
        "Function" => 0,
        "Input" | "CrossWorkgroup" => 1,
        "UniformConstant" => 2,
        "Workgroup" => 3,
        "Generic" => 4,
        "DeviceOnlyINTEL" => 5,
        "HostOnlyINTEL" => 6,
        _ => 0,
    }
}

/// `SPIRVType::getSizeInBytes`
fn size_in_bytes(t: &Type<'_>) -> Option<i64> {
    match t {
        Type::Integer { .. } | Type::Float(_) => {
            let w = t.bit_width()?;
            (w != 1).then_some(i64::from(w) / 8)
        }
        Type::Shaped(s) if s.kind == ShapedKind::Vector => Some(size_in_bytes(&s.elem)? * t.element_count()? as i64),
        _ => match SpirvType::try_from(t).ok()? {
            SpirvType::Array { len, elem, stride } => Some((size_in_bytes(&elem)? + i64::from(stride)) * i64::from(len)),
            _ => None,
        },
    }
}

/// `populateSPIRVToLLVMTypeConversion`: arrays, pointers, runtime arrays and structs
pub fn spirv_types(tc: &mut TypeConverter<'_>, opencl: bool) {
    tc.conversion_with(move |convert, t| {
        let s = SpirvType::try_from(t).ok()?;
        fn one(t: Option<Type<'_>>) -> Option<Option<Vec<Type<'_>>>> {
            Some(t.map(|t| vec![t]))
        }
        match s {
            SpirvType::Array { len, elem, stride } => {
                if stride != 0 && size_in_bytes(&elem) != Some(i64::from(stride)) {
                    return Some(None);
                }
                one(convert(&elem).map(|e| LlvmType::array(u64::from(len), e)))
            }
            SpirvType::Ptr { storage, .. } => one(Some(LlvmType::Ptr(address_space(opencl, &storage)).into())),
            SpirvType::RuntimeArray { elem, stride } => {
                if stride != 0 {
                    return Some(None);
                }
                one(convert(&elem).map(|e| LlvmType::array(0, e)))
            }
            SpirvType::Struct { members: Some(members), .. } => {
                if members.iter().any(|m| !m.decorations.is_empty()) {
                    return Some(None);
                }
                let offset = members.iter().any(|m| m.offset.is_some());
                if offset && mlirpass::VulkanLayout::decorate(t).is_none_or(|(d, ..)| d != *t) {
                    return Some(None);
                }
                let body: Option<Vec<Type<'_>>> = members.iter().map(|m| convert(&m.ty)).collect();
                one(body.map(|body| LlvmType::Struct { name: None, packed: !offset, body: Some(body), opaque: false }.into()))
            }
            _ => None,
        }
    });
}

/// `encodeBindAttribute`: the globals of each `spirv.module` with a descriptor set and a binding
/// get them in their names
pub fn encode_bind_attribute(b: &mut crate::Body<'_>, module: OpId) {
    let Some(region) = b[module].regions().first().copied() else { return };
    let Some(&blk) = b[region].blocks.first() else { return };
    for spv in b.block_ops(blk) {
        let Some(m) = b[spv].typed::<spirv::ModuleOp>() else { continue };
        let prefix = m.sym_name.as_ref().and_then(string);
        let mut globals = Vec::new();
        b.walk_post(spv, &mut |o| globals.push(o));
        for g in globals {
            let Some(v) = b[g].typed::<spirv::GlobalVariableOp>() else { continue };
            let (Some(set), Some(binding)) = (v.descriptor_set.as_ref().and_then(|a| a.int().ok()), v.binding.as_ref().and_then(|a| a.int().ok())) else { continue };
            let Some(sym) = string(&v.sym_name) else { continue };
            let base = match &prefix {
                Some(p) => format!("{p}_{sym}"),
                None => sym.clone(),
            };
            let name = format!("{base}_descriptor_set{set}_binding{binding}");
            b.rename_symbol(spv, &sym, &name);
            b.update::<spirv::GlobalVariableOp>(g, |v| {
                v.descriptor_set = None;
                v.binding = None;
            });
        }
    }
}

/// `getTypeMangling` (never signed: the patterns pass `false`)
fn mangling(t: &Type<'_>) -> Option<&'static str> {
    Some(match t {
        Type::Float(mlirformat::FloatKind::F16) => "Dh",
        Type::Float(mlirformat::FloatKind::F32) => "f",
        Type::Float(mlirformat::FloatKind::F64) => "d",
        Type::Integer { width: 1, .. } => "b",
        Type::Integer { width: 8, .. } => "c",
        Type::Integer { width: 16, .. } => "t",
        Type::Integer { width: 32, .. } => "j",
        Type::Integer { width: 64, .. } => "m",
        _ => return None,
    })
}

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

/// Builders the patterns share
trait SpirvLlvm<'a> {
    fn llvm(&mut self, to: crate::LlvmTarget<'a>, operands: &[ValueId], ty: &Type<'a>) -> ValueId;
    fn int_const(&mut self, src: &Type<'a>, dst: &Type<'a>, v: i128) -> ValueId;
    fn fp_const(&mut self, src: &Type<'a>, dst: &Type<'a>, v: f64) -> Option<ValueId>;
    fn trunc_or_ext(&mut self, v: ValueId, ty: &Type<'a>) -> ValueId;
    fn count_or_offset(&mut self, v: ValueId, src: &Type<'a>, dst: &Type<'a>) -> Option<ValueId>;
    fn spirv_fn(&mut self, module: OpId, name: &str, params: Vec<Type<'a>>, ret: Type<'a>) -> OpId;
    fn builtin_call(&mut self, name: &str, args: &[ValueId], results: Vec<Type<'a>>) -> Option<ValueId>;
}

impl<'a> SpirvLlvm<'a> for Cr<'_, 'a, '_> {
    fn llvm(&mut self, to: crate::LlvmTarget<'a>, operands: &[ValueId], ty: &Type<'a>) -> ValueId {
        self.llvm_op(to, operands, ty.clone(), &LlvmAttrs::default())
    }

    /// `createIntegerConstant`: `v` of `src`'s element type, splat over `src` if a vector
    fn int_const(&mut self, src: &Type<'a>, dst: &Type<'a>, v: i128) -> ValueId {
        let el = src.element_type().clone();
        let value = if is_vector(src) { Const::splat(Scalar::Int(ApInt::new(width(src), v)), src.clone()).into() } else { Attribute::integer(v, el) };
        self.llvm_constant(value, dst.clone())
    }

    /// `createFPConstant`
    fn fp_const(&mut self, src: &Type<'a>, dst: &Type<'a>, v: f64) -> Option<ValueId> {
        let Type::Float(k) = *src.element_type() else { return None };
        let s = Scalar::Float(ApFloat::from_f64(k, v)?);
        let value: Attribute<'a> = if is_vector(src) { Const::splat(s, src.clone()).into() } else { Const::scalar(s, src.clone()).into() };
        Some(self.llvm_constant(value, dst.clone()))
    }

    /// `optionallyTruncateOrExtend`
    fn trunc_or_ext(&mut self, v: ValueId, ty: &Type<'a>) -> ValueId {
        let (target, have) = (width(ty), width(&self.ty(v)));
        if have < target {
            return self.emit(llvm::ZExtOp { arg: v, arg_ty: self.ty(v), res: ty.clone(), ..Default::default() });
        }
        if have > target {
            return self.emit(llvm::TruncOp { arg: v, arg_ty: self.ty(v), res: ty.clone(), ..Default::default() });
        }
        v
    }

    /// `processCountOrOffset`: `v` broadcast to `src`'s shape when a vector, then made `dst`'s width
    fn count_or_offset(&mut self, v: ValueId, src: &Type<'a>, dst: &Type<'a>) -> Option<ValueId> {
        let mut out = v;
        if is_vector(src) {
            let n = src.element_count()? as i64;
            let vt = self.converted(&Type::vector(&[n], &[false], self.ty(v)))?;
            let i32t = self.converted(&Type::int(32))?;
            out = self.poison(vt.clone());
            for i in 0..n {
                let index = self.llvm_constant(Attribute::integer(i.into(), Type::int(32)), i32t.clone());
                out = self.emit(llvm::InsertElementOp { vector: out, value: v, position: index, value_ty: self.ty(v), position_ty: i32t.clone(), res: vt.clone(), ..Default::default() });
            }
        }
        Some(self.trunc_or_ext(out, dst))
    }

    /// `lookupOrCreateSPIRVFn`
    fn spirv_fn(&mut self, module: OpId, name: &str, params: Vec<Type<'a>>, ret: Type<'a>) -> OpId {
        if let Some(f) = self.rw.body.find_symbol(module, name)
            && self.rw.body[f].is::<llvm::LLVMFuncOp>()
        {
            return f;
        }
        let fty: Type<'a> = LlvmType::Func { ret: ret.into(), params, vararg: false }.into();
        let saved = self.rw.ip;
        let block = self.rw.body.top_block(module);
        self.rw.set_start(block);
        let loc = self.rw.body[module].loc().clone();
        let body = self.rw.new_region();
        let f = llvm::LLVMFuncOp { c_conv: Some(Attribute::dialect_with("llvm.cconv", "spir_funccc")), convergent: true, no_unwind: true, will_return: true, loc, ..crate::func_op(name, fty, body) };
        let f = self.rw.emit(f);
        self.rw.ip = saved;
        f
    }

    /// `createSPIRVBuiltinCall` of a function `spirv_fn` made: its result, if any
    fn builtin_call(&mut self, name: &str, args: &[ValueId], results: Vec<Type<'a>>) -> Option<ValueId> {
        let call = llvm::CallOp { c_conv: Some(Attribute::dialect_with("llvm.cconv", "spir_funccc")), convergent: true, no_unwind: true, will_return: true, ..crate::call_op(name, args.to_vec(), self.rw.body.types(args), results) };
        let c = self.rw.emit(call);
        self.rw.body[c].results.first().copied()
    }
}

pub struct SpirvToLlvm;

#[patterns(converter)]
#[map(mlirformat::spirv::IAddOp => mlirformat::llvm::AddOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::IMulOp => mlirformat::llvm::MulOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::ISubOp => mlirformat::llvm::SubOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::FAddOp => mlirformat::llvm::FAddOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::FDivOp => mlirformat::llvm::FDivOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::FMulOp => mlirformat::llvm::FMulOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::FNegateOp => mlirformat::llvm::FNegOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::FRemOp => mlirformat::llvm::FRemOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::FSubOp => mlirformat::llvm::FSubOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::SDivOp => mlirformat::llvm::SDivOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::SRemOp => mlirformat::llvm::SRemOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::UDivOp => mlirformat::llvm::UDivOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::UModOp => mlirformat::llvm::URemOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::BitCountOp => mlirformat::llvm::CtPopOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::BitwiseAndOp => mlirformat::llvm::AndOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::BitwiseOrOp => mlirformat::llvm::OrOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::BitwiseXorOp => mlirformat::llvm::XOrOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::ConvertFToSOp => mlirformat::llvm::FPToSIOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::ConvertFToUOp => mlirformat::llvm::FPToUIOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::ConvertSToFOp => mlirformat::llvm::SIToFPOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::ConvertUToFOp => mlirformat::llvm::UIToFPOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::ConvertPtrToUOp => mlirformat::llvm::PtrToIntOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::ConvertUToPtrOp => mlirformat::llvm::IntToPtrOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::PtrCastToGenericOp => mlirformat::llvm::AddrSpaceCastOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GenericCastToPtrOp => mlirformat::llvm::AddrSpaceCastOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GenericCastToPtrExplicitOp => mlirformat::llvm::AddrSpaceCastOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLCeilOp => mlirformat::llvm::FCeilOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLCosOp => mlirformat::llvm::CosOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLExpOp => mlirformat::llvm::ExpOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLExp2Op => mlirformat::llvm::Exp2Op, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLFAbsOp => mlirformat::llvm::FAbsOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLFloorOp => mlirformat::llvm::FFloorOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLFmaOp => mlirformat::llvm::FMAOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLFMaxOp => mlirformat::llvm::MaxNumOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLFMinOp => mlirformat::llvm::MinNumOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLNMaxOp => mlirformat::llvm::MaxNumOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLNMinOp => mlirformat::llvm::MinNumOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLLogOp => mlirformat::llvm::LogOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLLog2Op => mlirformat::llvm::Log2Op, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLPowOp => mlirformat::llvm::PowOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLRoundOp => mlirformat::llvm::RoundOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLRoundEvenOp => mlirformat::llvm::RoundEvenOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLSinOp => mlirformat::llvm::SinOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLSinhOp => mlirformat::llvm::SinhOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLCoshOp => mlirformat::llvm::CoshOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLSMaxOp => mlirformat::llvm::SMaxOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLSMinOp => mlirformat::llvm::SMinOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLSqrtOp => mlirformat::llvm::SqrtOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLUMaxOp => mlirformat::llvm::UMaxOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLUMinOp => mlirformat::llvm::UMinOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLTruncOp => mlirformat::llvm::FTruncOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLAsinOp => mlirformat::llvm::ASinOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLAcosOp => mlirformat::llvm::ACosOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLAtanOp => mlirformat::llvm::ATanOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLTanOp => mlirformat::llvm::TanOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::GLTanhOp => mlirformat::llvm::TanhOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLCeilOp => mlirformat::llvm::FCeilOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLCosOp => mlirformat::llvm::CosOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLExpOp => mlirformat::llvm::ExpOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLExp2Op => mlirformat::llvm::Exp2Op, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLFAbsOp => mlirformat::llvm::FAbsOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLFloorOp => mlirformat::llvm::FFloorOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLFmaOp => mlirformat::llvm::FMAOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLFMaxOp => mlirformat::llvm::MaxNumOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLFMinOp => mlirformat::llvm::MinNumOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLLogOp => mlirformat::llvm::LogOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLLog2Op => mlirformat::llvm::Log2Op, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLLog10Op => mlirformat::llvm::Log10Op, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLPowOp => mlirformat::llvm::PowOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLRoundOp => mlirformat::llvm::RoundOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLSinOp => mlirformat::llvm::SinOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLSinhOp => mlirformat::llvm::SinhOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLCoshOp => mlirformat::llvm::CoshOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLTanOp => mlirformat::llvm::TanOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLTanhOp => mlirformat::llvm::TanhOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLAsinOp => mlirformat::llvm::ASinOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLAcosOp => mlirformat::llvm::ACosOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLAtanOp => mlirformat::llvm::ATanOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLAtan2Op => mlirformat::llvm::ATan2Op, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLSqrtOp => mlirformat::llvm::SqrtOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLTruncOp => mlirformat::llvm::FTruncOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLCopysignOp => mlirformat::llvm::CopySignOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLFmodOp => mlirformat::llvm::FRemOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLSMaxOp => mlirformat::llvm::SMaxOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLSMinOp => mlirformat::llvm::SMinOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLUMaxOp => mlirformat::llvm::UMaxOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::CLUMinOp => mlirformat::llvm::UMinOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::LogicalAndOp => mlirformat::llvm::AndOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::LogicalOrOp => mlirformat::llvm::OrOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::spirv::SelectOp => mlirformat::llvm::SelectOp, via = map_to_llvm(MapFlags::SCALAR))]
impl SpirvToLlvm {
    fn ops(operands: &[Vec<ValueId>]) -> Option<Vec<ValueId>> {
        ConversionRewriter::one_to_one(operands)
    }

    fn result<'a>(cr: &Cr<'_, 'a, '_>, op: OpId) -> Type<'a> {
        cr.rw.body[cr.rw.body[op].results[0]].ty.clone()
    }

    /// The result type of `op` converted, and its operands, for the ops one llvm op of one operand
    /// replaces
    fn unary<'a>(cr: &Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>]) -> Option<(ValueId, Type<'a>)> {
        let ops = Self::ops(operands)?;
        let dst = cr.converted(&Self::result(cr, op))?;
        Some((*ops.first()?, dst))
    }

    #[convert(spirv::UndefOp)]
    fn undef<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], u: spirv::UndefOp<'a>) -> bool {
        let Some(dst) = cr.converted(&u.result) else { return false };
        cr.replace_by(op, llvm::UndefOp { res: dst, ..Default::default() });
        true
    }

    #[convert(spirv::CLExp10Op)]
    fn exp10<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: spirv::CLExp10Op<'a>) -> bool {
        let Some((x, res)) = Self::unary(cr, op, operands) else { return false };
        cr.replace_by(op, llvm::Exp10Op { in_: x, res, ..Default::default() });
        true
    }

    #[convert(spirv::BitReverseOp)]
    fn bit_reverse<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: spirv::BitReverseOp<'a>) -> bool {
        let Some((x, res)) = Self::unary(cr, op, operands) else { return false };
        cr.replace_by(op, llvm::BitReverseOp { in_: x, res, ..Default::default() });
        true
    }

    #[convert(spirv::CLRintOp)]
    fn rint<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: spirv::CLRintOp<'a>) -> bool {
        let Some((x, res)) = Self::unary(cr, op, operands) else { return false };
        cr.replace_by(op, llvm::RintOp { in_: x, res, ..Default::default() });
        true
    }

    #[convert(spirv::AccessChainOp)]
    fn access_chain<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], a: spirv::AccessChainOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let Some(dst) = cr.converted(&a.component_ptr) else { return false };
        let Some(index_ty) = a.indices_ty.first().cloned() else { return false };
        let Some(llvm_index) = cr.converted(&index_ty) else { return false };
        let Ok(SpirvType::Ptr { pointee, .. }) = SpirvType::try_from(&a.base_ptr_ty) else { return false };
        let Some(elem) = cr.converted(&pointee) else { return false };
        let zero = cr.llvm_constant(Attribute::integer(0, index_ty), llvm_index);
        let mut indices = vec![zero];
        indices.extend_from_slice(&ops[1..]);
        let (raw, dynamic) = Self::destructure(cr, &elem, &indices);
        let gep = llvm::GEPOp { base: ops[0], raw_constant_indices: Attribute::dense_i32(&raw), elem_type: Attribute::Type(elem), base_ty: cr.ty(ops[0]), dynamic_indices_ty: cr.rw.body.types(&dynamic), dynamic_indices: dynamic, res: dst, ..Default::default() };
        cr.replace_by(op, gep);
        true
    }

    /// `destructureIndices`: the indices into structs that constants give made constant
    fn destructure<'a>(cr: &Cr<'_, 'a, '_>, elem: &Type<'a>, indices: &[ValueId]) -> (Vec<i64>, Vec<ValueId>) {
        let (mut raw, mut dynamic) = (Vec::new(), Vec::new());
        let mut cur = Some(elem.clone());
        for &v in indices {
            let into_struct = !raw.is_empty() && matches!(cur.as_ref().map(LlvmType::try_from), Some(Ok(LlvmType::Struct { .. })));
            let constant = cr.rw.body.def_op(v).and_then(|d| cr.rw.body[d].typed::<llvm::ConstantOp>()).and_then(|c| c.value.int().ok()).and_then(|c| i32::try_from(c).ok());
            match constant.filter(|_| into_struct) {
                Some(c) => raw.push(i64::from(c)),
                None => {
                    raw.push(DYNAMIC_INDEX);
                    dynamic.push(v);
                }
            }
            if raw.len() == 1 {
                continue;
            }
            cur = match cur.as_ref().map(LlvmType::try_from) {
                Some(Ok(LlvmType::Array(_, e))) => Some(*e),
                Some(Ok(LlvmType::Struct { body: Some(body), .. })) => usize::try_from(*raw.last().expect("an index")).ok().and_then(|i| body.get(i).cloned()),
                _ => match &cur {
                    Some(Type::Shaped(sh)) if sh.kind == ShapedKind::Vector => Some((*sh.elem).clone()),
                    _ => None,
                },
            };
        }
        (raw, dynamic)
    }

    #[convert(spirv::AddressOfOp)]
    fn address_of<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], a: spirv::AddressOfOp<'a>) -> bool {
        let Some(dst) = cr.converted(&a.pointer) else { return false };
        cr.replace_by(op, llvm::AddressOfOp { global_name: a.variable, res: dst, ..Default::default() });
        true
    }

    #[convert(spirv::BitFieldInsertOp)]
    fn bit_field_insert<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], b: spirv::BitFieldInsertOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let src = b.result.clone();
        let Some(dst) = cr.converted(&src) else { return false };
        let Some(offset) = cr.count_or_offset(ops[2], &src, &dst) else { return false };
        let Some(count) = cr.count_or_offset(ops[3], &src, &dst) else { return false };
        let minus_one = cr.int_const(&src, &dst, -1);
        let by_count = cr.llvm(crate::map_target!(llvm::ShlOp), &[minus_one, count], &dst);
        let negated = cr.llvm(crate::map_target!(llvm::XOrOp), &[by_count, minus_one], &dst);
        let by_offset = cr.llvm(crate::map_target!(llvm::ShlOp), &[negated, offset], &dst);
        let mask = cr.llvm(crate::map_target!(llvm::XOrOp), &[by_offset, minus_one], &dst);
        let base_and_mask = cr.llvm(crate::map_target!(llvm::AndOp), &[ops[0], mask], &dst);
        let insert = cr.llvm(crate::map_target!(llvm::ShlOp), &[ops[1], offset], &dst);
        let r = cr.llvm(crate::map_target!(llvm::OrOp), &[base_and_mask, insert], &dst);
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(spirv::BitFieldSExtractOp)]
    fn bit_field_s_extract<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], b: spirv::BitFieldSExtractOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let src = b.result.clone();
        let Some(dst) = cr.converted(&src) else { return false };
        let Some(offset) = cr.count_or_offset(ops[1], &src, &dst) else { return false };
        let Some(count) = cr.count_or_offset(ops[2], &src, &dst) else { return false };
        let size = cr.int_const(&src, &dst, width(&src).into());
        let count_plus_offset = cr.llvm(crate::map_target!(llvm::AddOp), &[count, offset], &dst);
        let left = cr.llvm(crate::map_target!(llvm::SubOp), &[size, count_plus_offset], &dst);
        let shifted = cr.llvm(crate::map_target!(llvm::ShlOp), &[ops[0], left], &dst);
        let right = cr.llvm(crate::map_target!(llvm::AddOp), &[offset, left], &dst);
        let r = cr.llvm(crate::map_target!(llvm::AShrOp), &[shifted, right], &dst);
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(spirv::BitFieldUExtractOp)]
    fn bit_field_u_extract<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], b: spirv::BitFieldUExtractOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let src = b.result.clone();
        let Some(dst) = cr.converted(&src) else { return false };
        let Some(offset) = cr.count_or_offset(ops[1], &src, &dst) else { return false };
        let Some(count) = cr.count_or_offset(ops[2], &src, &dst) else { return false };
        let minus_one = cr.int_const(&src, &dst, -1);
        let by_count = cr.llvm(crate::map_target!(llvm::ShlOp), &[minus_one, count], &dst);
        let mask = cr.llvm(crate::map_target!(llvm::XOrOp), &[by_count, minus_one], &dst);
        let shifted = cr.llvm(crate::map_target!(llvm::LShrOp), &[ops[0], offset], &dst);
        let r = cr.llvm(crate::map_target!(llvm::AndOp), &[shifted, mask], &dst);
        cr.replace_values(op, &[r]);
        true
    }

    /// `ConstantScalarAndVectorPattern`
    #[convert(spirv::ConstantOp)]
    fn constant<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], c: spirv::ConstantOp<'a>) -> bool {
        let src = c.constant.clone();
        if !is_vector(&src) && !matches!(src, Type::Integer { .. } | Type::Float(_)) {
            return false;
        }
        let Some(dst) = cr.converted(&src) else { return false };
        let value = match src.element_type() {
            Type::Integer { signedness, width } if *signedness != mlirformat::Signedness::Signless => {
                let signless = Type::int(*width);
                let Ok(k) = Const::try_from(&c.value) else { return false };
                let ty = if is_vector(&src) { Type::vector(&src.dims().unwrap_or_default(), &[false], signless) } else { signless };
                Const { ty, ..k }.into()
            }
            _ => c.value,
        };
        cr.replace_by(op, llvm::ConstantOp { value, res: dst, ..Default::default() });
        true
    }

    #[convert(spirv::BranchOp)]
    fn branch<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: spirv::BranchOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let dest = cr.rw.body[op].successors()[0];
        let br = llvm::BrOp { dest_operands_ty: cr.rw.body.types(&ops), dest_operands: ops, dest, ..Default::default() };
        cr.replace_by(op, br);
        true
    }

    #[convert(spirv::BranchConditionalOp)]
    fn branch_conditional<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], c: spirv::BranchConditionalOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let (nt, nf) = (c.true_target_operands.len(), c.false_target_operands.len());
        let (t, f) = (ops[1..1 + nt].to_vec(), ops[1 + nt..1 + nt + nf].to_vec());
        let weights = c.branch_weights.as_ref().and_then(|w| w.int_values()).map(|w| Attribute::dense_i32(&w));
        let succ = cr.rw.body[op].successors().to_vec();
        let br = llvm::CondBrOp {
            condition: ops[0],
            true_dest_operands_ty: cr.rw.body.types(&t),
            false_dest_operands_ty: cr.rw.body.types(&f),
            true_dest_operands: t,
            false_dest_operands: f,
            branch_weights: weights,
            true_dest: succ[0],
            false_dest: succ[1],
            condition_ty: Type::int(1),
            ..Default::default()
        };
        cr.replace_by(op, br);
        true
    }

    #[convert(spirv::CompositeExtractOp)]
    fn composite_extract<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], c: spirv::CompositeExtractOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let Some(dst) = cr.converted(&c.component) else { return false };
        let Some(indices) = c.indices.int_values() else { return false };
        if is_vector(&c.composite_ty) {
            let index = cr.i32_const(indices[0]);
            let e = cr.emit(llvm::ExtractElementOp { vector: ops[0], position: index, vector_ty: cr.ty(ops[0]), position_ty: Type::int(32), res: dst, ..Default::default() });
            cr.replace_values(op, &[e]);
            return true;
        }
        let e = cr.extract(ops[0], &indices);
        cr.replace_values(op, &[e]);
        true
    }

    #[convert(spirv::CompositeInsertOp)]
    fn composite_insert<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], c: spirv::CompositeInsertOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let Some(dst) = cr.converted(&c.result) else { return false };
        let Some(indices) = c.indices.int_values() else { return false };
        let (object, composite) = (ops[0], ops[1]);
        if is_vector(&c.composite_ty) {
            let index = cr.i32_const(indices[0]);
            let e = cr.emit(llvm::InsertElementOp { vector: composite, value: object, position: index, value_ty: cr.ty(object), position_ty: Type::int(32), res: dst, ..Default::default() });
            cr.replace_values(op, &[e]);
            return true;
        }
        let e = cr.insert_value(composite, object, &indices);
        cr.replace_values(op, &[e]);
        true
    }

    /// `ExecutionModePattern`: a global struct of the mode and its values
    #[convert(spirv::ExecutionModeOp)]
    fn execution_mode<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], e: spirv::ExecutionModeOp<'a>) -> bool {
        let Some(module) = Self::parent_module(cr, op) else { return false };
        let Some(mode) = enum_value("ExecutionMode", &e.execution_mode) else { return false };
        let module_name = cr.rw.body[module].typed::<builtin::ModuleOp>().and_then(|m| m.sym_name.clone()).map(|n| format!("_{n}")).unwrap_or_default();
        let Some(func) = Self::symbol_name(&e.fn_) else { return false };
        let name = format!("__spv_{module_name}_{func}_execution_mode_info_{mode}");
        let values = match &e.values {
            Attribute::Array(v) => v.clone(),
            _ => Vec::new(),
        };
        let i32t = Type::int(32);
        let mut fields = vec![i32t.clone()];
        if !values.is_empty() {
            fields.push(LlvmType::array(values.len() as u64, i32t.clone()));
        }
        let st = LlvmType::literal(fields);
        let saved = cr.rw.ip;
        let block = cr.rw.body.top_block(module);
        cr.rw.set_start(block);
        let init = cr.rw.new_region();
        let g = cr.rw.emit(llvm::GlobalOp {
            global_type: Attribute::Type(st.clone()),
            constant: true,
            sym_name: Attribute::str(&name),
            linkage: Attribute::dialect("llvm.linkage", "<external>"),
            addr_space: Some(Attribute::i32(0)),
            initializer: init,
            ..Default::default()
        });
        let region = cr.rw.body[g].regions()[0];
        let blk = cr.rw.create_block(region, &[]);
        cr.rw.set_start(blk);
        let mut s = cr.poison(st.clone());
        let m = cr.llvm_constant(Attribute::integer(mode.into(), i32t.clone()), i32t.clone());
        s = cr.insert_value(s, m, &[0]);
        for (i, v) in values.into_iter().enumerate() {
            let entry = cr.llvm_constant(v, i32t.clone());
            s = cr.insert_value(s, entry, &[1, i as i64]);
        }
        cr.rw.emit(llvm::ReturnOp { arg: vec![s], arg_ty: vec![st], ..Default::default() });
        cr.rw.ip = saved;
        cr.erase(op);
        true
    }

    fn symbol_name(a: &Attribute<'_>) -> Option<String> {
        match a {
            Attribute::SymbolRef(parts) => parts.first().map(|p| String::from(&**p)),
            a => string(a),
        }
    }

    /// `getParentOfType<ModuleOp>`
    fn parent_module(cr: &Cr<'_, '_, '_>, op: OpId) -> Option<OpId> {
        let mut at = cr.rw.body.parent_op(op);
        while let Some(o) = at {
            if cr.rw.body[o].is::<builtin::ModuleOp>() {
                return Some(o);
            }
            at = cr.rw.body.parent_op(o);
        }
        None
    }

    /// `IndirectCastPattern`: an extension or a truncation as the widths go
    fn indirect_cast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], from: &Type<'a>, to: &Type<'a>, ext: crate::LlvmTarget<'a>, trunc: crate::LlvmTarget<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        if cr.converted(to).is_none() {
            return false;
        }
        let target = match width(from).cmp(&width(to)) {
            core::cmp::Ordering::Less => ext,
            core::cmp::Ordering::Greater => trunc,
            core::cmp::Ordering::Equal => return false,
        };
        cr.one_to_one_rewrite(op, target, &ops, &LlvmAttrs::default())
    }

    #[convert(spirv::FConvertOp)]
    fn f_convert<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], c: spirv::FConvertOp<'a>) -> bool {
        Self::indirect_cast(cr, op, operands, &c.operand_ty, &c.result, crate::map_target!(llvm::FPExtOp), crate::map_target!(llvm::FPTruncOp))
    }

    #[convert(spirv::SConvertOp)]
    fn s_convert<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], c: spirv::SConvertOp<'a>) -> bool {
        Self::indirect_cast(cr, op, operands, &c.operand_ty, &c.result, crate::map_target!(llvm::SExtOp), crate::map_target!(llvm::TruncOp))
    }

    #[convert(spirv::UConvertOp)]
    fn u_convert<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], c: spirv::UConvertOp<'a>) -> bool {
        Self::indirect_cast(cr, op, operands, &c.operand_ty, &c.result, crate::map_target!(llvm::ZExtOp), crate::map_target!(llvm::TruncOp))
    }

    #[convert(spirv::FunctionCallOp)]
    fn function_call<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], c: spirv::FunctionCallOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let results = match c.return_value.first() {
            None => Vec::new(),
            Some(t) => match cr.converted(t) {
                Some(t) => vec![t],
                None => return false,
            },
        };
        let call = llvm::CallOp {
            callee_operands_ty: cr.rw.body.types(&ops),
            callee_operands: ops,
            callee: Some(c.callee),
            arg_attrs: c.arg_attrs,
            res_attrs: c.res_attrs,
            op_bundle_sizes: Attribute::dense_i32::<i32>(&[]),
            result: results,
            ..Default::default()
        };
        cr.replace_by(op, call);
        true
    }

    #[convert(spirv::GLInverseSqrtOp)]
    fn inverse_sqrt<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: spirv::GLInverseSqrtOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let Some(dst) = cr.converted(&s.result) else { return false };
        let Some(one) = cr.fp_const(&s.result, &dst, 1.0) else { return false };
        let sqrt = cr.llvm(crate::map_target!(llvm::SqrtOp), &[ops[0]], &dst);
        let r = cr.llvm(crate::map_target!(llvm::FDivOp), &[one, sqrt], &dst);
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(spirv::SNegateOp)]
    fn s_negate<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: spirv::SNegateOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let Some(dst) = cr.converted(&s.result) else { return false };
        let zero = cr.int_const(&s.result, &dst, 0);
        let r = cr.llvm(crate::map_target!(llvm::SubOp), &[zero, ops[0]], &dst);
        cr.replace_values(op, &[r]);
        true
    }

    /// `ClampPattern`: `min(max(x, y), z)`
    fn clamp<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], min: crate::LlvmTarget<'a>, max: crate::LlvmTarget<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let res = Self::result(cr, op);
        let Some(dst) = cr.converted(&res) else { return false };
        let m = cr.llvm(max, &[ops[0], ops[1]], &dst);
        let r = cr.llvm(min, &[m, ops[2]], &dst);
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(spirv::GLFClampOp)]
    fn f_clamp<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: spirv::GLFClampOp<'a>) -> bool {
        Self::clamp(cr, op, operands, crate::map_target!(llvm::MinNumOp), crate::map_target!(llvm::MaxNumOp))
    }

    #[convert(spirv::GLSClampOp)]
    fn s_clamp<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: spirv::GLSClampOp<'a>) -> bool {
        Self::clamp(cr, op, operands, crate::map_target!(llvm::SMinOp), crate::map_target!(llvm::SMaxOp))
    }

    #[convert(spirv::GLUClampOp)]
    fn u_clamp<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: spirv::GLUClampOp<'a>) -> bool {
        Self::clamp(cr, op, operands, crate::map_target!(llvm::UMinOp), crate::map_target!(llvm::UMaxOp))
    }

    /// The alignment, volatility and non-temporality of a memory access, `None` when unsupported
    fn access(memory_access: &Option<Attribute<'_>>, alignment: &Option<Attribute<'_>>) -> Option<(i64, bool, bool)> {
        let Some(a) = memory_access else { return Some((0, false, false)) };
        Some(match case(a)?.as_str() {
            "Aligned" => (alignment.as_ref().and_then(|a| a.int().ok()).and_then(|a| i64::try_from(a).ok())?, false, false),
            "None" => (0, false, false),
            "Nontemporal" => (0, false, true),
            "Volatile" => (0, true, false),
            _ => return None,
        })
    }

    #[convert(spirv::LoadOp)]
    fn load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], l: spirv::LoadOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let Some((align, volatile_, nontemporal)) = Self::access(&l.memory_access, &l.alignment) else { return false };
        let Some(dst) = cr.converted(&l.value) else { return false };
        let load = llvm::LoadOp { addr: ops[0], alignment: (align != 0).then(|| Attribute::integer(align.into(), Type::int(64))), volatile_, nontemporal, ordering: Some(llvm::AtomicOrdering::NotAtomic), addr_ty: cr.ty(ops[0]), res: dst, ..Default::default() };
        cr.replace_by(op, load);
        true
    }

    #[convert(spirv::StoreOp)]
    fn store<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: spirv::StoreOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let Some((align, volatile_, nontemporal)) = Self::access(&s.memory_access, &s.alignment) else { return false };
        let (ptr, value) = (ops[0], ops[1]);
        let store = llvm::StoreOp { value, addr: ptr, alignment: (align != 0).then(|| Attribute::integer(align.into(), Type::int(64))), volatile_, nontemporal, ordering: Some(llvm::AtomicOrdering::NotAtomic), value_ty: cr.ty(value), addr_ty: cr.ty(ptr), ..Default::default() };
        cr.replace_by(op, store);
        true
    }

    /// `NotPattern`: `x ^ -1`
    fn not<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], src: &Type<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let Some(dst) = cr.converted(src) else { return false };
        let mask = cr.int_const(src, &dst, -1);
        let r = cr.llvm(crate::map_target!(llvm::XOrOp), &[ops[0], mask], &dst);
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(spirv::NotOp)]
    fn not_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], n: spirv::NotOp<'a>) -> bool {
        Self::not(cr, op, operands, &n.result)
    }

    #[convert(spirv::LogicalNotOp)]
    fn logical_not<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: spirv::LogicalNotOp<'a>) -> bool {
        let res = Self::result(cr, op);
        Self::not(cr, op, operands, &res)
    }

    #[convert(spirv::MergeOp)]
    fn merge<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: spirv::MergeOp<'a>) -> bool {
        cr.erase(op);
        true
    }

    #[convert(spirv::EntryPointOp)]
    fn entry_point<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: spirv::EntryPointOp<'a>) -> bool {
        cr.erase(op);
        true
    }

    #[convert(spirv::ReturnOp)]
    fn return_<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: spirv::ReturnOp<'a>) -> bool {
        cr.replace_by(op, llvm::ReturnOp::default());
        true
    }

    #[convert(spirv::ReturnValueOp)]
    fn return_value<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: spirv::ReturnValueOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        cr.replace_by(op, llvm::ReturnOp { arg_ty: cr.rw.body.types(&ops), arg: ops, ..Default::default() });
        true
    }

    #[convert(spirv::UnreachableOp)]
    fn unreachable<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: spirv::UnreachableOp<'a>) -> bool {
        cr.replace_by(op, llvm::UnreachableOp::default());
        true
    }

    /// `ControlBarrierPattern`
    fn control_barrier<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, name: &str, scopes: [&Attribute<'a>; 3]) -> bool {
        let Some(module) = cr.module_of(op) else { return false };
        let i32t = Type::int(32);
        let (Some(e), Some(m), Some(s)) = (enum_value("Scope", scopes[0]), enum_value("Scope", scopes[1]), enum_value("MemorySemantics", scopes[2])) else { return false };
        cr.spirv_fn(module, name, vec![i32t.clone(); 3], LlvmType::void());
        let args: Vec<ValueId> = [e, m, s].iter().map(|v| cr.llvm_constant(Attribute::integer((*v).into(), i32t.clone()), i32t.clone())).collect();
        cr.builtin_call(name, &args, Vec::new());
        cr.replace_values(op, &[]);
        true
    }

    #[convert(spirv::ControlBarrierOp)]
    fn control_barrier_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], b: spirv::ControlBarrierOp<'a>) -> bool {
        Self::control_barrier(cr, op, "_Z22__spirv_ControlBarrieriii", [&b.execution_scope, &b.memory_scope, &b.memory_semantics])
    }

    #[convert(spirv::INTELControlBarrierArriveOp)]
    fn control_barrier_arrive<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], b: spirv::INTELControlBarrierArriveOp<'a>) -> bool {
        Self::control_barrier(cr, op, "_Z33__spirv_ControlBarrierArriveINTELiii", [&b.execution_scope, &b.memory_scope, &b.memory_semantics])
    }

    #[convert(spirv::INTELControlBarrierWaitOp)]
    fn control_barrier_wait<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], b: spirv::INTELControlBarrierWaitOp<'a>) -> bool {
        Self::control_barrier(cr, op, "_Z31__spirv_ControlBarrierWaitINTELiii", [&b.execution_scope, &b.memory_scope, &b.memory_semantics])
    }

    /// `LoopPattern`
    #[convert(spirv::LoopOp)]
    fn loop_<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], l: spirv::LoopOp<'a>) -> bool {
        if case(&l.loop_control).as_deref() != Some("None") {
            return false;
        }
        let blocks = cr.rw.body[l.body].blocks.to_vec();
        let (Some(&entry), Some(&merge)) = (blocks.first(), blocks.last()) else {
            cr.erase(op);
            return true;
        };
        let Some(current) = cr.rw.body[op].parent else { return false };
        let end = cr.rw.split_block(current, op);
        let entry_ops = cr.rw.body.block_ops(entry);
        let [br] = entry_ops[..] else { return false };
        let Some(b) = cr.rw.body[br].typed::<spirv::BranchOp>().cloned() else { return false };
        let header = cr.rw.body[br].successors()[0];
        cr.rw.set_end(current);
        cr.rw.emit(llvm::BrOp { dest_operands_ty: cr.rw.body.types(&b.target_operands), dest_operands: b.target_operands, dest: header, ..Default::default() });
        cr.erase_block_recorded(entry);
        Self::branch_to(cr, merge, end);
        let region = cr.rw.body[current].parent.expect("in a region");
        cr.inline_region(l.body, region, Some(end));
        let args = cr.rw.body[end].args.to_vec();
        cr.replace_values(op, &args);
        true
    }

    /// An `llvm.br` from the end of `merge` to `to`, of its terminator's operands
    fn branch_to(cr: &mut Cr<'_, '_, '_>, merge: crate::BlockId, to: crate::BlockId) {
        let operands = cr.terminator(merge).map(|t| cr.rw.body[t].operands().to_vec()).unwrap_or_default();
        cr.rw.set_end(merge);
        cr.rw.emit(llvm::BrOp { dest_operands_ty: cr.rw.body.types(&operands), dest_operands: operands, dest: to, ..Default::default() });
    }

    /// `SelectionPattern`
    #[convert(spirv::SelectionOp)]
    fn selection<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], s: spirv::SelectionOp<'a>) -> bool {
        if case(&s.selection_control).as_deref() != Some("None") {
            return false;
        }
        let blocks = cr.rw.body[s.body].blocks.to_vec();
        if blocks.len() <= 2 {
            cr.erase(op);
            return true;
        }
        let Some(current) = cr.rw.body[op].parent else { return false };
        let Some(after) = cr.rw.body.next_op(op) else { return false };
        let cont = cr.rw.split_block(current, after);
        let header = blocks[0];
        let header_ops = cr.rw.body.block_ops(header);
        let [br] = header_ops[..] else { return false };
        let Some(c) = cr.rw.body[br].typed::<spirv::BranchConditionalOp>().cloned() else { return false };
        Self::branch_to(cr, *blocks.last().expect("blocks"), cont);
        cr.rw.set_end(current);
        cr.rw.emit(llvm::CondBrOp {
            condition: c.condition,
            true_dest_operands_ty: cr.rw.body.types(&c.true_target_operands),
            false_dest_operands_ty: cr.rw.body.types(&c.false_target_operands),
            true_dest_operands: c.true_target_operands,
            false_dest_operands: c.false_target_operands,
            true_dest: c.true_target,
            false_dest: c.false_target,
            condition_ty: Type::int(1),
            ..Default::default()
        });
        cr.erase_block_recorded(header);
        let region = cr.rw.body[current].parent.expect("in a region");
        cr.inline_region(s.body, region, Some(cont));
        let args = cr.rw.body[cont].args.to_vec();
        cr.replace_values(op, &args);
        true
    }

    /// `ShiftPattern`: the shift extended to the base's width
    fn shift<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::LlvmTarget<'a>, op2_ty: &Type<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let res = Self::result(cr, op);
        let Some(dst) = cr.converted(&res) else { return false };
        if res == *op2_ty {
            return cr.one_to_one_rewrite(op, to, &ops, &LlvmAttrs::default());
        }
        let (Some(dw), Some(ow)) = (dst.element_type().int_width().map(|w| w.0), op2_ty.element_type().int_width().map(|w| w.0)) else { return false };
        let extended = match ow.cmp(&dw) {
            core::cmp::Ordering::Less => {
                let unsigned = matches!(op2_ty.element_type(), Type::Integer { signedness: mlirformat::Signedness::Unsigned, .. });
                let ext = if unsigned { crate::map_target!(llvm::ZExtOp) } else { crate::map_target!(llvm::SExtOp) };
                cr.llvm(ext, &[ops[1]], &dst)
            }
            core::cmp::Ordering::Equal => ops[1],
            core::cmp::Ordering::Greater => return false,
        };
        let r = cr.llvm(to, &[ops[0], extended], &dst);
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(spirv::ShiftRightArithmeticOp)]
    fn shift_right_arithmetic<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: spirv::ShiftRightArithmeticOp<'a>) -> bool {
        Self::shift(cr, op, operands, crate::map_target!(llvm::AShrOp), &s.operand2_ty)
    }

    #[convert(spirv::ShiftRightLogicalOp)]
    fn shift_right_logical<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: spirv::ShiftRightLogicalOp<'a>) -> bool {
        Self::shift(cr, op, operands, crate::map_target!(llvm::LShrOp), &s.operand2_ty)
    }

    #[convert(spirv::ShiftLeftLogicalOp)]
    fn shift_left_logical<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: spirv::ShiftLeftLogicalOp<'a>) -> bool {
        Self::shift(cr, op, operands, crate::map_target!(llvm::ShlOp), &s.operand2_ty)
    }

    #[convert(spirv::GLSAbsOp)]
    fn s_abs<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: spirv::GLSAbsOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let Some(dst) = cr.converted(&s.result) else { return false };
        cr.replace_by(op, llvm::AbsOp { in_: ops[0], is_int_min_poison: Attribute::Bool(false), in_ty: cr.ty(ops[0]), res: dst, ..Default::default() });
        true
    }

    #[convert(spirv::GLFractOp)]
    fn fract<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], f: spirv::GLFractOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let Some(dst) = cr.converted(&f.result) else { return false };
        let floored = cr.llvm(crate::map_target!(llvm::FFloorOp), &[ops[0]], &dst);
        let r = cr.llvm(crate::map_target!(llvm::FSubOp), &[ops[0], floored], &dst);
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(spirv::GLFMixOp)]
    fn gl_f_mix<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], f: spirv::GLFMixOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let Some(dst) = cr.converted(&f.result) else { return false };
        let (x, y, a) = (ops[0], ops[1], ops[2]);
        let Some(one) = cr.fp_const(&f.result, &dst, 1.0) else { return false };
        let one_minus_a = cr.llvm(crate::map_target!(llvm::FSubOp), &[one, a], &dst);
        let lhs = cr.llvm(crate::map_target!(llvm::FMulOp), &[x, one_minus_a], &dst);
        let rhs = cr.llvm(crate::map_target!(llvm::FMulOp), &[y, a], &dst);
        let r = cr.llvm(crate::map_target!(llvm::FAddOp), &[lhs, rhs], &dst);
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(spirv::CLMixOp)]
    fn cl_mix<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], m: spirv::CLMixOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let Some(dst) = cr.converted(&m.result) else { return false };
        let (x, y, a) = (ops[0], ops[1], ops[2]);
        let diff = cr.llvm(crate::map_target!(llvm::FSubOp), &[y, x], &dst);
        let r = cr.llvm(crate::map_target!(llvm::FMAOp), &[a, diff, x], &dst);
        cr.replace_values(op, &[r]);
        true
    }

    /// `ScalePattern`
    fn scale<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], scale: f64) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let src = Self::result(cr, op);
        let Some(dst) = cr.converted(&src) else { return false };
        let Some(factor) = cr.fp_const(&src, &dst, scale) else { return false };
        let r = cr.llvm(crate::map_target!(llvm::FMulOp), &[ops[0], factor], &dst);
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(spirv::GLRadiansOp)]
    fn radians<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: spirv::GLRadiansOp<'a>) -> bool {
        Self::scale(cr, op, operands, 0.017453292519943295)
    }

    #[convert(spirv::GLDegreesOp)]
    fn degrees<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: spirv::GLDegreesOp<'a>) -> bool {
        Self::scale(cr, op, operands, 57.29577951308232)
    }

    #[convert(spirv::VariableOp)]
    fn variable<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], v: spirv::VariableOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let Ok(SpirvType::Ptr { pointee, .. }) = SpirvType::try_from(&v.pointer) else { return false };
        let pointee: Type<'a> = (*pointee).clone();
        let scalar = is_vector(&pointee) || matches!(pointee, Type::Integer { .. } | Type::Float(_));
        if !ops.is_empty() && !scalar {
            return false;
        }
        let Some(dst) = cr.converted(&v.pointer) else { return false };
        let size = cr.llvm_constant(Attribute::integer(1, Type::int(32)), Type::int(32));
        let Some(elem) = cr.converted(&pointee) else { return false };
        let alloca = llvm::AllocaOp { array_size: size, elem_type: Attribute::Type(elem), array_size_ty: Type::int(32), res: dst, ..Default::default() };
        let Some(&init) = ops.first() else {
            cr.replace_by(op, alloca);
            return true;
        };
        let allocated = cr.emit(alloca);
        cr.rw.emit(llvm::StoreOp { value: init, addr: allocated, ordering: Some(llvm::AtomicOrdering::NotAtomic), value_ty: cr.ty(init), addr_ty: cr.ty(allocated), ..Default::default() });
        cr.replace_values(op, &[allocated]);
        true
    }

    #[convert(spirv::BitcastOp)]
    fn bitcast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], b: spirv::BitcastOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let Some(dst) = cr.converted(&b.result) else { return false };
        if matches!(LlvmType::try_from(&dst), Ok(LlvmType::Ptr(_))) {
            cr.replace_values(op, &[ops[0]]);
            return true;
        }
        cr.replace_by(op, llvm::BitcastOp { arg: ops[0], arg_ty: cr.ty(ops[0]), res: dst, ..Default::default() });
        true
    }

    /// `ModuleConversionPattern`
    #[convert(spirv::ModuleOp)]
    fn module<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], m: spirv::ModuleOp<'a>) -> bool {
        let body = cr.rw.new_region();
        let sym_name = m.sym_name.as_ref().and_then(string);
        let new = cr.rw.emit(builtin::ModuleOp { sym_name, body, ..Default::default() });
        let loc = cr.rw.body[op].loc().clone();
        cr.rw.body[new].set_loc(loc);
        let into = cr.rw.body[new].regions()[0];
        cr.inline_region(m.region, into, None);
        cr.erase(op);
        true
    }

    #[convert(spirv::VectorShuffleOp)]
    fn vector_shuffle<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], s: spirv::VectorShuffleOp<'a>) -> bool {
        let Some(ops) = Self::ops(operands) else { return false };
        let (v1, v2) = (ops[0], ops[1]);
        let (n1, n2) = (cr.ty(v1).element_count().unwrap_or(0) as i64, cr.ty(v2).element_count().unwrap_or(0) as i64);
        let Some(components) = s.components.int_values() else { return false };
        let Some(dst) = cr.converted(&s.result) else { return false };
        if n1 == n2 {
            cr.replace_by(op, llvm::ShuffleVectorOp { v1, v2, mask: Attribute::dense_i32(&components), v1_ty: cr.ty(v1), res: dst, ..Default::default() });
            return true;
        }
        let scalar = dst.element_type().clone();
        let mut target = cr.poison(dst.clone());
        for (i, &index) in components.iter().enumerate() {
            if index == -1 {
                continue;
            }
            let (offset, base) = if index >= n1 { (n1, v2) } else { (0, v1) };
            let dst_index = cr.i32_const(i as i64);
            let idx = cr.i32_const(index - offset);
            let e = cr.emit(llvm::ExtractElementOp { vector: base, position: idx, vector_ty: cr.ty(base), position_ty: Type::int(32), res: scalar.clone(), ..Default::default() });
            target = cr.emit(llvm::InsertElementOp { vector: target, value: e, position: dst_index, value_ty: scalar.clone(), position_ty: Type::int(32), res: dst.clone(), ..Default::default() });
        }
        cr.replace_values(op, &[target]);
        true
    }
}


/// The patterns that need the options: globals (their address spaces) and functions (their
/// signatures)
impl SpirvToLlvm {
    /// `GlobalVariablePattern`
    fn global_variable<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, opts: SpirvToLlvmOptions, g: spirv::GlobalVariableOp<'a>) -> bool {
        if g.initializer.is_some() {
            return false;
        }
        let Attribute::Type(ty) = &g.type_ else { return false };
        let Ok(SpirvType::Ptr { pointee, storage }) = SpirvType::try_from(ty) else { return false };
        let Some(dst) = cr.converted(&pointee) else { return false };
        if !matches!(storage.as_str(), "Input" | "Private" | "Output" | "StorageBuffer" | "UniformConstant") {
            return false;
        }
        let constant = matches!(storage.as_str(), "Input" | "UniformConstant");
        let linkage = if storage == "Private" { "<private>" } else { "<external>" };
        let init = cr.rw.new_region();
        let new = llvm::GlobalOp {
            global_type: Attribute::Type(dst),
            constant,
            sym_name: g.sym_name.clone(),
            linkage: Attribute::dialect("llvm.linkage", linkage),
            addr_space: Some(Attribute::i32(address_space(opts.opencl, &storage).into())),
            initializer: init,
            ..Default::default()
        };
        let n = cr.replace_by(op, new);
        if let Some(l) = g.location {
            cr.rw.body[n].set("location", l);
        }
        true
    }

    /// `FuncConversionPattern`
    fn func<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, opts: SpirvToLlvmOptions, f: spirv::FuncOp<'a>) -> bool {
        let Attribute::Type(Type::Function(fty)) = &f.function_type else { return false };
        let Some(sig) = cr.llvm_signature(opts.llvm, &fty.inputs, &fty.results, false, false) else { return false };
        let Some(name) = string(&f.sym_name) else { return false };
        let loc = cr.rw.body[op].loc().clone();
        let body = cr.rw.new_region();
        let mut new = llvm::LLVMFuncOp { loc, ..crate::func_op(&name, sig.llvm.clone(), body) };
        match case(&f.function_control).as_deref() {
            Some("Inline") => new.always_inline = true,
            Some("DontInline") => new.no_inline = true,
            Some("Pure") => new.passthrough = Some(Attribute::Array(vec![Attribute::str("readonly")])),
            Some("Const") => new.passthrough = Some(Attribute::Array(vec![Attribute::str("readnone")])),
            _ => {}
        }
        let new = cr.rw.emit(new);
        let into = cr.rw.body[new].regions()[0];
        cr.inline_region(f.body, into, None);
        let Some(converter) = cr.current else { return false };
        if cr.convert_region_types(into, converter, Some(&sig.conversion)).is_none() {
            return false;
        }
        cr.erase(op);
        true
    }

}

/// `GlobalVariablePattern` and `FuncConversionPattern`
pub struct WithOptions {
    opts: SpirvToLlvmOptions,
    func: bool,
}

impl crate::ConversionPattern for WithOptions {
    fn name(&self) -> &str {
        if self.func { "FuncConversionPattern" } else { "GlobalVariablePattern" }
    }

    fn root(&self) -> Option<TypeId> {
        Some(if self.func { mlirpass::op_key!(spirv::FuncOp) } else { mlirpass::op_key!(spirv::GlobalVariableOp) })
    }

    fn rewrite(&self, cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>]) -> bool {
        if self.func {
            let Some(f) = cr.rw.body[op].typed::<spirv::FuncOp>().cloned() else { return false };
            return SpirvToLlvm::func(cr, op, self.opts, f);
        }
        let Some(g) = cr.rw.body[op].typed::<spirv::GlobalVariableOp>().cloned() else { return false };
        SpirvToLlvm::global_variable(cr, op, self.opts, g)
    }
}

/// The predicates of `IComparePattern` and `FComparePattern`
#[derive(Clone, Copy)]
enum Predicate {
    I(llvm::ICmpPredicate),
    F(llvm::FCmpPredicate),
}

impl From<llvm::ICmpPredicate> for Predicate {
    fn from(p: llvm::ICmpPredicate) -> Self {
        Predicate::I(p)
    }
}

impl From<llvm::FCmpPredicate> for Predicate {
    fn from(p: llvm::FCmpPredicate) -> Self {
        Predicate::F(p)
    }
}

/// `IComparePattern` / `FComparePattern` of one spirv comparison
pub struct Compare {
    root: TypeId,
    predicate: Predicate,
}

impl crate::ConversionPattern for Compare {
    fn name(&self) -> &str {
        match self.predicate {
            Predicate::I(_) => "IComparePattern",
            Predicate::F(_) => "FComparePattern",
        }
    }

    fn root(&self) -> Option<TypeId> {
        Some(self.root)
    }

    fn rewrite(&self, cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some(ops) = ConversionRewriter::one_to_one(operands) else { return false };
        let res = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let Some(dst) = cr.converted(&res) else { return false };
        let lhs_ty = cr.ty(ops[0]);
        match self.predicate {
            Predicate::I(predicate) => cr.replace_by(op, llvm::ICmpOp { lhs: ops[0], rhs: ops[1], predicate, lhs_ty, res: dst, ..Default::default() }),
            Predicate::F(predicate) => cr.replace_by(op, llvm::FCmpOp { lhs: ops[0], rhs: ops[1], predicate, lhs_ty, res: dst, ..Default::default() }),
        };
        true
    }
}

/// The scope and group operation of a group reduction
type GroupAttrs<'a> = (Attribute<'a>, Attribute<'a>);

/// `GroupReducePattern` of one spirv reduction: a call of its SPIR-V builtin
pub struct GroupReduce<'n> {
    root: TypeId,
    func: &'n str,
    non_uniform: bool,
    attrs: for<'a> fn(&crate::Body<'a>, OpId) -> Option<GroupAttrs<'a>>,
}

impl crate::ConversionPattern for GroupReduce<'_> {
    fn name(&self) -> &str {
        "GroupReducePattern"
    }

    fn root(&self) -> Option<TypeId> {
        Some(self.root)
    }

    fn rewrite(&self, cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some(ops) = ConversionRewriter::one_to_one(operands) else { return false };
        let ret = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let Some(m) = mangling(&ret) else { return false };
        let Some((scope, group)) = (self.attrs)(cr.rw.body, op) else { return false };
        let (Some(scope), Some(group)) = (enum_value("Scope", &scope), enum_value("GroupOperation", &group)) else { return false };
        let i32t = Type::int(32);
        let mut name = format!("{}{m}", self.func);
        let mut params = vec![i32t.clone(), i32t.clone(), ret.clone()];
        if self.non_uniform && ops.len() > 1 {
            name.push('j');
            params.push(i32t.clone());
        }
        let Some(module) = cr.module_of(op) else { return false };
        cr.spirv_fn(module, &name, params, ret.clone());
        let s = cr.llvm_constant(Attribute::integer(scope.into(), i32t.clone()), i32t.clone());
        let g = cr.llvm_constant(Attribute::integer(group.into(), i32t.clone()), i32t);
        let mut args = vec![s, g];
        args.extend(ops);
        let Some(r) = cr.builtin_call(&name, &args, vec![ret]) else { return false };
        cr.replace_values(op, &[r]);
        true
    }
}

macro_rules! compares {
    ($p:ident, $tc:ident; $($op:ident => $pred:ident: $kind:ident),* $(,)?) => {
        $($p.add_with($tc, Compare { root: mlirpass::op_key!(spirv::$op), predicate: Predicate::from(llvm::$kind::$pred) });)*
    };
}

macro_rules! reductions {
    ($p:ident, $tc:ident; $($op:ident => $func:literal, $nu:literal),* $(,)?) => {
        $($p.add_with($tc, GroupReduce {
            root: mlirpass::op_key!(spirv::$op),
            func: $func,
            non_uniform: $nu,
            attrs: |b, op| b[op].typed::<spirv::$op>().map(|o| (o.execution_scope.clone(), o.group_operation.clone())),
        });)*
    };
}

impl SpirvToLlvm {
    /// The comparisons and group reductions of `populateSPIRVToLLVMConversionPatterns`
    pub fn populate_more(patterns: &mut crate::ConversionPatterns<'_>, tc: usize, opts: SpirvToLlvmOptions) {
        let p = patterns;
        p.add_with(tc, WithOptions { opts, func: false });
        p.add_with(tc, WithOptions { opts, func: true });
        compares!(p, tc;
            IEqualOp => Eq: ICmpPredicate, INotEqualOp => Ne: ICmpPredicate,
            FOrdEqualOp => Oeq: FCmpPredicate, FOrdGreaterThanOp => Ogt: FCmpPredicate, FOrdGreaterThanEqualOp => Oge: FCmpPredicate,
            FOrdLessThanEqualOp => Ole: FCmpPredicate, FOrdLessThanOp => Olt: FCmpPredicate, FOrdNotEqualOp => One: FCmpPredicate,
            FUnordEqualOp => Ueq: FCmpPredicate, FUnordGreaterThanOp => Ugt: FCmpPredicate, FUnordGreaterThanEqualOp => Uge: FCmpPredicate,
            FUnordLessThanEqualOp => Ule: FCmpPredicate, FUnordLessThanOp => Ult: FCmpPredicate, FUnordNotEqualOp => Une: FCmpPredicate,
            OrderedOp => Ord: FCmpPredicate, UnorderedOp => Uno: FCmpPredicate,
            SGreaterThanOp => Sgt: ICmpPredicate, SGreaterThanEqualOp => Sge: ICmpPredicate, SLessThanEqualOp => Sle: ICmpPredicate, SLessThanOp => Slt: ICmpPredicate,
            UGreaterThanOp => Ugt: ICmpPredicate, UGreaterThanEqualOp => Uge: ICmpPredicate, ULessThanEqualOp => Ule: ICmpPredicate, ULessThanOp => Ult: ICmpPredicate,
            LogicalEqualOp => Eq: ICmpPredicate, LogicalNotEqualOp => Ne: ICmpPredicate,
        );
        reductions!(p, tc;
            GroupIAddOp => "_Z17__spirv_GroupIAddii", false,
            GroupFAddOp => "_Z17__spirv_GroupFAddii", false,
            GroupFMinOp => "_Z17__spirv_GroupFMinii", false,
            GroupUMinOp => "_Z17__spirv_GroupUMinii", false,
            GroupSMinOp => "_Z17__spirv_GroupSMinii", false,
            GroupFMaxOp => "_Z17__spirv_GroupFMaxii", false,
            GroupUMaxOp => "_Z17__spirv_GroupUMaxii", false,
            GroupSMaxOp => "_Z17__spirv_GroupSMaxii", false,
            GroupNonUniformIAddOp => "_Z27__spirv_GroupNonUniformIAddii", true,
            GroupNonUniformFAddOp => "_Z27__spirv_GroupNonUniformFAddii", true,
            GroupNonUniformIMulOp => "_Z27__spirv_GroupNonUniformIMulii", true,
            GroupNonUniformFMulOp => "_Z27__spirv_GroupNonUniformFMulii", true,
            GroupNonUniformSMinOp => "_Z27__spirv_GroupNonUniformSMinii", true,
            GroupNonUniformUMinOp => "_Z27__spirv_GroupNonUniformUMinii", true,
            GroupNonUniformFMinOp => "_Z27__spirv_GroupNonUniformFMinii", true,
            GroupNonUniformSMaxOp => "_Z27__spirv_GroupNonUniformSMaxii", true,
            GroupNonUniformUMaxOp => "_Z27__spirv_GroupNonUniformUMaxii", true,
            GroupNonUniformFMaxOp => "_Z27__spirv_GroupNonUniformFMaxii", true,
            GroupNonUniformBitwiseAndOp => "_Z33__spirv_GroupNonUniformBitwiseAndii", true,
            GroupNonUniformBitwiseOrOp => "_Z32__spirv_GroupNonUniformBitwiseOrii", true,
            GroupNonUniformBitwiseXorOp => "_Z33__spirv_GroupNonUniformBitwiseXorii", true,
            GroupNonUniformLogicalAndOp => "_Z33__spirv_GroupNonUniformLogicalAndii", true,
            GroupNonUniformLogicalOrOp => "_Z32__spirv_GroupNonUniformLogicalOrii", true,
            GroupNonUniformLogicalXorOp => "_Z33__spirv_GroupNonUniformLogicalXorii", true,
        );
    }
}
