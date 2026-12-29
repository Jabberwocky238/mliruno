//! 换成 `gpu.subgroup_mma_*`（MLIR `convertVectorToMMAOps`）

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;

use mlircontext::{Attr, AttrData, TypeData, OpId, Sym, Traits, Ty};
use mlirformat::{AffineExpr, Const};
use mlirformat::dialects::{arith, gpu, vector};

use super::slice::row_stride;
use super::{Mapping, fixed_dims, perm_map};
use crate::{PassCx, Rewriter};

/// 能映射成 `gpu.subgroup_mma_elementwise` 的 op 与其种类名（MLIR `convertElementwiseOpToMMA`）
pub(super) fn elementwise_kind(name: &str) -> Option<&'static str> {
    Some(match name {
        "arith.addf" => "addf",
        "arith.addi" => "addi",
        "arith.divf" => "divf",
        "arith.divsi" => "divs",
        "arith.divui" => "divu",
        "arith.extf" => "extf",
        "arith.maximumf" => "maxf",
        "arith.minimumf" => "minf",
        "arith.mulf" => "mulf",
        "arith.muli" => "muli",
        "arith.negf" => "negatef",
        "arith.subf" => "subf",
        "arith.subi" => "subi",
        "arith.truncf" => "truncf",
        _ => return None,
    })
}

/// `!gpu.mma_matrix<形状x元素, "片段">`
fn mma_type(shape: &[i64], elem: &str, frag: &str) -> Ty {
    let mut body = String::from("<");
    for d in shape {
        body.push_str(&format!("{d}x"));
    }
    body.push_str(&format!("{elem}, \"{frag}\">"));
    TypeData::Extended(Box::new(Extended { name: Str::from("gpu.mma_matrix"), body: Some(Str::from(body)), params: alloc::vec::Vec::new() }))
}

/// 片段的形状、元素、种类
fn mma_parts(ty: Ty) -> Option<(alloc::vec::Vec<i64>, String, String)> {
    let TypeData::Extended(e) = ty else { return None };
    let body = e.body.as_deref()?.trim().strip_prefix('<')?.strip_suffix('>')?;
    let (head, frag) = body.rsplit_once(',')?;
    let frag = frag.trim().trim_matches('"');
    let mut shape = alloc::vec::Vec::new();
    let mut s = head.trim();
    loop {
        let n = s.bytes().take_while(u8::is_ascii_digit).count();
        if n == 0 || s.as_bytes().get(n) != Some(&b'x') {
            break;
        }
        shape.push(s[..n].parse().ok()?);
        s = &s[n + 1..];
    }
    Some((shape, String::from(s), String::from(frag)))
}

/// 片段种类（MLIR `inferFragType`）：唯一使用者是逐元素 op 时看它；是 contract 的左 / 右操作数为 A / B，否则 C
fn frag_type(cx: PassCx<'_>, rw: &Rewriter<'_, '_>, op: OpId) -> &'static str {
    let ssa = rw.ssa();
    let r = ssa.op(op);
    let users: alloc::vec::Vec<OpId> = r.results().iter().flat_map(|&v| ssa.value(v).uses().iter().map(|u| u.op).collect::<alloc::vec::Vec<_>>()).collect();
    if users.len() == 1 && cx.ctx().has_trait(ssa.op(users[0]).data(), Traits::ELEMENTWISE) {
        return frag_type(cx, rw, users[0]);
    }
    let res = r.results().first().copied();
    for &u in &users {
        let Some(c) = ssa.op(u).get::<vector::ContractionOp>() else { continue };
        if Some(c.lhs) == res {
            return "AOp";
        }
        if Some(c.rhs) == res {
            return "BOp";
        }
    }
    "COp"
}

pub(super) fn convert(cx: PassCx<'_>, rw: &mut Rewriter<'_, '_>, map: &mut Mapping, op: OpId) {
    let r = rw.ssa().op(op);
    if let Some(t) = r.get::<vector::TransferReadOp>() {
        let Some(pm) = perm_map(&t.permutation_map) else { return };
        let Some(stride) = row_stride(rw.ssa(), t.base, &pm) else { return };
        let transpose = pm.dims > 0 && pm.results.first() == Some(&AffineExpr::Dim(pm.dims - 1));
        let res = r.result(0);
        let mut mapped = res;
        let mut elem = alloc::format!("{}", rw.ssa().cfg().interners().legacy_type(t.vector).element_type());
        let frag = frag_type(cx, rw, op);
        let users: alloc::vec::Vec<OpId> = rw.ssa().value(res).uses().iter().map(|u| u.op).collect();
        if users.len() == 1 {
            let u = rw.ssa().op(users[0]);
            let signed = u.is::<arith::ExtSI>();
            if signed || u.is::<arith::ExtUI>() {
                let w = rw.ssa().cfg().interners().legacy_type(t.vector).element_type().int_width().map_or(8, |x| x.0);
                elem = format!("{}i{w}", if signed { "s" } else { "u" });
                mapped = u.result(0);
            }
        }
        let shape = fixed_dims(rw.ssa().cfg().interners().legacy_type(t.vector)).unwrap_or_default();
        let load = gpu::SubgroupMmaLoadMatrixOp {
            src_memref: t.base,
            indices: t.indices.clone(),
            lead_dimension: Attribute::integer(i128::from(stride), Ty::INDEX),
            transpose,
            res: rw.ssa().cfg().interners().legacy_ty(&mma_type(&shape, &elem, frag)),
            ..Default::default()
        };
        let v = rw.create_value(&load, op);
        map.set(mapped, v);
    } else if let Some(w) = r.get::<vector::TransferWriteOp>() {
        let Some(pm) = perm_map(&w.permutation_map) else { return };
        let Some(stride) = row_stride(rw.ssa(), w.base, &pm) else { return };
        let Some(m) = map.get(w.value_to_store) else { return };
        let st = gpu::SubgroupMmaStoreMatrixOp {
            src: m,
            dst_memref: w.base,
            indices: w.indices.clone(),
            lead_dimension: Attribute::integer(i128::from(stride), Ty::INDEX),
            transpose: false,
            ..Default::default()
        };
        rw.create(&st, op);
        rw.erase(op);
    } else if let Some(c) = r.get::<vector::ContractionOp>() {
        let (Some(a), Some(b), Some(acc)) = (map.get(c.lhs), map.get(c.rhs), map.get(c.acc)) else { return };
        let res = rw.ty_of(acc);
        let old = r.result(0);
        let res_ty = rw.ssa().cfg().interners().legacy_ty(&res);
        let v = rw.create_value(&gpu::SubgroupMmaComputeOp { op_a: a, op_b: b, op_c: acc, res: res_ty, ..Default::default() }, op);
        map.set(old, v);
    } else if let Some(k) = r.get::<arith::Constant>() {
        let Ok(cv) = Const::try_from(&k.value) else { return };
        let elem = rw.ssa().cfg().interners().legacy_type(k.result).element_type().owned();
        let scalar = Attribute::from(Const { ty: elem.clone(), values: alloc::vec![cv.values[0]], elements: false });
        let h_result = rw.ssa().cfg().interners().legacy_ty(&elem);
        let s = rw.create_value(&arith::Constant { value: scalar, result: h_result, ..Default::default() }, op);
        let frag = frag_type(cx, rw, op);
        let shape = fixed_dims(rw.ssa().cfg().interners().legacy_type(k.result)).unwrap_or_default();
        let res_ty = rw.ssa().cfg().interners().legacy_ty(&mma_type(&shape, &format!("{elem}"), frag));
        let v = rw.create_value(&gpu::SubgroupMmaConstantMatrixOp { value: s, res: res_ty, ..Default::default() }, op);
        map.set(rw.ssa().op(op).result(0), v);
    } else if let Some(b) = r.get::<vector::BroadcastOp>() {
        let frag = frag_type(cx, rw, op);
        let shape = fixed_dims(rw.ssa().cfg().interners().legacy_type(b.vector)).unwrap_or_default();
        let ty = mma_type(&shape, &format!("{}", rw.ssa().cfg().interners().legacy_type(b.vector).element_type()), frag);
        let old = r.result(0);
        let res_ty = rw.ssa().cfg().interners().legacy_ty(&ty);
        let v = rw.create_value(&gpu::SubgroupMmaConstantMatrixOp { value: b.source, res: res_ty, ..Default::default() }, op);
        map.set(old, v);
    } else if let Some(kind) = elementwise_kind(r.name()) {
        let operands = r.operands().to_vec();
        let Some(args) = operands.iter().map(|&v| map.get(v)).collect::<Option<alloc::vec::Vec<_>>>() else { return };
        let Some(mut res) = args.first().map(|&a| rw.ty_of(a).clone()) else { return };
        if matches!(kind, "extf" | "truncf")
            && let Some((shape, _, frag)) = mma_parts(&res)
        {
            let out = rw.ty_of(r.result(0));
            res = mma_type(&shape, &format!("{}", out.element_type()), &frag);
        }
        let op_type = AttrData::Extended { ext: Box::new(Extended { name: Str::from("gpu"), body: Some(Str::from(format!("<mma_element_wise {kind}>"))), params: alloc::vec::Vec::new() }), ty: None };
        let res_v = r.result(0);
        let res_ty = rw.ssa().cfg().interners().legacy_ty(&res);
        let v = rw.create_value(&gpu::SubgroupMmaElementwiseOp { args, op_type, res: res_ty, ..Default::default() }, op);
        map.set(res_v, v);
    }
}
