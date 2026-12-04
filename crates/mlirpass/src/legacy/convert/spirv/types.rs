use alloc::vec;
use alloc::vec::Vec;
use mlirformat::spirv;

use mlirformat::spirv_types::{SpirvMember, SpirvType};
use mlirformat::{Attribute, Dim, FloatKind, Shaped, ShapedKind, Signedness, Type};

use super::TargetEnv;
use crate::{MemrefLayout, Rewriter, TypeConverter, ValueId};
use mlirformat::builtin;

#[derive(Debug, Clone, Copy)]
pub struct SpirvOptions {
    pub emulate_lt32: bool,
    pub emulate_unsupported_floats: bool,
    pub index64: bool,
    pub bool_bits: u32,
    pub sub_byte_packed: bool,
}

impl Default for SpirvOptions {
    fn default() -> Self {
        Self { emulate_lt32: true, emulate_unsupported_floats: true, index64: false, bool_bits: 8, sub_byte_packed: true }
    }
}

pub struct SpirvTypes<'t> {
    pub env: &'t TargetEnv,
    pub opts: SpirvOptions,
}

pub fn explicit_layout(storage: &str) -> bool {
    matches!(storage, "PhysicalStorageBuffer" | "PushConstant" | "StorageBuffer" | "Uniform")
}

impl<'t> SpirvTypes<'t> {
    pub fn index(&self) -> Type<'static> {
        Type::int(if self.opts.index64 { 64 } else { 32 })
    }

    fn is_float8(t: &Type<'_>) -> bool {
        matches!(t, Type::Float(FloatKind::F8E5M2 | FloatKind::F8E4M3 | FloatKind::F8E4M3FN | FloatKind::F8E5M2FNUZ | FloatKind::F8E4M3FNUZ | FloatKind::F8E4M3B11FNUZ | FloatKind::F8E3M4 | FloatKind::F8E8M0FNU))
    }

    fn ceil_div(a: i64, b: i64) -> i64 {
        (a + b - 1) / b
    }

    fn owned_shape(s: &Shaped<'_>) -> Shaped<'static> {
        match Type::Shaped(alloc::boxed::Box::new(s.clone())).owned() {
            Type::Shaped(s) => *s,
            _ => unreachable!("a shaped type stays shaped"),
        }
    }

    pub fn num_bytes(&self, t: &Type<'_>) -> Option<i64> {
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
                if dims.contains(&Dim::DYNAMIC) {
                    return None;
                }
                let (strides, offset) = s.strides_and_offset()?;
                let elem = self.num_bytes(&s.elem)?;
                if dims.is_empty() {
                    return Some(elem);
                }
                if offset == Dim::DYNAMIC || strides.contains(&Dim::DYNAMIC) {
                    return None;
                }
                let size = dims.iter().zip(&strides).map(|(d, s)| d * s).max().unwrap_or(-1);
                Some((offset + size) * elem)
            }
            Type::Shaped(s) if s.kind == ShapedKind::Tensor => {
                let dims = s.dims()?;
                if dims.contains(&Dim::DYNAMIC) {
                    return None;
                }
                Some(dims.iter().product::<i64>() * self.num_bytes(&s.elem)?)
            }
            _ => None,
        }
    }

    pub fn scalar(&self, t: &Type<'_>, storage: Option<&str>) -> Option<Type<'static>> {
        if self.env.allows_type(t, storage) {
            return Some(t.owned());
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

    fn sub_byte(&self, t: &Type<'_>) -> Option<Type<'static>> {
        let Type::Integer { signedness, width } = t else { return None };
        (*width <= 8 && self.opts.sub_byte_packed && width.is_power_of_two()).then_some(Type::Integer { signedness: *signedness, width: 32 })
    }

    fn element_converted(&self, s: &Shaped<'_>) -> Shaped<'static> {
        let mut s = Self::owned_shape(s);
        if *s.elem == Type::Index {
            s.elem = self.index().into();
        } else if self.opts.emulate_unsupported_floats && Self::is_float8(&s.elem) {
            s.elem = Type::int(8).into();
        }
        s
    }

    pub fn vector(&self, s: &Shaped<'_>, storage: Option<&str>) -> Option<Type<'static>> {
        let s = self.element_converted(s);
        let t = Type::Shaped(alloc::boxed::Box::new(s.clone()));
        let single = s.shape.as_ref().is_some_and(|d| d.len() <= 1) && t.element_count() == Some(1);
        if !TargetEnv::is_scalar(&s.elem) {
            let elem = self.sub_byte(&s.elem)?;
            if single {
                return Some(elem);
            }
            if t.element_count()? > 4 {
                return None;
            }
            return Some(Type::Shaped(alloc::boxed::Box::new(Shaped { elem: elem.into(), ..s })));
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
        Some(Type::Shaped(alloc::boxed::Box::new(Shaped { elem: elem.into(), ..s })))
    }

    fn complex(&self, e: &Type<'_>, storage: Option<&str>) -> Option<Type<'static>> {
        if !TargetEnv::is_scalar(e) {
            return None;
        }
        let elem = self.scalar(e, storage)?;
        (elem == e.owned()).then(|| Type::vector(&[2], &[false], elem))
    }

    fn tensor(&self, s: &Shaped<'_>) -> Option<Type<'static>> {
        let s = self.element_converted(s);
        if s.dims()?.contains(&Dim::DYNAMIC) || !TargetEnv::is_scalar(&s.elem) {
            return None;
        }
        let count = self.num_bytes(&Type::Shaped(alloc::boxed::Box::new(s.clone())))? / self.num_bytes(&s.elem)?;
        if count == 0 || count > i64::from(u32::MAX) {
            return None;
        }
        let elem = self.scalar(&s.elem, None)?;
        self.num_bytes(&elem)?;
        Some(SpirvType::array(count as u32, elem, 0))
    }

    fn wrapped(elem: Type<'static>, storage: &str) -> Type<'static> {
        let member = SpirvMember { ty: elem, offset: explicit_layout(storage).then_some(0), decorations: Vec::new() };
        SpirvType::ptr(SpirvType::Struct { name: None, members: Some(vec![member]), decorations: Vec::new() }.into(), storage)
    }

    fn array_ptr(&self, elem: Type<'static>, size: i64, count: Option<i64>, storage: &str) -> Option<Type<'static>> {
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

    pub fn storage_class(s: &Shaped<'_>) -> Option<alloc::string::String> {
        let Some(Attribute::Extended { ext, .. }) = s.memory_space() else { return None };
        if ext.name != "spirv.storage_class" {
            return None;
        }
        Some(alloc::string::String::from(ext.body.as_deref()?.trim_start_matches('<').trim_end_matches('>')))
    }

    pub fn memref(&self, s: &Shaped<'_>) -> Option<Type<'static>> {
        let storage = Self::storage_class(s)?;
        let st = Some(&*storage);
        let fixed = !s.dims()?.contains(&Dim::DYNAMIC);
        let elements = Type::Shaped(alloc::boxed::Box::new(s.clone())).element_count().unwrap_or(0) as i64;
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
            let params = [dim, "DepthUnknown", "NonArrayed", "SingleSampled", "NeedSampler", format].map(alloc::string::String::from);
            let image: Type<'static> = SpirvType::Image { elem: (*s.elem).owned().into(), params }.into();
            return Some(SpirvType::ptr(SpirvType::SampledImage(image.into()).into(), "UniformConstant"));
        }
        if let Type::Integer { width, signedness } = &*s.elem {
            if *width == 1 {
                if self.opts.bool_bits != 8 {
                    return None;
                }
                let elem = self.scalar(&Type::int(8), st)?;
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
        let mut s = Self::owned_shape(s);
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
        let bytes = self.num_bytes(&Type::Shaped(alloc::boxed::Box::new(s)))?;
        if bytes == 0 {
            return None;
        }
        self.array_ptr(elem, size, Some(Self::ceil_div(bytes, size)), &storage)
    }

    pub fn convert(&self, t: &Type<'_>) -> Option<Type<'static>> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => self.memref(s),
            Type::Shaped(s) if s.kind == ShapedKind::Tensor => self.tensor(s),
            Type::Shaped(s) if s.kind == ShapedKind::Vector => self.vector(s, None),
            Type::Complex(e) => self.complex(e, None),
            Type::Float(_) if TargetEnv::is_scalar(t) => self.scalar(t, None),
            Type::Float(_) if t.bit_width() == Some(8) && self.opts.emulate_unsupported_floats && Self::is_float8(t) => Some(Type::int(8)),
            Type::Float(_) => None,
            Type::Integer { .. } if TargetEnv::is_scalar(t) => self.scalar(t, None),
            Type::Integer { width, .. } if *width < 8 => self.sub_byte(t),
            Type::Integer { .. } => None,
            Type::Index => Some(self.index()),
            t if TargetEnv::is_spirv_type(t) => Some(t.owned()),
            _ => None,
        }
    }

    pub fn converter(&'t self) -> TypeConverter<'t> {
        let mut tc = TypeConverter::default();
        tc.conversion(move |t| Some(self.convert(t).map(|t| vec![t])));
        tc.source(move |rw, ty, inputs| {
            self.cast_to_source(rw, ty, inputs).or_else(|| {
                let o = { let o_: &[ValueId] = inputs; rw.emit(builtin::UnrealizedConversionCast { inputs: o_[0..].to_vec(), input_types: rw.body.types(&o_[0..]), outputs: (core::slice::from_ref(ty)).to_vec(), ..Default::default() }) };
                Some(rw.body[o].results[0])
            })
        });
        tc.target(|rw, types, inputs, _| {
            let o = { let o_: &[ValueId] = inputs; rw.emit(builtin::UnrealizedConversionCast { inputs: o_[0..].to_vec(), input_types: rw.body.types(&o_[0..]), outputs: (types).to_vec(), ..Default::default() }) };
            Some(rw.body[o].results.clone().to_vec())
        });
        tc
    }

    fn cast_to_source<'a>(&self, rw: &mut Rewriter<'_, 'a>, ty: &Type<'a>, inputs: &[ValueId]) -> Option<ValueId> {
        let [input] = inputs else { return None };
        let in_t = rw.body[*input].ty.clone();
        let (Type::Integer { width: iw, .. }, Type::Integer { width: w, signedness }) = (&in_t, ty) else { return None };
        if !TargetEnv::is_scalar(ty) || iw < w {
            return None;
        }
        if *w == 1 {
            let one = rw.put(spirv::ConstantOp::new(Attribute::integer(1, in_t.clone()), in_t.clone()));
            return Some(rw.put(spirv::IEqualOp { operand1: *input, operand2: one, operand1_ty: in_t, result: Type::I1, ..Default::default() }));
        }
        if !self.env.allows_type(ty, None) {
            return None;
        }
        Some(if *signedness == Signedness::Signed { rw.put(spirv::SConvertOp { operand: *input, operand_ty: in_t, result: ty.clone(), ..Default::default() }) } else { rw.put(spirv::UConvertOp { operand: *input, operand_ty: in_t, result: ty.clone(), ..Default::default() }) })
    }
}
