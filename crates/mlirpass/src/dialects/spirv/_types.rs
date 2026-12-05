//! The SPIR-V type converter (upstream `SPIRVTypeConverter` and its `SPIRVConversionOptions`): the
//! types of the builtin dialects made SPIR-V ones as the target environment allows them; the
//! options a conversion pass sets are a type's constants ([`SpirvConfig`]), the environment is
//! the converted op's ([`TargetEnv::lookup`])

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, FloatKind, OpId, Shaped, ShapedKind, Signedness, Type, SSA};
use mlirformat::spirv::{SpirvMember, SpirvType};

use super::_target::TargetEnv;
use crate::MemrefLayout;

/// upstream's `SPIRVConversionOptions`
#[derive(Debug, Clone, Copy)]
pub(crate) struct SpirvOptions {
    /// Scalars narrower than 32 bits the target does not allow made 32-bit
    pub(crate) emulate_lt32: bool,
    /// Floats SPIR-V has not (8-bit) made integers of their width
    pub(crate) emulate_unsupported_floats: bool,
    /// `index` made `i64` rather than `i32`
    pub(crate) index64: bool,
    /// The bits a boolean of a memref takes
    pub(crate) bool_bits: u32,
    /// Integers narrower than a byte packed into 32-bit ones
    pub(crate) sub_byte_packed: bool,
    /// gpu-to-spirv's conversions of gpu's types too (`!gpu.mma_matrix` as a cooperative matrix,
    /// `!gpu.named_barrier`)
    pub(crate) gpu_types: bool,
}

impl SpirvOptions {
    /// upstream's defaults
    pub(crate) const DEFAULT: SpirvOptions = SpirvOptions { emulate_lt32: true, emulate_unsupported_floats: true, index64: false, bool_bits: 8, sub_byte_packed: true, gpu_types: false };
}

/// The options of a conversion to SPIR-V, as a type for its patterns
pub(crate) trait SpirvConfig {
    const OPTIONS: SpirvOptions;
}

/// upstream's default options, `index` made of `INDEX64` bits or 32
pub(crate) struct SpirvDefaults<const INDEX64: bool>;

impl<const INDEX64: bool> SpirvConfig for SpirvDefaults<INDEX64> {
    const OPTIONS: SpirvOptions = SpirvOptions { index64: INDEX64, ..SpirvOptions::DEFAULT };
}

/// upstream's defaults but the emulations: of scalars narrower than 32 bits (`LT32`), of floats
/// SPIR-V has not (`FLOATS`)
pub(crate) struct SpirvEmulation<const LT32: bool, const FLOATS: bool>;

impl<const LT32: bool, const FLOATS: bool> SpirvConfig for SpirvEmulation<LT32, FLOATS> {
    const OPTIONS: SpirvOptions = SpirvOptions { emulate_lt32: LT32, emulate_unsupported_floats: FLOATS, ..SpirvOptions::DEFAULT };
}

/// upstream's defaults but `index`'s bits (`INDEX64`: 64, else 32) and a boolean's in a memref
/// gpu-to-spirv's options: `index`'s bits (`INDEX64`: 64, else 32), gpu's types converted
pub(crate) struct SpirvGpu<const INDEX64: bool>;

impl<const INDEX64: bool> SpirvConfig for SpirvGpu<INDEX64> {
    const OPTIONS: SpirvOptions = SpirvOptions { index64: INDEX64, gpu_types: true, ..SpirvOptions::DEFAULT };
}

pub(crate) struct SpirvMemref<const INDEX64: bool, const BOOL_BITS: u32>;

impl<const INDEX64: bool, const BOOL_BITS: u32> SpirvConfig for SpirvMemref<INDEX64, BOOL_BITS> {
    const OPTIONS: SpirvOptions = SpirvOptions { index64: INDEX64, bool_bits: BOOL_BITS, ..SpirvOptions::DEFAULT };
}

/// Whether storage class `storage` needs an explicit layout
pub(crate) fn explicit_layout(storage: &str) -> bool {
    matches!(storage, "PhysicalStorageBuffer" | "PushConstant" | "StorageBuffer" | "Uniform")
}

fn int<'a>(width: u32) -> Type<'a> {
    Type::Integer { signedness: Signedness::Signless, width }
}

fn shaped<'a>(s: Shaped<'a>) -> Type<'a> {
    Type::Shaped(Box::new(s))
}

/// The type converter of a target environment and options
pub(crate) struct SpirvTypes {
    pub(crate) env: TargetEnv,
    pub(crate) opts: SpirvOptions,
}

impl SpirvTypes {
    /// The converter for `op`: its target environment, options `C`
    pub(crate) fn at<'a, O: mlirformat::Registry<'a>, C: SpirvConfig>(ssa: &SSA<'a, O>, op: OpId) -> Self {
        Self { env: TargetEnv::lookup(ssa, op), opts: C::OPTIONS }
    }

    /// What `index` becomes
    pub(crate) fn index<'a>(&self) -> Type<'a> {
        int(if self.opts.index64 { 64 } else { 32 })
    }

    fn is_float8(t: &Type<'_>) -> bool {
        matches!(t, Type::Float(FloatKind::F8E5M2 | FloatKind::F8E4M3 | FloatKind::F8E4M3FN | FloatKind::F8E5M2FNUZ | FloatKind::F8E4M3FNUZ | FloatKind::F8E4M3B11FNUZ | FloatKind::F8E3M4 | FloatKind::F8E8M0FNU))
    }

    fn ceil_div(a: i64, b: i64) -> i64 {
        (a + b - 1) / b
    }

    /// The bytes `t` takes (upstream's `getTypeNumBytes`)
    pub(crate) fn num_bytes(&self, t: &Type<'_>) -> Option<i64> {
        if TargetEnv::is_scalar(t) {
            let w = t.bit_width()?;
            return (w != 1).then_some(i64::from(w / 8));
        }
        if self.opts.emulate_unsupported_floats && matches!(t, Type::Float(_)) {
            return (t.bit_width()? == 8).then_some(1);
        }
        match t {
            Type::Complex(e) => Some(2 * self.num_bytes(e)?),
            Type::Shaped(s) if s.kind == ShapedKind::Vector => Some(t.element_count()? as i64 * self.num_bytes(&s.elem)?),
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => {
                let dims = s.dims()?;
                if dims.contains(&mlircontext::Dim::DYNAMIC) {
                    return None;
                }
                let (strides, offset) = s.strides_and_offset()?;
                let elem = self.num_bytes(&s.elem)?;
                if dims.is_empty() {
                    return Some(elem);
                }
                if offset == mlircontext::Dim::DYNAMIC || strides.contains(&mlircontext::Dim::DYNAMIC) {
                    return None;
                }
                let size = dims.iter().zip(&strides).map(|(d, s)| d * s).max().unwrap_or(-1);
                Some((offset + size) * elem)
            }
            Type::Shaped(s) if s.kind == ShapedKind::Tensor => {
                let dims = s.dims()?;
                if dims.contains(&mlircontext::Dim::DYNAMIC) {
                    return None;
                }
                Some(dims.iter().product::<i64>() * self.num_bytes(&s.elem)?)
            }
            _ => None,
        }
    }

    /// A scalar as the target allows it in `storage` (upstream's `convertScalarType`)
    pub(crate) fn scalar<'a>(&self, t: &Type<'a>, storage: Option<&str>) -> Option<Type<'a>> {
        if self.env.allows_type(t, storage) {
            return Some(t.clone());
        }
        if !self.opts.emulate_lt32 || t.bit_width()? > 32 {
            return None;
        }
        Some(match t {
            Type::Float(_) => Type::Float(FloatKind::F32),
            Type::Integer { signedness, .. } => Type::Integer { signedness: *signedness, width: 32 },
            _ => return None,
        })
    }

    fn sub_byte<'a>(&self, t: &Type<'a>) -> Option<Type<'a>> {
        let Type::Integer { signedness, width } = t else { return None };
        (*width <= 8 && self.opts.sub_byte_packed && width.is_power_of_two()).then_some(Type::Integer { signedness: *signedness, width: 32 })
    }

    fn element_converted<'a>(&self, s: &Shaped<'a>) -> Shaped<'a> {
        let mut s = s.clone();
        if *s.elem == Type::Index {
            s.elem = self.index().into();
        } else if self.opts.emulate_unsupported_floats && Self::is_float8(&s.elem) {
            s.elem = int(8).into();
        }
        s
    }

    /// upstream's `convertVectorType`
    pub(crate) fn vector<'a>(&self, s: &Shaped<'a>, storage: Option<&str>) -> Option<Type<'a>> {
        let s = self.element_converted(s);
        let t = shaped(s.clone());
        let single = s.shape.as_ref().is_some_and(|d| d.len() <= 1) && t.element_count() == Some(1);
        if !TargetEnv::is_scalar(&s.elem) {
            let elem = self.sub_byte(&s.elem)?;
            if single {
                return Some(elem);
            }
            if t.element_count()? > 4 {
                return None;
            }
            return Some(shaped(Shaped { elem: elem.into(), ..s }));
        }
        if single {
            return self.scalar(&s.elem, storage);
        }
        if !TargetEnv::is_valid_vector(&t) {
            return None;
        }
        if self.env.allows_type(&t, storage) {
            return Some(t);
        }
        let elem = self.scalar(&s.elem, storage)?;
        Some(shaped(Shaped { elem: elem.into(), ..s }))
    }

    fn complex<'a>(&self, e: &Type<'a>, storage: Option<&str>) -> Option<Type<'a>> {
        if !TargetEnv::is_scalar(e) {
            return None;
        }
        let elem = self.scalar(e, storage)?;
        (elem == *e).then(|| Type::vector(&[2], &[false], elem))
    }

    fn tensor<'a>(&self, s: &Shaped<'a>) -> Option<Type<'a>> {
        let s = self.element_converted(s);
        if s.dims()?.contains(&mlircontext::Dim::DYNAMIC) || !TargetEnv::is_scalar(&s.elem) {
            return None;
        }
        let count = self.num_bytes(&shaped(s.clone()))? / self.num_bytes(&s.elem)?;
        if count == 0 || count > i64::from(u32::MAX) {
            return None;
        }
        let elem = self.scalar(&s.elem, None)?;
        self.num_bytes(&elem)?;
        Some(SpirvType::array(count as u32, elem, 0))
    }

    fn wrapped<'a>(elem: Type<'a>, storage: &str) -> Type<'a> {
        let member = SpirvMember { ty: elem, offset: explicit_layout(storage).then_some(0), decorations: Vec::new() };
        SpirvType::ptr(SpirvType::Struct { name: None, members: Some(vec![member]), decorations: Vec::new() }.into(), storage)
    }

    fn array_ptr<'a>(&self, elem: Type<'a>, size: i64, count: Option<i64>, storage: &str) -> Option<Type<'a>> {
        let stride = if explicit_layout(storage) { size as u32 } else { 0 };
        let kernel = self.env.allows_cap("Kernel");
        let Some(n) = count else {
            if kernel {
                return Some(SpirvType::ptr(elem, storage));
            }
            return Some(Self::wrapped(SpirvType::rtarray(elem, stride), storage));
        };
        let arr = SpirvType::array(n as u32, elem, stride);
        Some(if kernel { SpirvType::ptr(arr, storage) } else { Self::wrapped(arr, storage) })
    }

    /// The storage class of a memref's `#spirv.storage_class<..>` memory space
    pub(crate) fn storage_class(s: &Shaped<'_>) -> Option<String> {
        let Some(Attribute::Extended { ext, .. }) = s.memory_space() else { return None };
        if ext.name != "spirv.storage_class" {
            return None;
        }
        Some(String::from(ext.body.as_deref()?.trim_start_matches('<').trim_end_matches('>')))
    }

    /// upstream's `convertMemrefType`
    pub(crate) fn memref<'a>(&self, s: &Shaped<'a>) -> Option<Type<'a>> {
        let storage = Self::storage_class(s)?;
        let st = Some(&*storage);
        let fixed = !s.dims()?.contains(&mlircontext::Dim::DYNAMIC);
        let elements = shaped(s.clone()).element_count().unwrap_or(0) as i64;
        if storage == "Image" {
            let dim = match s.dims()?.len() {
                1 => "Dim1D",
                2 => "Dim2D",
                3 => "Dim3D",
                _ => return None,
            };
            if !TargetEnv::is_scalar(&s.elem) {
                return None;
            }
            let format = match &*s.elem {
                Type::Float(FloatKind::F16) => "R16f",
                Type::Float(FloatKind::F32) => "R32f",
                Type::Integer { width: 16, signedness: Signedness::Unsigned } => "R16ui",
                Type::Integer { width: 32, signedness: Signedness::Unsigned } => "R32ui",
                Type::Integer { width: 16, .. } => "R16i",
                Type::Integer { width: 32, .. } => "R32i",
                _ => return None,
            };
            let params = [dim, "DepthUnknown", "NonArrayed", "SingleSampled", "NeedSampler", format].map(String::from);
            let image: Type<'a> = SpirvType::Image { elem: s.elem.clone(), params }.into();
            return Some(SpirvType::ptr(SpirvType::SampledImage(image.into()).into(), "UniformConstant"));
        }
        if let Type::Integer { width, signedness } = &*s.elem {
            if *width == 1 {
                if self.opts.bool_bits != 8 {
                    return None;
                }
                let elem = self.scalar(&int(8), st)?;
                let size = self.num_bytes(&elem)?;
                if !fixed {
                    return self.array_ptr(elem, size, None, &storage);
                }
                if elements == 0 {
                    return None;
                }
                let bytes = Self::ceil_div(elements * 8, 8);
                return self.array_ptr(elem, size, Some(Self::ceil_div(bytes, size)), &storage);
            }
            if *width < 8 {
                let elem = self.sub_byte(&Type::Integer { signedness: *signedness, width: *width })?;
                let size = self.num_bytes(&elem)?;
                if !fixed {
                    return self.array_ptr(elem, size, None, &storage);
                }
                if elements == 0 {
                    return None;
                }
                let bytes = Self::ceil_div(elements * i64::from(*width), 8);
                return self.array_ptr(elem, size, Some(Self::ceil_div(bytes, size)), &storage);
            }
        }
        let mut s = s.clone();
        let elem = match &*s.elem {
            Type::Shaped(v) if v.kind == ShapedKind::Vector => self.vector(v, st)?,
            Type::Complex(e) => self.complex(e, st)?,
            e if TargetEnv::is_scalar(e) => self.scalar(e, st)?,
            Type::Index => {
                s.elem = self.index().into();
                self.index()
            }
            Type::Float(_) => {
                s = self.element_converted(&s);
                (*s.elem).clone()
            }
            _ => return None,
        };
        let size = self.num_bytes(&elem)?;
        if !fixed {
            return self.array_ptr(elem, size, None, &storage);
        }
        let bytes = self.num_bytes(&shaped(s))?;
        if bytes == 0 {
            return None;
        }
        self.array_ptr(elem, size, Some(Self::ceil_div(bytes, size)), &storage)
    }

    /// What `t` becomes (`None`: it does not convert)
    pub(crate) fn convert<'a>(&self, t: &Type<'a>) -> Option<Type<'a>> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => self.memref(s),
            Type::Shaped(s) if s.kind == ShapedKind::Tensor => self.tensor(s),
            Type::Shaped(s) if s.kind == ShapedKind::Vector => self.vector(s, None),
            Type::Complex(e) => self.complex(e, None),
            Type::Float(_) if TargetEnv::is_scalar(t) => self.scalar(t, None),
            Type::Float(_) if t.bit_width() == Some(8) && self.opts.emulate_unsupported_floats && Self::is_float8(t) => Some(int(8)),
            Type::Float(_) => None,
            Type::Integer { .. } if TargetEnv::is_scalar(t) => self.scalar(t, None),
            Type::Integer { width, .. } if *width < 8 => self.sub_byte(t),
            Type::Integer { .. } => None,
            Type::Index => Some(self.index()),
            Type::Extended(e) if self.opts.gpu_types && e.name == "gpu.named_barrier" => Some(SpirvType::NamedBarrier.into()),
            Type::Extended(e) if self.opts.gpu_types && e.name == "gpu.mma_matrix" => Self::mma_matrix(e.inner()?),
            t if TargetEnv::is_spirv_type(t) => Some(t.clone()),
            _ => None,
        }
    }

    /// upstream's `populateMMAToSPIRVCoopMatrixTypeConversion`: `<RxCxT, "AOp">` as a subgroup
    /// cooperative matrix of use MatrixA (BOp: MatrixB, else MatrixAcc)
    fn mma_matrix<'a>(body: &str) -> Option<Type<'a>> {
        let (shape, operand) = body.rsplit_once(',')?;
        let mut dims = shape.trim().splitn(3, 'x');
        let (rows, cols, elem) = (dims.next()?.trim().parse().ok()?, dims.next()?.trim().parse().ok()?, dims.next()?.trim());
        let elem = <Type<'_> as mlirformat::Read<'_>>::from_text(elem).ok().map(|t| mlircontext::IntoStatic::into_static(t))?;
        let usage = match operand.trim().trim_matches('"') {
            "AOp" => "MatrixA",
            "BOp" => "MatrixB",
            _ => "MatrixAcc",
        };
        Some(SpirvType::CoopMatrix { rows, cols, elem: alloc::boxed::Box::new(elem), scope: String::from("Subgroup"), usage: String::from(usage) }.into())
    }
}
