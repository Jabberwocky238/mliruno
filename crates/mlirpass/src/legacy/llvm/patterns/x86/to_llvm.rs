use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Attribute, Const, FloatKind, Scalar, Shaped, Type};

use crate::patterns;

use crate::{ConversionRewriter, LlvmOptions, MemrefLayout, MemrefToLlvm, OpId, TypeConverter, ValueId};
use crate::prelude::*;
use mlirformat::{llvm, x86};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct X86ToLlvm;

impl X86ToLlvm {
    pub fn convert_tiles(tc: &mut TypeConverter<'_>) {
        tc.conversion(|t| match t {
            Type::Extended(e) if e.name == "x86.amx.tile" => Some(Some(vec![LlvmType::X86Amx.into()])),
            _ => None,
        });
    }

    fn bits(t: &Type<'_>) -> Option<u64> {
        Some(t.element_count()? as u64 * u64::from(t.element_type().bit_width()?))
    }

    fn ty<'a>(cr: &Cr<'_, 'a, '_>, v: ValueId) -> Type<'a> {
        cr.rw.body[v].ty.clone()
    }

    fn suffix(t: &Type<'_>) -> Option<String> {
        Some(format!(".{}", Self::bits(t)?))
    }

    fn pspd(t: &Type<'_>) -> &'static str {
        if *t.element_type() == Type::Float(FloatKind::F32) { "ps" } else { "pd" }
    }

    fn half(t: &Type<'_>, bf: &str, f: &str) -> String {
        match t.element_type() {
            Type::Float(FloatKind::BF16) => String::from(bf),
            Type::Float(FloatKind::F16) => String::from(f),
            _ => String::new(),
        }
    }

    fn operand<'a>(cr: &Cr<'_, 'a, '_>, op: OpId, i: usize) -> Type<'a> {
        cr.rw.body[cr.rw.body[op].operands()[i]].ty.clone()
    }

    fn result<'a>(cr: &Cr<'_, 'a, '_>, op: OpId) -> Type<'a> {
        cr.rw.body[cr.rw.body[op].results[0]].ty.clone()
    }

    fn int<'a>(cr: &mut Cr<'_, 'a, '_>, width: u32, v: i128) -> ValueId {
        cr.llvm_constant(Attribute::integer(v, Type::int(width)), Type::int(width))
    }

    fn with_tile<R>(tile: &Type<'_>, f: impl FnOnce(&Type<'_>) -> Option<R>) -> Option<R> {
        let Type::Extended(e) = tile else { return None };
        let vector = format!("vector<{}>", e.body.as_deref()?.trim_matches(['<', '>']));
        mlirformat::Parser::read(&vector, |p| p.ty()).ok().and_then(|t| f(&t))
    }

    fn tile_sizes(cr: &mut Cr<'_, '_, '_>, tile: &Type<'_>) -> Option<[ValueId; 2]> {
        let (rows, cols) = Self::with_tile(tile, |t| Some((t.dims()?[0], t.dims()?[1] * i64::from(t.element_type().bit_width()? / 8))))?;
        Some([Self::int(cr, 16, i128::from(rows)), Self::int(cr, 16, i128::from(cols))])
    }

    fn stride_bytes(cr: &mut Cr<'_, '_, '_>, s: &Shaped<'_>, stride: ValueId) -> Option<ValueId> {
        let scale = Self::int(cr, 64, i128::from(s.elem.bit_width()? / 8));
        Some(cr.emit(llvm::MulOp { lhs: scale, rhs: stride, res: Type::int(64), ..Default::default() }))
    }

    fn infer_stride(cr: &mut Cr<'_, '_, '_>, s: &Shaped<'_>, desc: ValueId) -> Option<ValueId> {
        let rank = s.shape.as_ref()?.len();
        let (strides, _) = s.strides_and_offset()?;
        let pre = rank.checked_sub(2)?;
        if strides[pre] == mlirformat::Dim::DYNAMIC {
            let st = cr.extract(desc, &[4, pre as i64]);
            return Self::stride_bytes(cr, s, st);
        }
        let bytes = i128::from(s.elem.bit_width()? / 8);
        Some(Self::int(cr, 64, i128::from(strides[pre]) * bytes))
    }

    fn transfer(cr: &mut Cr<'_, '_, '_>, op: OpId, ops: &[ValueId], opts: LlvmOptions, store: bool) -> Option<Vec<ValueId>> {
        let b = &cr.rw.body;
        let segs = crate::llvm::targets::operand_segments(b, op)?;
        let mem = b[b[op].operands()[0]].ty.clone();
        let tile = if store { b[b[op].operands()[1 + segs[1]]].ty.clone() } else { b[b[op].results[0]].ty.clone() };
        let Type::Shaped(s) = mem else { return None };
        let indices = ops[1..1 + segs[1]].to_vec();
        let stride = ops.get(1 + segs[1] + usize::from(store)).copied().filter(|_| segs.last().is_some_and(|n| *n == 1));
        let mut out = Vec::from(Self::tile_sizes(cr, &tile)?);
        out.push(MemrefToLlvm::strided_ptr(cr, opts, &s, ops[0], &indices, 0)?);
        out.push(match stride {
            Some(st) => Self::stride_bytes(cr, &s, st)?,
            None => Self::infer_stride(cr, &s, ops[0])?,
        });
        if store {
            out.push(ops[1 + segs[1]]);
        }
        Some(out)
    }
}

#[patterns(converter, options = LlvmOptions)]
impl X86ToLlvm {
    #[convert(x86::MaskCompressOp)]
    fn mask_compress<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, compress: x86::MaskCompressOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let ty = Self::ty(cr, ops[1]);
        let src = match ops.get(2) {
            Some(s) => *s,
            None => {
                let value = compress.constant_src.unwrap_or_else(|| {
                    let zero = match ty.element_type() {
                        Type::Float(k) => Scalar::Float(mlirformat::ApFloat::from_f64(*k, 0.0).expect("a float")),
                        e => Scalar::Int(mlirformat::ApInt::zero(e.bit_width().unwrap_or(32))),
                    };
                    Const::splat(zero, ty.clone()).into()
                });
                cr.llvm_constant(value, ty)
            }
        };
        Self::intrinsic_call(cr, op, "llvm.x86.avx512.mask.compress", vec![ops[1], src, ops[0]])
    }

    #[convert(x86::MaskRndScaleOp)]
    fn mask_rndscale<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: x86::MaskRndScaleOp<'a>) -> bool {
        let t = Self::operand(cr, op, 0);
        Self::plain(cr, op, operands, Self::suffix(&t).map(|s| format!("llvm.x86.avx512.mask.rndscale.{}{s}", Self::pspd(&t))))
    }

    #[convert(x86::MaskScaleFOp)]
    fn mask_scalef<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: x86::MaskScaleFOp<'a>) -> bool {
        let t = Self::operand(cr, op, 0);
        Self::plain(cr, op, operands, Self::suffix(&t).map(|s| format!("llvm.x86.avx512.mask.scalef.{}{s}", Self::pspd(&t))))
    }

    #[convert(x86::Vp2IntersectOp)]
    fn vp2intersect<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: x86::Vp2IntersectOp<'a>) -> bool {
        let t = Self::operand(cr, op, 0);
        let dq = if *t.element_type() == Type::int(32) { "d" } else { "q" };
        Self::plain(cr, op, operands, Self::suffix(&t).map(|s| format!("llvm.x86.avx512.vp2intersect.{dq}{s}")))
    }

    #[convert(x86::DotBF16Op)]
    fn dot_bf16<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: x86::DotBF16Op<'a>) -> bool {
        let t = Self::operand(cr, op, 0);
        Self::plain(cr, op, operands, Self::suffix(&t).map(|s| format!("llvm.x86.avx512bf16.dpbf16ps{s}")))
    }

    #[convert(x86::CvtPackedF32ToBF16Op)]
    fn cvt_f32_to_bf16<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: x86::CvtPackedF32ToBF16Op<'a>) -> bool {
        let t = Self::operand(cr, op, 0);
        Self::plain(cr, op, operands, Self::suffix(&t).map(|s| format!("llvm.x86.avx512bf16.cvtneps2bf16{s}")))
    }

    #[convert(x86::AVX10DotInt8Op)]
    fn avx10_dot_i8<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: x86::AVX10DotInt8Op<'a>) -> bool {
        Self::plain(cr, op, operands, Some(String::from("llvm.x86.avx10.vpdpbssd.512")))
    }

    #[convert(x86::RsqrtOp)]
    fn rsqrt<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: x86::RsqrtOp<'a>) -> bool {
        Self::plain(cr, op, operands, Some(String::from("llvm.x86.avx.rsqrt.ps.256")))
    }

    #[convert(x86::DotOp)]
    fn dot<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: x86::DotOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let scale = Self::int(cr, 8, -1);
        Self::intrinsic_call(cr, op, "llvm.x86.avx.dp.ps.256", vec![ops[0], ops[1], scale])
    }

    #[convert(x86::DotInt8Op)]
    fn dot_i8<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: x86::DotInt8Op<'a>) -> bool {
        let t = Self::operand(cr, op, 0);
        Self::plain(cr, op, operands, Self::suffix(&t).map(|s| format!("llvm.x86.avx2.vpdpbssd{s}")))
    }

    #[convert(x86::BcstToPackedF32Op)]
    fn bcst_to_f32<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], opts: LlvmOptions, _: x86::BcstToPackedF32Op<'a>) -> bool {
        Self::from_buffer(cr, op, operands, opts, ("vbcstnebf162ps", "vbcstnesh2ps"))
    }

    #[convert(x86::CvtPackedEvenIndexedToF32Op)]
    fn cvt_even_to_f32<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], opts: LlvmOptions, _: x86::CvtPackedEvenIndexedToF32Op<'a>) -> bool {
        Self::from_buffer(cr, op, operands, opts, ("vcvtneebf162ps", "vcvtneeph2ps"))
    }

    #[convert(x86::CvtPackedOddIndexedToF32Op)]
    fn cvt_odd_to_f32<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], opts: LlvmOptions, _: x86::CvtPackedOddIndexedToF32Op<'a>) -> bool {
        Self::from_buffer(cr, op, operands, opts, ("vcvtneobf162ps", "vcvtneoph2ps"))
    }

    #[convert(x86::TileZeroOp)]
    fn tile_zero<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: x86::TileZeroOp<'a>) -> bool {
        if Cr::one_to_one(operands).is_none() {
            return false;
        }
        let t = Self::result(cr, op);
        let Some(sizes) = Self::tile_sizes(cr, &t) else { return false };
        Self::intrinsic_call(cr, op, "llvm.x86.tilezero.internal", Vec::from(sizes))
    }

    #[convert(x86::TileLoadOp)]
    fn tile_load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], opts: LlvmOptions, _: x86::TileLoadOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(args) = Self::transfer(cr, op, &ops, opts, false) else { return false };
        Self::intrinsic_call(cr, op, "llvm.x86.tileloadd64.internal", args)
    }

    #[convert(x86::TileStoreOp)]
    fn tile_store<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], opts: LlvmOptions, _: x86::TileStoreOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(args) = Self::transfer(cr, op, &ops, opts, true) else { return false };
        Self::intrinsic_call(cr, op, "llvm.x86.tilestored64.internal", args)
    }

    #[convert(x86::TileMulFOp)]
    fn tile_mulf<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: x86::TileMulFOp<'a>) -> bool {
        let elem = |i: usize| Self::with_tile(&Self::operand(cr, op, i), |t| match t.element_type() {
            Type::Float(k) => Some(*k),
            _ => None,
        });
        let (Some(lhs), Some(rhs)) = (elem(0), elem(1)) else { return false };
        let fp8 = |k: FloatKind| if k == FloatKind::F8E4M3FN { "b" } else { "h" };
        let kind = match lhs {
            FloatKind::F16 => String::from("fp16"),
            FloatKind::BF16 => String::from("bf16"),
            FloatKind::F8E4M3FN | FloatKind::F8E5M2 if lhs == rhs => format!("{}f8", fp8(lhs)),
            FloatKind::F8E4M3FN | FloatKind::F8E5M2 => format!("{}{}f8", fp8(lhs), fp8(rhs)),
            _ => String::new(),
        };
        Self::tile_mul(cr, op, operands, &format!("llvm.x86.tdp{kind}ps.internal"))
    }

    #[convert(x86::TileMulIOp)]
    fn tile_muli<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, mul: x86::TileMulIOp<'a>) -> bool {
        let su = |zext: bool| if zext { "u" } else { "s" };
        Self::tile_mul(cr, op, operands, &format!("llvm.x86.tdpb{}{}d.internal", su(mul.is_zext_lhs), su(mul.is_zext_rhs)))
    }
}

impl X86ToLlvm {
    /// The intrinsic `name` called with the op's operands as they are
    fn plain(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], name: Option<String>) -> bool {
        let (Some(ops), Some(name)) = (Cr::one_to_one(operands), name) else { return false };
        Self::intrinsic_call(cr, op, &name, ops)
    }

    /// An op reading a memref (its operand) into packed f32: `names` is the intrinsic stem for
    /// bf16 and for f16 elements, the result's bit count completing the name
    fn from_buffer(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], opts: LlvmOptions, names: (&str, &str)) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let (src, res) = (Self::operand(cr, op, 0), Self::result(cr, op));
        let Some(bits) = Self::bits(&res) else { return false };
        let name = format!("llvm.x86.{}{bits}", Self::half(&src, names.0, names.1));
        let Type::Shaped(s) = src else { return false };
        let Some(ptr) = MemrefToLlvm::buffer_ptr(cr, opts, &s, ops[0]) else { return false };
        Self::intrinsic_call(cr, op, &name, vec![ptr])
    }

    /// An AMX tile multiply: the tile shapes go first
    fn tile_mul(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], name: &str) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let (lt, rt) = (Self::operand(cr, op, 0), Self::operand(cr, op, 1));
        let (Some(a), Some(b)) = (Self::tile_sizes(cr, &lt), Self::tile_sizes(cr, &rt)) else { return false };
        Self::intrinsic_call(cr, op, name, vec![a[0], b[1], a[1], ops[2], ops[0], ops[1]])
    }

    fn intrinsic_call(cr: &mut Cr<'_, '_, '_>, op: OpId, name: &str, args: Vec<ValueId>) -> bool {
        if !args.iter().all(|v| LlvmType::compatible(&cr.rw.body[*v].ty)) {
            return false;
        }
        let results = cr.rw.body[op].results.clone();
        let Some(tc) = cr.type_converter() else { return false };
        let Some(types) = results.iter().map(|r| tc.convert(&cr.rw.body[*r].ty)).collect::<Option<Vec<_>>>() else { return false };
        let packed = match &types[..] {
            [] => None,
            [t] => Some(t.clone()),
            ts => Some(LlvmType::literal(ts.to_vec())),
        };
        let attrs = cr.rw.body[op].all_attrs().into_iter().filter(|a| a.name != "operandSegmentSizes").collect();
        let call = cr.rw.emit(llvm::CallIntrinsicOp {
            args_ty: cr.rw.body.types(&args),
            args,
            intrin: Attribute::str(name),
            op_bundle_sizes: Attribute::dense_i32::<i32>(&[]),
            results: packed.into_iter().collect(),
            attrs,
            ..Default::default()
        });
        if results.len() <= 1 {
            let rs = cr.rw.body[call].results.clone();
            cr.replace_values(op, &rs);
            return true;
        }
        let packed = cr.rw.body[call].results[0];
        let parts: Vec<ValueId> = (0..results.len()).map(|i| cr.extract(packed, &[i as i64])).collect();
        cr.replace_values(op, &parts);
        true
    }
}
