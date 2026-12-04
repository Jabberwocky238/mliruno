use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::{DialectRules, Invalid, Operation, VerifyCx};
use crate::{Attribute, FloatKind, MlirOpt, Parser, R, ShapedKind, Type};

keywords! {
    enum Kind {
        Array = "array",
        CoopMatrix = "coopmatrix",
        Image = "image",
        Ptr = "ptr",
        RtArray = "rtarray",
        SampledImage = "sampled_image",
        Struct = "struct",
        Matrix = "matrix",
        TensorArm = "arm.tensor",
        Sampler = "sampler",
        NamedBarrier = "named_barrier",
    }
}

use super::_enums as enums;

pub(crate) struct SpirvEnum {
    pub(crate) mnemonic: &'static str,
    pub(crate) name: &'static str,
    pub(crate) bits: bool,
    pub(crate) cases: &'static [(&'static str, u32)],
}

impl SpirvEnum {
    fn named(mnemonic: &str) -> Option<&'static SpirvEnum> {
        enums::ENUMS.binary_search_by(|e| e.mnemonic.cmp(mnemonic)).ok().map(|i| &enums::ENUMS[i])
    }

    fn of(name: &str) -> Option<&'static SpirvEnum> {
        enums::ENUMS.iter().find(|e| e.name == name)
    }

    fn value(&self, text: &str) -> Option<u32> {
        let one = |w: &str| self.cases.iter().find(|(c, _)| *c == w.trim()).map(|(_, v)| *v);
        match self.bits {
            true => text.split('|').try_fold(0, |acc, w| Some(acc | one(w)?)),
            false => one(text),
        }
    }

    fn listed(&self) -> String {
        self.cases.iter().map(|(c, _)| *c).collect::<Vec<_>>().join(", ")
    }
}

/// `A|B|..`, the cases of one bit enum, in the order MLIR prints them (the enum's), `None` where
/// they are not the cases of one
pub(crate) fn reprint_bits(body: &str) -> Option<String> {
    let words: Vec<&str> = body.split('|').map(str::trim).collect();
    let e = enums::ENUMS.iter().find(|e| e.bits && words.iter().all(|w| e.cases.iter().any(|(c, _)| c == w)))?;
    let names: Vec<&str> = e.cases.iter().map(|(c, _)| *c).filter(|c| words.contains(c)).collect();
    Some(names.join("|"))
}

struct SpirvText<'a, 'd, 'e> {
    p: Parser<'a, 'd>,
    enclosing: &'e mut Vec<String>,
}

impl<'a, 'd> SpirvText<'a, 'd, '_> {
    fn keyword(&mut self, e: &str, what: &str) -> R<&'a str> {
        let w = self.p.ident().or_else(|_| self.p.err(alloc::format!("expected {what}")))?;
        match SpirvEnum::of(e).and_then(|e| e.value(w)) {
            Some(_) if !w.contains('|') => Ok(w),
            _ => self.p.err(alloc::format!("unknown {what}: {w}")),
        }
    }

    fn dims(&mut self, dynamic: bool) -> R<Vec<i64>> {
        let mut out = Vec::new();
        loop {
            self.p.ws();
            let n = match self.p.rest().as_bytes().first() {
                Some(b'?') if dynamic => {
                    self.p.skip(1);
                    -1
                }
                Some(c) if c.is_ascii_digit() => self.p.number()?,
                _ => return Ok(out),
            };
            out.push(n);
            self.p.ws();
            if !self.p.rest().starts_with('x') {
                return self.p.err("expected 'x' in dimension list");
            }
            self.p.skip(1);
        }
    }

    fn ty(&mut self) -> R<Type<'a>> {
        let t = self.p.ty()?;
        if let Type::Extended(e) = &t
            && let Some(m) = e.name.strip_prefix("spirv.")
            && let Err(why) = Spirv::why(self.p.opt(), m, e.body.as_deref(), self.enclosing)
        {
            return self.p.err(why);
        }
        Ok(t)
    }

    fn element(&mut self) -> R<Type<'a>> {
        let t = self.ty()?;
        match &t {
            Type::Extended(e) if e.name.starts_with("spirv.") => {}
            Type::Extended(e) if !e.name.contains('.') && e.body.is_none() => {}
            Type::Float(_) if Self::scalar(&t) => {}
            Type::Float(_) => return self.p.err(alloc::format!("only 8/16/32/64-bit float type allowed but found '{t}'")),
            Type::Integer { width, .. } if [1, 8, 16, 32, 64].contains(width) => {}
            Type::Integer { .. } => return self.p.err(alloc::format!("only 1/8/16/32/64-bit integer type allowed but found '{t}'")),
            Type::Shaped(s) if s.kind == ShapedKind::Vector => match s.shape.as_deref() {
                Some([d]) if t.element_count().is_some_and(|n| n <= 4) => {
                    let _ = d;
                }
                Some([_]) => return self.p.err("vector length has to be less than or equal to 4"),
                _ => return self.p.err(alloc::format!("only 1-D vector allowed but found '{t}'")),
            },
            _ => return self.p.err(alloc::format!("cannot use '{t}' to compose SPIR-V types")),
        }
        Ok(t)
    }

    fn scalar(t: &Type<'_>) -> bool {
        match t {
            Type::Float(FloatKind::F8E4M3FN | FloatKind::F8E5M2) => true,
            Type::Float(_) => matches!(t.bit_width(), Some(16 | 32 | 64)),
            Type::Integer { width, .. } => [1, 8, 16, 32, 64].contains(width),
            _ => false,
        }
    }

    fn spirv_type(t: &Type<'_>) -> bool {
        match t {
            Type::Extended(e) => e.name.starts_with("spirv.") || (!e.name.contains('.') && e.body.is_none()),
            Type::Shaped(s) if s.kind == ShapedKind::Vector => {
                matches!(s.shape.as_deref(), Some([_])) && t.element_count().is_some_and(|n| [2, 3, 4, 8, 16].contains(&n)) && (Self::scalar(&s.elem) || matches!(&*s.elem, Type::Extended(e) if e.name == "spirv.ptr"))
            }
            t => Self::scalar(t),
        }
    }

    fn stride(&mut self) -> R<()> {
        if self.p.eat(",") {
            self.p.expect("stride")?;
            self.p.expect("=")?;
            if self.p.number::<u32>()? == 0 {
                return self.p.err("ArrayStride must be greater than zero");
            }
        }
        Ok(())
    }

    fn decoration(&mut self) -> R<()> {
        self.keyword("Decoration", "decoration")?;
        if self.p.eat("=") {
            self.p.attr()?;
        }
        Ok(())
    }

    fn image(&mut self) -> R<&'a str> {
        self.element()?;
        let mut dim = "";
        for (i, (cases, what)) in [("Dim", "Dim"), ("ImageDepthInfo", "ImageDepthInfo"), ("ImageArrayedInfo", "ImageArrayedInfo"), ("ImageSamplingInfo", "ImageSamplingInfo"), ("ImageSamplerUseInfo", "ImageSamplerUseInfo"), ("ImageFormat", "ImageFormat")].into_iter().enumerate() {
            self.p.expect(",")?;
            let w = self.keyword(cases, what)?;
            if i == 0 {
                dim = w;
            }
        }
        Ok(dim)
    }

    fn structure(&mut self) -> R<()> {
        let mut named = None;
        if !self.p.at(b'(') {
            let id = self.p.ident()?;
            let enclosing = self.enclosing.iter().any(|n| n == id);
            if self.p.eat(">") {
                return if enclosing { Ok(()) } else { self.p.err("recursive struct reference not nested in struct definition") };
            }
            self.p.expect(",")?;
            if enclosing {
                return self.p.err("identifier already used for an enclosing struct");
            }
            self.enclosing.push(id.into());
            named = Some(());
        }
        let r = self.members();
        if named.is_some() {
            self.enclosing.pop();
        }
        r
    }

    fn members(&mut self) -> R<()> {
        self.p.expect("(")?;
        if self.p.eat(")") {
            return self.p.expect(">");
        }
        let (mut members, mut offsets) = (0usize, 0usize);
        loop {
            if !Self::spirv_type(&self.ty()?) {
                return self.p.err("member type must be a valid SPIR-V type");
            }
            members += 1;
            if self.p.eat("[") {
                self.p.ws();
                let offset = self.p.rest().starts_with(|c: char| c.is_ascii_digit());
                if offset {
                    if offsets != members - 1 {
                        return self.p.err("offset specification must be given for all members");
                    }
                    self.p.number::<u32>()?;
                    offsets += 1;
                }
                if !self.p.eat("]") {
                    if offset {
                        self.p.expect(",")?;
                    }
                    loop {
                        self.decoration()?;
                        if !self.p.eat(",") {
                            break;
                        }
                    }
                    self.p.expect("]")?;
                }
            }
            if !self.p.eat(",") {
                break;
            }
        }
        if offsets != 0 && offsets != members {
            return self.p.err("offset specification must be given for all members");
        }
        self.p.expect(")")?;
        while self.p.eat(",") {
            self.decoration()?;
        }
        self.p.expect(">")
    }

    fn read(&mut self, kind: Kind) -> R<()> {
        self.p.expect("<")?;
        match kind {
            Kind::Array => {
                let dims = self.dims(false)?;
                match dims.as_slice() {
                    [0] => return self.p.err("expected array length greater than 0"),
                    [_] => {}
                    _ => return self.p.err("expected single integer for array element count"),
                }
                self.element()?;
                self.stride()?;
            }
            Kind::RtArray => {
                self.element()?;
                self.stride()?;
            }
            Kind::Ptr => {
                self.element()?;
                self.p.expect(",")?;
                self.keyword("StorageClass", "storage class")?;
            }
            Kind::Image => {
                self.image()?;
            }
            Kind::SampledImage => {
                self.p.ws();
                if !self.p.rest().starts_with("!spirv.image<") {
                    let t = self.p.ty()?;
                    return self.p.err(alloc::format!("sampled image must be composed using image type, got '{t}'"));
                }
                self.p.skip("!spirv.image<".len());
                let dim = self.image()?;
                self.p.expect(">")?;
                if ["SubpassData", "Buffer"].contains(&dim) {
                    return self.p.err(alloc::format!("sampled image Dim must not be SubpassData or Buffer, got {dim}"));
                }
            }
            Kind::CoopMatrix => {
                if self.dims(false)?.len() != 2 {
                    return self.p.err("expected row and column count");
                }
                self.element()?;
                self.p.expect(",")?;
                self.keyword("Scope", "scope <id>")?;
                self.p.expect(",")?;
                self.keyword("CooperativeMatrixUseKHR", "use <id>")?;
            }
            Kind::Matrix => {
                match self.dims(false)?.as_slice() {
                    [c] if (2..=4).contains(c) => {}
                    [_] => return self.p.err("matrix is expected to have 2, 3, or 4 columns"),
                    _ => return self.p.err("expected single unsigned integer for number of columns"),
                }
                let t = self.p.ty()?;
                match &t {
                    Type::Shaped(s) if s.kind == ShapedKind::Vector && s.shape.as_ref().is_some_and(|d| d.len() == 1) => {
                        if !t.element_count().is_some_and(|n| (2..=4).contains(&n)) {
                            return self.p.err("matrix columns size has to be less than or equal to 4 and greater than or equal 2");
                        }
                        if !matches!(*s.elem, Type::Float(_)) {
                            return self.p.err(alloc::format!("matrix columns' elements must be of Float type, got '{}'", s.elem));
                        }
                    }
                    Type::Shaped(s) if s.kind == ShapedKind::Vector => return self.p.err(alloc::format!("only 1-D vector allowed but found '{t}'")),
                    _ => return self.p.err(alloc::format!("matrix must be composed using vector type, got '{t}'")),
                }
            }
            Kind::Sampler | Kind::NamedBarrier => {}
            Kind::TensorArm => {
                let dims = if self.p.eat("*") {
                    self.p.ws();
                    if !self.p.rest().starts_with('x') {
                        return self.p.err("expected 'x' in dimension list");
                    }
                    self.p.skip(1);
                    None
                } else {
                    Some(self.dims(true)?)
                };
                if let Some(d) = &dims {
                    if d.is_empty() {
                        return self.p.err("arm.tensors do not support rank zero");
                    }
                    if d.contains(&0) {
                        return self.p.err("arm.tensors do not support zero dimensions");
                    }
                    if d.iter().any(|x| *x < 0) && d.iter().any(|x| *x > 0) {
                        return self.p.err("arm.tensor shape dimensions must be either fully dynamic or completed shaped");
                    }
                }
                self.element()?;
            }
            Kind::Struct => return self.structure(),
        }
        self.p.expect(">")
    }
}

pub(crate) struct Spirv;

impl Spirv {
    fn why(opt: &MlirOpt, mnemonic: &str, body: Option<&str>, enclosing: &mut Vec<String>) -> Result<(), String> {
        let kind = Kind::try_from(mnemonic).map_err(|()| alloc::format!("unknown SPIR-V type: {mnemonic}"))?;
        if matches!(kind, Kind::Sampler | Kind::NamedBarrier) {
            return body.map_or(Ok(()), |b| Err(alloc::format!("unexpected `{b}` after `spirv.{mnemonic}`")));
        }
        let body = body.ok_or_else(|| alloc::format!("`spirv.{mnemonic}` needs `<...>`"))?;
        let mut s = SpirvText { p: Parser::new(body, opt), enclosing };
        s.read(kind)
            .and_then(|()| {
                s.p.ws();
                if s.p.rest().is_empty() { Ok(()) } else { s.p.err("expected end of the type") }
            })
            .map_err(|e| e.placed(body).to_string())
    }
}

/// The ops whose verifier is `verifyGroupNonUniformArithmeticOp`
const GROUP_ARITH: &[&str] = &[
    "spirv.GroupNonUniformBitwiseAnd", "spirv.GroupNonUniformBitwiseOr", "spirv.GroupNonUniformBitwiseXor", "spirv.GroupNonUniformFAdd",
    "spirv.GroupNonUniformFMax", "spirv.GroupNonUniformFMin", "spirv.GroupNonUniformFMul", "spirv.GroupNonUniformIAdd", "spirv.GroupNonUniformIMul",
    "spirv.GroupNonUniformLogicalAnd", "spirv.GroupNonUniformLogicalOr", "spirv.GroupNonUniformLogicalXor", "spirv.GroupNonUniformSMax",
    "spirv.GroupNonUniformSMin", "spirv.GroupNonUniformUMax", "spirv.GroupNonUniformUMin",
];

/// The ops whose verifier is `verifyArithmeticExtendedBinaryOp`
const EXTENDED_BINARY: &[&str] = &["spirv.IAddCarry", "spirv.ISubBorrow", "spirv.SMulExtended", "spirv.UMulExtended"];

/// The ops whose verifier is `verifyFloatIntegerBuiltin` (of operands 0 and 1)
const FLOAT_INT: &[&str] = &["spirv.CL.ldexp", "spirv.CL.pown", "spirv.CL.rootn", "spirv.GL.Ldexp"];

/// A dimension a matrix op's `PredOpTrait` compares
#[derive(Clone, Copy)]
enum MatDim {
    Rows,
    Columns,
    /// A vector's element count
    Elements,
}

/// A trait of a matrix op, its values named by their place: operands, then the result
#[derive(Clone, Copy)]
enum MatRule {
    /// `AllElementTypesMatch`
    Elem(&'static [(&'static str, usize)]),
    /// `SPIRV_MatrixDimMatch` / `SPIRV_MatrixVectorDimMatch`
    Dim((&'static str, usize), MatDim, (&'static str, usize), MatDim),
}

const RES: usize = usize::MAX;

/// The spirv matrix ops' traits, in their order in SPIRVMatrixOps.td
const MATRIX: &[(&str, &[MatRule])] = {
    use MatDim::*;
    use MatRule::*;
    &[
        (
            "spirv.MatrixTimesMatrix",
            &[
                Elem(&[("leftmatrix", 0), ("rightmatrix", 1), ("result", RES)]),
                Dim(("leftmatrix", 0), Columns, ("rightmatrix", 1), Rows),
                Dim(("rightmatrix", 1), Columns, ("result", RES), Columns),
                Dim(("leftmatrix", 0), Rows, ("result", RES), Rows),
            ],
        ),
        (
            "spirv.OuterProduct",
            &[Elem(&[("vector1", 0), ("vector2", 1), ("result", RES)]), Dim(("result", RES), Rows, ("vector1", 0), Elements), Dim(("result", RES), Columns, ("vector2", 1), Elements)],
        ),
        ("spirv.MatrixTimesScalar", &[Elem(&[("matrix", 0), ("scalar", 1)])]),
        (
            "spirv.MatrixTimesVector",
            &[Elem(&[("matrix", 0), ("result", RES)]), Elem(&[("vector", 1), ("result", RES)]), Dim(("matrix", 0), Columns, ("vector", 1), Elements), Dim(("matrix", 0), Rows, ("result", RES), Elements)],
        ),
        ("spirv.Transpose", &[Elem(&[("matrix", 0), ("result", RES)]), Dim(("matrix", 0), Rows, ("result", RES), Columns), Dim(("matrix", 0), Columns, ("result", RES), Rows)]),
        (
            "spirv.VectorTimesMatrix",
            &[Elem(&[("vector", 0), ("result", RES)]), Elem(&[("matrix", 1), ("result", RES)]), Dim(("matrix", 1), Rows, ("vector", 0), Elements), Dim(("matrix", 1), Columns, ("result", RES), Elements)],
        ),
    ]
};

/// A trait of an image op on its image (`SPIRVImageOps.td`)
#[derive(Clone, Copy)]
enum ImgRule {
    DimIs(&'static [&'static str]),
    DimIsNot(&'static [&'static str]),
    MsIs(&'static [&'static str]),
    SampledIs(&'static [&'static str]),
    /// `SPIRV_NoneOrElementMatchImage` of the named value at that place (operands, then the result)
    ElemMatch(&'static str, usize),
    /// `SPIRV_ImageOperandIsPresent<"image_operands", ["Lod", "Grad"]>`
    LodOrGrad,
    /// The result is the `!spirv.sampled_image` of the image
    Wraps,
    /// The result is the image of the sampled image
    ImageOf,
    /// The result is the element type of the sampled image's image
    ElemOf,
}

/// The image ops: whether their operand 0 is a sampled image (else an image), and their traits
const IMAGE: &[(&str, bool, &[ImgRule])] = {
    use ImgRule::*;
    &[
        ("spirv.SampledImage", false, &[Wraps, DimIsNot(&["SubpassData"]), SampledIs(&["SamplerUnknown", "NeedSampler"])]),
        ("spirv.ImageDrefGather", true, &[DimIs(&["Dim2D", "Cube", "Rect"]), MsIs(&["SingleSampled"]), ElemMatch("result", RES)]),
        ("spirv.ImageRead", false, &[SampledIs(&["SamplerUnknown", "NoSampler"]), ElemMatch("result", RES)]),
        ("spirv.ImageWrite", false, &[SampledIs(&["SamplerUnknown", "NoSampler"]), DimIsNot(&["SubpassData"]), ElemMatch("texel", 2)]),
        ("spirv.Image", true, &[ImageOf]),
        ("spirv.ImageSampleExplicitLod", true, &[DimIsNot(&["Buffer"]), MsIs(&["SingleSampled"]), ElemMatch("result", RES), LodOrGrad]),
        ("spirv.ImageSampleImplicitLod", true, &[DimIsNot(&["Buffer"]), MsIs(&["SingleSampled"]), ElemMatch("result", RES)]),
        ("spirv.ImageSampleProjDrefImplicitLod", true, &[DimIsNot(&["Buffer"]), MsIs(&["SingleSampled"]), ElemOf]),
        ("spirv.ImageFetch", false, &[DimIsNot(&["Cube"]), SampledIs(&["NeedSampler"]), ElemMatch("result", RES)]),
    ]
};

/// The type of a typed attribute, as text (`None`: one with no type read here)
fn attr_type(a: &Attribute<'_>) -> Option<String> {
    match a {
        Attribute::Bool(_) => Some(String::from("i1")),
        Attribute::Int { ty, .. } => Some(ty.as_ref().map_or(String::from("i64"), |t| t.to_string())),
        Attribute::Float { ty, .. } => Some(ty.as_ref().map_or(String::from("f64"), |t| t.to_string())),
        _ => None,
    }
}

/// `text` without whitespace
fn bare(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

impl Spirv {
    /// The parameters of an image type's text `!spirv.image<T, Dim, Depth, Arrayed, MS, Sampled,
    /// Format>`, or of the image of a `!spirv.sampled_image<..>`, without whitespace
    fn image_params(text: &str, sampled: bool) -> Option<Vec<String>> {
        let mut t = bare(text);
        if sampled {
            t = String::from(t.strip_prefix("!spirv.sampled_image<")?.strip_suffix('>')?);
        }
        let body = t.strip_prefix("!spirv.image<")?.strip_suffix('>')?;
        let (mut out, mut depth, mut start) = (Vec::new(), 0i32, 0);
        for (i, c) in body.char_indices() {
            match c {
                '<' | '(' | '[' => depth += 1,
                '>' | ')' | ']' => depth -= 1,
                ',' if depth == 0 => {
                    out.push(String::from(&body[start..i]));
                    start = i + 1;
                }
                _ => {}
            }
        }
        out.push(String::from(&body[start..]));
        (out.len() == 7).then_some(out)
    }

    fn image_ops(op: &Operation<'_>) -> Result<(), String> {
        let Some((_, sampled, rules)) = IMAGE.iter().find(|(n, ..)| *n == &*op.name) else { return Ok(()) };
        if op.ty.inputs.len() != op.operands.len() || op.ty.results.len() != op.results.len() {
            return Ok(());
        }
        let Some(img) = op.ty.inputs.first() else { return Ok(()) };
        let img_text = img.to_string();
        let Some(ps) = Self::image_params(&img_text, *sampled) else { return Ok(()) };
        let at = |i: usize| if i == RES { op.ty.results.first() } else { op.ty.inputs.get(i) };
        let is = |k: usize, vs: &[&str]| vs.contains(&&*ps[k]);
        for r in *rules {
            let (ok, what) = match *r {
                ImgRule::DimIs(vs) => (is(1, vs), alloc::format!("the Dim operand of the underlying image must be {}", vs.join(" or "))),
                ImgRule::DimIsNot(vs) => (!is(1, vs), alloc::format!("the Dim operand of the underlying image must not be {}", vs.join(" or "))),
                ImgRule::MsIs(vs) => (is(4, vs), alloc::format!("the MS operand of the underlying image type must be {}", vs.join(" or "))),
                ImgRule::SampledIs(vs) => (is(5, vs), alloc::format!("the sampled operand of the underlying image must be {}", vs.join(" or "))),
                ImgRule::ElemMatch(name, i) => {
                    let Some(t) = at(i) else { continue };
                    let ok = ps[0] == "none" || bare(&t.element_type().to_string()) == ps[0];
                    (ok, alloc::format!("the {name} component type must match the image sampled type"))
                }
                ImgRule::LodOrGrad => {
                    let Some(a) = crate::op::prop(op, "image_operands") else { continue };
                    let text = a.to_string();
                    let words = text.split(|c: char| !c.is_ascii_alphanumeric());
                    (words.clone().any(|w| w == "Lod" || w == "Grad"), String::from("either Lod or Grad image operands must be present"))
                }
                ImgRule::Wraps => {
                    let Some(r) = at(RES) else { continue };
                    let ok = bare(&r.to_string()).strip_prefix("!spirv.sampled_image<").and_then(|x| x.strip_suffix('>')).is_none_or(|x| x == bare(&img_text));
                    (ok, String::from("type of 'result' wraps the image type of 'image'"))
                }
                ImgRule::ImageOf => {
                    let Some(r) = at(RES) else { continue };
                    let inner = bare(&img_text);
                    let ok = inner.strip_prefix("!spirv.sampled_image<").and_then(|x| x.strip_suffix('>')).is_none_or(|x| x == bare(&r.to_string()));
                    (ok, String::from("type of 'result' matches image type of 'sampled_image'"))
                }
                ImgRule::ElemOf => {
                    let Some(r) = at(RES) else { continue };
                    (bare(&r.to_string()) == ps[0], String::from("type of 'result' matches image type of 'sampled_image'"))
                }
            };
            if !ok {
                return Err(alloc::format!("failed to verify that {what}"));
            }
        }
        Ok(())
    }

    /// `verifyImageOperands`: the image operands' arguments, after the op's fixed operands
    fn image_operands(op: &Operation<'_>) -> Result<(), String> {
        // the fixed operands, and whether the op is sampling / implicit-lod / explicit-lod / fetch
        let (fixed, implicit, explicit, fetch) = match &*op.name {
            "spirv.ImageDrefGather" => (3, false, false, false),
            "spirv.ImageRead" => (2, false, false, false),
            "spirv.ImageWrite" => (3, false, false, false),
            "spirv.ImageSampleExplicitLod" => (2, false, true, false),
            "spirv.ImageSampleImplicitLod" => (2, true, false, false),
            "spirv.ImageSampleProjDrefImplicitLod" => (3, true, false, false),
            "spirv.ImageFetch" => (2, false, false, true),
            _ => return Ok(()),
        };
        if op.ty.inputs.len() != op.operands.len() || op.operands.len() < fixed {
            return Ok(());
        }
        let args = &op.ty.inputs[fixed..];
        let sampling = IMAGE.iter().any(|(n, sampled, _)| *n == &*op.name && *sampled);
        let Some(attr) = crate::op::prop(op, "image_operands") else {
            return if args.is_empty() { Ok(()) } else { Err("the Image Operands should encode what operands follow, as per Image Operands".into()) };
        };
        let text = attr.to_string();
        let has = |w: &str| text.split(|c: char| !c.is_ascii_alphanumeric()).any(|x| x == w);
        if has("Lod") && has("Grad") {
            return Err("it is invalid to set both the Lod and Grad bits".into());
        }
        let Some(ps) = op.ty.inputs.first().and_then(|t| Self::image_params(&t.to_string(), sampling)) else { return Ok(()) };
        let dims_ok = ["Dim1D", "Dim2D", "Dim3D", "Cube"].contains(&&*ps[1]);
        let single = ps[4] == "SingleSampled";
        let float = |t: &Type<'_>| matches!(t, Type::Float(_));
        let mut index = 0;
        if has("Bias") {
            if !implicit {
                return Err("Bias is only valid with implicit-lod instructions".into());
            }
            let Some(t) = args.get(index) else { return Err("Bias operand requires 1 argument".into()) };
            if !float(t) {
                return Err("Bias must be a floating-point type scalar".into());
            }
            if !dims_ok {
                return Err("Bias must only be used with an image type that has a dim operand of 1D, 2D, 3D, or Cube".into());
            }
            if !single {
                return Err("Bias must only be used with an image type that has a MS operand of 0".into());
            }
            index += 1;
        }
        if has("Lod") {
            if !explicit && !fetch {
                return Err("Lod is only valid with explicit-lod and fetch instructions".into());
            }
            let Some(t) = args.get(index) else { return Err("Lod operand requires 1 argument".into()) };
            if sampling && !float(t) {
                return Err("for sampling operations, Lod must be a floating-point type scalar".into());
            }
            if !sampling && !matches!(t, Type::Integer { .. }) {
                return Err("for fetch operations, Lod must be an integer type scalar".into());
            }
            if !dims_ok {
                return Err("Lod must only be used with an image type that has a dim operand of 1D, 2D, 3D, or Cube".into());
            }
            if !single {
                return Err("Lod must only be used with an image type that has a MS operand of 0".into());
            }
            index += 1;
        }
        if has("Grad") {
            if !explicit {
                return Err("Grad is only valid with explicit-lod instructions".into());
            }
            let (Some(dx), Some(dy)) = (args.get(index), args.get(index + 1)) else { return Err("Grad operand requires 2 arguments (scalars or vectors)".into()) };
            if !single {
                return Err("Grad must only be used with an image type that has a MS operand of 0".into());
            }
            let coord = &op.ty.inputs[1];
            let n = match Self::lanes(coord) {
                Some(k) => k - usize::from(ps[3] == "Arrayed"),
                None => 1,
            };
            const COUNT: &str = "number of components of each Grad argument must equal the number of components in coordinate, minus the array layer component, if present";
            match (Self::lanes(dx), Self::lanes(dy)) {
                (Some(x), Some(y)) => {
                    if x != y || x != n {
                        return Err(COUNT.into());
                    }
                    if !float(dx.element_type()) || !float(dy.element_type()) {
                        return Err("Grad arguments must be a vector of floating-point type".into());
                    }
                }
                _ if float(dx) && float(dy) => {
                    if n != 1 {
                        return Err(COUNT.into());
                    }
                }
                _ => return Err("Grad arguments must be a scalar or vector of floating-point type".into()),
            }
            index += 2;
        }
        if index < args.len() {
            return Err("too many image operand arguments have been provided".into());
        }
        Ok(())
    }

    /// A SPIR-V composite type's text: its element count (`None`: not known at compile time) and
    /// its element types' texts (one for all, or one for each struct member)
    fn composite(text: &str) -> Option<(Option<usize>, Vec<String>)> {
        let t = text.trim();
        // the parameters of `<..>` split at the top-level commas
        let params = |body: &str| -> Vec<String> {
            let (mut out, mut depth, mut start) = (Vec::new(), 0i32, 0);
            for (i, c) in body.char_indices() {
                match c {
                    '<' | '(' | '[' | '{' => depth += 1,
                    '>' | ')' | ']' | '}' => depth -= 1,
                    ',' if depth == 0 => {
                        out.push(String::from(body[start..i].trim()));
                        start = i + 1;
                    }
                    _ => {}
                }
            }
            out.push(String::from(body[start..].trim()));
            out
        };
        let counted = |p: &str| -> Option<(usize, String)> {
            let (n, e) = p.split_once('x')?;
            Some((n.trim().parse().ok()?, String::from(e.trim())))
        };
        if let Some(b) = t.strip_prefix("vector<").and_then(|b| b.strip_suffix('>')) {
            let (n, e) = counted(b)?;
            return (!e.contains('x') || e.starts_with('!')).then(|| (Some(n), alloc::vec![e]));
        }
        if let Some(b) = t.strip_prefix("!spirv.array<").and_then(|b| b.strip_suffix('>')) {
            let (n, e) = counted(params(b).first()?)?;
            return Some((Some(n), alloc::vec![e]));
        }
        if let Some(b) = t.strip_prefix("!spirv.matrix<").and_then(|b| b.strip_suffix('>')) {
            let (n, e) = counted(b)?;
            return Some((Some(n), alloc::vec![e]));
        }
        if let Some(b) = t.strip_prefix("!spirv.rtarray<").and_then(|b| b.strip_suffix('>')) {
            return Some((None, alloc::vec![params(b).first()?.clone()]));
        }
        if let Some(b) = t.strip_prefix("!spirv.coopmatrix<").and_then(|b| b.strip_suffix('>')) {
            let first = params(b).first()?.clone();
            return Some((None, alloc::vec![String::from(first.rsplit('x').next()?.trim())]));
        }
        if let Some(b) = t.strip_prefix("!spirv.struct<").and_then(|b| b.strip_suffix('>')) {
            // an identified struct's members: as those of a literal one (`None`: not known here)
            let literal = match params(b).as_slice() {
                [first, ..] if !first.starts_with('(') => {
                    let rest = b.split_once(',').map(|(_, r)| r.trim()).unwrap_or("");
                    alloc::format!("!spirv.struct<{rest}>")
                }
                _ => String::from(t),
            };
            let read = |text: &str| Parser::read(text, |p| p.ty()).ok().and_then(|ty| Self::struct_members(&ty).map(|ms| ms.iter().map(|m| m.to_string()).collect::<Vec<_>>()));
            return Some(match read(&literal) {
                Some(ms) if literal.contains('(') => (Some(ms.len()), ms),
                _ => (None, Vec::new()),
            });
        }
        None
    }

    /// The element `i` of a composite of [`Self::composite`]
    fn member(elems: &[String], i: usize) -> Option<&String> {
        if elems.len() == 1 { elems.first() } else { elems.get(i) }
    }

    /// `getElementType` of `CompositeExtract` / `CompositeInsert`
    fn extracted(op: &Operation<'_>, composite: &Type<'_>) -> Result<Option<String>, String> {
        let Some(Attribute::Array(is)) = crate::op::prop(op, "indices") else { return Ok(None) };
        if is.is_empty() {
            return Err("expected at least one index for spirv.CompositeExtract".into());
        }
        let mut t = composite.to_string();
        for i in is.iter() {
            let Attribute::Int { lit, .. } = i else { return Ok(None) };
            let Ok(k) = lit.trim().parse::<i64>() else { return Ok(None) };
            let Some((n, elems)) = Self::composite(&t) else {
                return Err(alloc::format!("cannot extract from non-composite type '{t}' with index {k}"));
            };
            if let Some(n) = n
                && (k < 0 || k as usize >= n)
            {
                return Err(alloc::format!("index {k} out of bounds for '{t}'"));
            }
            let Some(e) = Self::member(&elems, usize::try_from(k).unwrap_or(0)) else { return Ok(None) };
            t = e.clone();
        }
        Ok(Some(t))
    }

    fn composites(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        if op.ty.inputs.len() != op.operands.len() || op.ty.results.len() != op.results.len() {
            return Ok(());
        }
        let (ins, outs) = (&op.ty.inputs, &op.ty.results);
        match &*op.name {
            "spirv.CompositeExtract" => {
                if let (Some(c), Some(r)) = (ins.first(), outs.first())
                    && let Some(want) = Self::extracted(op, c)?
                    && bare(&want) != bare(&r.to_string())
                {
                    return Err(alloc::format!("invalid result type: expected '{want}' but provided '{r}'"));
                }
            }
            "spirv.CompositeInsert" => {
                if let ([obj, c], Some(r)) = (ins.as_slice(), outs.first()) {
                    if let Some(want) = Self::extracted(op, c)?
                        && bare(&want) != bare(&obj.to_string())
                    {
                        return Err(alloc::format!("object operand type should be '{want}', but found '{obj}'"));
                    }
                    if !Self::same(c, r) {
                        return Err(alloc::format!("result type should be the same as the composite type, but found '{c}' vs '{r}'"));
                    }
                }
            }
            "spirv.CompositeConstruct" => {
                let Some(r) = outs.first() else { return Ok(()) };
                let rt = r.to_string();
                let Some((n, elems)) = Self::composite(&rt) else { return Ok(()) };
                if rt.trim_start().starts_with("!spirv.coopmatrix<") {
                    if ins.len() != 1 {
                        return Err(alloc::format!("has incorrect number of operands: expected 1, but provided {}", ins.len()));
                    }
                    if bare(&elems[0]) != bare(&ins[0].to_string()) {
                        return Err(alloc::format!("operand type mismatch: expected operand type '{}', but provided '{}'", elems[0], ins[0]));
                    }
                    return Ok(());
                }
                let Some(n) = n else { return Ok(()) };
                if ins.len() == n {
                    for (i, t) in ins.iter().enumerate() {
                        if let Some(e) = Self::member(&elems, i)
                            && bare(e) != bare(&t.to_string())
                        {
                            return Err(alloc::format!("operand type mismatch: expected operand type '{e}', but provided '{t}'"));
                        }
                    }
                    return Ok(());
                }
                if !matches!(r, Type::Shaped(s) if s.kind == ShapedKind::Vector) {
                    return Err("expected to return a vector or cooperative matrix when the number of constituents is less than what the result needs".into());
                }
                let mut total = 0;
                for t in ins {
                    let (k, e) = match t {
                        Type::Shaped(s) if s.kind == ShapedKind::Vector => (Self::lanes(t).unwrap_or(0), t.element_type()),
                        Type::Integer { .. } | Type::Float(_) => (1, t),
                        _ => return Err(alloc::format!("operand type mismatch: expected operand to have a scalar or vector type, but provided '{t}'")),
                    };
                    if !Self::same(e, r.element_type()) {
                        return Err(alloc::format!("operand element type mismatch: expected to be '{}', but provided '{e}'", r.element_type()));
                    }
                    total += k;
                }
                if total != n {
                    return Err(alloc::format!("has incorrect number of operands: expected {n}, but provided {total}"));
                }
            }
            "spirv.AccessChain" => {
                let Some(base) = ins.first() else { return Ok(()) };
                let bt = base.to_string();
                let Some(mut t) = bt.trim().strip_prefix("!spirv.ptr<").and_then(|b| b.strip_suffix('>')).and_then(|b| b.rsplit_once(',')).map(|(p, _)| String::from(p.trim())) else { return Ok(()) };
                let mut index = 0i64;
                for ix in op.operands.iter().skip(1) {
                    let Some((n, elems)) = Self::composite(&t) else {
                        return Err(alloc::format!("cannot extract from non-composite type '{t}' with index {index}"));
                    };
                    index = 0;
                    if t.trim_start().starts_with("!spirv.struct<") {
                        match v.producer(*ix) {
                            None => return Ok(()),
                            Some(None) => return Err("index must be an integer spirv.Constant to access element of spirv.struct".into()),
                            Some(Some(p)) => match Self::constant(v, *ix) {
                                Ok(Some(c)) => index = c,
                                Ok(None) => return Ok(()),
                                Err(()) => return Err(alloc::format!("index must be an integer spirv.Constant to access element of spirv.struct, but provided {}", p.name)),
                            },
                        }
                        if index < 0 || n.is_some_and(|n| index as usize >= n) {
                            return Err(alloc::format!("index {index} out of bounds for '{t}'"));
                        }
                    }
                    let Some(e) = Self::member(&elems, usize::try_from(index).unwrap_or(0)) else { return Ok(()) };
                    t = e.clone();
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// A `!spirv.ptr<T, SC>`'s pointee and storage class, as text
    fn ptr_parts(t: &Type<'_>) -> Option<(String, String)> {
        let text = t.to_string();
        let (p, sc) = text.trim().strip_prefix("!spirv.ptr<")?.strip_suffix('>')?.rsplit_once(',')?;
        Some((String::from(p.trim()), String::from(sc.trim())))
    }

    /// Whether an op's memory-access attribute `name` has the bit `bit`
    fn has_bit(op: &Operation<'_>, name: &str, bit: &str) -> Option<bool> {
        let text = crate::op::prop(op, name)?.to_string();
        Some(text.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w == bit))
    }

    /// `verifyMemoryAccessAttribute` of an op's memory-access attribute and its alignment
    fn memory_access(op: &Operation<'_>, access: &str, alignment: &str) -> Result<(), String> {
        let aligned = crate::op::prop(op, alignment).is_some();
        match Self::has_bit(op, access, "Aligned") {
            None if aligned => Err("invalid alignment specification without aligned memory access specification".into()),
            Some(true) if !aligned => Err("missing alignment value".into()),
            Some(false) if aligned => Err("invalid alignment specification with non-aligned memory access specification".into()),
            _ => Ok(()),
        }
    }

    /// Checks of single ops' verifiers on pointers, dot products, cooperative matrices and branches
    fn more(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        let typed = op.ty.inputs.len() == op.operands.len() && op.ty.results.len() == op.results.len();
        let (ins, outs) = (&op.ty.inputs, &op.ty.results);
        const PRIVATE: &[&str] = &["Workgroup", "CrossWorkgroup", "Function"];
        match &*op.name {
            name @ ("spirv.PtrCastToGeneric" | "spirv.GenericCastToPtr" | "spirv.GenericCastToPtrExplicit") if typed => {
                let (Some((pa, sa)), Some((pb, sb))) = (ins.first().and_then(Self::ptr_parts), outs.first().and_then(Self::ptr_parts)) else { return Ok(()) };
                if name == "spirv.PtrCastToGeneric" {
                    if !PRIVATE.contains(&&*sa) {
                        return Err("pointer must point to the Workgroup, CrossWorkgroup, or Function Storage Class".into());
                    }
                    if sb != "Generic" {
                        return Err("result type must be of storage class Generic".into());
                    }
                } else {
                    if sa != "Generic" {
                        return Err("pointer type must be of storage class Generic".into());
                    }
                    if !PRIVATE.contains(&&*sb) {
                        return Err("result must point to the Workgroup, CrossWorkgroup, or Function Storage Class".into());
                    }
                }
                if bare(&pa) != bare(&pb) {
                    return Err(alloc::format!("pointer operand's pointee type must have the same as the op result type, but found '{pa}' vs '{pb}'"));
                }
            }
            "spirv.SDot" | "spirv.SUDot" | "spirv.UDot" | "spirv.SDotAccSat" | "spirv.SUDotAccSat" | "spirv.UDotAccSat" if typed => {
                let (Some(f), Some(r)) = (ins.first(), outs.first()) else { return Ok(()) };
                let format = crate::op::prop(op, "format");
                if let Type::Integer { width, .. } = f {
                    let Some(fmt) = format else { return Err("requires Packed Vector Format attribute for integer vector operands".into()) };
                    if *width != 32 {
                        let text = fmt.to_string();
                        let name = text.rsplit(['<', ' ']).next().unwrap_or("").trim_end_matches('>');
                        return Err(alloc::format!("with specified Packed Vector Format ({name}) requires integer vector operands to be 32-bits wide"));
                    }
                } else if format.is_some() {
                    return Err(alloc::format!("with invalid format attribute for vector operands of type '{f}'"));
                }
                if let (Some(x), Some(y)) = (Self::bits(f), Self::bits(r))
                    && x > y
                {
                    return Err(alloc::format!("result type has insufficient bit-width ({y} bits) for the specified vector operand type ({x} bits)"));
                }
            }
            "spirv.BranchConditional" => {
                if let Some(Attribute::Array(ws)) = crate::op::prop(op, "branch_weights") {
                    if ws.len() != 2 {
                        return Err("must have exactly two branch weights".into());
                    }
                    if ws.iter().all(|w| matches!(w, Attribute::Int { lit, .. } if lit.trim().parse::<i128>().is_ok_and(|x| x == 0))) {
                        return Err("branch weights cannot both be zero".into());
                    }
                }
            }
            "spirv.GroupNonUniformBroadcast" => {
                // before SPIR-V 1.5 (the default target), a constant id
                let newer = v.parents().iter().any(|p| p.attributes.iter().any(|a| a.name == "spirv.target_env" && a.value.as_ref().is_some_and(|val| ["v1.5", "v1.6"].iter().any(|x| val.to_string().contains(x)))));
                if !newer
                    && let Some(id) = op.operands.get(1)
                    && matches!(v.producer(*id), Some(p) if !p.is_some_and(|p| matches!(&*p.name, "spirv.Constant" | "spirv.mlir.referenceof")))
                {
                    return Err("id must be the result of a constant op".into());
                }
            }
            "spirv.CopyMemory" if typed => {
                if let [a, b] = ins.as_slice()
                    && let (Some((pa, _)), Some((pb, _))) = (Self::ptr_parts(a), Self::ptr_parts(b))
                    && bare(&pa) != bare(&pb)
                {
                    return Err("both operands must be pointers to the same type".into());
                }
                Self::memory_access(op, "memory_access", "alignment")?;
                Self::memory_access(op, "source_memory_access", "source_alignment")?;
            }
            name @ ("spirv.KHR.CooperativeMatrixLoad" | "spirv.KHR.CooperativeMatrixStore") if typed => {
                if let Some((p, _)) = ins.first().and_then(Self::ptr_parts)
                    && Self::composite(&p).is_some()
                    && !p.trim_start().starts_with("vector<")
                {
                    return Err(alloc::format!("Pointer must point to a scalar or vector type but provided '{p}'"));
                }
                if crate::op::prop(op, "memory_operand").is_some() {
                    let has = |b: &str| Self::has_bit(op, "memory_operand", b).unwrap_or(false);
                    if name.ends_with("Load") && has("MakePointerAvailable") {
                        return Err("not compatible with memory operand 'MakePointerAvailable'".into());
                    }
                    if name.ends_with("Store") && has("MakePointerVisible") {
                        return Err("not compatible with memory operand 'MakePointerVisible'".into());
                    }
                    let aligned = crate::op::prop(op, "alignment").is_some();
                    if has("Aligned") && !aligned {
                        return Err("missing value for the 'Aligned' memory operand".into());
                    }
                    if !has("Aligned") && aligned {
                        return Err("found alignment attribute for non-'Aligned' memory operand".into());
                    }
                }
            }
            "spirv.FunctionCall" if typed => {
                let Some(Attribute::SymbolRef(callee)) = crate::op::prop(op, "callee") else { return Ok(()) };
                let name = callee.last().map_or("", |n| n.trim_matches('"'));
                let Some(f) = v.nearest_symbol(name).filter(|f| f.name == "spirv.func") else {
                    return Err(alloc::format!("callee function '{name}' not found in nearest symbol table"));
                };
                let Some(ft) = Self::function_type(f) else { return Ok(()) };
                if ft.inputs.len() != ins.len() {
                    return Err(alloc::format!("has incorrect number of operands for callee: expected {}, but provided {}", ft.inputs.len(), ins.len()));
                }
                for (i, (want, got)) in ft.inputs.iter().zip(ins).enumerate() {
                    if !Self::same(want, got) {
                        return Err(alloc::format!("operand type mismatch: expected operand type '{want}', but provided '{got}' for operand number {i}"));
                    }
                }
                if ft.results.len() != outs.len() {
                    return Err(alloc::format!("has incorrect number of results has for callee: expected {}, but provided {}", ft.results.len(), outs.len()));
                }
                if let (Some(want), Some(got)) = (ft.results.first(), outs.first())
                    && !Self::same(want, got)
                {
                    return Err(alloc::format!("result type mismatch: expected '{want}', but provided '{got}'"));
                }
            }
            "spirv.mlir.referenceof" if typed => {
                let Some(Attribute::SymbolRef(r)) = crate::op::prop(op, "spec_const") else { return Ok(()) };
                let name = r.last().map_or("", |n| n.trim_matches('"'));
                let found = v.nearest_symbol(name);
                let ty = match found {
                    Some(c) if c.name == "spirv.SpecConstant" => crate::op::prop(c, "default_value").and_then(attr_type),
                    Some(c) if c.name == "spirv.SpecConstantComposite" => match crate::op::prop(c, "type") {
                        Some(Attribute::Type(t)) => Some(t.to_string()),
                        _ => None,
                    },
                    _ => return Err("expected spirv.SpecConstant or spirv.SpecConstantComposite symbol".into()),
                };
                if let (Some(t), Some(r)) = (ty, outs.first())
                    && bare(&t) != bare(&r.to_string())
                {
                    return Err("result type mismatch with the referenced specialization constant's type".into());
                }
            }
            "spirv.KHR.CooperativeMatrixMulAdd" if typed => {
                // `!spirv.coopmatrix<RxCxT, scope, use>`: rows, columns, element, scope, use
                let coop = |t: &Type<'_>| -> Option<(String, String, String, String, String)> {
                    let text = t.to_string();
                    let b = text.trim().strip_prefix("!spirv.coopmatrix<")?.strip_suffix('>')?;
                    let mut ps = b.split(',').map(str::trim);
                    let (shape, scope, usage) = (ps.next()?, ps.next()?, ps.next()?);
                    let mut d = shape.splitn(3, 'x');
                    Some((String::from(d.next()?), String::from(d.next()?), String::from(d.next()?), String::from(scope), String::from(usage)))
                };
                let [a, b, c] = ins.as_slice() else { return Ok(()) };
                let (Some(a), Some(b), Some(c)) = (coop(a), coop(b), coop(c)) else { return Ok(()) };
                for (i, (m, want)) in [(&a, "MatrixA"), (&b, "MatrixB"), (&c, "MatrixAcc")].into_iter().enumerate() {
                    if m.4 != want {
                        return Err(alloc::format!("operand #{i} must be of use '{want}'"));
                    }
                }
                if a.3 != b.3 || a.3 != c.3 {
                    return Err("matrix scope mismatch".into());
                }
                if a.0 != c.0 {
                    return Err("matrix size mismatch on dimension 'M'".into());
                }
                if b.1 != c.1 {
                    return Err("matrix size mismatch on dimension 'N'".into());
                }
                if a.1 != b.0 {
                    return Err("matrix size mismatch on dimension 'K'".into());
                }
                if crate::op::prop(op, "matrix_operands").is_some() && [&a.2, &b.2, &c.2].iter().any(|e| !e.starts_with('i') && !e.starts_with("si") && !e.starts_with("ui")) {
                    return Err("Matrix Operands require all matrix element types to be Integer Types".into());
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// A `!spirv.matrix<C x vector<RxT>>`: its columns, rows and element type (as text)
    fn matrix(t: &Type<'_>) -> Option<(usize, usize, String)> {
        let crate::Extended { name, body: Some(body), .. } = t.extended()? else { return None };
        (name == "spirv.matrix").then_some(())?;
        let body = body.trim().strip_prefix('<')?.strip_suffix('>')?;
        let (c, col) = body.split_once('x')?;
        let col = col.trim().strip_prefix("vector<")?.strip_suffix('>')?;
        let (r, elem) = col.split_once('x')?;
        Some((c.trim().parse().ok()?, r.trim().parse().ok()?, elem.chars().filter(|c| !c.is_whitespace()).collect()))
    }

    /// The element type of a matrix, a vector or a scalar, as text
    fn elem_text(t: &Type<'_>) -> Option<String> {
        if let Some((_, _, e)) = Self::matrix(t) {
            return Some(e);
        }
        match t {
            Type::Extended(_) => None,
            t => Some(t.element_type().to_string().chars().filter(|c| !c.is_whitespace()).collect()),
        }
    }

    fn matrix_ops(op: &Operation<'_>) -> Result<(), String> {
        let Some((_, rules)) = MATRIX.iter().find(|(n, _)| *n == &*op.name) else { return Ok(()) };
        if op.ty.inputs.len() != op.operands.len() || op.ty.results.len() != 1 {
            return Ok(());
        }
        let at = |i: usize| if i == RES { op.ty.results.first() } else { op.ty.inputs.get(i) };
        let dim = |i: usize, d: MatDim| -> Option<usize> {
            let t = at(i)?;
            match d {
                MatDim::Rows => Self::matrix(t).map(|m| m.1),
                MatDim::Columns => Self::matrix(t).map(|m| m.0),
                MatDim::Elements => Self::lanes(t),
            }
        };
        let word = |d: MatDim| match d {
            MatDim::Rows => "rows",
            MatDim::Columns => "columns",
            MatDim::Elements => "elements",
        };
        for r in *rules {
            match *r {
                MatRule::Elem(vs) => {
                    let es: Vec<Option<String>> = vs.iter().map(|(_, i)| at(*i).and_then(Self::elem_text)).collect();
                    if es.iter().all(Option::is_some) && es.windows(2).any(|w| w[0] != w[1]) {
                        let names: Vec<&str> = vs.iter().map(|(n, _)| *n).collect();
                        return Err(alloc::format!("failed to verify that all of {{{}}} have same element type", names.join(", ")));
                    }
                }
                MatRule::Dim((a, i), da, (b, j), db) => {
                    if let (Some(x), Some(y)) = (dim(i, da), dim(j, db))
                        && x != y
                    {
                        return Err(alloc::format!("failed to verify that {a} {} count matches {b} {} count", word(da), word(db)));
                    }
                }
            }
        }
        Ok(())
    }

    /// The member types of a `!spirv.struct<(..)>` (`None`: not one, or a named one)
    fn struct_members<'t>(t: &'t Type<'_>) -> Option<Vec<Type<'t>>> {
        let crate::Extended { name, body: Some(body), .. } = t.extended()? else { return None };
        (name == "spirv.struct").then_some(())?;
        Parser::read(body, |p| {
            p.expect("<")?;
            p.expect("(")?;
            let mut out = Vec::new();
            if p.eat(")") {
                return Ok(out);
            }
            loop {
                out.push(p.ty()?);
                if p.eat("[") {
                    let end = p.rest().find(']').unwrap_or(0);
                    p.seek(p.pos() + end);
                    p.expect("]")?;
                }
                if !p.eat(",") {
                    break;
                }
            }
            p.expect(")")?;
            let rest = p.rest().len();
            p.seek(p.pos() + rest);
            Ok(out)
        })
        .ok()
    }

    /// `extractValueFromConstOp`: the integer of the `spirv.Constant` of a value (`Err`: not
    /// one, `Ok(None)`: not known)
    fn constant(v: &VerifyCx<'_, '_>, value: crate::ValueId) -> Result<Option<i64>, ()> {
        match v.producer(value) {
            None => Ok(None),
            Some(Some(op)) if op.name == "spirv.Constant" => match crate::op::prop(op, "value") {
                Some(Attribute::Int { lit, .. }) => Ok(lit.trim().parse().ok()),
                _ => Err(()),
            },
            Some(_) => Err(()),
        }
    }

    fn cluster_size(v: &VerifyCx<'_, '_>, value: crate::ValueId) -> Result<(), String> {
        match Self::constant(v, value) {
            Err(()) => Err("cluster size operand must come from a constant op".into()),
            Ok(Some(k)) if k <= 0 || k & (k - 1) != 0 => Err("cluster size operand must be a power of two".into()),
            Ok(_) => Ok(()),
        }
    }

    fn op_why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        let name = &*op.name;
        if GROUP_ARITH.contains(&name) {
            let clustered = crate::op::prop(op, "group_operation").is_some_and(|a| a.to_string().contains("ClusteredReduce"));
            if clustered && op.operands.len() == 1 {
                return Err("cluster size operand must be provided for 'ClusteredReduce' group operation".into());
            }
            if let Some(c) = op.operands.get(1) {
                Self::cluster_size(v, *c)?;
            }
        }
        if name == "spirv.GroupNonUniformRotateKHR"
            && let Some(c) = op.operands.get(2)
        {
            Self::cluster_size(v, *c)?;
        }
        let typed = op.ty.inputs.len() == op.operands.len();
        if EXTENDED_BINARY.contains(&name)
            && typed
            && let [a, b] = op.ty.inputs.as_slice()
            && let Some(ms) = op.ty.results.first().and_then(Self::struct_members)
        {
            if ms.len() != 2 {
                return Err("expected result struct type containing two members".into());
            }
            if !Self::same(a, b) || ms.iter().any(|m| !Self::same(m, a)) {
                return Err("expected all operand types and struct member types are the same".into());
            }
        }
        if FLOAT_INT.contains(&name)
            && typed
            && let [f, i, ..] = op.ty.inputs.as_slice()
        {
            if matches!(f, Type::Float(_)) != matches!(i, Type::Integer { .. }) {
                return Err("operands must both be scalars or vectors".into());
            }
            let count = |t: &Type<'_>| match t {
                Type::Shaped(s) if s.kind == ShapedKind::Vector => s.shape.as_ref().map(|d| d.len()).and(t.element_count()),
                _ => Some(1),
            };
            if let (Some(x), Some(y)) = (count(f), count(i))
                && x != y
            {
                return Err("operands must have the same number of elements".into());
            }
        }
        Self::functions(v, op)?;
        Self::matrix_ops(op)?;
        Self::image_ops(op)?;
        Self::image_operands(op)?;
        Self::composites(v, op)?;
        Self::more(v, op)?;
        Self::values(v, op)
    }

    /// The bit width of a scalar or a vector of scalars (`None`: another type)
    fn bits(t: &Type<'_>) -> Option<u32> {
        match t {
            Type::Integer { .. } | Type::Float(_) => t.bit_width(),
            Type::Shaped(s) if s.kind == ShapedKind::Vector => Some(t.bit_width()? * u32::try_from(t.element_count()?).ok()?),
            _ => None,
        }
    }

    /// The element count of a vector
    fn lanes(t: &Type<'_>) -> Option<usize> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::Vector => t.element_count(),
            _ => None,
        }
    }

    /// The storage class of a `!spirv.ptr<T, SC>`
    fn storage_class<'t>(t: &'t Type<'_>) -> Option<&'t str> {
        let crate::Extended { name, body: Some(body), .. } = t.extended()? else { return None };
        (name == "spirv.ptr").then_some(())?;
        Some(body.trim().strip_suffix('>')?.rsplit(',').next()?.trim())
    }

    /// Checks of single ops' verifiers on their values' types and attributes
    fn values(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        let typed = op.ty.inputs.len() == op.operands.len() && op.ty.results.len() == op.results.len();
        let (ins, outs) = (&op.ty.inputs, &op.ty.results);
        // `InModuleScope`: right in a symbol table's block
        const IN_MODULE: &[&str] = &["spirv.SpecConstant", "spirv.SpecConstantComposite", "spirv.EXT.SpecConstantCompositeReplicate", "spirv.GlobalVariable", "spirv.func", "spirv.EntryPoint", "spirv.ExecutionMode", "spirv.ARM.Graph", "spirv.ARM.GraphEntryPoint"];
        if IN_MODULE.contains(&&*op.name)
            && let Some(p) = v.parents().last()
            && !v.opt().traits(&p.name).is_some_and(|t| t.set.symbol_table)
        {
            return Err("failed to verify that op must appear in a module-like op's block".into());
        }
        match &*op.name {
            "spirv.FConvert" | "spirv.SConvert" | "spirv.UConvert" if typed => {
                if let (Some(a), Some(b)) = (ins.first(), outs.first())
                    && matches!(a, Type::Integer { .. } | Type::Float(_) | Type::Shaped(_))
                    && let (Some(x), Some(y)) = (a.bit_width(), b.bit_width())
                    && x == y
                {
                    return Err(alloc::format!("expected the different bit widths for operand type and result type, but provided {} and {}", a.element_type(), b.element_type()));
                }
            }
            "spirv.Bitcast" if typed => {
                if let (Some(a), Some(b)) = (ins.first(), outs.first())
                    && let (Some(x), Some(y)) = (Self::bits(a), Self::bits(b))
                    && x != y
                {
                    return Err(alloc::format!("mismatch in result type bitwidth {y} and operand type bitwidth {x}"));
                }
            }
            "spirv.Select" if typed => {
                if let (Some(c), Some(r)) = (ins.first().and_then(Self::lanes), outs.first()) {
                    match Self::lanes(r) {
                        None if !matches!(r, Type::Shaped(s) if s.kind == ShapedKind::Vector) => return Err("result expected to be of vector type when condition is of vector type".into()),
                        Some(k) if k != c => return Err("result should have the same number of elements as the condition when condition is of vector type".into()),
                        _ => {}
                    }
                }
            }
            "spirv.VectorShuffle" if typed => {
                let Some(Attribute::Array(cs)) = crate::op::prop(op, "components") else { return Ok(()) };
                if let Some(k) = outs.first().and_then(Self::lanes)
                    && k != cs.len()
                {
                    return Err(alloc::format!("result type element count ({k}) mismatch with the number of component selectors ({})", cs.len()));
                }
                if let [a, b] = ins.as_slice()
                    && let (Some(x), Some(y)) = (Self::lanes(a), Self::lanes(b))
                {
                    for c in cs {
                        if let Attribute::Int { lit, .. } = c
                            && let Ok(i) = lit.trim().parse::<i64>()
                            && i >= (x + y) as i64
                            && i != 0xffff_ffff
                            && i != -1
                        {
                            return Err(alloc::format!("component selector {i} out of range: expected to be in [0, {}) or 0xffffffff", x + y));
                        }
                    }
                }
            }
            "spirv.Constant" => {
                match crate::op::prop(op, "value") {
                    Some(Attribute::Unit) => return Err("cannot have attribute: unit".into()),
                    Some(Attribute::Array(_)) => {
                        if let Some(r) = outs.first()
                            && let Some(b) = r.to_string().trim().strip_prefix("!spirv.struct<")
                            && !b.trim_start().starts_with('(')
                        {
                            return Err("cannot have an identified struct as a constant type".into());
                        }
                    }
                    _ => {}
                }
            }
            "spirv.module" => {
                if let (Some(ir), Some(r)) = (v.ir(), op.regions.first())
                    && ir.blocks(*r).len() > 1
                {
                    return Err("expects region #0 to have 0 or 1 blocks".into());
                }
            }
            "spirv.VectorTimesScalar" if typed => {
                if let ([vec, scalar], [r]) = (ins.as_slice(), outs.as_slice()) {
                    if !Self::same(vec, r) {
                        return Err("vector operand and result type mismatch".into());
                    }
                    if matches!(r, Type::Shaped(_)) && !Self::same(scalar, r.element_type()) {
                        return Err("scalar operand and result element type match".into());
                    }
                }
            }
            "spirv.GlobalVariable" => {
                if let Some(Attribute::Type(t)) = crate::op::prop(op, "type")
                    && let Some(sc @ ("Generic" | "Function")) = Self::storage_class(t)
                {
                    return Err(alloc::format!("storage class cannot be '{sc}'"));
                }
            }
            "spirv.Variable" => {
                if let Some(init) = op.operands.first()
                    && matches!(v.producer(*init), Some(p) if !p.is_some_and(|p| matches!(&*p.name, "spirv.Constant" | "spirv.mlir.referenceof" | "spirv.mlir.addressof")))
                {
                    return Err("initializer must be the result of a constant or spirv.GlobalVariable op".into());
                }
                for d in ["descriptor_set", "binding", "built_in"] {
                    if op.attributes.iter().any(|a| a.name == d) {
                        return Err(alloc::format!("cannot have '{d}' attribute (only allowed in spirv.GlobalVariable)"));
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Whether two types are one, a SPIR-V type written with spaces or not
    fn same(a: &Type<'_>, b: &Type<'_>) -> bool {
        let bare = |t: &Type<'_>| t.to_string().chars().filter(|c| !c.is_whitespace()).collect::<String>();
        a == b || bare(a) == bare(b)
    }

    /// The function type of a `spirv.func`
    fn function_type<'t>(f: &'t Operation<'_>) -> Option<&'t crate::FunctionType<'t>> {
        match crate::op::prop(f, "function_type")? {
            Attribute::Type(Type::Function(ft)) => Some(&**ft),
            _ => None,
        }
    }

    /// `spirv.func`'s `verifyBody`, and `spirv.Unreachable`'s entry-block check
    fn functions(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        match &*op.name {
            "spirv.func" => {
                let Some(ft) = Self::function_type(op) else { return Ok(()) };
                if ft.results.len() > 1 {
                    return Err("cannot have more than one result".into());
                }
                if let (Some(ir), Some(r)) = (v.ir(), op.regions.first())
                    && let Some(b) = ir.blocks(*r).first()
                    && ir.node(*b).args.len() != ft.inputs.len()
                {
                    return Err(alloc::format!("entry block must have {} arguments to match function signature", ft.inputs.len()));
                }
            }
            "spirv.Return" | "spirv.ReturnValue" => {
                let Some(ft) = v.parents().iter().rev().find(|p| p.name == "spirv.func").and_then(|f| Self::function_type(f)) else { return Ok(()) };
                if op.name == "spirv.Return" {
                    if !ft.results.is_empty() {
                        return Err("cannot be used in functions returning value".into());
                    }
                } else if ft.results.len() != 1 {
                    return Err(alloc::format!("returns 1 value but enclosing function requires {} results", ft.results.len()));
                } else if let Some(t) = op.ty.inputs.first().filter(|_| op.ty.inputs.len() == op.operands.len())
                    && !Self::same(t, &ft.results[0])
                {
                    return Err(alloc::format!(" return value's type ({t}) mismatch with function's result type ({})", ft.results[0]));
                }
            }
            "spirv.Unreachable" => {
                let (Some(ir), Some(p)) = (v.ir(), v.parents().last()) else { return Ok(()) };
                let entry = p.regions.iter().filter_map(|r| ir.blocks(*r).first()).any(|b| ir.node(*b).ops.iter().any(|o| core::ptr::eq(o, op)));
                if entry {
                    return Err("cannot be used in reachable block".into());
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl DialectRules for Spirv {
    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::op_why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }

    #[inline]
    fn namespace(&self) -> &str {
        "spirv"
    }
}

impl crate::VerifyDialect for super::SpirvDialect {
    fn verify_type(&self, v: &VerifyCx<'_, '_>, t: &Type<'_>) -> Result<(), Invalid> {
        let Type::Extended(e) = t else { return Ok(()) };
        Spirv::why(v.opt(), e.mnemonic(), e.body.as_deref(), &mut Vec::new()).map_err(|why| Invalid::DialectType { ty: t.to_string(), why })
    }

    fn verify_attr(&self, _v: &VerifyCx<'_, '_>, a: &Attribute<'_>) -> Result<(), Invalid> {
        let Attribute::Extended { ext, .. } = a else { return Ok(()) };
        let Some(e) = SpirvEnum::named(ext.mnemonic()) else { return Ok(()) };
        let body = ext.body.as_deref().unwrap_or("");
        let word = body.trim().strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(body).trim();
        match e.value(word) {
            Some(_) => Ok(()),
            None => Err(Invalid::DialectAttr { attr: a.to_string(), why: alloc::format!("expected ::mlir::spirv::{} to be one of: {}", e.name, e.listed()) }),
        }
    }
}
