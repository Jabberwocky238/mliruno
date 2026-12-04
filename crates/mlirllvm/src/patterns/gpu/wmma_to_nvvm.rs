use alloc::format;
use crate::{LlvmAttrs, LlvmTarget};
use alloc::vec;
use alloc::vec::Vec;
use mlirformat::gpu;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Attribute, FloatKind, Signedness, Type};

use super::wmma_nvvm_gen as tables;
use crate::patterns;
use crate::{ConversionRewriter, LlvmOptions, MemrefToLlvm, OpId, TypeConverter, ValueId};
use crate::prelude::*;
use mlirformat::{llvm, nvvm};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmaLayout {
    Row,
    Col,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmaType {
    F16,
    F32,
    Tf32,
    F64,
    S8,
    U8,
    S32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmaFrag {
    A,
    B,
    C,
}

impl MmaLayout {
    const fn name(self) -> &'static str {
        match self {
            MmaLayout::Row => "row",
            MmaLayout::Col => "col",
        }
    }

    fn of(transpose: bool) -> Self {
        if transpose { MmaLayout::Col } else { MmaLayout::Row }
    }
}

impl MmaType {
    const fn name(self) -> &'static str {
        match self {
            MmaType::F16 => "f16",
            MmaType::F32 => "f32",
            MmaType::Tf32 => "tf32",
            MmaType::F64 => "f64",
            MmaType::S8 => "s8",
            MmaType::U8 => "u8",
            MmaType::S32 => "s32",
        }
    }
}

impl MmaFrag {
    const fn name(self) -> &'static str {
        match self {
            MmaFrag::A => "a",
            MmaFrag::B => "b",
            MmaFrag::C => "c",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Elementwise {
    AddF,
    MulF,
    DivF,
    MaxF,
    MinF,
}

impl Elementwise {
    const NAMES: [(&'static str, Self); 5] = [("addf", Self::AddF), ("mulf", Self::MulF), ("divf", Self::DivF), ("maxf", Self::MaxF), ("minf", Self::MinF)];
}

impl TryFrom<&Attribute<'_>> for Elementwise {
    type Error = ();
    fn try_from(a: &Attribute<'_>) -> Result<Self, ()> {
        let Attribute::Extended { ext, .. } = a else { return Err(()) };
        let case = ext.inner().and_then(|b| b.trim().strip_prefix("mma_element_wise")).ok_or(())?.trim();
        Self::NAMES.iter().find(|(n, _)| *n == case).map(|(_, v)| *v).ok_or(())
    }
}

#[derive(Debug, Clone)]
pub struct MmaMatrix {
    pub rows: i64,
    pub cols: i64,
    pub elem: Type<'static>,
    pub frag: MmaFrag,
}

impl TryFrom<&Type<'_>> for MmaMatrix {
    type Error = ();
    fn try_from(t: &Type<'_>) -> Result<Self, ()> {
        let Type::Extended(e) = t else { return Err(()) };
        if e.name != "gpu.mma_matrix" {
            return Err(());
        }
        let body = e.body.as_deref().ok_or(())?.trim().strip_prefix('<').and_then(|b| b.strip_suffix('>')).ok_or(())?;
        let (shape, operand) = body.rsplit_once(',').ok_or(())?;
        let frag = match operand.trim().trim_matches('"') {
            "AOp" => MmaFrag::A,
            "BOp" => MmaFrag::B,
            "COp" => MmaFrag::C,
            _ => return Err(()),
        };
        let text = format!("vector<{}>", shape.trim());
        let Ok(Type::Shaped(s)) = mlirformat::Parser::read(&text, |p| p.ty()) else { return Err(()) };
        let dims = s.dims().ok_or(())?;
        let [rows, cols] = dims[..] else { return Err(()) };
        Ok(Self { rows, cols, elem: (*s.elem).owned(), frag })
    }
}

impl MmaMatrix {
    fn mma_type(&self) -> Option<MmaType> {
        Some(match &self.elem {
            Type::Float(FloatKind::F16) => MmaType::F16,
            Type::Float(FloatKind::F32) if self.frag == MmaFrag::C => MmaType::F32,
            Type::Float(FloatKind::F32) => MmaType::Tf32,
            Type::Float(FloatKind::F64) => MmaType::F64,
            Type::Integer { width: 8, signedness: Signedness::Signed } => MmaType::S8,
            Type::Integer { width: 8, signedness: Signedness::Unsigned } => MmaType::U8,
            Type::Integer { width: 32, .. } => MmaType::S32,
            _ => return None,
        })
    }

    fn registers(&self) -> Option<(Type<'static>, usize)> {
        let ab = matches!(self.frag, MmaFrag::A | MmaFrag::B);
        let f16x2 = Type::vector(&[2], &[false], Type::Float(FloatKind::F16));
        Some(match self.mma_type()? {
            MmaType::F16 => (f16x2, if ab { 8 } else { 4 }),
            MmaType::F32 => (Type::Float(FloatKind::F32), 8),
            MmaType::F64 => (Type::Float(FloatKind::F64), if ab { 1 } else { 2 }),
            MmaType::Tf32 => (Type::int(32), 4),
            MmaType::S8 | MmaType::U8 => {
                let parallel = match self.frag {
                    MmaFrag::A => self.rows,
                    MmaFrag::B => self.cols,
                    MmaFrag::C => 0,
                };
                let n = match parallel {
                    16 => 2,
                    8 => 1,
                    32 => 4,
                    _ => return None,
                };
                (Type::int(32), n)
            }
            MmaType::S32 => (Type::int(32), 8),
        })
    }

    pub fn llvm(&self) -> Option<Type<'static>> {
        let (t, n) = self.registers()?;
        if t == Type::Float(FloatKind::F64) && n == 1 {
            return Some(t);
        }
        Some(LlvmType::literal(vec![t; n]))
    }
}

pub fn convert_mma_types(tc: &mut TypeConverter<'_>) {
    tc.conversion(|t| {
        let m = MmaMatrix::try_from(t).ok()?;
        Some(m.llvm().map(|t| vec![t]))
    });
}

fn infer(table: &[(i64, i64, MmaType, i64)], a: i64, b: i64, t: MmaType) -> i64 {
    table.iter().find(|(x, y, e, _)| *x == a && *y == b && *e == t).map_or(0, |r| r.3)
}

pub struct WmmaToNvvm;

#[patterns(converter, options = LlvmOptions)]
impl WmmaToNvvm {
    fn llvm_operands(cr: &Cr<'_, '_, '_>, operands: &[Vec<ValueId>]) -> bool {
        operands.iter().flatten().all(|v| LlvmType::compatible(&cr.rw.body[*v].ty))
    }

    fn matrix(cr: &Cr<'_, '_, '_>, v: ValueId) -> Option<MmaMatrix> {
        MmaMatrix::try_from(&cr.rw.body[v].ty).ok()
    }

    fn layout<'a>(l: MmaLayout) -> Attribute<'a> {
        Attribute::dialect_with("nvvm.mma_layout", l.name())
    }

    fn mma_type<'a>(t: MmaType) -> Attribute<'a> {
        Attribute::dialect_with("nvvm.mma_type", t.name())
    }

    fn ptr_and_stride<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, memref: usize, desc: ValueId, indices: &[ValueId], lead: Attribute<'a>, o: LlvmOptions) -> Option<(ValueId, ValueId)> {
        let mt = cr.rw.body[cr.rw.body[op].operands()[memref]].ty.clone();
        let mlirformat::Type::Shaped(s) = &mt else { return None };
        let s = s.clone();
        cr.rw.set_before(op);
        let ptr = MemrefToLlvm::strided_ptr(cr, o, &s, desc, indices, 0)?;
        let stride = cr.llvm_constant(lead, Type::int(32));
        Some((ptr, stride))
    }

    #[convert(gpu::SubgroupMmaLoadMatrixOp)]
    fn load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: LlvmOptions, load: gpu::SubgroupMmaLoadMatrixOp<'a>) -> bool {
        if !Self::llvm_operands(cr, operands) {
            return false;
        }
        let layout = MmaLayout::of(load.transpose);
        let Some(ret) = Self::matrix(cr, cr.rw.body[op].results[0]) else { return false };
        let Some(el) = ret.mma_type() else { return false };
        let (m, n, k) = match ret.frag {
            MmaFrag::A => (ret.rows, infer(&tables::LOAD_INFER_N, ret.rows, ret.cols, el), ret.cols),
            MmaFrag::B => (infer(&tables::LOAD_INFER_M, ret.cols, ret.rows, el), ret.cols, ret.rows),
            MmaFrag::C => (ret.rows, ret.cols, infer(&tables::LOAD_INFER_K, ret.rows, ret.cols, el)),
        };
        if !tables::LOAD.contains(&(layout, m, n, k, el, ret.frag)) {
            return false;
        }
        let Some(res) = ret.llvm() else { return false };
        let indices: Vec<ValueId> = operands[1..].iter().flatten().copied().collect();
        let Some((ptr, stride)) = Self::ptr_and_stride(cr, op, 0, operands[0][0], &indices, load.lead_dimension, o) else { return false };
        let (ptr_ty, stride_ty) = (cr.rw.body[ptr].ty.clone(), cr.rw.body[stride].ty.clone());
        cr.replace_by(op, nvvm::WMMALoadOp {
            ptr,
            stride,
            m: Attribute::i32(m),
            n: Attribute::i32(n),
            k: Attribute::i32(k),
            layout: Self::layout(layout),
            eltype: Self::mma_type(el),
            frag: Attribute::dialect_with("nvvm.mma_frag", ret.frag.name()),
            ptr_ty,
            stride_ty,
            res,
            ..Default::default()
        });
        true
    }

    #[convert(gpu::SubgroupMmaStoreMatrixOp)]
    fn store<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: LlvmOptions, store: gpu::SubgroupMmaStoreMatrixOp<'a>) -> bool {
        if !Self::llvm_operands(cr, operands) {
            return false;
        }
        let Some(src) = Self::matrix(cr, cr.rw.body[op].operands()[0]) else { return false };
        let layout = MmaLayout::of(store.transpose);
        let Some(el) = src.mma_type() else { return false };
        let (m, n) = (src.rows, src.cols);
        let k = infer(&tables::STORE_INFER_K, m, n, el);
        if !tables::STORE.contains(&(layout, m, n, k, el)) {
            return false;
        }
        let value = operands[0][0];
        let Ok(LlvmType::Struct { body: Some(fields), .. }) = LlvmType::try_from(&cr.rw.body[value].ty) else { return false };
        cr.rw.set_before(op);
        let args: Vec<ValueId> = (0..fields.len()).map(|i| cr.extract(value, &[i as i64])).collect();
        let indices: Vec<ValueId> = operands[2..].iter().flatten().copied().collect();
        let Some((ptr, stride)) = Self::ptr_and_stride(cr, op, 1, operands[1][0], &indices, store.lead_dimension, o) else { return false };
        let (ptr_ty, stride_ty) = (cr.rw.body[ptr].ty.clone(), cr.rw.body[stride].ty.clone());
        let args_ty = args.iter().map(|&a| cr.rw.body[a].ty.clone()).collect();
        cr.replace_by(op, nvvm::WMMAStoreOp {
            ptr,
            args,
            stride,
            m: Attribute::i32(m),
            n: Attribute::i32(n),
            k: Attribute::i32(k),
            layout: Self::layout(layout),
            eltype: Self::mma_type(el),
            ptr_ty,
            args_ty,
            stride_ty,
            ..Default::default()
        });
        true
    }

    #[convert(gpu::SubgroupMmaComputeOp)]
    fn compute<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, compute: gpu::SubgroupMmaComputeOp<'a>) -> bool {
        if !Self::llvm_operands(cr, operands) {
            return false;
        }
        let ops = cr.rw.body[op].operands().clone();
        let (Some(a), Some(b), Some(c)) = (Self::matrix(cr, ops[0]), Self::matrix(cr, ops[1]), Self::matrix(cr, ops[2])) else { return false };
        let (m, n, k) = (c.rows, c.cols, a.cols);
        let la = MmaLayout::of(compute.a_transpose);
        let lb = MmaLayout::of(compute.b_transpose);
        let (Some(src), Some(dst)) = (a.mma_type(), c.mma_type()) else { return false };
        if !tables::MMA.contains(&(la, lb, m, n, k, src, dst)) || b.mma_type() != Some(src) {
            return false;
        }
        cr.rw.set_before(op);
        let mut unpacked = Vec::new();
        for v in [operands[0][0], operands[1][0], operands[2][0]] {
            match LlvmType::try_from(&cr.rw.body[v].ty) {
                Ok(LlvmType::Struct { body: Some(fields), .. }) => unpacked.extend((0..fields.len()).map(|i| cr.extract(v, &[i as i64]))),
                _ => unpacked.push(v),
            }
        }
        let rt = cr.rw.body[operands[2][0]].ty.clone();
        let args_ty = unpacked.iter().map(|&a| cr.rw.body[a].ty.clone()).collect();
        cr.replace_by(op, nvvm::WMMAMmaOp {
            args: unpacked,
            m: Attribute::i32(m),
            n: Attribute::i32(n),
            k: Attribute::i32(k),
            layout_a: Self::layout(la),
            layout_b: Self::layout(lb),
            eltype_a: Self::mma_type(src),
            eltype_b: Self::mma_type(dst),
            args_ty,
            res: rt,
            ..Default::default()
        });
        true
    }

    #[convert(gpu::SubgroupMmaConstantMatrixOp)]
    fn constant<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: gpu::SubgroupMmaConstantMatrixOp<'a>) -> bool {
        if !Self::llvm_operands(cr, operands) {
            return false;
        }
        let Some(ty) = Self::matrix(cr, cr.rw.body[op].results[0]).and_then(|m| m.llvm()) else { return false };
        let mut cst = operands[0][0];
        let Ok(LlvmType::Struct { body: Some(fields), .. }) = LlvmType::try_from(&ty) else {
            cr.replace(op, vec![vec![cst]]);
            return true;
        };
        cr.rw.set_before(op);
        if let Type::Shaped(v) = &fields[0] {
            let lanes: i64 = v.dims().unwrap_or_default().iter().product();
            let vt = fields[0].clone();
            let mut vec_cst = cr.poison(vt.clone());
            for i in 0..lanes {
                let idx = cr.llvm_constant(Attribute::i32(i), Type::int(32));
                vec_cst = cr.emit(llvm::InsertElementOp { vector: vec_cst, value: cst, position: idx, value_ty: cr.ty(cst), position_ty: cr.ty(idx), res: vt.clone(), ..Default::default() });
            }
            cst = vec_cst;
        }
        let mut s = cr.poison(ty.clone());
        for i in 0..fields.len() {
            s = cr.insert_value(s, cst, &[i as i64]);
        }
        cr.replace(op, vec![vec![s]]);
        true
    }

    fn min_max(cr: &mut Cr<'_, '_, '_>, a: ValueId, b: ValueId, min: bool) -> ValueId {
        let ty = cr.rw.body[a].ty.clone();
        let i1 = match &ty {
            Type::Shaped(s) => Type::vector(&s.dims().unwrap_or_default(), &[], Type::int(1)).owned(),
            _ => Type::int(1),
        };
        let fcmp = |cr: &mut Cr<'_, '_, '_>, pred: i64, i1: &Type<'_>| cr.emit(llvm::FCmpOp { lhs: a, rhs: b, predicate: llvm::FCmpPredicate::try_from((pred) as i64).expect("case"), fastmath_flags: Some(Attribute::dialect("llvm.fastmath", "<none>")), lhs_ty: cr.ty(a), res: i1.clone().owned(), ..Default::default() });
        let cmp = fcmp(cr, if min { 4 } else { 2 }, &i1);
        let sel = cr.emit(llvm::SelectOp { condition: cmp, true_value: a, false_value: b, condition_ty: cr.ty(cmp), res: ty.clone(), ..Default::default() });
        let nan_c = fcmp(cr, 14, &i1);
        let elem = ty.element_type().clone();
        let Type::Float(k) = elem else { return sel };
        let nan = mlirformat::ApFloat::nan(k);
        let value: Attribute<'_> = mlirformat::Const::scalar(mlirformat::Scalar::Float(nan), Type::Float(k)).into();
        let n = cr.llvm_constant(value, ty.clone());
        cr.emit(llvm::SelectOp { condition: nan_c, true_value: n, false_value: sel, condition_ty: cr.ty(nan_c), res: ty, ..Default::default() })
    }

    fn scalar<'a>(cr: &mut Cr<'_, 'a, '_>, kind: Elementwise, ops: &[ValueId]) -> ValueId {
        let ty = cr.rw.body[ops[0]].ty.clone();
        let bin = |cr: &mut Cr<'_, 'a, '_>, to: LlvmTarget<'a>| cr.llvm_op(to, ops, ty.clone(), &LlvmAttrs { fastmath: Some(Attribute::dialect("llvm.fastmath", "<none>")), ..LlvmAttrs::default() });
        match kind {
            Elementwise::AddF => bin(cr, crate::map_target!(mlirformat::llvm::FAddOp)),
            Elementwise::MulF => bin(cr, crate::map_target!(mlirformat::llvm::FMulOp)),
            Elementwise::DivF => bin(cr, crate::map_target!(mlirformat::llvm::FDivOp)),
            Elementwise::MaxF => Self::min_max(cr, ops[0], ops[1], false),
            Elementwise::MinF => Self::min_max(cr, ops[0], ops[1], true),
        }
    }

    #[convert(gpu::SubgroupMmaElementwiseOp)]
    fn elementwise<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, elementwise: gpu::SubgroupMmaElementwiseOp<'a>) -> bool {
        if !Self::llvm_operands(cr, operands) {
            return false;
        }
        let Ok(kind) = Elementwise::try_from(&elementwise.op_type) else { return false };
        let Some(dest) = Self::matrix(cr, cr.rw.body[op].results[0]).and_then(|m| m.llvm()) else { return false };
        let ops: Vec<ValueId> = operands.iter().flatten().copied().collect();
        cr.rw.set_before(op);
        let Ok(LlvmType::Struct { body: Some(fields), .. }) = LlvmType::try_from(&dest) else {
            let e = Self::scalar(cr, kind, &ops);
            cr.replace(op, vec![vec![e]]);
            return true;
        };
        let mut s = cr.poison(dest.clone());
        for i in 0..fields.len() {
            let parts: Vec<ValueId> = ops.iter().map(|v| cr.extract(*v, &[i as i64])).collect();
            let e = Self::scalar(cr, kind, &parts);
            s = cr.insert_value(s, e, &[i as i64]);
        }
        cr.replace(op, vec![vec![s]]);
        true
    }
}
