use alloc::string::String;
use alloc::vec::Vec;
use mlirformat::gpu;

use mlirformat::spirv_types::SpirvType;
use mlirformat::{Attribute, Const, Signedness, Type};

use crate::patterns;

use crate::{MemrefSpirvOptions, MemrefToSpirv};
use crate::{ConversionRewriter, OpId, TypeConverter, ValueId};
use crate::prelude::*;
use mlirformat::spirv;
use mlirformat::arith;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct WmmaToSpirv;

impl WmmaToSpirv {
    pub fn convert_types(tc: &mut TypeConverter<'_>) {
        tc.conversion(|t| {
            let Type::Extended(e) = t else { return None };
            if e.name != "gpu.mma_matrix" {
                return None;
            }
            let body = e.body.as_deref()?.trim_matches(['<', '>']);
            let (shape, operand) = body.rsplit_once(',')?;
            let usage = match operand.trim().trim_matches('"') {
                "AOp" => "MatrixA",
                "BOp" => "MatrixB",
                _ => "MatrixAcc",
            };
            let vector = alloc::format!("vector<{}>", shape.trim());
            let Ok(Type::Shaped(s)) = mlirformat::Parser::read(&vector, |p| p.ty()) else { return Some(None) };
            let dims = s.dims()?;
            let coop = SpirvType::CoopMatrix { rows: dims[0] as u32, cols: dims[1] as u32, elem: (*s.elem).owned().into(), scope: String::from("Subgroup"), usage: String::from(usage) };
            Some(Some(alloc::vec![Type::from(coop).owned()]))
        });
    }

    fn const_indices<'a>(cr: &Cr<'_, 'a, '_>, idx: &[ValueId]) -> Option<Attribute<'a>> {
        let b = &cr.rw.body;
        let vals = idx.iter().map(|v| {
            let d = b.def_op(*v).filter(|d| b[*d].is::<arith::Constant>() && b[*v].ty == Type::Index)?;
            let i = Const::try_from(&b[d].get("value")?).ok()?.as_int()?.signed();
            Some(Attribute::i32((i as i32).into()))
        });
        Some(Attribute::Array(vals.collect::<Option<Vec<_>>>()?))
    }

    fn result_ty<'a>(cr: &Cr<'_, 'a, '_>, op: OpId) -> Option<Type<'a>> {
        let r = cr.rw.body[op].results[0];
        cr.converted(&cr.rw.body[r].ty.clone())
    }

    fn is_coop(t: &Type<'_>) -> bool {
        matches!(SpirvType::try_from(t), Ok(SpirvType::CoopMatrix { .. }))
    }

    fn same_coop(cr: &Cr<'_, '_, '_>, ops: &[ValueId]) -> bool {
        let t = &cr.rw.body[ops[0]].ty;
        Self::is_coop(t) && ops.iter().all(|v| cr.rw.body[*v].ty == *t)
    }

    fn stride_layout<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId) -> Option<(ValueId, Attribute<'a>)> {
        let stride = Const::try_from(&cr.rw.body[op].get("leadDimension")?).ok()?.as_int()?.signed();
        let col = cr.rw.body[op].get("transpose").is_some_and(|a| !matches!(a, Attribute::Bool(false)));
        let s = cr.spirv_const(Type::int(32), Attribute::integer(stride, Type::int(32)));
        Some((s, Cr::spirv_enum("coop_matrix_layout_khr", if col { "ColumnMajor" } else { "RowMajor" })))
    }

    fn ptr(cr: &mut Cr<'_, '_, '_>, op: OpId, ops: &[ValueId], at: usize, o: MemrefSpirvOptions) -> Option<ValueId> {
        let m = cr.rw.body[op].operands()[at];
        let Type::Shaped(s) = cr.rw.body[m].ty.clone() else { return None };
        MemrefToSpirv::element_ptr(cr, &s, ops[at], &ops[at + 1..], o)
    }
}

#[patterns(converter, options = MemrefSpirvOptions)]
impl WmmaToSpirv {
    #[convert(gpu::SubgroupMmaLoadMatrixOp)]
    fn load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: MemrefSpirvOptions, _: gpu::SubgroupMmaLoadMatrixOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ptr) = Self::ptr(cr, op, &ops, 0, o) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let Some((stride, layout)) = Self::stride_layout(cr, op) else { return false };
        cr.replace_by(op, spirv::KHRCooperativeMatrixLoadOp { pointer: ptr, stride, matrix_layout: layout, pointer_ty: cr.ty(ptr), stride_ty: cr.ty(stride), result: ty, ..Default::default() });
        true
    }

    #[convert(gpu::SubgroupMmaComputeOp)]
    fn compute<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MemrefSpirvOptions, _: gpu::SubgroupMmaComputeOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let ty = cr.rw.body[ops[2]].ty.clone();
        let Some(res) = Self::result_ty(cr, op) else { return false };
        let signed = |t: &Type<'_>| matches!(SpirvType::try_from(t), Ok(SpirvType::CoopMatrix { elem, .. }) if matches!(*elem, Type::Integer { signedness: Signedness::Signed, .. }));
        let types = [cr.rw.body[ops[0]].ty.clone(), cr.rw.body[ops[1]].ty.clone(), ty.clone(), res];
        let names: Vec<&str> = ["ASigned", "BSigned", "CSigned", "ResultSigned"].into_iter().zip(&types).filter(|(_, t)| signed(t)).map(|(n, _)| n).collect();
        let operands = (!names.is_empty()).then(|| Attribute::dialect_with("spirv.cooperative_matrix_operands_khr", names.join("|")));
        let [at, bt, ..] = types;
        cr.replace_by(op, spirv::KHRCooperativeMatrixMulAddOp { a: ops[0], b: ops[1], c: ops[2], matrix_operands: operands, a_ty: at, b_ty: bt, result: ty, ..Default::default() });
        true
    }

    #[convert(gpu::SubgroupMmaStoreMatrixOp)]
    fn store<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: MemrefSpirvOptions, _: gpu::SubgroupMmaStoreMatrixOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ptr) = Self::ptr(cr, op, &ops, 1, o) else { return false };
        let Some((stride, layout)) = Self::stride_layout(cr, op) else { return false };
        cr.replace_by(op, spirv::KHRCooperativeMatrixStoreOp { pointer: ptr, object: ops[0], stride, matrix_layout: layout, pointer_ty: cr.ty(ptr), object_ty: cr.ty(ops[0]), stride_ty: cr.ty(stride), ..Default::default() });
        true
    }

    #[convert(gpu::SubgroupMmaConstantMatrixOp)]
    fn constant<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MemrefSpirvOptions, _: gpu::SubgroupMmaConstantMatrixOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        { let o_: &[ValueId] = &ops; cr.replace_by(op, spirv::CompositeConstructOp { constituents: o_[0..].to_vec(), constituents_ty: cr.rw.body.types(&o_[0..]), result: ty, ..Default::default() }) };
        true
    }

    #[convert(gpu::SubgroupMmaExtractThreadLocalOp)]
    fn extract<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MemrefSpirvOptions, _: gpu::SubgroupMmaExtractThreadLocalOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Ok(SpirvType::CoopMatrix { elem, .. }) = SpirvType::try_from(&cr.rw.body[ops[0]].ty) else { return false };
        let idx = cr.rw.body[op].operands()[1..].to_vec();
        let Some(indices) = Self::const_indices(cr, &idx) else { return false };
        let ct = cr.ty(ops[0]);
        cr.replace_by(op, spirv::CompositeExtractOp::new(ops[0], indices, ct, (*elem).owned()));
        true
    }

    #[convert(gpu::SubgroupMmaInsertThreadLocalOp)]
    fn insert<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MemrefSpirvOptions, _: gpu::SubgroupMmaInsertThreadLocalOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let ty = cr.rw.body[ops[1]].ty.clone();
        let idx = cr.rw.body[op].operands()[2..].to_vec();
        let Some(indices) = Self::const_indices(cr, &idx) else { return false };
        let ot = cr.ty(ops[0]);
        cr.replace_by(op, spirv::CompositeInsertOp::new(ops[0], ops[1], indices, ot, ty.clone(), ty));
        true
    }

    #[convert(gpu::SubgroupMmaElementwiseOp)]
    fn elementwise<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MemrefSpirvOptions, _: gpu::SubgroupMmaElementwiseOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if !Self::same_coop(cr, &ops) {
            return false;
        }
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let Some(Attribute::Extended { ext, .. }) = cr.rw.body[op].get("opType") else { return false };
        let kind = ext.body.as_deref().unwrap_or("").trim_matches(['<', '>']).rsplit(' ').next().unwrap_or("");
        let binary = |ops: &[ValueId]| <[ValueId; 2]>::try_from(ops).ok();
        let unary = |ops: &[ValueId]| <[ValueId; 1]>::try_from(ops).ok();
        match kind {
            "addf" | "addi" | "subf" | "subi" | "mulf" | "divf" | "divs" | "divu" => {
                let Some([l, r]) = binary(&ops) else { return false };
                match kind {
                    "addf" => cr.replace_by(op, spirv::FAddOp { operand1: l, operand2: r, result: ty, ..Default::default() }),
                    "addi" => cr.replace_by(op, spirv::IAddOp { operand1: l, operand2: r, result: ty, ..Default::default() }),
                    "subf" => cr.replace_by(op, spirv::FSubOp { operand1: l, operand2: r, result: ty, ..Default::default() }),
                    "subi" => cr.replace_by(op, spirv::ISubOp { operand1: l, operand2: r, result: ty, ..Default::default() }),
                    "mulf" => cr.replace_by(op, spirv::FMulOp { operand1: l, operand2: r, result: ty, ..Default::default() }),
                    "divf" => cr.replace_by(op, spirv::FDivOp { operand1: l, operand2: r, result: ty, ..Default::default() }),
                    "divs" => cr.replace_by(op, spirv::SDivOp { operand1: l, operand2: r, result: ty, ..Default::default() }),
                    _ => cr.replace_by(op, spirv::UDivOp { operand1: l, operand2: r, result: ty, ..Default::default() }),
                };
            }
            "negatef" | "negates" | "extf" | "truncf" => {
                let Some([x]) = unary(&ops) else { return false };
                match kind {
                    "negatef" => cr.replace_by(op, spirv::FNegateOp { operand: x, result: ty, ..Default::default() }),
                    "negates" => cr.replace_by(op, spirv::SNegateOp { operand: x, result: ty, ..Default::default() }),
                    _ => {
                        let xt = cr.ty(x);
                        cr.replace_by(op, spirv::FConvertOp { operand: x, operand_ty: xt, result: ty, ..Default::default() })
                    }
                };
            }
            _ => return false,
        }
        true
    }

    #[convert(gpu::SubgroupMmaElementwiseOp, benefit = 2)]
    fn scalar_mul<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MemrefSpirvOptions, _: gpu::SubgroupMmaElementwiseOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if ops.len() != 2 || !Self::same_coop(cr, &ops) {
            return false;
        }
        let b = &cr.rw.body;
        if !matches!(b[op].get("opType"), Some(Attribute::Extended { ext, .. }) if ext.body.as_deref().unwrap_or("").contains("mulf")) {
            return false;
        }
        let is_const = |v: ValueId| b.def_op(v).is_some_and(|d| b[d].is::<gpu::SubgroupMmaConstantMatrixOp>());
        let (splat, matrix) = if is_const(b[op].operands()[0]) {
            (ops[0], ops[1])
        } else if is_const(b[op].operands()[1]) {
            (ops[1], ops[0])
        } else {
            return false;
        };
        let Some(cc) = b.def_op(splat).filter(|d| b[*d].is::<spirv::CompositeConstructOp>()) else { return false };
        let [scalar] = b[cc].operands()[..] else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        cr.replace_by(op, spirv::MatrixTimesScalarOp { matrix, scalar, scalar_ty: cr.ty(scalar), result: ty, ..Default::default() });
        true
    }
}
