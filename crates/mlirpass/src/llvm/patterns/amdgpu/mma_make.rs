//! The rocdl matrix and dot intrinsics the amdgpu lowerings make, typed: each struct's
//! [`RocdlMma::make`] builds it from the packed operands, the result type and the modifiers.

use alloc::boxed::Box;

use mlirformat::{rocdl, Attribute, Op, Type};

use crate::{Body, ValueId};

/// The modifiers a lowering gives the intrinsic: each one the struct has takes it
#[derive(Clone, Default)]
pub(super) struct MmaAttrs<'a> {
    pub cbsz: Option<Attribute<'a>>,
    pub abid: Option<Attribute<'a>>,
    pub blgp: Option<Attribute<'a>>,
    pub opsel_a: Option<Attribute<'a>>,
    pub opsel_b: Option<Attribute<'a>>,
    pub opsel: Option<Attribute<'a>>,
    pub sign_a: Option<Attribute<'a>>,
    pub sign_b: Option<Attribute<'a>>,
    pub reuse_a: Option<Attribute<'a>>,
    pub reuse_b: Option<Attribute<'a>>,
    pub clamp: Option<Attribute<'a>>,
}

/// An intrinsic made from its operands (`a`, `b`, `c`, then the index or the scales), its result type and modifiers
pub(super) type MakeMma = for<'a> fn(&Body<'a>, &[ValueId], Type<'a>, &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a>;

/// A rocdl intrinsic struct an amdgpu lowering makes: how
pub(super) trait RocdlMma {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a>;
}

/// The [`MakeMma`] of the rocdl struct `$op` (`mfma_f32_32x32x1f32`)
macro_rules! mma {
    ($op:ident) => {
        <mlirformat::rocdl::$op<'_> as $crate::llvm::patterns::amdgpu::mma_make::RocdlMma>::make as $crate::llvm::patterns::amdgpu::mma_make::MakeMma
    };
}
pub(super) use mma;

// impls: generated below

impl RocdlMma for rocdl::dot4_f32_bf8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::dot4_f32_bf8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::dot4_f32_bf8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::dot4_f32_bf8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::dot4_f32_fp8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::dot4_f32_fp8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::dot4_f32_fp8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::dot4_f32_fp8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::fdot2<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::fdot2 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), clamp: attrs.clamp.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::fdot2_bf16_bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::fdot2_bf16_bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::fdot2_f16_f16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::fdot2_f16_f16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::fdot2_f32_bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::fdot2_f32_bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), clamp: attrs.clamp.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_16x16x16bf16_1k<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_16x16x16bf16_1k { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_16x16x16f16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_16x16x16f16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_16x16x1f32<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_16x16x1f32 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_16x16x2bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_16x16x2bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_16x16x32_bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_16x16x32_bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_16x16x32_bf8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_16x16x32_bf8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_16x16x32_bf8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_16x16x32_bf8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_16x16x32_f16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_16x16x32_f16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_16x16x32_fp8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_16x16x32_fp8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_16x16x32_fp8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_16x16x32_fp8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_16x16x4bf16_1k<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_16x16x4bf16_1k { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_16x16x4f16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_16x16x4f16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_16x16x4f32<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_16x16x4f32 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_16x16x8_xf32<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_16x16x8_xf32 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_16x16x8bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_16x16x8bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_32x32x16_bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_32x32x16_bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_32x32x16_bf8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_32x32x16_bf8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_32x32x16_bf8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_32x32x16_bf8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_32x32x16_f16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_32x32x16_f16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_32x32x16_fp8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_32x32x16_fp8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_32x32x16_fp8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_32x32x16_fp8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_32x32x1f32<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_32x32x1f32 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_32x32x2bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_32x32x2bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_32x32x2f32<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_32x32x2f32 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_32x32x4_xf32<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_32x32x4_xf32 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_32x32x4bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_32x32x4bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_32x32x4bf16_1k<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_32x32x4bf16_1k { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_32x32x4f16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_32x32x4f16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_32x32x8bf16_1k<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_32x32x8bf16_1k { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_32x32x8f16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_32x32x8f16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_4x4x1f32<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_4x4x1f32 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_4x4x2bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_4x4x2bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_4x4x4bf16_1k<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_4x4x4bf16_1k { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f32_4x4x4f16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f32_4x4x4f16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f64_16x16x4f64<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f64_16x16x4f64 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_f64_4x4x4f64<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_f64_4x4x4f64 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_i32_16x16x16i8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_i32_16x16x16i8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_i32_16x16x32_i8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_i32_16x16x32_i8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_i32_16x16x4i8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_i32_16x16x4i8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_i32_16x16x64_i8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_i32_16x16x64_i8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_i32_32x32x16_i8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_i32_32x32x16_i8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_i32_32x32x32_i8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_i32_32x32x32_i8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_i32_32x32x4i8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_i32_32x32x4i8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_i32_32x32x8i8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_i32_32x32x8i8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_i32_4x4x4i8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_i32_4x4x4i8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_scale_f32_16x16x128_f8f6f4<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_scale_f32_16x16x128_f8f6f4 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), scale_a: operands[3], scale_a_ty: body[operands[3]].ty.clone(), scale_b: operands[4], scale_b_ty: body[operands[4]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), opsel_a: attrs.opsel_a.clone().unwrap_or_default(), opsel_b: attrs.opsel_b.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::mfma_scale_f32_32x32x64_f8f6f4<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::mfma_scale_f32_32x32x64_f8f6f4 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), scale_a: operands[3], scale_a_ty: body[operands[3]].ty.clone(), scale_b: operands[4], scale_b_ty: body[operands[4]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), blgp: attrs.blgp.clone().unwrap_or_default(), opsel_a: attrs.opsel_a.clone().unwrap_or_default(), opsel_b: attrs.opsel_b.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::sdot2<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::sdot2 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), clamp: attrs.clamp.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::sdot4<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::sdot4 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), clamp: attrs.clamp.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::sdot8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::sdot8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), clamp: attrs.clamp.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_16x16x128_bf8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_16x16x128_bf8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_16x16x128_bf8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_16x16x128_bf8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_16x16x128_fp8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_16x16x128_fp8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_16x16x128_fp8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_16x16x128_fp8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_16x16x32_bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_16x16x32_bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_16x16x32_f16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_16x16x32_f16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_16x16x64_bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_16x16x64_bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_16x16x64_bf8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_16x16x64_bf8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_16x16x64_bf8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_16x16x64_bf8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_16x16x64_f16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_16x16x64_f16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_16x16x64_fp8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_16x16x64_fp8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_16x16x64_fp8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_16x16x64_fp8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_32x32x16_bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_32x32x16_bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_32x32x16_f16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_32x32x16_f16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_32x32x32_bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_32x32x32_bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_32x32x32_bf8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_32x32x32_bf8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_32x32x32_bf8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_32x32x32_bf8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_32x32x32_f16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_32x32x32_f16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_32x32x32_fp8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_32x32x32_fp8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_32x32x32_fp8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_32x32x32_fp8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_32x32x64_bf8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_32x32x64_bf8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_32x32x64_bf8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_32x32x64_bf8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_32x32x64_fp8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_32x32x64_fp8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_f32_32x32x64_fp8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_f32_32x32x64_fp8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_i32_16x16x128_i8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_i32_16x16x128_i8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_i32_16x16x64_i8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_i32_16x16x64_i8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_i32_32x32x32_i8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_i32_32x32x32_i8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::smfmac_i32_32x32x64_i8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::smfmac_i32_32x32x64_i8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), cbsz: attrs.cbsz.clone().unwrap_or_default(), abid: attrs.abid.clone().unwrap_or_default(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::sudot4<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::sudot4 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), sign_a: attrs.sign_a.clone(), sign_b: attrs.sign_b.clone(), clamp: attrs.clamp.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::sudot8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::sudot8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), sign_a: attrs.sign_a.clone(), sign_b: attrs.sign_b.clone(), clamp: attrs.clamp.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_bf16_16x16x32_bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_bf16_16x16x32_bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_bf16_16x16x64_bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_bf16_16x16x64_bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), sign_a: attrs.sign_a.clone(), sign_b: attrs.sign_b.clone(), reuse_a: attrs.reuse_a.clone(), reuse_b: attrs.reuse_b.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_f16_16x16x128_bf8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_f16_16x16x128_bf8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), reuse_a: attrs.reuse_a.clone(), reuse_b: attrs.reuse_b.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_f16_16x16x128_bf8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_f16_16x16x128_bf8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), reuse_a: attrs.reuse_a.clone(), reuse_b: attrs.reuse_b.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_f16_16x16x128_fp8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_f16_16x16x128_fp8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), reuse_a: attrs.reuse_a.clone(), reuse_b: attrs.reuse_b.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_f16_16x16x128_fp8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_f16_16x16x128_fp8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), reuse_a: attrs.reuse_a.clone(), reuse_b: attrs.reuse_b.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_f16_16x16x32_f16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_f16_16x16x32_f16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_f16_16x16x64_f16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_f16_16x16x64_f16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), sign_a: attrs.sign_a.clone(), sign_b: attrs.sign_b.clone(), reuse_a: attrs.reuse_a.clone(), reuse_b: attrs.reuse_b.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_f32_16x16x128_bf8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_f32_16x16x128_bf8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), reuse_a: attrs.reuse_a.clone(), reuse_b: attrs.reuse_b.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_f32_16x16x128_bf8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_f32_16x16x128_bf8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), reuse_a: attrs.reuse_a.clone(), reuse_b: attrs.reuse_b.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_f32_16x16x128_fp8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_f32_16x16x128_fp8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), reuse_a: attrs.reuse_a.clone(), reuse_b: attrs.reuse_b.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_f32_16x16x128_fp8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_f32_16x16x128_fp8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), reuse_a: attrs.reuse_a.clone(), reuse_b: attrs.reuse_b.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_f32_16x16x32_bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_f32_16x16x32_bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_f32_16x16x32_bf8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_f32_16x16x32_bf8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_f32_16x16x32_bf8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_f32_16x16x32_bf8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_f32_16x16x32_f16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_f32_16x16x32_f16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_f32_16x16x32_fp8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_f32_16x16x32_fp8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_f32_16x16x32_fp8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_f32_16x16x32_fp8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_f32_16x16x64_bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_f32_16x16x64_bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), sign_a: attrs.sign_a.clone(), sign_b: attrs.sign_b.clone(), reuse_a: attrs.reuse_a.clone(), reuse_b: attrs.reuse_b.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_f32_16x16x64_f16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_f32_16x16x64_f16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), sign_a: attrs.sign_a.clone(), sign_b: attrs.sign_b.clone(), reuse_a: attrs.reuse_a.clone(), reuse_b: attrs.reuse_b.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_i32_16x16x128_iu8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_i32_16x16x128_iu8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), sign_a: attrs.sign_a.clone(), sign_b: attrs.sign_b.clone(), reuse_a: attrs.reuse_a.clone(), reuse_b: attrs.reuse_b.clone(), clamp: attrs.clamp.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_i32_16x16x32_iu4<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_i32_16x16x32_iu4 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), sign_a: attrs.sign_a.clone(), sign_b: attrs.sign_b.clone(), clamp: attrs.clamp.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_i32_16x16x32_iu8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_i32_16x16x32_iu8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), sign_a: attrs.sign_a.clone(), sign_b: attrs.sign_b.clone(), clamp: attrs.clamp.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::swmmac_i32_16x16x64_iu4<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::swmmac_i32_16x16x64_iu4 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), index: operands[3], index_ty: body[operands[3]].ty.clone(), sign_a: attrs.sign_a.clone(), sign_b: attrs.sign_b.clone(), clamp: attrs.clamp.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::udot2<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::udot2 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), clamp: attrs.clamp.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::udot4<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::udot4 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), clamp: attrs.clamp.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::udot8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::udot8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), clamp: attrs.clamp.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::wmma_bf16_16x16x16_bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::wmma_bf16_16x16x16_bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), opsel: attrs.opsel.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::wmma_f16_16x16x16_f16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::wmma_f16_16x16x16_f16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), opsel: attrs.opsel.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::wmma_f32_16x16x16_bf16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::wmma_f32_16x16x16_bf16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::wmma_f32_16x16x16_bf8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::wmma_f32_16x16x16_bf8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::wmma_f32_16x16x16_bf8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::wmma_f32_16x16x16_bf8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::wmma_f32_16x16x16_f16<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::wmma_f32_16x16x16_f16 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::wmma_f32_16x16x16_fp8_bf8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::wmma_f32_16x16x16_fp8_bf8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::wmma_f32_16x16x16_fp8_fp8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, _: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::wmma_f32_16x16x16_fp8_fp8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::wmma_i32_16x16x16_iu4<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::wmma_i32_16x16x16_iu4 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), sign_a: attrs.sign_a.clone(), sign_b: attrs.sign_b.clone(), clamp: attrs.clamp.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::wmma_i32_16x16x16_iu8<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::wmma_i32_16x16x16_iu8 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), sign_a: attrs.sign_a.clone(), sign_b: attrs.sign_b.clone(), clamp: attrs.clamp.clone(), res: ty, ..Default::default() })
    }
}

impl RocdlMma for rocdl::wmma_i32_16x16x32_iu4<'_> {
    fn make<'a>(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>, attrs: &MmaAttrs<'a>) -> Box<dyn Op<'a> + 'a> {
        Box::new(rocdl::wmma_i32_16x16x32_iu4 { a: operands[0], a_ty: body[operands[0]].ty.clone(), b: operands[1], b_ty: body[operands[1]].ty.clone(), c: operands[2], c_ty: body[operands[2]].ty.clone(), sign_a: attrs.sign_a.clone(), sign_b: attrs.sign_b.clone(), clamp: attrs.clamp.clone(), res: ty, ..Default::default() })
    }
}

