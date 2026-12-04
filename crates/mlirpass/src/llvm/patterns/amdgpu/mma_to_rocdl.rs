use alloc::vec;
use alloc::vec::Vec;
use mlirformat::amdgpu;

use mlirformat::{Attribute, FloatKind, ShapedKind, Type};

use super::cvt_to_rocdl::Small;
use crate::patterns;
use super::mma_make::{mma, MakeMma, MmaAttrs};
use crate::{AmdChipset, AmdgpuRocdlOptions, ConversionRewriter, OpId, ValueId};
use crate::prelude::*;
use mlirformat::llvm;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

const GFX908: AmdChipset = AmdChipset::new(9, 0, 8);
const GFX90A: AmdChipset = AmdChipset::new(9, 0, 0xa);
const GFX942: AmdChipset = AmdChipset::new(9, 4, 2);
const GFX950: AmdChipset = AmdChipset::new(9, 5, 0);
const GFX1250: AmdChipset = AmdChipset::new(12, 5, 0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum El {
    F32,
    F16,
    Bf16,
    F64,
    I4,
    I8,
    I32,
    Fp8,
    Bf8,
}

impl El {
    fn of(t: &Type<'_>, small: impl Fn(&Type<'_>) -> Option<Small>) -> Option<Self> {
        Some(match t.element_type() {
            Type::Float(FloatKind::F32) => El::F32,
            Type::Float(FloatKind::F16) => El::F16,
            Type::Float(FloatKind::BF16) => El::Bf16,
            Type::Float(FloatKind::F64) => El::F64,
            Type::Integer { width: 4, .. } => El::I4,
            Type::Integer { width: 8, .. } => El::I8,
            Type::Integer { width: 32, .. } => El::I32,
            e => match small(e)? {
                Small::Fp8 => El::Fp8,
                Small::Bf8 => El::Bf8,
                Small::Fp4 => return None,
            },
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Since {
    Any,
    Chip(AmdChipset),
    Xf32,
}

const MFMA: &[(El, El, [u32; 4], Since, MakeMma)] = &[
    (El::F32, El::F32, [32, 32, 4, 1], Since::Xf32, mma!(mfma_f32_32x32x4_xf32)),
    (El::F32, El::F32, [16, 16, 8, 1], Since::Xf32, mma!(mfma_f32_16x16x8_xf32)),
    (El::F32, El::F32, [32, 32, 1, 2], Since::Any, mma!(mfma_f32_32x32x1f32)),
    (El::F32, El::F32, [16, 16, 1, 4], Since::Any, mma!(mfma_f32_16x16x1f32)),
    (El::F32, El::F32, [4, 4, 1, 16], Since::Any, mma!(mfma_f32_4x4x1f32)),
    (El::F32, El::F32, [32, 32, 2, 1], Since::Any, mma!(mfma_f32_32x32x2f32)),
    (El::F32, El::F32, [16, 16, 4, 1], Since::Any, mma!(mfma_f32_16x16x4f32)),
    (El::F16, El::F32, [32, 32, 16, 1], Since::Chip(GFX950), mma!(mfma_f32_32x32x16_f16)),
    (El::F16, El::F32, [16, 16, 32, 1], Since::Chip(GFX950), mma!(mfma_f32_16x16x32_f16)),
    (El::F16, El::F32, [32, 32, 4, 2], Since::Any, mma!(mfma_f32_32x32x4f16)),
    (El::F16, El::F32, [16, 16, 4, 4], Since::Any, mma!(mfma_f32_16x16x4f16)),
    (El::F16, El::F32, [4, 4, 4, 16], Since::Any, mma!(mfma_f32_4x4x4f16)),
    (El::F16, El::F32, [32, 32, 8, 1], Since::Any, mma!(mfma_f32_32x32x8f16)),
    (El::F16, El::F32, [16, 16, 16, 1], Since::Any, mma!(mfma_f32_16x16x16f16)),
    (El::Bf16, El::F32, [32, 32, 16, 1], Since::Chip(GFX950), mma!(mfma_f32_32x32x16_bf16)),
    (El::Bf16, El::F32, [16, 16, 32, 1], Since::Chip(GFX950), mma!(mfma_f32_16x16x32_bf16)),
    (El::Bf16, El::F32, [32, 32, 4, 2], Since::Chip(GFX90A), mma!(mfma_f32_32x32x4bf16_1k)),
    (El::Bf16, El::F32, [16, 16, 4, 4], Since::Chip(GFX90A), mma!(mfma_f32_16x16x4bf16_1k)),
    (El::Bf16, El::F32, [4, 4, 4, 16], Since::Chip(GFX90A), mma!(mfma_f32_4x4x4bf16_1k)),
    (El::Bf16, El::F32, [32, 32, 8, 1], Since::Chip(GFX90A), mma!(mfma_f32_32x32x8bf16_1k)),
    (El::Bf16, El::F32, [16, 16, 16, 1], Since::Chip(GFX90A), mma!(mfma_f32_16x16x16bf16_1k)),
    (El::Bf16, El::F32, [32, 32, 2, 2], Since::Any, mma!(mfma_f32_32x32x2bf16)),
    (El::Bf16, El::F32, [16, 16, 2, 4], Since::Any, mma!(mfma_f32_16x16x2bf16)),
    (El::Bf16, El::F32, [4, 4, 2, 16], Since::Any, mma!(mfma_f32_4x4x2bf16)),
    (El::Bf16, El::F32, [32, 32, 4, 1], Since::Any, mma!(mfma_f32_32x32x4bf16)),
    (El::Bf16, El::F32, [16, 16, 8, 1], Since::Any, mma!(mfma_f32_16x16x8bf16)),
    (El::I8, El::I32, [32, 32, 32, 1], Since::Chip(GFX950), mma!(mfma_i32_32x32x32_i8)),
    (El::I8, El::I32, [16, 16, 64, 1], Since::Chip(GFX950), mma!(mfma_i32_16x16x64_i8)),
    (El::I8, El::I32, [32, 32, 4, 2], Since::Any, mma!(mfma_i32_32x32x4i8)),
    (El::I8, El::I32, [16, 16, 4, 4], Since::Any, mma!(mfma_i32_16x16x4i8)),
    (El::I8, El::I32, [4, 4, 4, 16], Since::Any, mma!(mfma_i32_4x4x4i8)),
    (El::I8, El::I32, [32, 32, 8, 1], Since::Any, mma!(mfma_i32_32x32x8i8)),
    (El::I8, El::I32, [16, 16, 16, 1], Since::Any, mma!(mfma_i32_16x16x16i8)),
    (El::I8, El::I32, [32, 32, 16, 1], Since::Chip(GFX942), mma!(mfma_i32_32x32x16_i8)),
    (El::I8, El::I32, [16, 16, 32, 1], Since::Chip(GFX942), mma!(mfma_i32_16x16x32_i8)),
    (El::F64, El::F64, [16, 16, 4, 1], Since::Chip(GFX90A), mma!(mfma_f64_16x16x4f64)),
    (El::F64, El::F64, [4, 4, 4, 4], Since::Chip(GFX90A), mma!(mfma_f64_4x4x4f64)),
    (El::Bf8, El::Bf8, [16, 16, 32, 1], Since::Any, mma!(mfma_f32_16x16x32_bf8_bf8)),
    (El::Bf8, El::Fp8, [16, 16, 32, 1], Since::Any, mma!(mfma_f32_16x16x32_bf8_fp8)),
    (El::Bf8, El::Bf8, [32, 32, 16, 1], Since::Any, mma!(mfma_f32_32x32x16_bf8_bf8)),
    (El::Bf8, El::Fp8, [32, 32, 16, 1], Since::Any, mma!(mfma_f32_32x32x16_bf8_fp8)),
    (El::Fp8, El::Bf8, [16, 16, 32, 1], Since::Any, mma!(mfma_f32_16x16x32_fp8_bf8)),
    (El::Fp8, El::Fp8, [16, 16, 32, 1], Since::Any, mma!(mfma_f32_16x16x32_fp8_fp8)),
    (El::Fp8, El::Bf8, [32, 32, 16, 1], Since::Any, mma!(mfma_f32_32x32x16_fp8_bf8)),
    (El::Fp8, El::Fp8, [32, 32, 16, 1], Since::Any, mma!(mfma_f32_32x32x16_fp8_fp8)),
];

const SMFMAC: &[(El, El, El, [u32; 3], bool, MakeMma)] = &[
    (El::F16, El::F16, El::F32, [16, 16, 32], false, mma!(smfmac_f32_16x16x32_f16)),
    (El::Bf16, El::Bf16, El::F32, [16, 16, 32], false, mma!(smfmac_f32_16x16x32_bf16)),
    (El::F16, El::F16, El::F32, [16, 16, 64], true, mma!(smfmac_f32_16x16x64_f16)),
    (El::Bf16, El::Bf16, El::F32, [16, 16, 64], true, mma!(smfmac_f32_16x16x64_bf16)),
    (El::I8, El::I8, El::I32, [16, 16, 64], false, mma!(smfmac_i32_16x16x64_i8)),
    (El::Fp8, El::Fp8, El::F32, [16, 16, 64], false, mma!(smfmac_f32_16x16x64_fp8_fp8)),
    (El::Fp8, El::Bf8, El::F32, [16, 16, 64], false, mma!(smfmac_f32_16x16x64_fp8_bf8)),
    (El::Bf8, El::Fp8, El::F32, [16, 16, 64], false, mma!(smfmac_f32_16x16x64_bf8_fp8)),
    (El::Bf8, El::Bf8, El::F32, [16, 16, 64], false, mma!(smfmac_f32_16x16x64_bf8_bf8)),
    (El::I8, El::I8, El::I32, [16, 16, 128], true, mma!(smfmac_i32_16x16x128_i8)),
    (El::Fp8, El::Fp8, El::F32, [16, 16, 128], true, mma!(smfmac_f32_16x16x128_fp8_fp8)),
    (El::Fp8, El::Bf8, El::F32, [16, 16, 128], true, mma!(smfmac_f32_16x16x128_fp8_bf8)),
    (El::Bf8, El::Fp8, El::F32, [16, 16, 128], true, mma!(smfmac_f32_16x16x128_bf8_fp8)),
    (El::Bf8, El::Bf8, El::F32, [16, 16, 128], true, mma!(smfmac_f32_16x16x128_bf8_bf8)),
    (El::F16, El::F16, El::F32, [32, 32, 16], false, mma!(smfmac_f32_32x32x16_f16)),
    (El::Bf16, El::Bf16, El::F32, [32, 32, 16], false, mma!(smfmac_f32_32x32x16_bf16)),
    (El::F16, El::F16, El::F32, [32, 32, 32], true, mma!(smfmac_f32_32x32x32_f16)),
    (El::Bf16, El::Bf16, El::F32, [32, 32, 32], true, mma!(smfmac_f32_32x32x32_bf16)),
    (El::I8, El::I8, El::I32, [32, 32, 32], false, mma!(smfmac_i32_32x32x32_i8)),
    (El::Fp8, El::Fp8, El::F32, [32, 32, 32], false, mma!(smfmac_f32_32x32x32_fp8_fp8)),
    (El::Fp8, El::Bf8, El::F32, [32, 32, 32], false, mma!(smfmac_f32_32x32x32_fp8_bf8)),
    (El::Bf8, El::Fp8, El::F32, [32, 32, 32], false, mma!(smfmac_f32_32x32x32_bf8_fp8)),
    (El::Bf8, El::Bf8, El::F32, [32, 32, 32], false, mma!(smfmac_f32_32x32x32_bf8_bf8)),
    (El::I8, El::I8, El::I32, [32, 32, 64], true, mma!(smfmac_i32_32x32x64_i8)),
    (El::Fp8, El::Fp8, El::F32, [32, 32, 64], true, mma!(smfmac_f32_32x32x64_fp8_fp8)),
    (El::Fp8, El::Bf8, El::F32, [32, 32, 64], true, mma!(smfmac_f32_32x32x64_fp8_bf8)),
    (El::Bf8, El::Fp8, El::F32, [32, 32, 64], true, mma!(smfmac_f32_32x32x64_bf8_fp8)),
    (El::Bf8, El::Bf8, El::F32, [32, 32, 64], true, mma!(smfmac_f32_32x32x64_bf8_bf8)),
];

const WMMA_RDNA: &[(El, Option<El>, El, u32, bool, bool, MakeMma)] = &[
    (El::F16, None, El::F32, 16, true, true, mma!(wmma_f32_16x16x16_f16)),
    (El::Bf16, None, El::F32, 16, true, true, mma!(wmma_f32_16x16x16_bf16)),
    (El::F16, None, El::F16, 16, true, true, mma!(wmma_f16_16x16x16_f16)),
    (El::Bf16, None, El::Bf16, 16, true, true, mma!(wmma_bf16_16x16x16_bf16)),
    (El::I8, None, El::I32, 16, true, true, mma!(wmma_i32_16x16x16_iu8)),
    (El::I4, None, El::I32, 16, true, false, mma!(wmma_i32_16x16x16_iu4)),
    (El::Fp8, Some(El::Fp8), El::F32, 16, false, true, mma!(wmma_f32_16x16x16_fp8_fp8)),
    (El::Fp8, Some(El::Bf8), El::F32, 16, false, true, mma!(wmma_f32_16x16x16_fp8_bf8)),
    (El::Bf8, Some(El::Bf8), El::F32, 16, false, true, mma!(wmma_f32_16x16x16_bf8_bf8)),
    (El::Bf8, Some(El::Fp8), El::F32, 16, false, true, mma!(wmma_f32_16x16x16_bf8_fp8)),
    (El::I4, None, El::I32, 16, false, true, mma!(wmma_i32_16x16x16_iu4)),
    (El::I4, None, El::I32, 32, false, true, mma!(wmma_i32_16x16x32_iu4)),
];

const MFMA_PERM_B: [&str; 8] = ["none", "bcast_first_32", "bcast_second_32", "rotate_16_right", "bcast_first_16", "bcast_second_16", "bcast_third_16", "bcast_fourth_16"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum SparseGen {
    Rdna4,
    Gfx1250,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SEl {
    F16,
    Bf16,
    F32,
    I4,
    I8,
    I32,
    Fp8,
    Bf8,
}

impl SEl {
    fn is(self, t: &Type<'_>) -> bool {
        match (self, t) {
            (SEl::F16, Type::Float(FloatKind::F16)) | (SEl::Bf16, Type::Float(FloatKind::BF16)) | (SEl::F32, Type::Float(FloatKind::F32)) => true,
            (SEl::Fp8, Type::Float(FloatKind::F8E4M3FN)) | (SEl::Bf8, Type::Float(FloatKind::F8E5M2)) => true,
            (SEl::I4, Type::Integer { width: 4, .. }) | (SEl::I8, Type::Integer { width: 8, .. }) | (SEl::I32, Type::Integer { width: 32, .. }) => true,
            _ => false,
        }
    }
}

#[derive(Clone, Copy)]
struct SparseWmma {
    chip: SparseGen,
    k: u32,
    a: SEl,
    b: SEl,
    d: SEl,
    make: MakeMma,
    sign: bool,
    reuse: bool,
    clamp: bool,
}

macro_rules! swmmac {
    ($($chip:ident $k:literal $a:ident $b:ident $d:ident $name:ident $sign:literal $reuse:literal $clamp:literal;)*) => {
        &[$(SparseWmma { chip: SparseGen::$chip, k: $k, a: SEl::$a, b: SEl::$b, d: SEl::$d, make: mma!($name), sign: $sign, reuse: $reuse, clamp: $clamp }),*]
    };
}

const SPARSE_WMMA: &[SparseWmma] = swmmac! {
    Rdna4 32 F16 F16 F32 swmmac_f32_16x16x32_f16 false false false;
    Rdna4 32 Bf16 Bf16 F32 swmmac_f32_16x16x32_bf16 false false false;
    Rdna4 32 F16 F16 F16 swmmac_f16_16x16x32_f16 false false false;
    Rdna4 32 Bf16 Bf16 Bf16 swmmac_bf16_16x16x32_bf16 false false false;
    Rdna4 32 I8 I8 I32 swmmac_i32_16x16x32_iu8 true false true;
    Rdna4 32 I4 I4 I32 swmmac_i32_16x16x32_iu4 true false true;
    Rdna4 32 Fp8 Fp8 F32 swmmac_f32_16x16x32_fp8_fp8 false false false;
    Rdna4 32 Fp8 Bf8 F32 swmmac_f32_16x16x32_fp8_bf8 false false false;
    Rdna4 32 Bf8 Fp8 F32 swmmac_f32_16x16x32_bf8_fp8 false false false;
    Rdna4 32 Bf8 Bf8 F32 swmmac_f32_16x16x32_bf8_bf8 false false false;
    Rdna4 64 I4 I4 I32 swmmac_i32_16x16x64_iu4 true false true;
    Gfx1250 64 F16 F16 F32 swmmac_f32_16x16x64_f16 true true false;
    Gfx1250 64 Bf16 Bf16 F32 swmmac_f32_16x16x64_bf16 true true false;
    Gfx1250 64 F16 F16 F16 swmmac_f16_16x16x64_f16 true true false;
    Gfx1250 64 Bf16 Bf16 Bf16 swmmac_bf16_16x16x64_bf16 true true false;
    Gfx1250 128 Fp8 Fp8 F32 swmmac_f32_16x16x128_fp8_fp8 false true false;
    Gfx1250 128 Fp8 Bf8 F32 swmmac_f32_16x16x128_fp8_bf8 false true false;
    Gfx1250 128 Bf8 Fp8 F32 swmmac_f32_16x16x128_bf8_fp8 false true false;
    Gfx1250 128 Bf8 Bf8 F32 swmmac_f32_16x16x128_bf8_bf8 false true false;
    Gfx1250 128 Fp8 Fp8 F16 swmmac_f16_16x16x128_fp8_fp8 false true false;
    Gfx1250 128 Fp8 Bf8 F16 swmmac_f16_16x16x128_fp8_bf8 false true false;
    Gfx1250 128 Bf8 Fp8 F16 swmmac_f16_16x16x128_bf8_fp8 false true false;
    Gfx1250 128 Bf8 Bf8 F16 swmmac_f16_16x16x128_bf8_bf8 false true false;
    Gfx1250 128 I8 I8 F16 swmmac_f16_16x16x128_bf8_bf8 false true false;
    Gfx1250 128 I8 I8 I32 swmmac_i32_16x16x128_iu8 true true true;
};

pub struct AmdgpuMmaToRocdl;

#[patterns(converter, options = AmdgpuRocdlOptions)]
impl AmdgpuMmaToRocdl {
    fn c32(cr: &mut Cr<'_, '_, '_>, v: i64) -> ValueId {
        cr.llvm_constant(Attribute::i32(v), Type::int(32))
    }

    fn bitcast<'a>(cr: &mut Cr<'_, 'a, '_>, v: ValueId, t: Type<'a>) -> ValueId {
        cr.emit(llvm::BitcastOp { arg: v, arg_ty: cr.ty(v), res: t, ..Default::default() })
    }

    /// Makes the intrinsic at the insertion point: its result
    fn make<'a>(cr: &mut Cr<'_, 'a, '_>, make: MakeMma, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> ValueId {
        let op = make(&cr.rw.body, operands, ty, attrs);
        cr.emit_box(op)
    }

    fn int(a: &Attribute<'_>) -> i64 {
        super::AmdgpuOperands::int_of(a).unwrap_or(0)
    }

    fn int_or(a: Option<&Attribute<'_>>, default: i64) -> i64 {
        a.and_then(super::AmdgpuOperands::int_of).unwrap_or(default)
    }

    fn ty<'a>(cr: &Cr<'_, 'a, '_>, v: ValueId) -> Type<'a> {
        cr.rw.body[v].ty.clone()
    }

    fn vector<'t, 'a>(t: &'t Type<'a>) -> Option<(i64, &'t Type<'a>)> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::Vector => Some((t.element_count()? as i64, &s.elem)),
            _ => None,
        }
    }

    fn bf16_as_i16<'a>(t: &Type<'a>) -> Option<Type<'a>> {
        Self::vector(t).filter(|(_, e)| matches!(e, Type::Float(FloatKind::BF16))).map(|_| t.with_element(Type::int(16)))
    }

    fn pack(cr: &mut Cr<'_, '_, '_>, v: ValueId, allow_bf16: bool, sparse: bool) -> ValueId {
        let t = Self::ty(cr, v);
        let Some((n, e)) = Self::vector(&t) else { return v };
        if !allow_bf16 && let Some(i16s) = Self::bf16_as_i16(&t) {
            return Self::bitcast(cr, v, i16s);
        }
        let Some((w, _)) = e.int_width().filter(|_| matches!(e, Type::Integer { .. })) else { return v };
        if !sparse && w == 8 && n <= 8 {
            return Self::bitcast(cr, v, Type::int((n * 8) as u32));
        }
        if w <= 8 {
            let words = ((n * i64::from(w)) as u64).div_ceil(32) as i64;
            let packed = if words > 1 { Type::vector(&[words], &[false], Type::int(32)) } else { Type::int(32) };
            return Self::bitcast(cr, v, packed);
        }
        v
    }

    fn chip_el(chipset: AmdChipset, t: &Type<'_>) -> Option<El> {
        El::of(t, |e| Small::of_chipset(chipset, e))
    }

    /// The plain mfma intrinsic for these operand types and shape, with `a`'s element
    fn mfma_intrinsic(types: [&Type<'_>; 3], reduce: bool, chipset: AmdChipset, shape: [u32; 4]) -> Option<(MakeMma, El)> {
        let [a, bt, d] = types;
        let (a, d) = (Self::chip_el(chipset, a)?, Self::chip_el(chipset, d)?);
        let small = matches!(a, El::Fp8 | El::Bf8);
        let second = if small {
            if d != El::F32 {
                return None;
            }
            Self::chip_el(chipset, bt)?
        } else {
            d
        };
        MFMA.iter().find(|(ra, rd, s, since, _)| {
            *ra == a && *rd == second && *s == shape && match since {
                Since::Any => true,
                Since::Chip(c) => chipset >= *c,
                Since::Xf32 => reduce && chipset >= GFX942,
            }
        }).map(|r| (r.4, a))
    }

    fn matrix_format(t: &Type<'_>) -> Option<&'static str> {
        match t.element_type() {
            Type::Float(FloatKind::F8E4M3FN) => Some("fp8_e4m3"),
            Type::Float(FloatKind::F8E5M2) => Some("fp8_e5m2"),
            Type::Float(FloatKind::F6E2M3FN) => Some("fp6_e2m3"),
            Type::Float(FloatKind::F6E3M2FN) => Some("fp6_e3m2"),
            Type::Float(FloatKind::F4E2M1FN) => Some("fp4_e2m1"),
            _ => None,
        }
    }

    fn matrix_format_attr<'a>(f: &str) -> Attribute<'a> {
        Attribute::dialect_with("rocdl", format_args!("matrix_format {f}"))
    }

    fn neg_modifier<'a>(bits: i64) -> Attribute<'a> {
        let names: Vec<&str> = ["neg_a", "neg_b", "neg_c"].iter().enumerate().filter(|(i, _)| bits >> i & 1 == 1).map(|(_, n)| *n).collect();
        let body = if names.is_empty() { alloc::string::String::from("none") } else { names.join("|") };
        Attribute::dialect_with("rocdl", format_args!("mfma_neg_modifier {body}"))
    }

    /// The scaled mfma intrinsic for these operand types and shape, with `a`'s and `b`'s matrix formats
    fn scaled_intrinsic(types: [&Type<'_>; 3], chipset: AmdChipset, shape: [u32; 4]) -> Option<(MakeMma, &'static str, &'static str)> {
        let [a, b, c] = types;
        if chipset < GFX950 || !matches!(c.element_type(), Type::Float(FloatKind::F32)) {
            return None;
        }
        let (ac, bc) = (Self::matrix_format(a)?, Self::matrix_format(b)?);
        match shape {
            [32, 32, 64, 1] => Some((mma!(mfma_scale_f32_32x32x64_f8f6f4), ac, bc)),
            [16, 16, 128, 1] => Some((mma!(mfma_scale_f32_16x16x128_f8f6f4), ac, bc)),
            _ => None,
        }
    }

    fn shape(m: &Attribute<'_>, n: &Attribute<'_>, k: &Attribute<'_>, blocks: Option<&Attribute<'_>>) -> [u32; 4] {
        [Self::int(m), Self::int(n), Self::int(k), Self::int_or(blocks, 1)].map(|v| v as u32)
    }

    fn blgp(blgp: Option<&Attribute<'_>>) -> Option<i64> {
        let Some(Attribute::Extended { ext, .. }) = blgp else { return Some(0) };
        let body = ext.inner()?.trim();
        let name = body.strip_prefix("mfma_perm_b").map_or(body, str::trim);
        MFMA_PERM_B.iter().position(|p| *p == name).map(|p| p as i64)
    }

    #[convert(amdgpu::MFMAOp)]
    fn mfma<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, mfma: amdgpu::MFMAOp<'a>) -> bool {
        let chipset = o.chipset;
        if chipset.major != 9 || chipset < GFX908 {
            return false;
        }
        let d_ty = Self::ty(cr, cr.rw.body[op].results[0]);
        let Some(out) = cr.converted(&d_ty) else { return false };
        let raw_out = Self::bf16_as_i16(&out).unwrap_or_else(|| out.clone());
        let Some(mut blgp) = Self::blgp(mfma.blgp.as_ref()) else { return false };
        let negate = [mfma.negate_a, mfma.negate_b, mfma.negate_c];
        if negate.iter().any(|n| *n) {
            if chipset < GFX942 {
                return false;
            }
            blgp |= negate.iter().enumerate().map(|(i, n)| i64::from(*n) << i).sum::<i64>();
        }
        let shape = Self::shape(&mfma.m, &mfma.n, &mfma.k, mfma.blocks.as_ref());
        let c_ty = Self::ty(cr, mfma.dest_c);
        let types = [&mfma.source_a_ty, &mfma.source_b_ty, &c_ty];
        let plain = Self::mfma_intrinsic(types, mfma.reduce_precision, chipset, shape);
        let scaled = Self::scaled_intrinsic(types, chipset, shape);
        let (cbsz, abid) = (Self::int_or(mfma.cbsz.as_ref(), 0), Self::int_or(mfma.abid.as_ref(), 0));
        let (make, allow_bf16) = match (plain, scaled) {
            (Some((make, a)), _) => (make, chipset >= GFX950 && a == El::Bf16 && matches!(shape, [16, 16, 32, 1] | [32, 32, 16, 1])),
            (None, Some((make, ..))) => {
                if abid > 0 || blgp > 0 || cbsz > 0 {
                    return false;
                }
                (make, chipset >= GFX950)
            }
            (None, None) => return false,
        };
        cr.rw.set_before(op);
        let a = Self::pack(cr, operands[0][0], allow_bf16, false);
        let b = Self::pack(cr, operands[1][0], allow_bf16, false);
        let mut r = match scaled.filter(|_| plain.is_none()) {
            Some((_, ac, bc)) => {
                let zero = Self::c32(cr, 0);
                let attrs = MmaAttrs {
                    cbsz: Some(Self::matrix_format_attr(ac)),
                    blgp: Some(Self::matrix_format_attr(bc)),
                    opsel_a: Some(Attribute::i32(0)),
                    opsel_b: Some(Attribute::i32(0)),
                    ..Default::default()
                };
                Self::make(cr, make, &[a, b, operands[2][0], zero, zero], raw_out.clone(), &attrs)
            }
            None => {
                let f64_dest = matches!(d_ty.element_type(), Type::Float(FloatKind::F64));
                let perm = MFMA_PERM_B.get(blgp as usize).copied().unwrap_or("none");
                let attrs = MmaAttrs {
                    cbsz: Some(Attribute::i32(cbsz)),
                    abid: Some(Attribute::i32(abid)),
                    blgp: Some(if f64_dest { Self::neg_modifier(blgp) } else { Attribute::dialect_with("rocdl", format_args!("mfma_perm_b {perm}")) }),
                    ..Default::default()
                };
                Self::make(cr, make, &[a, b, operands[2][0]], raw_out.clone(), &attrs)
            }
        };
        if raw_out != out {
            r = Self::bitcast(cr, r, out);
        }
        cr.replace(op, vec![vec![r]]);
        true
    }

    fn scale(cr: &mut Cr<'_, '_, '_>, v: ValueId) -> ValueId {
        let t = Self::ty(cr, v);
        match Self::vector(&t) {
            Some((n, _)) => Self::bitcast(cr, v, Type::int(if n == 4 { 32 } else { 64 })),
            None => cr.emit(llvm::ZExtOp { arg: v, arg_ty: cr.ty(v), res: Type::int(32), ..Default::default() }),
        }
    }

    #[convert(amdgpu::ScaledMFMAOp)]
    fn scaled_mfma<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, mfma: amdgpu::ScaledMFMAOp<'a>) -> bool {
        if o.chipset.major != 9 || o.chipset < GFX950 {
            return false;
        }
        let d_ty = Self::ty(cr, cr.rw.body[op].results[0]);
        let Some(out) = cr.converted(&d_ty) else { return false };
        let shape = Self::shape(&mfma.m, &mfma.n, &mfma.k, None);
        let c_ty = Self::ty(cr, mfma.dest_c);
        let Some((make, ac, bc)) = Self::scaled_intrinsic([&mfma.source_a_ty, &mfma.source_b_ty, &c_ty], o.chipset, shape) else { return false };
        let (ia, ib) = (Self::int(&mfma.scales_idx_a), Self::int(&mfma.scales_idx_b));
        cr.rw.set_before(op);
        let a = Self::pack(cr, operands[0][0], true, false);
        let b = Self::pack(cr, operands[1][0], true, false);
        let sa = Self::scale(cr, operands[3][0]);
        let sb = Self::scale(cr, operands[4][0]);
        let attrs = MmaAttrs {
            cbsz: Some(Self::matrix_format_attr(ac)),
            blgp: Some(Self::matrix_format_attr(bc)),
            opsel_a: Some(Attribute::i32(ia)),
            opsel_b: Some(Attribute::i32(ib)),
            ..Default::default()
        };
        let r = Self::make(cr, make, &[a, b, operands[2][0], sa, sb], out, &attrs);
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(amdgpu::SparseMFMAOp)]
    fn sparse_mfma<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, mfma: amdgpu::SparseMFMAOp<'a>) -> bool {
        let chipset = o.chipset;
        if chipset.major != 9 || chipset < GFX942 {
            return false;
        }
        let d_ty = Self::ty(cr, cr.rw.body[op].results[0]);
        let Some(out) = cr.converted(&d_ty) else { return false };
        let c_ty = Self::ty(cr, mfma.dest_c);
        let els: Option<Vec<El>> = [&mfma.source_a_ty, &mfma.source_b_ty, &c_ty].iter().map(|t| Self::chip_el(chipset, t)).collect();
        let Some(&[a, b, d]) = els.as_deref() else { return false };
        let [m, n, k, _] = Self::shape(&mfma.m, &mfma.n, &mfma.k, None);
        let Some(row) = SMFMAC.iter().find(|r| (r.0, r.1, r.2, r.3) == (a, b, d, [m, n, k]) && (!r.4 || chipset >= GFX950)) else { return false };
        // gfx942's bf16 smfmacs take their operands as i16s
        let gfx942_bf16 = a == El::Bf16 && !row.4;
        let gfx950 = chipset >= GFX950 && !gfx942_bf16;
        cr.rw.set_before(op);
        let av = Self::pack(cr, operands[0][0], gfx950, true);
        let bv = Self::pack(cr, operands[1][0], gfx950, true);
        let mut idx = operands[3][0];
        if Self::ty(cr, idx) != Type::int(32) {
            idx = Self::bitcast(cr, idx, Type::int(32));
        }
        let attrs = MmaAttrs {
            cbsz: Some(Attribute::i32(Self::int_or(mfma.cbsz.as_ref(), 0))),
            abid: Some(Attribute::i32(Self::int_or(mfma.abid.as_ref(), 0))),
            ..Default::default()
        };
        let r = Self::make(cr, row.5, &[av, bv, operands[2][0], idx], out, &attrs);
        cr.replace(op, vec![vec![r]]);
        true
    }

    /// Packs a wmma input of small elements into words: an integer one tells its signedness in `sign`
    fn wmma_input<'a>(cr: &mut Cr<'_, 'a, '_>, v: ValueId, mlir: &Type<'_>, unsigned: bool, sign: &mut Option<Attribute<'a>>) -> ValueId {
        let t = Self::ty(cr, v);
        let Some((n, e)) = Self::vector(&t) else { return v };
        let Some(w) = e.bit_width().filter(|w| *w <= 8) else { return v };
        if matches!(mlir.element_type(), Type::Integer { .. }) {
            *sign = Some(Attribute::Bool(!unsigned));
        }
        let bits = n * i64::from(w);
        let packed = if bits <= 32 { Type::int(bits as u32) } else { Type::vector(&[bits / 32], &[false], Type::int(32)) };
        let mut r = Self::bitcast(cr, v, packed);
        if bits < 32 {
            r = cr.emit(llvm::ZExtOp { arg: r, arg_ty: cr.ty(r), res: Type::int(32), ..Default::default() });
        }
        r
    }

    #[convert(amdgpu::WMMAOp)]
    fn wmma<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, wmma: amdgpu::WMMAOp<'a>) -> bool {
        let chipset = o.chipset;
        let (rdna3, rdna4) = (chipset.major == 11, chipset.major == 12 && chipset.minor == 0);
        if !rdna3 && !rdna4 {
            return false;
        }
        let d_ty = Self::ty(cr, cr.rw.body[op].results[0]);
        let Some(out) = cr.converted(&d_ty) else { return false };
        let ocp = |e: &Type<'_>| match e {
            Type::Float(FloatKind::F8E4M3FN) => Some(Small::Fp8),
            Type::Float(FloatKind::F8E5M2) => Some(Small::Bf8),
            _ => None,
        };
        let (ma, mb) = (&wmma.source_a_ty, &wmma.source_b_ty);
        let (Some(a), Some(b), Some(d)) = (El::of(ma, ocp), El::of(mb, ocp), El::of(&d_ty, ocp)) else { return false };
        let k = Self::int(&wmma.k) as u32;
        let Some(make) = WMMA_RDNA.iter().find(|r| r.0 == a && r.1.is_none_or(|rb| rb == b) && r.2 == d && r.3 == k && if rdna3 { r.4 } else { r.5 }).map(|r| r.6) else { return false };
        let sub = Self::int_or(wmma.subword_offset.as_ref(), 0);
        if chipset.major >= 12 && sub != 0 {
            return false;
        }
        let raw_out = Self::bf16_as_i16(&out).unwrap_or_else(|| out.clone());
        cr.rw.set_before(op);
        let mut vals = [operands[0][0], operands[1][0], operands[2][0]];
        for v in &mut vals {
            let t = Self::ty(cr, *v);
            if let Some(i16s) = Self::bf16_as_i16(&t) {
                *v = Self::bitcast(cr, *v, i16s);
            }
        }
        let mut attrs = MmaAttrs::default();
        let a = Self::wmma_input(cr, vals[0], ma, wmma.unsigned_a, &mut attrs.sign_a);
        let b = Self::wmma_input(cr, vals[1], mb, wmma.unsigned_b, &mut attrs.sign_b);
        match Self::vector(&Self::ty(cr, vals[2])).map(|(_, e)| e.clone()) {
            Some(Type::Float(FloatKind::F16 | FloatKind::BF16) | Type::Integer { width: 16, .. }) => attrs.opsel = Some(Attribute::Bool(sub != 0)),
            Some(Type::Integer { width: 32, .. }) => attrs.clamp = Some(Attribute::Bool(wmma.clamp)),
            _ => {}
        }
        let mut r = Self::make(cr, make, &[a, b, vals[2]], raw_out.clone(), &attrs);
        if raw_out != out {
            r = Self::bitcast(cr, r, out);
        }
        cr.replace(op, vec![vec![r]]);
        true
    }

    /// The dot intrinsic for `dot`, whether it takes signs, whether it takes clamp
    fn dot_intrinsic(cr: &Cr<'_, '_, '_>, dot: &amdgpu::DotOp<'_>, chipset: AmdChipset) -> Option<(MakeMma, bool, bool)> {
        let dest = Self::ty(cr, dot.dest_c);
        let (a, b) = (dot.source_a_ty.element_type(), dot.source_b_ty.element_type());
        let (ua, ub) = (dot.unsigned_a, dot.unsigned_b);
        use FloatKind::*;
        let f = |t: &Type<'_>| if let Type::Float(k) = t { Some(*k) } else { None };
        match (f(a), f(b), f(&dest)) {
            (Some(F16), Some(F16), Some(F32)) if chipset.has_dot10() => return Some((mma!(fdot2), false, true)),
            (Some(F16), Some(F16), Some(F16)) if chipset.has_dot9() => return Some((mma!(fdot2_f16_f16), false, false)),
            (Some(F16), Some(F16), _) => return None,
            (Some(BF16), Some(BF16), Some(F32)) if chipset.has_dot12() => return Some((mma!(fdot2_f32_bf16), false, true)),
            (Some(BF16), Some(BF16), Some(BF16)) if chipset.has_dot9() => return Some((mma!(fdot2_bf16_bf16), false, false)),
            (Some(BF16), Some(BF16), _) => return None,
            (Some(x @ (F8E4M3FN | F8E5M2)), Some(y @ (F8E4M3FN | F8E5M2)), Some(F32)) => {
                if !chipset.has_dot11() {
                    return None;
                }
                let make = match (x == F8E4M3FN, y == F8E4M3FN) {
                    (true, true) => mma!(dot4_f32_fp8_fp8),
                    (true, false) => mma!(dot4_f32_fp8_bf8),
                    (false, true) => mma!(dot4_f32_bf8_fp8),
                    (false, false) => mma!(dot4_f32_bf8_bf8),
                };
                return Some((make, false, false));
            }
            _ => {}
        }
        let (Type::Integer { width, .. }, Type::Integer { .. }, Type::Integer { width: 32, .. }) = (a, b, &dest) else { return None };
        if ua != ub {
            let make = match width {
                8 => mma!(sudot4),
                4 => mma!(sudot8),
                _ => return None,
            };
            return chipset.has_dot8().then_some((make, true, true));
        }
        let (make, supported) = match width {
            16 => (if ua { mma!(udot2) } else { mma!(sdot2) }, chipset.has_dot1()),
            8 => (if ua { mma!(udot4) } else { mma!(sdot4) }, if ua { chipset.has_dot7() } else { chipset.has_dot1() || chipset.has_dot8() }),
            4 => (if ua { mma!(udot8) } else { mma!(sdot8) }, if ua { chipset.has_dot7() } else { chipset.has_dot1() || chipset.has_dot8() }),
            _ => return None,
        };
        supported.then_some((make, false, true))
    }

    #[convert(amdgpu::DotOp)]
    fn dot<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, dot: amdgpu::DotOp<'a>) -> bool {
        let Some((make, signs, clamp)) = Self::dot_intrinsic(cr, &dot, o.chipset) else { return false };
        let d_ty = Self::ty(cr, cr.rw.body[op].results[0]);
        let Some(out) = cr.converted(&d_ty) else { return false };
        cr.rw.set_before(op);
        let a = Self::pack(cr, operands[0][0], true, true);
        let b = Self::pack(cr, operands[1][0], true, true);
        let mut attrs = MmaAttrs::default();
        if signs {
            attrs.sign_a = Some(Attribute::Bool(!dot.unsigned_a));
            attrs.sign_b = Some(Attribute::Bool(!dot.unsigned_b));
        }
        if clamp {
            attrs.clamp = Some(Attribute::Bool(dot.clamp));
        }
        let r = Self::make(cr, make, &[a, b, operands[2][0]], out, &attrs);
        cr.replace(op, vec![vec![r]]);
        true
    }

    fn sparse_wmma_intrinsic(cr: &Cr<'_, '_, '_>, wmma: &amdgpu::SparseWMMAOp<'_>, chipset: AmdChipset) -> Option<SparseWmma> {
        let c_ty = Self::ty(cr, wmma.dest_c);
        let [a, b, d] = [&wmma.source_a_ty, &wmma.source_b_ty, &c_ty].map(|t| t.element_type());
        let [m, n, k, _] = Self::shape(&wmma.m, &wmma.n, &wmma.k, None);
        if (m, n) != (16, 16) {
            return None;
        }
        let chip = if chipset.major == 12 && chipset.minor == 0 {
            SparseGen::Rdna4
        } else if chipset == GFX1250 && !wmma.wave64 {
            SparseGen::Gfx1250
        } else {
            return None;
        };
        SPARSE_WMMA.iter().find(|r| r.chip == chip && r.k == k && r.a.is(a) && r.b.is(b) && r.d.is(d)).copied()
    }

    #[convert(amdgpu::SparseWMMAOp)]
    fn sparse_wmma<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, wmma: amdgpu::SparseWMMAOp<'a>) -> bool {
        let d_ty = Self::ty(cr, cr.rw.body[op].results[0]);
        let Some(out) = cr.converted(&d_ty) else { return false };
        let Some(w) = Self::sparse_wmma_intrinsic(cr, &wmma, o.chipset) else { return false };
        if (wmma.unsigned_a || wmma.unsigned_b) && !w.sign || (wmma.reuse_a || wmma.reuse_b) && !w.reuse || wmma.clamp && !w.clamp {
            return false;
        }
        let gfx1250 = o.chipset.major == 12 && o.chipset.minor >= 5;
        cr.rw.set_before(op);
        let a = Self::pack(cr, operands[0][0], gfx1250, true);
        let b = Self::pack(cr, operands[1][0], gfx1250, true);
        let c = if gfx1250 { operands[2][0] } else { Self::pack(cr, operands[2][0], false, true) };
        let raw_out = Self::ty(cr, c);
        let idx = Self::bitcast(cr, operands[3][0], Type::int(32));
        // the modifiers stay at their defaults
        let mut r = Self::make(cr, w.make, &[a, b, c, idx], raw_out.clone(), &MmaAttrs::default());
        if raw_out != out {
            r = Self::bitcast(cr, r, out);
        }
        cr.replace(op, vec![vec![r]]);
        true
    }
}
