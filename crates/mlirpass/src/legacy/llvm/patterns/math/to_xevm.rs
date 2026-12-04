use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlirformat::{arith, llvm, math, Attribute, FloatKind, ShapedKind, Type};

use crate::patterns;
use crate::{llvm_fastmath, CConv, ConversionRewriter, Fmf, LlvmLibcalls, OpId, ValueId};
use crate::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MathXevmOptions {
    pub convert_arith: bool,
    /// The math ops of no native form (or not `afn`) as calls of OpenCL's built-ins
    /// (`__spirv_ocl_*`)
    pub convert_to_ocl: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Native {
    Exp,
    Cos,
    Exp2,
    Log,
    Log2,
    Log10,
    Powr,
    Rsqrt,
    Sin,
    Sqrt,
    Tan,
    Divide,
}

impl Native {
    fn name(self) -> &'static str {
        match self {
            Self::Exp => "__spirv_ocl_native_exp",
            Self::Cos => "__spirv_ocl_native_cos",
            Self::Exp2 => "__spirv_ocl_native_exp2",
            Self::Log => "__spirv_ocl_native_log",
            Self::Log2 => "__spirv_ocl_native_log2",
            Self::Log10 => "__spirv_ocl_native_log10",
            Self::Powr => "__spirv_ocl_native_powr",
            Self::Rsqrt => "__spirv_ocl_native_rsqrt",
            Self::Sin => "__spirv_ocl_native_sin",
            Self::Sqrt => "__spirv_ocl_native_sqrt",
            Self::Tan => "__spirv_ocl_native_tan",
            Self::Divide => "__spirv_ocl_native_divide",
        }
    }

    fn mangled(self, types: &[Type<'_>]) -> String {
        let base = self.name();
        let mut out = format!("_Z{}{base}", base.len());
        let float = |t: &Type<'_>| match t {
            Type::Float(FloatKind::F32) => "f",
            Type::Float(FloatKind::F16) => "Dh",
            Type::Float(FloatKind::F64) => "d",
            _ => "",
        };
        for t in types {
            match t {
                Type::Shaped(s) if s.kind == ShapedKind::Vector => {
                    let n = match s.shape.as_deref() {
                        Some([mlirformat::Dim::Static(n)]) => *n,
                        _ => 0,
                    };
                    out.push_str(&format!("Dv{n}_{}", float(&s.elem)));
                }
                t => out.push_str(float(t)),
            }
        }
        out
    }

    fn compatible(t: &Type<'_>) -> bool {
        match t {
            Type::Float(_) => true,
            Type::Shaped(s) if s.kind == ShapedKind::Vector => matches!(s.elem.as_ref(), Type::Float(_)) && matches!(s.shape.as_deref(), Some([mlirformat::Dim::Static(2 | 3 | 4 | 8 | 16)])),
            _ => false,
        }
    }
}

pub struct MathToXevm;

#[patterns(options = MathXevmOptions)]
impl MathToXevm {
    #[convert(math::ExpOp)]
    fn exp<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, x: math::ExpOp<'a>) -> bool {
        Self::native(cr, op, operands, o, Native::Exp, x.fastmath.as_ref()) || Self::ocl(cr, op, operands, o, "__spirv_ocl_exp")
    }

    #[convert(math::CosOp)]
    fn cos<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, x: math::CosOp<'a>) -> bool {
        Self::native(cr, op, operands, o, Native::Cos, x.fastmath.as_ref()) || Self::ocl(cr, op, operands, o, "__spirv_ocl_cos")
    }

    #[convert(math::Exp2Op)]
    fn exp2<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, x: math::Exp2Op<'a>) -> bool {
        Self::native(cr, op, operands, o, Native::Exp2, x.fastmath.as_ref()) || Self::ocl(cr, op, operands, o, "__spirv_ocl_exp2")
    }

    #[convert(math::LogOp)]
    fn log<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, x: math::LogOp<'a>) -> bool {
        Self::native(cr, op, operands, o, Native::Log, x.fastmath.as_ref()) || Self::ocl(cr, op, operands, o, "__spirv_ocl_log")
    }

    #[convert(math::Log2Op)]
    fn log2<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, x: math::Log2Op<'a>) -> bool {
        Self::native(cr, op, operands, o, Native::Log2, x.fastmath.as_ref()) || Self::ocl(cr, op, operands, o, "__spirv_ocl_log2")
    }

    #[convert(math::Log10Op)]
    fn log10<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, x: math::Log10Op<'a>) -> bool {
        Self::native(cr, op, operands, o, Native::Log10, x.fastmath.as_ref()) || Self::ocl(cr, op, operands, o, "__spirv_ocl_log10")
    }

    #[convert(math::PowFOp)]
    fn powf<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, x: math::PowFOp<'a>) -> bool {
        Self::native(cr, op, operands, o, Native::Powr, x.fastmath.as_ref()) || Self::ocl(cr, op, operands, o, "__spirv_ocl_pow")
    }

    #[convert(math::RsqrtOp)]
    fn rsqrt<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, x: math::RsqrtOp<'a>) -> bool {
        Self::native(cr, op, operands, o, Native::Rsqrt, x.fastmath.as_ref()) || Self::ocl(cr, op, operands, o, "__spirv_ocl_rsqrt")
    }

    #[convert(math::SinOp)]
    fn sin<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, x: math::SinOp<'a>) -> bool {
        Self::native(cr, op, operands, o, Native::Sin, x.fastmath.as_ref()) || Self::ocl(cr, op, operands, o, "__spirv_ocl_sin")
    }

    #[convert(math::SqrtOp)]
    fn sqrt<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, x: math::SqrtOp<'a>) -> bool {
        Self::native(cr, op, operands, o, Native::Sqrt, x.fastmath.as_ref()) || Self::ocl(cr, op, operands, o, "__spirv_ocl_sqrt")
    }

    #[convert(math::TanOp)]
    fn tan<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, x: math::TanOp<'a>) -> bool {
        Self::native(cr, op, operands, o, Native::Tan, x.fastmath.as_ref()) || Self::ocl(cr, op, operands, o, "__spirv_ocl_tan")
    }

    #[convert(arith::DivF)]
    fn divf<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, x: arith::DivF<'a>) -> bool {
        Self::native(cr, op, operands, o, Native::Divide, x.fastmath.as_ref())
    }

    #[convert(math::AcosOp)]
    fn ocl_acos<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, _: math::AcosOp<'a>) -> bool {
        Self::ocl(cr, op, operands, o, "__spirv_ocl_acos")
    }

    #[convert(math::AcoshOp)]
    fn ocl_acosh<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, _: math::AcoshOp<'a>) -> bool {
        Self::ocl(cr, op, operands, o, "__spirv_ocl_acosh")
    }

    #[convert(math::AsinOp)]
    fn ocl_asin<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, _: math::AsinOp<'a>) -> bool {
        Self::ocl(cr, op, operands, o, "__spirv_ocl_asin")
    }

    #[convert(math::AsinhOp)]
    fn ocl_asinh<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, _: math::AsinhOp<'a>) -> bool {
        Self::ocl(cr, op, operands, o, "__spirv_ocl_asinh")
    }

    #[convert(math::AtanOp)]
    fn ocl_atan<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, _: math::AtanOp<'a>) -> bool {
        Self::ocl(cr, op, operands, o, "__spirv_ocl_atan")
    }

    #[convert(math::Atan2Op)]
    fn ocl_atan2<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, _: math::Atan2Op<'a>) -> bool {
        Self::ocl(cr, op, operands, o, "__spirv_ocl_atan2")
    }

    #[convert(math::AtanhOp)]
    fn ocl_atanh<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, _: math::AtanhOp<'a>) -> bool {
        Self::ocl(cr, op, operands, o, "__spirv_ocl_atanh")
    }

    #[convert(math::CbrtOp)]
    fn ocl_cbrt<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, _: math::CbrtOp<'a>) -> bool {
        Self::ocl(cr, op, operands, o, "__spirv_ocl_cbrt")
    }

    #[convert(math::CopySignOp)]
    fn ocl_copysign<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, _: math::CopySignOp<'a>) -> bool {
        Self::ocl(cr, op, operands, o, "__spirv_ocl_copysign")
    }

    #[convert(math::CoshOp)]
    fn ocl_cosh<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, _: math::CoshOp<'a>) -> bool {
        Self::ocl(cr, op, operands, o, "__spirv_ocl_cosh")
    }

    #[convert(math::ErfOp)]
    fn ocl_erf<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, _: math::ErfOp<'a>) -> bool {
        Self::ocl(cr, op, operands, o, "__spirv_ocl_erf")
    }

    #[convert(math::ErfcOp)]
    fn ocl_erfc<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, _: math::ErfcOp<'a>) -> bool {
        Self::ocl(cr, op, operands, o, "__spirv_ocl_erfc")
    }

    #[convert(math::ExpM1Op)]
    fn ocl_expm1<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, _: math::ExpM1Op<'a>) -> bool {
        Self::ocl(cr, op, operands, o, "__spirv_ocl_expm1")
    }

    #[convert(math::Log1pOp)]
    fn ocl_log1p<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, _: math::Log1pOp<'a>) -> bool {
        Self::ocl(cr, op, operands, o, "__spirv_ocl_log1p")
    }

    #[convert(math::SinhOp)]
    fn ocl_sinh<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, _: math::SinhOp<'a>) -> bool {
        Self::ocl(cr, op, operands, o, "__spirv_ocl_sinh")
    }

    #[convert(math::TanhOp)]
    fn ocl_tanh<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, _: math::TanhOp<'a>) -> bool {
        Self::ocl(cr, op, operands, o, "__spirv_ocl_tanh")
    }

    /// `op` as a call of the OpenCL built-in `base` (`spir_funccc`, its name mangled for one
    /// float type: `f`, `d`), a vector op a call for each element, a 16-bit float one on `f32`
    fn ocl(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, base: &str) -> bool {
        if !o.convert_to_ocl || cr.parent_function(op).is_none() {
            return false;
        }
        let args: Vec<ValueId> = operands.iter().flatten().copied().collect();
        let ty = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        cr.rw.set_before(op);
        let r = match &ty {
            Type::Shaped(s) if s.kind == ShapedKind::Vector => {
                // a call for each element, in a vector as poison at first
                let Some(dims) = s.dims().filter(|d| d.len() == 1) else { return false };
                let elem = (*s.elem).clone();
                let mut r = cr.poison(ty.clone());
                for i in 0..dims[0] {
                    let index = cr.llvm_constant(Attribute::of_int(i.into(), Type::int(64)), Type::int(64));
                    let scalars: Vec<ValueId> = args.iter().map(|v| cr.emit(llvm::ExtractElementOp { vector: *v, position: index, vector_ty: cr.ty(*v), position_ty: cr.ty(index), res: elem.clone(), ..Default::default() })).collect();
                    let Some(x) = Self::ocl_scalar(cr, op, &scalars, elem.clone(), base) else { return false };
                    r = cr.emit(llvm::InsertElementOp { vector: r, value: x, position: index, value_ty: cr.ty(x), position_ty: cr.ty(index), res: ty.clone(), ..Default::default() });
                }
                r
            }
            _ => match Self::ocl_scalar(cr, op, &args, ty, base) {
                Some(r) => r,
                None => return false,
            },
        };
        cr.replace(op, alloc::vec![alloc::vec![r]]);
        true
    }

    /// The call of `base` on the scalars `args` of type `ty`, at the insertion point
    fn ocl_scalar<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, args: &[ValueId], ty: Type<'a>, base: &str) -> Option<ValueId> {
        let (suffix, call_ty) = match &ty {
            Type::Float(FloatKind::F32) => ("f", ty.clone()),
            Type::Float(FloatKind::F64) => ("d", ty.clone()),
            Type::Float(FloatKind::F16 | FloatKind::BF16) => ("f", Type::Float(FloatKind::F32)),
            _ => return None,
        };
        let name = format!("_Z{}{base}{suffix}", base.len());
        let fty: Type<'_> = mlirformat::llvm_types::LlvmType::Func { ret: call_ty.clone().into(), params: alloc::vec![call_ty.clone(); args.len()], vararg: false }.into();
        cr.declare_before_function(op, &name, fty)?;
        if let Some(f) = cr.nearest_llvm_func(op, &name) {
            cr.modify(f, |b| {
                if let Some(f) = b[f].typed_mut::<llvm::LLVMFuncOp>() {
                    f.c_conv = Some(CConv::SpirFunc.into());
                }
            });
        }
        let args: Vec<ValueId> = args.iter().map(|&v| if cr.rw.body[v].ty == call_ty { v } else { cr.emit(llvm::FPExtOp { arg: v, arg_ty: cr.ty(v), res: call_ty.clone(), ..Default::default() }) }).collect();
        let call = cr.llvm_call(&name, &args, &[call_ty.clone()]);
        cr.modify(call, |b| {
            if let Some(c) = b[call].typed_mut::<llvm::CallOp>() {
                c.c_conv = Some(CConv::SpirFunc.into());
            }
        });
        let r = cr.rw.body[call].results[0];
        Some(if call_ty != ty { cr.emit(llvm::FPTruncOp { arg: r, arg_ty: call_ty, res: ty, ..Default::default() }) } else { r })
    }

    fn native(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathXevmOptions, f: Native, fastmath: Option<&Attribute<'_>>) -> bool {
        if f == Native::Divide && !o.convert_arith {
            return false;
        }
        let ty = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        if !Native::compatible(&ty) || !Fmf::from(fastmath).afn() {
            return false;
        }
        let args: Vec<ValueId> = operands.iter().flatten().copied().collect();
        let types = cr.rw.body.types(&args);
        if !types.iter().all(Native::compatible) {
            return false;
        }
        let Some(module) = cr.module_of(op) else { return false };
        let name = f.mangled(&types);
        if cr.llvm_func(module, &name, types, ty.clone(), false).is_none() {
            return false;
        }
        let fmf = llvm_fastmath(fastmath);
        cr.rw.set_before(op);
        let call = cr.llvm_call(&name, &args, &[ty]);
        cr.modify(call, |b| {
            if let Some(c) = b[call].typed_mut::<llvm::CallOp>() {
                c.fastmath_flags = Some(fmf);
            }
        });
        let r = cr.rw.body[call].results[0];
        cr.replace(op, alloc::vec![alloc::vec![r]]);
        true
    }
}
