use alloc::borrow::ToOwned;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::str::FromStr;
use mlirformat::{arith, glsl};

use mlirformat::spirv_types::SpirvType;
use mlirformat::{Attribute, Dim, Error, Op, ShapedKind, Type};

use crate::patterns;
use crate::{Attrs, Body, ConversionRewriter, Heads, OpId, Quiet, Rewriter, Symbol, ValueId};
use mlirformat::glsl::{Builtin, BuiltinVar, GlslCall, GlslConstruct, GlslGlobal, GlslStage, Interpolation, GlslLoad, Lod, GlslShader, Storage, GlslStore, GlslTexelFetch, GlslTexture};
use crate::prelude::*;
use mlirformat::spirv;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GlslClient {
    #[default]
    Opengl,
    Vulkan,
}

impl FromStr for GlslClient {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, ()> {
        match s {
            "opengl" => Ok(GlslClient::Opengl),
            "vulkan" => Ok(GlslClient::Vulkan),
            _ => Err(()),
        }
    }
}

impl GlslClient {
    const fn built_in(self, b: BuiltinVar) -> Option<&'static str> {
        match (self, b) {
            (_, BuiltinVar::Position) => Some("Position"),
            (_, BuiltinVar::PointSize) => Some("PointSize"),
            (GlslClient::Opengl, BuiltinVar::VertexId) => Some("VertexId"),
            (GlslClient::Vulkan, BuiltinVar::VertexId) => Some("VertexIndex"),
            (GlslClient::Opengl, BuiltinVar::InstanceId) => Some("InstanceId"),
            (GlslClient::Vulkan, BuiltinVar::InstanceId) => Some("InstanceIndex"),
            (_, BuiltinVar::FragCoord) => Some("FragCoord"),
            (_, BuiltinVar::FrontFacing) => Some("FrontFacing"),
            (_, BuiltinVar::PointCoord) => Some("PointCoord"),
            (_, BuiltinVar::FragDepth) => Some("FragDepth"),
            (_, BuiltinVar::FragColor | BuiltinVar::FragData) => None,
        }
    }

    const fn origin(self) -> &'static str {
        match self {
            GlslClient::Opengl => "OriginLowerLeft",
            GlslClient::Vulkan => "OriginUpperLeft",
        }
    }
}

/// What a shader stage is in SPIR-V
trait StageSpirv {
    fn execution_model(self) -> &'static str;
}

impl StageSpirv for GlslStage {
    fn execution_model(self) -> &'static str {
        match self {
            GlslStage::Vertex => "Vertex",
            GlslStage::Fragment => "Fragment",
        }
    }
}

/// Where a GLSL global lives in SPIR-V
trait StorageSpirv {
    fn class(self, ty: &Type<'_>, client: GlslClient) -> Result<&'static str, Error>;
    fn interface(self) -> bool;
}

impl StorageSpirv for Storage {
    fn class(self, ty: &Type<'_>, client: GlslClient) -> Result<&'static str, Error> {
        let spirv = SpirvType::try_from(ty);
        let opaque = matches!(spirv, Ok(SpirvType::SampledImage(_) | SpirvType::Image { .. } | SpirvType::Sampler));
        let block = matches!(&spirv, Ok(SpirvType::Struct { decorations, .. }) if decorations.iter().any(|d| d.name == GlslToSpirv::BLOCK));
        match (self, client) {
            (Storage::In, _) => Ok("Input"),
            (Storage::Out, _) => Ok("Output"),
            (Storage::Private, _) => Ok("Private"),
            (Storage::Uniform, _) if block => Ok("Uniform"),
            (Storage::Uniform, _) if opaque => Ok("UniformConstant"),
            (Storage::Uniform, GlslClient::Opengl) => Ok("UniformConstant"),
            (Storage::Uniform, GlslClient::Vulkan) => Err(Error(format!("a uniform of {ty} outside a block has no Vulkan form"))),
        }
    }

    fn interface(self) -> bool {
        matches!(self, Storage::In | Storage::Out)
    }
}

/// A texture lookup as a SPIR-V op
trait LodSpirv {
    /// The SPIR-V sample op of `ops` (the sampled image, the coordinate, a depth reference if `dref`, then the image
    /// operands' arguments), if there is one
    fn spirv<'a>(self, proj: bool, dref: bool, ops: &[ValueId], t: &[Type<'a>], image_operands: Option<Attribute<'a>>, ty: Type<'a>) -> Option<Box<dyn Op<'a> + 'a>>;
    fn operand(self) -> Option<&'static str>;
}

impl LodSpirv for Lod {
    fn spirv<'a>(self, proj: bool, dref: bool, ops: &[ValueId], t: &[Type<'a>], image_operands: Option<Attribute<'a>>, ty: Type<'a>) -> Option<Box<dyn Op<'a> + 'a>> {
        let explicit = matches!(self, Lod::Explicit | Lod::Grad);
        let at = if dref { 3 } else { 2 };
        let (rest, rest_ty) = (ops.get(at..)?.to_vec(), t.get(at..)?.to_vec());
        Some(match (explicit, proj, dref) {
            (false, false, false) => Box::new(spirv::ImageSampleImplicitLodOp { sampled_image: ops[0], coordinate: ops[1], operand_arguments: rest, image_operands, sampled_image_ty: t[0].clone(), coordinate_ty: t[1].clone(), operand_arguments_ty: rest_ty, result: ty, ..Default::default() }),
            (true, false, false) => Box::new(spirv::ImageSampleExplicitLodOp { sampled_image: ops[0], coordinate: ops[1], operand_arguments: rest, image_operands: image_operands?, sampled_image_ty: t[0].clone(), coordinate_ty: t[1].clone(), operand_arguments_ty: rest_ty, result: ty, ..Default::default() }),
            (false, true, true) => Box::new(spirv::ImageSampleProjDrefImplicitLodOp { sampled_image: ops[0], coordinate: ops[1], dref: ops[2], operand_arguments: rest, image_operands, sampled_image_ty: t[0].clone(), coordinate_ty: t[1].clone(), dref_ty: t[2].clone(), operand_arguments_ty: rest_ty, result: ty, ..Default::default() }),
            _ => return None,
        })
    }

    fn operand(self) -> Option<&'static str> {
        match self {
            Lod::Implicit => None,
            Lod::Bias => Some("Bias"),
            Lod::Explicit => Some("Lod"),
            Lod::Grad => Some("Grad"),
        }
    }
}

/// A built-in function as a SPIR-V op
trait BuiltinSpirv {
    /// The SPIR-V op computing it of `a` (of types `t`) as a `ty`, if there is one
    fn spirv<'a>(self, float: bool, a: &[ValueId], t: &[Type<'a>], ty: Type<'a>) -> Option<Box<dyn Op<'a> + 'a>>;
    fn splats(self) -> bool;
}

impl BuiltinSpirv for Builtin {
    fn spirv<'a>(self, float: bool, a: &[ValueId], t: &[Type<'a>], ty: Type<'a>) -> Option<Box<dyn Op<'a> + 'a>> {
        Some(match (self, float) {
            (Builtin::Radians, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLRadiansOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Degrees, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLDegreesOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Sin, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLSinOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Cos, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLCosOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Tan, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLTanOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Asin, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLAsinOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Acos, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLAcosOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Atan, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLAtanOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Atan2, true) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::GLAtan2Op { lhs: x, rhs: y, result: ty, ..Default::default() })
            }
            (Builtin::Sinh, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLSinhOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Cosh, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLCoshOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Tanh, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLTanhOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Asinh, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLAsinhOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Acosh, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLAcoshOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Atanh, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLAtanhOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Exp, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLExpOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Log, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLLogOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Exp2, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLExp2Op { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Log2, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLLog2Op { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Sqrt, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLSqrtOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::InverseSqrt, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLInverseSqrtOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Abs, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLFAbsOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Abs, false) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLSAbsOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Floor, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLFloorOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Trunc, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLTruncOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Round, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLRoundOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::RoundEven, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLRoundEvenOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Ceil, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLCeilOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Min, true) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::GLFMinOp { lhs: x, rhs: y, result: ty, ..Default::default() })
            }
            (Builtin::Min, false) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::GLSMinOp { lhs: x, rhs: y, result: ty, ..Default::default() })
            }
            (Builtin::Max, true) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::GLFMaxOp { lhs: x, rhs: y, result: ty, ..Default::default() })
            }
            (Builtin::Max, false) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::GLSMaxOp { lhs: x, rhs: y, result: ty, ..Default::default() })
            }
            (Builtin::UMin, false) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::GLUMinOp { lhs: x, rhs: y, result: ty, ..Default::default() })
            }
            (Builtin::UMax, false) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::GLUMaxOp { lhs: x, rhs: y, result: ty, ..Default::default() })
            }
            (Builtin::UClamp, false) => {
                let &[x, y, z] = a else { return None };
                Box::new(spirv::GLUClampOp { x, y, z, result: ty, ..Default::default() })
            }
            (Builtin::Pow, true) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::GLPowOp { lhs: x, rhs: y, result: ty, ..Default::default() })
            }
            (Builtin::Sign, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLFSignOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Sign, false) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLSSignOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Clamp, true) => {
                let &[x, y, z] = a else { return None };
                Box::new(spirv::GLFClampOp { x, y, z, result: ty, ..Default::default() })
            }
            (Builtin::Clamp, false) => {
                let &[x, y, z] = a else { return None };
                Box::new(spirv::GLSClampOp { x, y, z, result: ty, ..Default::default() })
            }
            (Builtin::Fract, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLFractOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Mod, true) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::FModOp { operand1: x, operand2: y, result: ty, ..Default::default() })
            }
            (Builtin::Mix, true) => {
                let &[x, y, z] = a else { return None };
                Box::new(spirv::GLFMixOp { x, y, a: z, result: ty, ..Default::default() })
            }
            (Builtin::Step, true) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::GLStepOp { lhs: x, rhs: y, result: ty, ..Default::default() })
            }
            (Builtin::Smoothstep, true) => {
                let &[x, y, z] = a else { return None };
                Box::new(spirv::GLSmoothStepOp { x, y, z, result: ty, ..Default::default() })
            }
            (Builtin::IsNan, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::IsNanOp { operand: x, operand_ty: t[0].clone(), result: ty, ..Default::default() })
            }
            (Builtin::IsInf, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::IsInfOp { operand: x, operand_ty: t[0].clone(), result: ty, ..Default::default() })
            }
            (Builtin::Length, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLLengthOp { operand: x, operand_ty: t[0].clone(), result: ty, ..Default::default() })
            }
            (Builtin::Distance, true) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::GLDistanceOp { p0: x, p1: y, p0_ty: t[0].clone(), result: ty, ..Default::default() })
            }
            (Builtin::Dot, true) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::DotOp { vector1: x, vector2: y, vector1_ty: t[0].clone(), result: ty, ..Default::default() })
            }
            (Builtin::Cross, true) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::GLCrossOp { lhs: x, rhs: y, result: ty, ..Default::default() })
            }
            (Builtin::Normalize, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLNormalizeOp { operand: x, result: ty, ..Default::default() })
            }
            (Builtin::Reflect, true) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::GLReflectOp { lhs: x, rhs: y, result: ty, ..Default::default() })
            }
            (Builtin::OuterProduct, true) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::OuterProductOp { vector1: x, vector2: y, vector1_ty: t[0].clone(), vector2_ty: t[1].clone(), result: ty, ..Default::default() })
            }
            (Builtin::Transpose, true) => {
                let &[x] = a else { return None };
                Box::new(spirv::TransposeOp { matrix: x, matrix_ty: t[0].clone(), result: ty, ..Default::default() })
            }
            (Builtin::MatrixTimesMatrix, true) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::MatrixTimesMatrixOp { leftmatrix: x, rightmatrix: y, leftmatrix_ty: t[0].clone(), rightmatrix_ty: t[1].clone(), result: ty, ..Default::default() })
            }
            (Builtin::MatrixTimesVector, true) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::MatrixTimesVectorOp { matrix: x, vector: y, matrix_ty: t[0].clone(), vector_ty: t[1].clone(), result: ty, ..Default::default() })
            }
            (Builtin::VectorTimesMatrix, true) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::VectorTimesMatrixOp { vector: x, matrix: y, vector_ty: t[0].clone(), matrix_ty: t[1].clone(), result: ty, ..Default::default() })
            }
            (Builtin::MatrixTimesScalar, true) => {
                let &[x, y] = a else { return None };
                Box::new(spirv::MatrixTimesScalarOp { matrix: x, scalar: y, scalar_ty: t[1].clone(), result: ty, ..Default::default() })
            }
            (Builtin::PackHalf2x16, _) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLPackHalf2x16Op { operand: x, operand_ty: t[0].clone(), result: ty, ..Default::default() })
            }
            (Builtin::UnpackHalf2x16, _) => {
                let &[x] = a else { return None };
                Box::new(spirv::GLUnpackHalf2x16Op { operand: x, operand_ty: t[0].clone(), result: ty, ..Default::default() })
            }
            _ => return None,
        })
    }

    fn splats(self) -> bool {
        matches!(self, Builtin::Clamp | Builtin::Mix | Builtin::Step | Builtin::Smoothstep | Builtin::Mod)
    }
}

pub struct GlslToSpirv;

impl GlslToSpirv {
    const ENTRY: &str = "main";
    const BLOCK: &str = "Block";
    const SAMPLE_BASE: usize = 2;

    const FETCH_OPERANDS: usize = 2;
    const CONST_OFFSET: &str = "ConstOffset";

    fn mask(lod: Option<&str>, offset: bool) -> Option<String> {
        let parts: Vec<&str> = lod.into_iter().chain(offset.then_some(Self::CONST_OFFSET)).collect();
        (!parts.is_empty()).then(|| parts.join("|"))
    }

    fn sampled_as<'a>(cr: &Cr<'_, 'a, '_>, sampler: ValueId, result: &Type<'a>) -> Type<'a> {
        let elem = match SpirvType::try_from(&Self::ty_of(cr, sampler)) {
            Ok(SpirvType::SampledImage(image)) => match SpirvType::try_from(&*image) {
                Ok(SpirvType::Image { elem, .. }) => *elem,
                _ => return result.clone(),
            },
            _ => return result.clone(),
        };
        match result {
            Type::Shaped(sh) if *sh.elem != elem && matches!(elem, Type::Integer { .. }) => Type::vector(&[Self::lanes(result).map_or(1, |n| n as i64)], &[], elem),
            _ => result.clone(),
        }
    }

    fn image_of<'a>(cr: &mut Cr<'_, 'a, '_>, sampled: ValueId) -> Option<ValueId> {
        let Ok(SpirvType::SampledImage(image)) = SpirvType::try_from(&Self::ty_of(cr, sampled)) else { return None };
        Some(cr.emit(spirv::ImageOp { sampled_image: sampled, sampled_image_ty: cr.ty(sampled), result: *image, ..Default::default() }))
    }

    fn image_operands<'a>(o: &str) -> Attribute<'a> {
        Attribute::dialect_with("spirv.image_operands", o)
    }

    fn sym<'a>(name: &str) -> Attribute<'a> {
        Attribute::SymbolRef(vec![String::from(name).into()])
    }

    fn ptr<'a>(pointee: Type<'a>, class: &str) -> Type<'a> {
        SpirvType::Ptr { pointee: Box::new(pointee), storage: class.to_owned() }.into()
    }

    pub fn modules(body: &mut Body<'_>, root: OpId, client: GlslClient) -> Result<Vec<OpId>, Error> {
        let mut shaders = Vec::new();
        body.walk(root, &mut |o| shaders.push(o));
        shaders.retain(|&o| body[o].is::<GlslShader>());
        shaders.into_iter().map(|s| Self::module(body, s, client)).collect()
    }

    /// The `spirv.GlobalVariable` for `g`, with the decorations it carries besides its fields
    fn variable<'a>(g: &GlslGlobal<'a>, name: &str, client: GlslClient) -> Result<(spirv::GlobalVariableOp<'a>, Vec<&'a str>), Error> {
        let class = g.storage.class(&g.ty, client)?;
        let mut var = spirv::GlobalVariableOp::new(Attribute::Type(Self::ptr(g.ty.clone(), class)), Attribute::str(name), None, None, None, None, None, None);
        match g.builtin.map(|b| (b, client.built_in(b))) {
            Some((_, Some(spirv))) => var.built_in = Some(Attribute::str(spirv)),
            Some((BuiltinVar::FragColor, None)) => var.location = Some(Attribute::i32(0)),
            Some((b, None)) => return Err(Error(format!("{} is not lowered yet", b.glsl()))),
            None => {}
        }
        if let Some(l) = g.location {
            var.location = Some(Attribute::i32(l.into()));
        }
        if let Some(b) = g.binding {
            var.binding = Some(Attribute::i32(b.into()));
            var.descriptor_set = Some(Attribute::i32(0));
        }
        let mut marks = Vec::new();
        if g.interpolation == Some(Interpolation::Flat) {
            marks.push("flat");
        }
        if g.centroid {
            marks.push("centroid");
        }
        if g.invariant {
            marks.push("invariant");
        }
        Ok((var, marks))
    }

    fn module(body: &mut Body<'_>, shader: OpId, client: GlslClient) -> Result<OpId, Error> {
        let head = body.head::<GlslShader>(shader)?;
        let inner: Vec<OpId> = body.ops(body.top_block(shader)).collect();
        let mut quiet = Quiet;
        let mut rw = Rewriter::new(body, &mut quiet);
        rw.set_before(shader);
        let region = rw.new_region();
        let module = spirv::ModuleOp { addressing_model: Attribute::dialect("spirv.addressing_model", "<Logical>"), memory_model: Attribute::dialect("spirv.memory_model", "<GLSL450>"), vce_triple: Some(Attribute::dialect("spirv.vce", "<v1.0, [Shader], []>")), region, ..Default::default() };
        let m = rw.emit_with(alloc::boxed::Box::new(module), |b, op| {
            let r = b.add_region(op);
            b.add_block(r, &[]);
        });
        let block = rw.body.top_block(m);
        let mut interface = Vec::new();
        for o in inner {
            if rw.body[o].is::<GlslGlobal>() {
                let g = rw.body.head::<GlslGlobal>(o)?;
                let name = Symbol::defined(&g.sym_name)?.to_owned();
                let var = Self::variable(&g, &name, client)?;
                if g.storage.interface() {
                    interface.push(Self::sym(&name));
                }
                rw.set_end(block);
                let (var, marks) = var;
                let v = rw.emit(var);
                for m in marks {
                    rw.body[v].set(m, Attribute::Unit);
                }
                rw.erase_op(o);
            } else {
                rw.move_before(o, block, None);
            }
        }
        rw.set_end(block);
        rw.emit(spirv::EntryPointOp::new(Attribute::dialect_with("spirv.execution_model", head.stage.execution_model()), Self::sym(Self::ENTRY), Attribute::Array(interface)));
        if head.stage == GlslStage::Fragment {
            rw.emit(spirv::ExecutionModeOp::new(Self::sym(Self::ENTRY), Attribute::dialect_with("spirv.execution_mode", client.origin()), Attribute::Array(Vec::new())));
        }
        rw.erase_op(shader);
        Ok(m)
    }

    pub fn seal_kills(body: &mut Body<'_>, modules: &[OpId]) {
        let mut kills = Vec::new();
        for &m in modules {
            body.walk(m, &mut |o| kills.push(o));
        }
        kills.retain(|&o| body[o].is::<spirv::KillOp>());
        let mut quiet = Quiet;
        let mut rw = Rewriter::new(body, &mut quiet);
        for k in kills {
            let mut dead = Vec::new();
            let mut at = rw.body.next_op(k);
            while let Some(o) = at {
                dead.push(o);
                at = rw.body.next_op(o);
            }
            for o in dead.into_iter().rev() {
                rw.erase_op(o);
            }
        }
    }

    fn var_name<'s>(a: &'s Attribute<'_>) -> Option<&'s str> {
        match a {
            Attribute::SymbolRef(p) if p.len() == 1 => Some(p[0].trim_matches('"')),
            _ => None,
        }
    }

    fn global<'a>(body: &Body<'a>, from: OpId, name: &str) -> Option<(Type<'a>, String)> {
        let mut at = from;
        let module = loop {
            at = body.parent_op(at)?;
            if body[at].is::<spirv::ModuleOp>() {
                break at;
            }
        };
        body.ops(body.top_block(module)).find_map(|o| {
            let found = body[o].is::<spirv::GlobalVariableOp>() && body[o].get("sym_name").and_then(|s| s.text().ok()).as_deref() == Some(name);
            match (found, body[o].get("type")) {
                (true, Some(Attribute::Type(t))) => match SpirvType::try_from(&t) {
                    Ok(SpirvType::Ptr { pointee, storage }) => Some((*pointee, storage)),
                    _ => None,
                },
                _ => None,
            }
        })
    }

    fn constant(body: &Body<'_>, v: ValueId) -> Option<usize> {
        let d = body.def_op(v)?;
        if !(body[d].is::<arith::Constant>() || body[d].is::<spirv::ConstantOp>()) {
            return None;
        }
        usize::try_from(Attrs::as_int(&body[d].get("value")?).ok()?).ok()
    }

    fn element<'a>(body: &Body<'a>, t: &Type<'a>, index: ValueId) -> Option<Type<'a>> {
        match SpirvType::try_from(t) {
            Ok(SpirvType::Array { elem, .. } | SpirvType::RuntimeArray { elem, .. }) => Some(*elem),
            Ok(SpirvType::Matrix { column, .. }) => Some(*column),
            Ok(SpirvType::Struct { members: Some(m), .. }) => m.get(Self::constant(body, index)?).map(|m| m.ty.clone()),
            _ => matches!(t, Type::Shaped(s) if s.kind == ShapedKind::Vector).then(|| t.element_type().clone()),
        }
    }

    fn pointer<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, var: &Attribute<'_>, indices: &[ValueId]) -> Option<(ValueId, Type<'a>)> {
        let name = Self::var_name(var)?.to_owned();
        let (pointee, class) = Self::global(&cr.rw.body, op, &name)?;
        let base = cr.emit(spirv::AddressOfOp { variable: Self::sym(&name), pointer: Self::ptr(pointee.clone(), &class), ..Default::default() });
        if indices.is_empty() {
            return Some((base, pointee));
        }
        let elem = indices.iter().try_fold(pointee, |t, &i| Self::element(&cr.rw.body, &t, i))?;
        let mut operands = vec![base];
        operands.extend_from_slice(indices);
        Some(({ let o_: &[ValueId] = &operands; cr.emit(spirv::AccessChainOp { base_ptr: o_[0], indices: o_[1..].to_vec(), base_ptr_ty: cr.ty(o_[0]), indices_ty: cr.rw.body.types(&o_[1..]), component_ptr: Self::ptr(elem.clone(), &class), ..Default::default() }) }, elem))
    }

    const UNIFORM: &str = "Uniform";

    fn holds_struct(t: &Type<'_>) -> bool {
        match SpirvType::try_from(t) {
            Ok(SpirvType::Struct { .. }) => true,
            Ok(SpirvType::Array { elem, .. }) => Self::holds_struct(&elem),
            _ => false,
        }
    }

    fn gather<'a>(cr: &mut Cr<'_, 'a, '_>, (base, class): (ValueId, &str), at: &mut Vec<ValueId>, ty: &Type<'a>) -> ValueId {
        let parts: Option<Vec<Type<'a>>> = match SpirvType::try_from(ty) {
            Ok(SpirvType::Struct { members: Some(m), .. }) => Some(m.into_iter().map(|x| x.ty).collect()),
            Ok(SpirvType::Array { len, elem, .. }) if Self::holds_struct(&elem) => Some((0..len).map(|_| (*elem).clone()).collect()),
            _ => None,
        };
        let Some(parts) = parts else {
            let mut operands = vec![base];
            operands.extend_from_slice(at);
            let ptr = { let o_: &[ValueId] = &operands; cr.emit(spirv::AccessChainOp { base_ptr: o_[0], indices: o_[1..].to_vec(), base_ptr_ty: cr.ty(o_[0]), indices_ty: cr.rw.body.types(&o_[1..]), component_ptr: Self::ptr(ty.clone(), class), ..Default::default() }) };
            return cr.emit(spirv::LoadOp::new(ptr, None, None, cr.ty(ptr), ty.clone()));
        };
        let mut pieces = Vec::new();
        for (k, t) in parts.iter().enumerate() {
            let i = cr.spirv_const(Type::int(32), Attribute::of_int(k as i128, Type::int(32)));
            at.push(i);
            pieces.push(Self::gather(cr, (base, class), at, t));
            at.pop();
        }
        { let o_: &[ValueId] = &pieces; cr.emit(spirv::CompositeConstructOp { constituents: o_[0..].to_vec(), constituents_ty: cr.rw.body.types(&o_[0..]), result: ty.clone(), ..Default::default() }) }
    }

    fn extract<'a>(cr: &mut Cr<'_, 'a, '_>, v: ValueId, i: usize, ty: &Type<'a>) -> ValueId {
        cr.emit(spirv::CompositeExtractOp::new(v, Attribute::int_array_of(32, &[i as i64]), cr.ty(v), ty.clone()))
    }

    fn columns<'a>(t: &Type<'a>) -> Option<(usize, Type<'a>)> {
        match SpirvType::try_from(t) {
            Ok(SpirvType::Matrix { cols, column }) => Some((cols as usize, *column)),
            _ => None,
        }
    }

    fn sum_columns<'a>(cr: &mut Cr<'_, 'a, '_>, m: ValueId, (cols, column): &(usize, Type<'a>), scale: ValueId) -> ValueId {
        let scalar = Self::scalar(column);
        let mut terms = (0..*cols).map(|i| (i, Self::extract(cr, m, i, column), Self::extract(cr, scale, i, &scalar))).collect::<Vec<_>>().into_iter();
        let term = |cr: &mut Cr<'_, 'a, '_>, (_, c, k): (usize, ValueId, ValueId)| cr.emit(spirv::VectorTimesScalarOp { vector: c, scalar: k, vector_ty: cr.ty(c), scalar_ty: cr.ty(k), result: column.clone(), ..Default::default() });
        let Some(first) = terms.next() else { return m };
        let first = term(cr, first);
        terms.fold(first, |acc, t| {
            let p = term(cr, t);
            cr.emit(spirv::FAddOp { operand1: acc, operand2: p, result: column.clone(), ..Default::default() })
        })
    }

    fn as_opengl<'a>(cr: &mut Cr<'_, 'a, '_>, func: Builtin, args: &[ValueId], ty: &Type<'a>) -> Option<ValueId> {
        let [a, b] = <[ValueId; 2]>::try_from(args).ok()?;
        match func {
            Builtin::MatrixTimesVector => {
                let shape = Self::columns(&Self::ty_of(cr, a))?;
                Some(Self::sum_columns(cr, a, &shape, b))
            }
            Builtin::MatrixTimesMatrix => {
                let shape = Self::columns(&Self::ty_of(cr, a))?;
                let (cols, b_column) = Self::columns(&Self::ty_of(cr, b))?;
                let out: Vec<ValueId> = (0..cols)
                    .map(|j| {
                        let bj = Self::extract(cr, b, j, &b_column);
                        Self::sum_columns(cr, a, &shape, bj)
                    })
                    .collect();
                Some({ let o_: &[ValueId] = &out; cr.emit(spirv::CompositeConstructOp { constituents: o_[0..].to_vec(), constituents_ty: cr.rw.body.types(&o_[0..]), result: ty.clone(), ..Default::default() }) })
            }
            Builtin::VectorTimesMatrix => {
                let (cols, column) = Self::columns(&Self::ty_of(cr, b))?;
                let scalar = Self::scalar(&column);
                let out: Vec<ValueId> = (0..cols)
                    .map(|i| {
                        let c = Self::extract(cr, b, i, &column);
                        cr.emit(spirv::DotOp { vector1: a, vector2: c, vector1_ty: cr.ty(a), result: scalar.clone(), ..Default::default() })
                    })
                    .collect();
                Some({ let o_: &[ValueId] = &out; cr.emit(spirv::CompositeConstructOp { constituents: o_[0..].to_vec(), constituents_ty: cr.rw.body.types(&o_[0..]), result: ty.clone(), ..Default::default() }) })
            }
            _ => None,
        }
    }

    fn cast<'a>(cr: &mut Cr<'_, 'a, '_>, v: ValueId, to: &Type<'a>) -> ValueId {
        let from = Self::ty_of(cr, v);
        if from == *to {
            return v;
        }
        let parts: Option<Vec<Type<'a>>> = match (SpirvType::try_from(&from), SpirvType::try_from(to)) {
            (Ok(SpirvType::Struct { members: Some(_), .. }), Ok(SpirvType::Struct { members: Some(m), .. })) => Some(m.into_iter().map(|x| x.ty).collect()),
            (Ok(SpirvType::Array { .. }), Ok(SpirvType::Array { len, elem, .. })) => Some((0..len).map(|_| (*elem).clone()).collect()),
            (Ok(SpirvType::Matrix { .. }), Ok(SpirvType::Matrix { cols, column })) => Some((0..cols).map(|_| (*column).clone()).collect()),
            _ => None,
        };
        let bool_of = |t: &Type<'_>| *t.element_type() == Type::I1;
        if bool_of(to) && !bool_of(&from) {
            let zero = crate::ArithToSpirv::splat(&from, |_| mlirformat::Scalar::Int(mlirformat::ApInt::from_bits(32, 0)));
            let zero = cr.spirv_const(from.clone(), zero);
            return cr.emit(spirv::INotEqualOp { operand1: v, operand2: zero, operand1_ty: cr.ty(v), result: to.clone(), ..Default::default() });
        }
        let Some(parts) = parts else { return cr.emit(spirv::BitcastOp { operand: v, operand_ty: cr.ty(v), result: to.clone(), ..Default::default() }) };
        let src: Vec<Type<'a>> = match SpirvType::try_from(&from) {
            Ok(SpirvType::Struct { members: Some(m), .. }) => m.into_iter().map(|x| x.ty).collect(),
            Ok(SpirvType::Array { elem, .. }) => (0..parts.len()).map(|_| (*elem).clone()).collect(),
            Ok(SpirvType::Matrix { column, .. }) => (0..parts.len()).map(|_| (*column).clone()).collect(),
            _ => return v,
        };
        let pieces: Vec<ValueId> = parts
            .iter()
            .zip(src)
            .enumerate()
            .map(|(k, (t, s))| {
                let x = Self::extract(cr, v, k, &s);
                Self::cast(cr, x, t)
            })
            .collect();
        { let o_: &[ValueId] = &pieces; cr.emit(spirv::CompositeConstructOp { constituents: o_[0..].to_vec(), constituents_ty: cr.rw.body.types(&o_[0..]), result: to.clone(), ..Default::default() }) }
    }

    fn lanes(t: &Type<'_>) -> Option<usize> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::Vector => match s.shape.as_deref() {
                Some([Dim::Static(n)]) => usize::try_from(*n).ok(),
                _ => None,
            },
            Type::Integer { .. } | Type::Float(_) => Some(1),
            _ => None,
        }
    }

    fn scalar<'a>(t: &Type<'a>) -> Type<'a> {
        match SpirvType::try_from(t) {
            Ok(SpirvType::Matrix { column, .. }) => column.element_type().clone(),
            _ => t.element_type().clone(),
        }
    }

    fn ty_of<'a>(cr: &Cr<'_, 'a, '_>, v: ValueId) -> Type<'a> {
        cr.rw.body[v].ty.clone()
    }

    fn splat<'a>(cr: &mut Cr<'_, 'a, '_>, v: ValueId, to: &Type<'a>) -> ValueId {
        match Self::lanes(to) {
            Some(n) if n > 1 && Self::lanes(&Self::ty_of(cr, v)) == Some(1) => { let o_: &[ValueId] = &vec![v; n]; cr.emit(spirv::CompositeConstructOp { constituents: o_[0..].to_vec(), constituents_ty: cr.rw.body.types(&o_[0..]), result: to.clone(), ..Default::default() }) },
            _ => v,
        }
    }
}

#[patterns(converter, options = GlslClient)]
impl GlslToSpirv {
    #[convert(glsl::GlslLoad)]
    fn load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GlslClient, _: glsl::GlslLoad<'a>) -> bool {
        let Ok(l) = cr.rw.body.head::<GlslLoad>(op) else { return false };
        let Some(indices) = Cr::one_to_one(operands) else { return false };
        let r = cr.rw.body[op].results[0];
        let Some(ty) = cr.converted(&cr.rw.body[r].ty.clone()) else { return false };
        let Some(name) = Self::var_name(&l.var).map(str::to_owned) else { return false };
        let Some((pointee, class)) = Self::global(&cr.rw.body, op, &name) else { return false };
        let Some(elem) = indices.iter().try_fold(pointee.clone(), |t, &i| Self::element(&cr.rw.body, &t, i)) else { return false };
        let loaded = if class == Self::UNIFORM && !indices.is_empty() && Self::holds_struct(&elem) {
            let base = cr.emit(spirv::AddressOfOp { variable: Self::sym(&name), pointer: Self::ptr(pointee, &class), ..Default::default() });
            Self::gather(cr, (base, &class), &mut indices.clone(), &elem)
        } else {
            let Some((ptr, declared)) = Self::pointer(cr, op, &l.var, &indices) else { return false };
            cr.emit(spirv::LoadOp::new(ptr, None, None, cr.ty(ptr), declared))
        };
        let v = Self::cast(cr, loaded, &ty);
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(glsl::GlslStore)]
    fn store<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GlslClient, _: glsl::GlslStore<'a>) -> bool {
        let Ok(s) = cr.rw.body.head::<GlslStore>(op) else { return false };
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some((&value, indices)) = ops.split_first() else { return false };
        let Some((ptr, declared)) = Self::pointer(cr, op, &s.var, indices) else { return false };
        let value = Self::cast(cr, value, &declared);
        cr.replace_by(op, spirv::StoreOp::new(ptr, value, None, None, cr.ty(ptr), cr.ty(value)));
        true
    }

    #[convert(glsl::GlslConstruct)]
    fn construct<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GlslClient, _: glsl::GlslConstruct<'a>) -> bool {
        if cr.rw.body.head::<GlslConstruct>(op).is_err() {
            return false;
        }
        let Some(parts) = Cr::one_to_one(operands) else { return false };
        let r = cr.rw.body[op].results[0];
        let Some(ty) = cr.converted(&cr.rw.body[r].ty.clone()) else { return false };
        if let Some((cols, column)) = Self::columns(&ty) {
            if parts.len() != cols || parts.iter().any(|&p| Self::ty_of(cr, p) != column) {
                return false;
            }
            { let o_: &[ValueId] = &parts; cr.replace_by(op, spirv::CompositeConstructOp { constituents: o_[0..].to_vec(), constituents_ty: cr.rw.body.types(&o_[0..]), result: ty, ..Default::default() }) };
            return true;
        }
        let Some(n) = Self::lanes(&ty) else { return false };
        let elem = ty.element_type().clone();
        let types: Vec<Type<'_>> = parts.iter().map(|&p| Self::ty_of(cr, p)).collect();
        if types.iter().any(|t| *t.element_type() != elem) {
            return false;
        }
        let Some(counts) = types.iter().map(Self::lanes).collect::<Option<Vec<usize>>>() else { return false };
        let construct = |cr: &mut Cr<'_, 'a, '_>, parts: Vec<ValueId>, ty: Type<'a>| {
            let types = cr.rw.body.types(&parts);
            cr.replace_by(op, spirv::CompositeConstructOp { constituents: parts, constituents_ty: types, result: ty, ..Default::default() });
        };
        match (&parts[..], &counts[..]) {
            ([p], [1]) if n > 1 => construct(cr, vec![*p; n], ty),
            ([p], [1]) | ([p], _) if Self::ty_of(cr, *p) == ty => cr.replace_values(op, &[*p]),
            ([p], [_]) if n == 1 => {
                let pt = cr.ty(*p);
                cr.replace_by(op, spirv::CompositeExtractOp::new(*p, Attribute::int_array_of(32, &[0]), pt, ty));
            }
            ([p], [m]) if *m > n => {
                let pt = cr.ty(*p);
                cr.replace_by(op, spirv::VectorShuffleOp { vector1: *p, vector2: *p, components: Attribute::Array((0..n).map(|i| Attribute::i32(i as i64)).collect()), vector1_ty: pt.clone(), vector2_ty: pt, result: ty, ..Default::default() });
            }
            _ if counts.iter().sum::<usize>() == n => construct(cr, parts.to_vec(), ty),
            _ => return false,
        }
        true
    }

    #[convert(glsl::GlslCall)]
    fn builtin<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], client: GlslClient, _: glsl::GlslCall<'a>) -> bool {
        let Ok(c) = cr.rw.body.head::<GlslCall>(op) else { return false };
        let Some(mut args) = Cr::one_to_one(operands) else { return false };
        let r = cr.rw.body[op].results[0];
        let Some(ty) = cr.converted(&cr.rw.body[r].ty.clone()) else { return false };
        let Some(&first) = args.first() else { return false };
        let float = matches!(Self::scalar(&Self::ty_of(cr, first)), Type::Float(_));
        if client == GlslClient::Opengl
            && let Some(v) = Self::as_glsl_compiler(cr, c.func, &args, &ty).or_else(|| Self::as_opengl(cr, c.func, &args, &ty))
        {
            cr.replace_values(op, &[v]);
            return true;
        }
        if c.func.splats() {
            let wide = args.iter().map(|&a| Self::ty_of(cr, a)).max_by_key(|t| Self::lanes(t).unwrap_or(1));
            if let Some(wide) = wide {
                args = args.into_iter().map(|a| Self::splat(cr, a, &wide)).collect();
            }
        }
        let types = cr.rw.body.types(&args);
        let Some(new) = c.func.spirv(float, &args, &types, ty) else { return false };
        cr.replace_box(op, new);
        true
    }

    #[convert(glsl::GlslTexture)]
    fn texture<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GlslClient, _: glsl::GlslTexture<'a>) -> bool {
        let Ok(t) = cr.rw.body.head::<GlslTexture>(op) else { return false };
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if ops.len() != Self::SAMPLE_BASE + usize::from(t.dref) + t.lod.operands() + usize::from(t.offset) {
            return false;
        }
        let r = cr.rw.body[op].results[0];
        let Some(ty) = cr.converted(&cr.rw.body[r].ty.clone()) else { return false };
        let image_operands = Self::mask(t.lod.operand(), t.offset).map(|o| Self::image_operands(&o));
        let sampled = Self::sampled_as(cr, ops[0], &ty);
        let types = cr.rw.body.types(&ops);
        let Some(sample) = t.lod.spirv(t.proj, t.dref, &ops, &types, image_operands, sampled) else { return false };
        let v = cr.rw.emit_box(sample);
        let v = cr.rw.body[v].results[0];
        let v = Self::cast(cr, v, &ty);
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(glsl::GlslTexelFetch)]
    fn texel_fetch<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GlslClient, _: glsl::GlslTexelFetch<'a>) -> bool {
        let Ok(t) = cr.rw.body.head::<GlslTexelFetch>(op) else { return false };
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some((&sampled, rest)) = ops.split_first() else { return false };
        if rest.len() != Self::FETCH_OPERANDS + usize::from(t.offset) {
            return false;
        }
        let Some(image) = Self::image_of(cr, sampled) else { return false };
        let r = cr.rw.body[op].results[0];
        let Some(ty) = cr.converted(&cr.rw.body[r].ty.clone()) else { return false };
        let mut args = vec![image];
        args.extend_from_slice(rest);
        let Some(mask) = Self::mask(Lod::Explicit.operand(), t.offset) else { return false };
        let fetched = Self::sampled_as(cr, sampled, &ty);
        let v = { let o_: &[ValueId] = &args; cr.emit(spirv::ImageFetchOp { image: o_[0], coordinate: o_[1], operand_arguments: o_[2..].to_vec(), image_operands: Some(Self::image_operands(&mask)), image_ty: cr.ty(o_[0]), coordinate_ty: cr.ty(o_[1]), operand_arguments_ty: cr.rw.body.types(&o_[2..]), result: fetched, ..Default::default() }) };
        let v = Self::cast(cr, v, &ty);
        cr.replace_values(op, &[v]);
        true
    }

    /// `c ? x : y` on vectors with a scalar `c`: GLSL picks whole vectors, SPIR-V before 1.4 picks lane by lane, so
    /// every lane gets `c`
    #[convert(arith::Select, benefit = 2)]
    fn select_lanes<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: GlslClient, _: arith::Select<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let ty = Self::ty_of(cr, ops[1]);
        let (Some(n), Some(1)) = (Self::lanes(&ty), Self::lanes(&Self::ty_of(cr, ops[0]))) else { return false };
        let Type::Shaped(s) = &ty else { return false };
        if n < 2 {
            return false;
        }
        let lanes = Type::Shaped(Box::new(mlirformat::Shaped { elem: Type::I1.into(), ..*s.clone() }));
        let c = { let o_: &[ValueId] = &vec![ops[0]; n]; cr.emit(spirv::CompositeConstructOp { constituents: o_[0..].to_vec(), constituents_ty: cr.rw.body.types(&o_[0..]), result: lanes, ..Default::default() }) };
        let v = cr.emit(spirv::SelectOp { condition: c, true_value: ops[1], false_value: ops[2], condition_ty: cr.ty(c), result: ty, ..Default::default() });
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(mlirformat::glsl::GlslDiscard)]
    fn discard(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: GlslClient, _: mlirformat::glsl::GlslDiscard) -> bool {
        cr.replace_by(op, spirv::KillOp { ..Default::default() });
        true
    }
}
