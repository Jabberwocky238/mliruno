//! `tosa-to-spirv-tosa`: TOSA graphs as SPIR-V `ARM.Graph`s of `spirv.Tosa.*` ops
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::spirv_types::{SpirvMember, SpirvType};
use mlirformat::{Attribute, Const, FunctionType, NamedAttr, Scalar, Type, func, spirv, tosa};

use crate::patterns;
use crate::{ConversionPattern, ConversionPatterns, ConversionRewriter, OpId, SignatureConversion, ValueId};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

/// The discardable attribute naming a constant's graph constant id
pub const GRAPH_CONSTANT_ID: &str = "grapharm.graph_constant_id";
/// The source-side interface ABI attribute of a graph argument or result
const GRAPH_ABI: &str = "grapharm.interface_var_abi";
const SPIRV_ABI: &str = "spirv.interface_var_abi";
/// The most inputs one `spirv.Tosa.Concat` takes
const MAX_CONCAT_INPUTS: usize = 64;

/// The type conversions of `tosa-to-spirv-tosa`: TOSA's integers, tensors and shapes as SPIR-V's
pub struct TosaSpirvTypes;

impl TosaSpirvTypes {
    fn integer<'a>(t: &Type<'a>) -> Type<'a> {
        match t {
            Type::Integer { width: 48, signedness } => Type::Integer { width: 64, signedness: *signedness },
            Type::Integer { width: 4, signedness } => Type::Integer { width: 8, signedness: *signedness },
            t => t.clone(),
        }
    }

    /// An ARM tensor of `shape` (`None`: unranked) and `elem`
    pub fn arm_tensor<'a>(shape: Option<Vec<i64>>, elem: Type<'a>) -> Type<'a> {
        SpirvType::TensorArm { shape, elem: elem.into() }.into()
    }

    fn tensor<'a>(t: &Type<'a>) -> Option<Option<Type<'a>>> {
        let s = t.shaped().filter(|s| s.kind == mlirformat::ShapedKind::Tensor)?;
        let elem = match &*s.elem {
            Type::Index => Type::int(32),
            e @ Type::Integer { .. } => Self::integer(e),
            e => e.clone(),
        };
        let Some(dims) = t.dims() else { return Some(Some(Self::arm_tensor(None, elem))) };
        let shape = if dims.is_empty() {
            vec![1]
        } else if dims.contains(&0) {
            return Some(None);
        } else if dims.iter().any(|d| *d < 0) && dims.iter().any(|d| *d > 0) {
            vec![-1; dims.len()]
        } else {
            dims
        };
        Some(Some(Self::arm_tensor(Some(shape), elem)))
    }

    fn shape<'a>(t: &Type<'a>) -> Option<Type<'a>> {
        let e = t.extended().filter(|e| e.name == "tosa.shape")?;
        let rank: i64 = e.inner()?.trim().parse().ok()?;
        Some(Self::arm_tensor(Some(vec![rank.max(1)]), Type::int(32)))
    }

    /// The conversion of `t`: `None` where it is not one of TOSA's, `Some(None)` where it has none
    pub fn convert<'a>(t: &Type<'a>) -> Option<Option<Type<'a>>> {
        match t {
            Type::Integer { .. } => Some(Some(Self::integer(t))),
            Type::Shaped(_) => Self::tensor(t),
            Type::Extended(_) => Self::shape(t).map(Some),
            _ => None,
        }
    }
}

/// The patterns of `tosa-to-spirv-tosa`
pub struct TosaToSpirvTosa;

#[patterns(converter, extra = TosaToSpirvTosa::extra, env: Attribute<'static>, opcodes: BTreeMap<String, i32>)]
impl TosaToSpirvTosa {
    fn extra<'p>(patterns: &mut ConversionPatterns<'p>, tc: usize, env: Attribute<'static>, opcodes: BTreeMap<String, i32>) {
        patterns.add_with(tc, FuncToGraph { env });
        if !opcodes.is_empty() {
            patterns.add_with(tc, CustomToMlCall { opcodes });
        }
    }

    /// A TOSA enum case (`#tosa.nan_mode<PROPAGATE>`) as the SPIR-V one of `name` (`<Propagate>`)
    fn case<'a>(a: &Attribute<'a>, name: &str) -> Attribute<'a> {
        let camel: String = a.inner().unwrap_or("").split('_').map(|w| {
            let mut cs = w.chars();
            cs.next().map(|c| { let mut w = String::from(c.to_ascii_uppercase()); w.push_str(&cs.as_str().to_ascii_lowercase()); w }).unwrap_or_default()
        }).collect();
        Attribute::dialect_with(name, camel)
    }

    fn nan<'a>(a: &Option<Attribute<'a>>) -> Attribute<'a> {
        match a {
            Some(a) => Self::case(a, "spirv.tosa_ext_nan_propagation_mode_type"),
            None => Attribute::dialect_with("spirv.tosa_ext_nan_propagation_mode_type", "Propagate"),
        }
    }

    fn flag<'a>(a: &Option<Attribute<'a>>) -> Attribute<'a> {
        a.clone().unwrap_or(Attribute::Bool(false))
    }

    /// An accumulator type as its `#spirv.tosa_ext_acc_type`
    fn acc<'a>(a: &Attribute<'a>) -> Option<Attribute<'a>> {
        let Attribute::Type(t) = a else { return None };
        let case = match t {
            Type::Integer { width: 32, .. } => "INT32",
            Type::Integer { width: 48, .. } => "INT48",
            Type::Float(mlirformat::FloatKind::F16) => "FP16",
            Type::Float(mlirformat::FloatKind::F32) => "FP32",
            _ => return None,
        };
        Some(Attribute::dialect_with("spirv.tosa_ext_acc_type", case))
    }

    /// `values` (a dense array) as an `i32` ARM tensor's dense elements
    fn i32_tensor<'a>(a: &Attribute<'a>) -> Attribute<'a> {
        let values = a.dense_values().unwrap_or_default();
        let n = values.len() as i64;
        let c = Const { ty: Type::tensor(&[n], Type::int(32)), values: values.iter().map(|v| Scalar::Int(mlirformat::ApInt::new(32, i128::from(*v)))).collect(), elements: true };
        Self::retyped(c.into(), TosaSpirvTypes::arm_tensor(Some(vec![n]), Type::int(32)))
    }

    /// Dense elements `a` typed `ty`
    fn retyped<'a>(a: Attribute<'a>, ty: Type<'a>) -> Attribute<'a> {
        match a {
            Attribute::Builtin { name, body, .. } => Attribute::Builtin { name, body, ty: Some(ty) },
            a => a,
        }
    }

    /// The shape and element type of an ARM tensor
    fn arm_parts<'a>(t: &Type<'a>) -> Option<(Option<Vec<i64>>, Type<'static>)> {
        match SpirvType::try_from(t).ok()? {
            SpirvType::TensorArm { shape, elem } => Some((shape, elem.owned())),
            _ => None,
        }
    }

    #[convert(func::Return)]
    fn tosa_spirv_outputs<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: func::Return<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let value_ty = cr.rw.body.types(&o);
        cr.replace_by(op, spirv::GraphOutputsARMOp { value: o, value_ty, ..Default::default() });
        true
    }

    #[convert(tosa::IdentityOp)]
    fn tosa_spirv_identity<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::IdentityOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        cr.replace_values(op, &o);
        true
    }

    #[convert(tosa::ConcatOp)]
    fn tosa_spirv_concat<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::ConcatOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let concat = |cr: &mut Cr<'_, 'a, '_>, inputs: Vec<ValueId>, ty: Type<'a>| spirv::TosaConcatOp { input1_ty: cr.rw.body.types(&inputs), input1: inputs, axis: t.axis.clone(), output: ty, ..Default::default() };
        if o.len() <= MAX_CONCAT_INPUTS {
            let new = concat(cr, o, output);
            cr.replace_by(op, new);
            return true;
        }
        let Some((Some(shape), elem)) = Self::arm_parts(&output) else { return false };
        let Ok(axis) = usize::try_from(t.axis.int().unwrap_or(-1)) else { return false };
        let (mut inputs, mut chunk) = (Vec::new(), shape.clone());
        chunk[axis] = 0;
        for (i, v) in o.iter().enumerate() {
            let Some((Some(s), _)) = Self::arm_parts(&cr.ty(*v)) else { return false };
            chunk[axis] = if s[axis] < 0 || chunk[axis] < 0 { -1 } else { chunk[axis] + s[axis] };
            inputs.push(*v);
            if inputs.len() != MAX_CONCAT_INPUTS || i == o.len() - 1 {
                continue;
            }
            cr.rw.set_before(op);
            let part = concat(cr, core::mem::take(&mut inputs), TosaSpirvTypes::arm_tensor(Some(chunk.clone()), elem.clone()));
            let v = cr.emit(part);
            inputs.push(v);
        }
        let new = concat(cr, inputs, output);
        cr.replace_by(op, new);
        true
    }

    /// The real and imaginary parts of `result`, a struct of two
    fn parts<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, result: ValueId, types: &[Type<'a>]) {
        let composite_ty = cr.ty(result);
        let parts: Vec<ValueId> = (0..2).map(|i| cr.emit(spirv::CompositeExtractOp { composite: result, indices: Attribute::int_array_of(32, &[i]), composite_ty: composite_ty.clone(), component: types[i as usize].clone(), ..Default::default() })).collect();
        cr.replace_values(op, &parts);
    }

    fn pair<'a>(cr: &Cr<'_, 'a, '_>, op: OpId) -> Option<(Vec<Type<'a>>, Type<'a>)> {
        let tc = cr.type_converter()?;
        let types = tc.convert_all(&cr.rw.body.types(&cr.rw.body[op].results))?;
        let members = types.iter().map(|t| SpirvMember { ty: t.clone(), offset: None, decorations: Vec::new() }).collect();
        Some((types, SpirvType::Struct { name: None, members: Some(members), decorations: Vec::new() }.into()))
    }

    #[convert(tosa::FFT2dOp)]
    fn tosa_spirv_fft2d<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::FFT2dOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some((types, output)) = Self::pair(cr, op) else { return false };
        cr.rw.set_before(op);
        let new = spirv::TosaFFT2DOp { input_real: o[0], input_imag: o[1], inverse: t.inverse.clone(), local_bound: Self::flag(&t.local_bound), input_real_ty: cr.ty(o[0]), input_imag_ty: cr.ty(o[1]), output, ..Default::default() };
        let r = cr.emit(new);
        Self::parts(cr, op, r, &types);
        true
    }

    #[convert(tosa::RFFT2dOp)]
    fn tosa_spirv_rfft2d<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::RFFT2dOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some((types, output)) = Self::pair(cr, op) else { return false };
        cr.rw.set_before(op);
        let new = spirv::TosaRFFT2DOp { input_real: o[0], local_bound: Self::flag(&t.local_bound), input_real_ty: cr.ty(o[0]), output, ..Default::default() };
        let r = cr.emit(new);
        Self::parts(cr, op, r, &types);
        true
    }

    /// A `tosa.const` or `tosa.const_shape` of `values`: a graph constant where it has an id,
    /// otherwise a `spirv.Constant` of its values converted
    fn constant<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, values: &Attribute<'a>) -> bool {
        let Some(output) = cr.converted_result(op) else { return false };
        if let Some(id @ Attribute::Int { .. }) = cr.rw.body[op].get(GRAPH_CONSTANT_ID) {
            cr.replace_by(op, spirv::GraphConstantARMOp { graph_constant_id: id, output, ..Default::default() });
            return true;
        }
        let Some((Some(shape), elem)) = Self::arm_parts(&output) else { return false };
        let Some(c) = Const::elements_attr(values) else { return false };
        let ty = Type::tensor(&shape, elem.clone());
        let source = c.ty.element_type().clone();
        let converted = if source == elem {
            Const { ty, ..c }
        } else {
            let Type::Integer { width, .. } = elem else { return false };
            if c.values.is_empty() && source == Type::Index {
                Const { ty, values: vec![Scalar::Int(mlirformat::ApInt::new(width, 1))], elements: true }
            } else {
                let Some(m) = c.map(ty, |s| Some(Scalar::Int(mlirformat::ApInt::new(width, s.int()?.signed())))) else { return false };
                m
            }
        };
        let value = Self::retyped(converted.into(), output.clone());
        cr.replace_by(op, spirv::ConstantOp { value, constant: output, ..Default::default() });
        true
    }

    #[convert(tosa::ConstOp)]
    fn tosa_spirv_const<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], t: tosa::ConstOp<'a>) -> bool {
        Self::constant(cr, op, &t.values)
    }

    #[convert(tosa::ConstShapeOp)]
    fn tosa_spirv_const_shape<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], t: tosa::ConstShapeOp<'a>) -> bool {
        Self::constant(cr, op, &t.values)
    }

    #[convert(tosa::AbsOp)]
    fn tosa_spirv_abs<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::AbsOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaAbsOp { input1: o[0], output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::AddOp)]
    fn tosa_spirv_add<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::AddOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaAddOp { input1: o[0], input2: o[1], input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::ArgMaxOp)]
    fn tosa_spirv_arg_max<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::ArgMaxOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaArgMaxOp { input: o[0], axis: t.axis.clone(), nan_mode: Self::nan(&t.nan_mode), input_ty: cr.ty(o[0]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::ArithmeticRightShiftOp)]
    fn tosa_spirv_arithmetic_right_shift<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::ArithmeticRightShiftOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaArithmeticRightShiftOp { input1: o[0], input2: o[1], round: t.round.clone(), input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::AvgPool2dOp)]
    fn tosa_spirv_avg_pool2d<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::AvgPool2dOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let Some(acc) = Self::acc(&t.acc_type) else { return false };
        let new = spirv::TosaAvgPool2DOp { input: o[0], input_zp: o[1], output_zp: o[2], kernel: Self::i32_tensor(&t.kernel), stride: Self::i32_tensor(&t.stride), pad: Self::i32_tensor(&t.pad), acc_type: acc, input_ty: cr.ty(o[0]), input_zp_ty: cr.ty(o[1]), output_zp_ty: cr.ty(o[2]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::BitwiseAndOp)]
    fn tosa_spirv_bitwise_and<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::BitwiseAndOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaBitwiseAndOp { input1: o[0], input2: o[1], input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::BitwiseNotOp)]
    fn tosa_spirv_bitwise_not<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::BitwiseNotOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaBitwiseNotOp { input1: o[0], output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::BitwiseOrOp)]
    fn tosa_spirv_bitwise_or<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::BitwiseOrOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaBitwiseOrOp { input1: o[0], input2: o[1], input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::BitwiseXorOp)]
    fn tosa_spirv_bitwise_xor<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::BitwiseXorOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaBitwiseXorOp { input1: o[0], input2: o[1], input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::CastOp)]
    fn tosa_spirv_cast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::CastOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaCastOp { input: o[0], input_ty: cr.ty(o[0]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::CeilOp)]
    fn tosa_spirv_ceil<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::CeilOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaCeilOp { input1: o[0], output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::ClampOp)]
    fn tosa_spirv_clamp<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::ClampOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaClampOp { input: o[0], min_val: t.min_val.clone(), max_val: t.max_val.clone(), nan_mode: Self::nan(&t.nan_mode), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::ClzOp)]
    fn tosa_spirv_clz<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::ClzOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaClzOp { input1: o[0], output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::Conv2DOp)]
    fn tosa_spirv_conv2_d<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::Conv2DOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let Some(acc) = Self::acc(&t.acc_type) else { return false };
        let new = spirv::TosaConv2DOp { input: o[0], weight: o[1], bias: o[2], input_zp: o[3], weight_zp: o[4], pad: Self::i32_tensor(&t.pad), stride: Self::i32_tensor(&t.stride), dilation: Self::i32_tensor(&t.dilation), acc_type: acc, local_bound: Self::flag(&t.local_bound), input_ty: cr.ty(o[0]), weight_ty: cr.ty(o[1]), bias_ty: cr.ty(o[2]), input_zp_ty: cr.ty(o[3]), weight_zp_ty: cr.ty(o[4]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::Conv3DOp)]
    fn tosa_spirv_conv3_d<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::Conv3DOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let Some(acc) = Self::acc(&t.acc_type) else { return false };
        let new = spirv::TosaConv3DOp { input: o[0], weight: o[1], bias: o[2], input_zp: o[3], weight_zp: o[4], pad: Self::i32_tensor(&t.pad), stride: Self::i32_tensor(&t.stride), dilation: Self::i32_tensor(&t.dilation), acc_type: acc, local_bound: Self::flag(&t.local_bound), input_ty: cr.ty(o[0]), weight_ty: cr.ty(o[1]), bias_ty: cr.ty(o[2]), input_zp_ty: cr.ty(o[3]), weight_zp_ty: cr.ty(o[4]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::CosOp)]
    fn tosa_spirv_cos<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::CosOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaCosOp { input1: o[0], output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::DepthwiseConv2DOp)]
    fn tosa_spirv_depthwise_conv2_d<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::DepthwiseConv2DOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let Some(acc) = Self::acc(&t.acc_type) else { return false };
        let new = spirv::TosaDepthwiseConv2DOp { input: o[0], weight: o[1], bias: o[2], input_zp: o[3], weight_zp: o[4], pad: Self::i32_tensor(&t.pad), stride: Self::i32_tensor(&t.stride), dilation: Self::i32_tensor(&t.dilation), acc_type: acc, local_bound: Self::flag(&t.local_bound), input_ty: cr.ty(o[0]), weight_ty: cr.ty(o[1]), bias_ty: cr.ty(o[2]), input_zp_ty: cr.ty(o[3]), weight_zp_ty: cr.ty(o[4]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::EqualOp)]
    fn tosa_spirv_equal<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::EqualOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaEqualOp { input1: o[0], input2: o[1], input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::ErfOp)]
    fn tosa_spirv_erf<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::ErfOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaErfOp { input: o[0], output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::ExpOp)]
    fn tosa_spirv_exp<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::ExpOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaExpOp { input1: o[0], output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::FloorOp)]
    fn tosa_spirv_floor<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::FloorOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaFloorOp { input1: o[0], output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::GatherOp)]
    fn tosa_spirv_gather<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::GatherOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaGatherOp { values: o[0], indices: o[1], values_ty: cr.ty(o[0]), indices_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::GreaterEqualOp)]
    fn tosa_spirv_greater_equal<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::GreaterEqualOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaGreaterEqualOp { input1: o[0], input2: o[1], input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::GreaterOp)]
    fn tosa_spirv_greater<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::GreaterOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaGreaterOp { input1: o[0], input2: o[1], input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::IntDivOp)]
    fn tosa_spirv_int_div<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::IntDivOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaIntDivOp { input1: o[0], input2: o[1], input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::LogOp)]
    fn tosa_spirv_log<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::LogOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaLogOp { input1: o[0], output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::LogicalAndOp)]
    fn tosa_spirv_logical_and<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::LogicalAndOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaLogicalAndOp { input1: o[0], input2: o[1], input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::LogicalLeftShiftOp)]
    fn tosa_spirv_logical_left_shift<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::LogicalLeftShiftOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaLogicalLeftShiftOp { input1: o[0], input2: o[1], input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::LogicalNotOp)]
    fn tosa_spirv_logical_not<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::LogicalNotOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaLogicalNotOp { input1: o[0], output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::LogicalOrOp)]
    fn tosa_spirv_logical_or<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::LogicalOrOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaLogicalOrOp { input1: o[0], input2: o[1], input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::LogicalRightShiftOp)]
    fn tosa_spirv_logical_right_shift<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::LogicalRightShiftOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaLogicalRightShiftOp { input1: o[0], input2: o[1], input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::LogicalXorOp)]
    fn tosa_spirv_logical_xor<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::LogicalXorOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaLogicalXorOp { input1: o[0], input2: o[1], input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::MatMulOp)]
    fn tosa_spirv_mat_mul<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::MatMulOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaMatMulOp { a: o[0], b: o[1], a_zp: o[2], b_zp: o[3], a_ty: cr.ty(o[0]), b_ty: cr.ty(o[1]), a_zp_ty: cr.ty(o[2]), b_zp_ty: cr.ty(o[3]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::MaxPool2dOp)]
    fn tosa_spirv_max_pool2d<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::MaxPool2dOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaMaxPool2DOp { input: o[0], kernel: Self::i32_tensor(&t.kernel), stride: Self::i32_tensor(&t.stride), pad: Self::i32_tensor(&t.pad), nan_mode: Self::nan(&t.nan_mode), input_ty: cr.ty(o[0]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::MaximumOp)]
    fn tosa_spirv_maximum<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::MaximumOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaMaximumOp { input1: o[0], input2: o[1], nan_mode: Self::nan(&t.nan_mode), input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::MinimumOp)]
    fn tosa_spirv_minimum<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::MinimumOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaMinimumOp { input1: o[0], input2: o[1], nan_mode: Self::nan(&t.nan_mode), input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::MulOp)]
    fn tosa_spirv_mul<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::MulOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaMulOp { input1: o[0], input2: o[1], shift: o[2], input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), shift_ty: cr.ty(o[2]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::NegateOp)]
    fn tosa_spirv_negate<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::NegateOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaNegateOp { input1: o[0], input1_zp: o[1], output_zp: o[2], input1_zp_ty: cr.ty(o[1]), output_zp_ty: cr.ty(o[2]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::PadOp)]
    fn tosa_spirv_pad<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::PadOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaPadOp { input1: o[0], padding: o[1], pad_const: o[2], input1_ty: cr.ty(o[0]), padding_ty: cr.ty(o[1]), pad_const_ty: cr.ty(o[2]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::PowOp)]
    fn tosa_spirv_pow<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::PowOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaPowOp { input1: o[0], input2: o[1], input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::ReciprocalOp)]
    fn tosa_spirv_reciprocal<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::ReciprocalOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaReciprocalOp { input1: o[0], output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::ReduceAllOp)]
    fn tosa_spirv_reduce_all<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::ReduceAllOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaReduceAllOp { input: o[0], axis: t.axis.clone(), input_ty: cr.ty(o[0]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::ReduceAnyOp)]
    fn tosa_spirv_reduce_any<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::ReduceAnyOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaReduceAnyOp { input: o[0], axis: t.axis.clone(), input_ty: cr.ty(o[0]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::ReduceMaxOp)]
    fn tosa_spirv_reduce_max<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::ReduceMaxOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaReduceMaxOp { input: o[0], axis: t.axis.clone(), nan_mode: Self::nan(&t.nan_mode), input_ty: cr.ty(o[0]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::ReduceMinOp)]
    fn tosa_spirv_reduce_min<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::ReduceMinOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaReduceMinOp { input: o[0], axis: t.axis.clone(), nan_mode: Self::nan(&t.nan_mode), input_ty: cr.ty(o[0]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::ReduceProductOp)]
    fn tosa_spirv_reduce_product<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::ReduceProductOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaReduceProductOp { input: o[0], axis: t.axis.clone(), input_ty: cr.ty(o[0]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::ReduceSumOp)]
    fn tosa_spirv_reduce_sum<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::ReduceSumOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaReduceSumOp { input: o[0], axis: t.axis.clone(), input_ty: cr.ty(o[0]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::RescaleOp)]
    fn tosa_spirv_rescale<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::RescaleOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaRescaleOp { input: o[0], multiplier: o[1], shift: o[2], input_zp: o[3], output_zp: o[4], scale32: t.scale32.clone(), rounding_mode: Self::case(&t.rounding_mode, "spirv.tosa_ext_rounding_mode_type"), per_channel: t.per_channel.clone(), input_unsigned: t.input_unsigned.clone(), output_unsigned: t.output_unsigned.clone(), input_ty: cr.ty(o[0]), multiplier_ty: cr.ty(o[1]), shift_ty: cr.ty(o[2]), input_zp_ty: cr.ty(o[3]), output_zp_ty: cr.ty(o[4]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::ReshapeOp)]
    fn tosa_spirv_reshape<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::ReshapeOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaReshapeOp { input1: o[0], shape: o[1], input1_ty: cr.ty(o[0]), shape_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::ResizeOp)]
    fn tosa_spirv_resize<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::ResizeOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaResizeOp { input: o[0], scale: o[1], offset: o[2], border: o[3], mode: Self::case(&t.mode, "spirv.tosa_ext_resize_mode_type"), input_ty: cr.ty(o[0]), scale_ty: cr.ty(o[1]), offset_ty: cr.ty(o[2]), border_ty: cr.ty(o[3]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::ReverseOp)]
    fn tosa_spirv_reverse<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::ReverseOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaReverseOp { input1: o[0], axis: t.axis.clone(), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::RsqrtOp)]
    fn tosa_spirv_rsqrt<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::RsqrtOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaRsqrtOp { input1: o[0], output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::ScatterOp)]
    fn tosa_spirv_scatter<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::ScatterOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaScatterOp { values_in: o[0], indices: o[1], input: o[2], indices_ty: cr.ty(o[1]), input_ty: cr.ty(o[2]), values_out: output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::SelectOp)]
    fn tosa_spirv_select<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::SelectOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaSelectOp { condition: o[0], true_value: o[1], false_value: o[2], condition_ty: cr.ty(o[0]), true_value_ty: cr.ty(o[1]), false_value_ty: cr.ty(o[2]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::SigmoidOp)]
    fn tosa_spirv_sigmoid<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::SigmoidOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaSigmoidOp { input: o[0], output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::SinOp)]
    fn tosa_spirv_sin<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::SinOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaSinOp { input1: o[0], output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::SliceOp)]
    fn tosa_spirv_slice<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::SliceOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaSliceOp { input1: o[0], start: o[1], size: o[2], input1_ty: cr.ty(o[0]), start_ty: cr.ty(o[1]), size_ty: cr.ty(o[2]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::SubOp)]
    fn tosa_spirv_sub<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::SubOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaSubOp { input1: o[0], input2: o[1], input1_ty: cr.ty(o[0]), input2_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::TableOp)]
    fn tosa_spirv_table<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::TableOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaTableOp { input1: o[0], table: o[1], input1_ty: cr.ty(o[0]), table_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::TanhOp)]
    fn tosa_spirv_tanh<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::TanhOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaTanhOp { input: o[0], output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::TileOp)]
    fn tosa_spirv_tile<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: tosa::TileOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaTileOp { input1: o[0], multiples: o[1], input1_ty: cr.ty(o[0]), multiples_ty: cr.ty(o[1]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::TransposeConv2DOp)]
    fn tosa_spirv_transpose_conv2_d<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::TransposeConv2DOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let Some(acc) = Self::acc(&t.acc_type) else { return false };
        let new = spirv::TosaTransposeConv2DOp { input: o[0], weight: o[1], bias: o[2], input_zp: o[3], weight_zp: o[4], out_pad: Self::i32_tensor(&t.out_pad), stride: Self::i32_tensor(&t.stride), acc_type: acc, local_bound: Self::flag(&t.local_bound), input_ty: cr.ty(o[0]), weight_ty: cr.ty(o[1]), bias_ty: cr.ty(o[2]), input_zp_ty: cr.ty(o[3]), weight_zp_ty: cr.ty(o[4]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(tosa::TransposeOp)]
    fn tosa_spirv_transpose<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], t: tosa::TransposeOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let Some(output) = cr.converted_result(op) else { return false };
        let new = spirv::TosaTransposeOp { input1: o[0], perms: Self::i32_tensor(&t.perms), input1_ty: cr.ty(o[0]), output, ..Default::default() };
        cr.replace_by(op, new);
        true
    }
}

/// `func.func` as a `spirv.module` holding it as its entry point `spirv.ARM.Graph`
pub struct FuncToGraph {
    env: Attribute<'static>,
}

impl FuncToGraph {
    fn dicts<'a>(attrs: &Option<Attribute<'a>>, n: usize) -> Vec<Vec<NamedAttr<'a>>> {
        (0..n).map(|i| match attrs.as_ref().and_then(|a| a.dict_at(i)) {
            Some(Attribute::Dict(d)) => d.clone(),
            _ => Vec::new(),
        }).collect()
    }

    /// The interface ABI of each of `dicts`: the GraphARM one given, else the SPIR-V one, else
    /// descriptor set 0 at binding `first + i`
    fn normalize<'a>(dicts: &mut [Vec<NamedAttr<'a>>], first: usize) {
        for (i, d) in dicts.iter_mut().enumerate() {
            let find = |name: &str| d.iter().find(|a| a.name == name).and_then(|a| a.value.clone());
            let abi = find(GRAPH_ABI).or_else(|| find(SPIRV_ABI)).unwrap_or_else(|| Attribute::dialect_with(SPIRV_ABI, format_args!("(0, {})", first + i)));
            d.retain(|a| a.name != GRAPH_ABI && a.name != SPIRV_ABI);
            d.push(NamedAttr { name: SPIRV_ABI.into(), value: Some(abi) });
            d.sort_by(|x, y| x.name.cmp(&y.name));
        }
    }

    fn go<'a>(&self, cr: &mut Cr<'_, 'a, '_>, op: OpId) -> bool {
        let Some(f) = cr.rw.body[op].typed::<func::FuncOp<'a>>().cloned() else { return false };
        let Type::Function(fty) = &f.function_type else { return false };
        let Some(tc) = cr.type_converter() else { return false };
        let mut sig = SignatureConversion::new(fty.inputs.len());
        for (i, t) in fty.inputs.iter().enumerate() {
            let Some(c) = tc.convert(t) else {
                cr.rw.body.emit_error(op, "failed to convert function argument types");
                return false;
            };
            sig.add_inputs(i, vec![c]);
        }
        let Some(results) = tc.convert_all(&fty.results) else {
            cr.rw.body.emit_error(op, "failed to convert function result types");
            return false;
        };
        let (n_in, n_out) = (fty.inputs.len(), fty.results.len());
        let mut args = Self::dicts(&f.arg_attrs, n_in);
        let mut res = Self::dicts(&f.res_attrs, n_out);
        Self::normalize(&mut args, 0);
        Self::normalize(&mut res, n_in);
        let mut copied = cr.rw.body[op].attributes();
        copied.retain(|a| a.name != "entry_point");
        if let Some(v) = &f.sym_visibility {
            copied.push(NamedAttr { name: "sym_visibility".into(), value: Some(Attribute::str(v)) });
        }
        if f.no_inline {
            copied.push(NamedAttr { name: "no_inline".into(), value: None });
        }
        let graph_ty = Type::Function(alloc::boxed::Box::new(FunctionType { inputs: sig.converted_types().to_vec(), results }));
        cr.rw.set_before(op);
        let region = cr.rw.new_region();
        let module = spirv::ModuleOp {
            addressing_model: Attribute::dialect_with("spirv.addressing_model", "Logical"),
            memory_model: Attribute::dialect_with("spirv.memory_model", "Vulkan"),
            sym_name: Some(Attribute::str(&alloc::format!("_spirv_tosa_{}", f.sym_name))),
            region,
            ..Default::default()
        };
        let env = self.env.clone();
        let module = cr.rw.emit_with(alloc::boxed::Box::new(module), |b, m| {
            b[m].set("spirv.target_env", env);
            let r = b.add_region(m);
            b.add_block(r, &[]);
        });
        let block = cr.rw.body[cr.rw.body[module].regions()[0]].blocks[0];
        cr.rw.set_end(block);
        let body = cr.rw.new_region();
        let graph = spirv::GraphARMOp {
            function_type: Attribute::Type(graph_ty),
            arg_attrs: Attribute::dicts(args),
            res_attrs: Attribute::dicts(res),
            entry_point: Some(Attribute::Bool(true)),
            sym_name: Attribute::str(&f.sym_name),
            body,
            ..Default::default()
        };
        let graph = cr.rw.emit_with(alloc::boxed::Box::new(graph), |b, g| {
            for a in copied {
                b[g].set(&a.name, a.value.unwrap_or(Attribute::Unit));
            }
            b.add_region(g);
        });
        let into = cr.rw.body[graph].regions()[0];
        cr.inline_region(f.body, into, None);
        let Some(current) = cr.current else { return false };
        if cr.convert_region_types(into, current, Some(&sig)).is_none() {
            cr.rw.body.emit_error(op, "failed to convert function regions");
            return false;
        }
        cr.erase(op);
        true
    }
}

impl ConversionPattern for FuncToGraph {
    fn name(&self) -> &str {
        "FuncToGraph"
    }

    fn root(&self) -> Option<core::any::TypeId> {
        Some(crate::op_key!(func::FuncOp))
    }

    fn rewrite(&self, cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>]) -> bool {
        self.go(cr, op)
    }
}

/// A `tosa.custom` of a mapped domain as a `spirv.ExperimentalML.Call` of its opcode
pub struct CustomToMlCall {
    opcodes: BTreeMap<String, i32>,
}

impl CustomToMlCall {
    /// `s` as a constant `i8` array, a NUL where it is empty
    fn bytes<'a>(cr: &mut Cr<'_, 'a, '_>, s: &Attribute<'a>) -> ValueId {
        let mut bytes = match s {
            Attribute::Str { lit, .. } => crate::unescape(lit),
            _ => Vec::new(),
        };
        if bytes.is_empty() {
            bytes.push(0);
        }
        let ty = SpirvType::array(bytes.len() as u32, Type::int(8), 0);
        let value = Attribute::Array(bytes.iter().map(|b| Attribute::of_int(i128::from(*b), Type::int(8))).collect());
        cr.emit(spirv::ConstantOp { value, constant: ty, ..Default::default() })
    }

    fn go<'a>(&self, cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some(t) = cr.rw.body[op].typed::<tosa::CustomOp<'a>>().cloned() else { return false };
        let domain = match &t.domain_name {
            Attribute::Str { lit, .. } => String::from_utf8_lossy(&crate::unescape(lit)).into_owned(),
            _ => return false,
        };
        let Some(&opcode) = self.opcodes.get(&domain) else { return false };
        if t.output_list.is_empty() {
            cr.rw.body.emit_error(op, "with mapped domain requires at least one result");
            return false;
        }
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(types) = cr.type_converter().and_then(|tc| tc.convert_all(&t.output_list)) else { return false };
        let output = if let [one] = &types[..] {
            one.clone()
        } else {
            let members = types.iter().map(|t| SpirvMember { ty: t.clone(), offset: None, decorations: Vec::new() }).collect();
            SpirvType::Struct { name: None, members: Some(members), decorations: Vec::new() }.into()
        };
        cr.rw.set_before(op);
        let mut parameters = vec![Self::bytes(cr, &t.operator_name), Self::bytes(cr, &t.implementation_attrs)];
        parameters.extend(ops);
        let parameters_ty = cr.rw.body.types(&parameters);
        let call = cr.emit(spirv::ExperimentalMLCallOp { parameters, opcode: Attribute::i32(i64::from(opcode)), parameters_ty, output: output.clone(), ..Default::default() });
        if types.len() == 1 {
            cr.replace_values(op, &[call]);
            return true;
        }
        let parts: Vec<ValueId> = types.iter().enumerate().map(|(i, ty)| cr.emit(spirv::CompositeExtractOp { composite: call, indices: Attribute::int_array_of(32, &[i as i64]), composite_ty: output.clone(), component: ty.clone(), ..Default::default() })).collect();
        cr.replace_values(op, &parts);
        true
    }
}

impl ConversionPattern for CustomToMlCall {
    fn name(&self) -> &str {
        "CustomToMlCall"
    }

    fn root(&self) -> Option<core::any::TypeId> {
        Some(crate::op_key!(tosa::CustomOp))
    }

    fn rewrite(&self, cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        self.go(cr, op, operands)
    }
}
