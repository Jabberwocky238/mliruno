//! xevm 方言自己的结构约束（`XeVMDialect.cpp` 的手写校验）与方言专有的类型约束，写在各 op 的 `traits(..)` 里
//!（SPEC 6.4、12.17.3）。报错文字同上游（不带 op 名，由宏加）。

use alloc::format;
use alloc::string::{String, ToString};

use mlircontext::{Attribute, Context, FloatKind, Interners, OpId, ShapedKind, Ty, TypeData, ValueId};

use crate::shaped::Shaped;
use crate::{Constraint, ContextConstraint, SsaCfg};

/// 上游 `subgroupSize`
const SUBGROUP_SIZE: i64 = 16;

fn flag(a: &Attribute<'_>) -> bool {
    a.as_bool().unwrap_or(false)
}

fn is_vector(itn: &Interners, ty: Ty) -> bool {
    Shaped::of(ty, itn).is_some_and(|s| s.kind == ShapedKind::Vector)
}

/// 一维定长向量
fn vec1(itn: &Interners, ty: Ty) -> bool {
    is_vector(itn, ty) && Shaped::dims_of(ty, itn).is_some_and(|d| d.len() == 1 && d[0] >= 0) && Shaped::of(ty, itn).is_some_and(|s| !s.shape.is_some_and(|sh| sh.iter().any(|d| matches!(d, mlircontext::Dim::Scalable(_)))))
}

fn signless(itn: &Interners, ty: Ty, ws: &[u32]) -> bool {
    Shaped::int_width_of(ty, itn).is_some_and(|(w, s)| s == mlircontext::Signedness::Signless && ws.contains(&w))
}

fn any_int(itn: &Interners, ty: Ty, ws: &[u32]) -> bool {
    Shaped::int_width_of(ty, itn).is_some_and(|(w, _)| ws.contains(&w))
}

fn float(itn: &Interners, ty: Ty, ks: &[FloatKind]) -> bool {
    matches!(itn.ty_data(ty), TypeData::Float(k) if ks.contains(k))
}

/// 常量整数操作数（`arith.constant` / `llvm.mlir.constant`）的值
fn const_int(ssa: &SsaCfg<'_>, v: ValueId) -> Option<i64> {
    let op = ssa.value(v).defining_op()?;
    let o = ssa.op(op);
    if !matches!(o.name(), "arith.constant" | "llvm.mlir.constant") {
        return None;
    }
    o.data().prop_or_attr(ssa.interners(), "value")?.as_i64().map(|v| v as i64)
}

/// 上游 `verifyMatrixInput`
fn matrix_input(ssa: &SsaCfg<'_>, width: ValueId, pitch: ValueId, elem: i64, tile_height: i64, v_blocks: Option<i64>) -> Result<(), String> {
    if let (Some(w), Some(p)) = (const_int(ssa, width), const_int(ssa, pitch))
        && p < w
    {
        return Err(String::from("4th operand (base pitch) should be >= 2nd operand (base width)"));
    }
    let pow2 = |x: i64| x > 0 && x & (x - 1) == 0;
    if elem < 8 || !pow2(elem) || elem > 32 {
        return Err(String::from("expecting 'elem_size_in_bits' to be 8, 16, or 32"));
    }
    if tile_height > 32 || !pow2(tile_height) {
        return Err(String::from("expecting tile_height to be 1, 2, 4, 8, 16, or 32"));
    }
    if let Some(v) = v_blocks
        && (v > 8 || !pow2(v))
    {
        return Err(String::from("expecting v_blocks to be 1, 2, 4, or 8"));
    }
    Ok(())
}

/// 上游 `verify2DBlockLoadRestriction`
fn load_restriction(itn: &Interners, res: Ty, elem: i64, th: i64, tw: i64, vb: i64, transpose: bool, pack: bool) -> Result<(), String> {
    let e = Shaped::elem_of(res, itn);
    if Shaped::bit_width_of(e, itn).is_none() || !(Shaped::int_width_of(e, itn).is_some() || matches!(itn.ty_data(e), TypeData::Float(_))) {
        return Err(String::from("expecting result element type to be int or float"));
    }
    let res_size = Shaped::dims_of(res, itn).unwrap_or_default().iter().product::<i64>() * i64::from(Shaped::bit_width_of(e, itn).unwrap_or(0));
    let expected = elem * th * tw * vb / SUBGROUP_SIZE;
    if res_size != expected {
        return Err(format!("result size of {res_size} bits does not match the expected size of {expected} bits"));
    }
    if transpose && pack {
        return Err(String::from("transpose and pack_register are mutually exclusive"));
    }
    if !transpose && !pack {
        if !(1..=32).contains(&th) {
            return Err(String::from("expecting tile_height to be between 1 and 32"));
        }
        match elem {
            8 => {
                if !(4..=64).contains(&tw) {
                    return Err(String::from("expecting tile_width to be between 4 and 64"));
                }
                if !matches!(vb, 1 | 2 | 4) {
                    return Err(String::from("expecting v_blocks to be 1, 2, or 4"));
                }
                if tw * vb > 64 {
                    return Err(String::from("tile_width * v_blocks should be less than or equal to 64 for 8 bit elements"));
                }
            }
            16 => {
                if !(2..=32).contains(&tw) {
                    return Err(String::from("expecting tile_width to be between 2 and 32"));
                }
                if !matches!(vb, 1 | 2 | 4) {
                    return Err(String::from("expecting v_blocks to be 1, 2, or 4"));
                }
                if tw * vb > 32 {
                    return Err(String::from("tile_width * v_blocks should be less than or equal to 32 for 16 bit elements"));
                }
            }
            32 => {
                if !(1..=16).contains(&tw) {
                    return Err(String::from("expecting tile_width to be between 1 and 16"));
                }
                if !matches!(vb, 1 | 2) {
                    return Err(String::from("expecting v_blocks to be 1 or 2"));
                }
                if tw * vb > 16 {
                    return Err(String::from("tile_width * v_blocks should be less than or equal to 16 for 32 bit elements"));
                }
            }
            64 => {
                if !(1..=8).contains(&tw) {
                    return Err(String::from("expecting tile_width to be between 1 and 8"));
                }
                if vb != 1 {
                    return Err(String::from("expecting v_blocks to be 1"));
                }
            }
            _ => return Err(String::from("expecting elem_size_in_bits to be 8, 16, 32, or 64")),
        }
        return Ok(());
    }
    if transpose {
        if vb != 1 {
            return Err(String::from("expecting v_blocks to be 1"));
        }
        match elem {
            32 => {
                if !(1..=32).contains(&th) {
                    return Err(String::from("expecting tile_height to be between 1 and 32"));
                }
                if !(1..=8).contains(&tw) {
                    return Err(String::from("expecting tile_width to be between 1 and 8"));
                }
            }
            64 => {
                if th != 8 {
                    return Err(String::from("expecting tile_height to be 8 for 64 bit elements"));
                }
                if !matches!(tw, 1 | 2 | 4) {
                    return Err(String::from("expecting tile_width to be 1, 2, or 4"));
                }
            }
            _ => return Err(String::from("transpose is only supported for 32 and 64 bit elements")),
        }
        return Ok(());
    }
    if !matches!(vb, 1 | 2 | 4) {
        return Err(String::from("expecting v_blocks to be 1, 2, or 4"));
    }
    match elem {
        8 => {
            if !(4..=32).contains(&th) {
                return Err(String::from("expecting tile_height to be between 4 and 32"));
            }
            if !(4..=16).contains(&tw) {
                return Err(String::from("expecting tile_width to be between 4 and 16"));
            }
        }
        16 => {
            if !(2..=32).contains(&th) {
                return Err(String::from("expecting tile_height to be between 2 and 32"));
            }
            if !(2..=16).contains(&tw) {
                return Err(String::from("expecting tile_width to be between 2 and 16"));
            }
            if tw * vb > 32 {
                return Err(String::from("tile_width * v_blocks should be less than or equal to 32 for 16 bit elements"));
            }
        }
        _ => return Err(String::from("pack_register is only supported for 8 and 16 bit elements")),
    }
    Ok(())
}

/// `xevm.blockload2d`：`BlockLoad2dOp::verify`
pub struct BlockLoad2d;

impl ContextConstraint<(&ValueId, &ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, Ty)> for BlockLoad2d {
    fn check(
        _: &Context,
        ssa: &SsaCfg<'_>,
        _: OpId,
        (width, pitch, elem, tw, th, vb, transpose, pack, res): (&ValueId, &ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, Ty),
    ) -> Result<(), String> {
        let itn = ssa.interners();
        let (elem, tw, th, vb, transpose, pack) = (elem.as_i64().unwrap_or(0), tw.as_i64().unwrap_or(0), th.as_i64().unwrap_or(0), vb.as_i64().unwrap_or(0), flag(transpose), flag(pack));
        load_restriction(itn, res, elem, th, tw, vb, transpose, pack)?;
        matrix_input(ssa, *width, *pitch, elem, th, Some(vb))?;
        let e = Shaped::elem_of(res, itn);
        if Shaped::bit_width_of(e, itn).is_none() {
            return Err(String::from("expecting result element type to be int of float"));
        }
        if (elem == 32 || pack) && Shaped::bit_width_of(e, itn) != Some(32) {
            return Err(String::from("expecting result element type to be 32 bits"));
        }
        if pack && tw != 16 {
            return Err(String::from("tile_width when pack_register is true should be equal to subgroup size (16 elements)"));
        }
        Ok(())
    }
}

/// `xevm.blockstore2d`：`BlockStore2dOp::verify`（含 `verify2DBlockStoreRestriction`，store 没有 v_blocks，按 1）
pub struct BlockStore2d;

impl ContextConstraint<(&ValueId, &ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)> for BlockStore2d {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (width, pitch, elem, tw, th): (&ValueId, &ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)) -> Result<(), String> {
        let (elem, tw, th) = (elem.as_i64().unwrap_or(0), tw.as_i64().unwrap_or(0), th.as_i64().unwrap_or(0));
        if !(1..=8).contains(&th) {
            return Err(String::from("expecting tile_height to be between 1 and 8"));
        }
        match elem {
            8 if !(4..=64).contains(&tw) => return Err(String::from("expecting tile_width to be between 4 and 64")),
            16 if !(2..=32).contains(&tw) => return Err(String::from("expecting tile_width to be between 2 and 32")),
            32 if !(1..=16).contains(&tw) => return Err(String::from("expecting tile_width to be between 1 and 16")),
            64 if !(1..=8).contains(&tw) => return Err(String::from("expecting tile_width to be between 1 and 8")),
            8 | 16 | 32 | 64 => {}
            _ => return Err(String::from("expecting elem_size_in_bits to be 8, 16, 32, or 64")),
        }
        matrix_input(ssa, *width, *pitch, elem, th, None)?;
        match elem {
            8 if tw != 16 && tw != 32 => Err(String::from("tile_width for 8 bit elements should be equal to 16 or 32")),
            16 if tw != 16 => Err(String::from("tile_width for 16 bit elements should be equal to 16")),
            32 if tw != 16 => Err(String::from("tile_width for 32 bit elements should be equal to 16")),
            _ => Ok(()),
        }
    }
}

/// `xevm.blockprefetch2d`：`BlockPrefetch2dOp::verify`
pub struct BlockPrefetch2d;

impl ContextConstraint<(&ValueId, &ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)> for BlockPrefetch2d {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (width, pitch, elem, tw, th, vb): (&ValueId, &ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)) -> Result<(), String> {
        let (elem, tw, th, vb) = (elem.as_i64().unwrap_or(0), tw.as_i64().unwrap_or(0), th.as_i64().unwrap_or(0), vb.as_i64().unwrap_or(0));
        matrix_input(ssa, *width, *pitch, elem, th, Some(vb))?;
        match elem {
            8 if tw != 16 && tw != 32 => Err(String::from("tile_width for 8 bit elements should be equal to 16 or 32")),
            16 if tw != 16 => Err(String::from("tile_width for 16 bit elements should be equal to 16")),
            32 if tw != 8 && tw != 16 => Err(String::from("tile_width for 32 bit elements should be equal to 8 or 16")),
            _ => Ok(()),
        }
    }
}

/// 上游 `verify1DBlockArg`
fn block_1d(itn: &Interners, ty: Ty) -> Result<(), String> {
    if !is_vector(itn, ty) {
        return Ok(());
    }
    let n = Shaped::dims_of(ty, itn).unwrap_or_default().iter().product::<i64>();
    if Shaped::bit_width_of(ty, itn).unwrap_or(0) / 8 == 1 {
        if matches!(n, 2 | 4 | 8 | 16) { Ok(()) } else { Err(String::from("vector size must be 2, 4, 8 or 16 for 8-bit element type")) }
    } else if matches!(n, 2 | 4 | 8) {
        Ok(())
    } else {
        Err(String::from("vector size must be 2, 4 or 8 for element type > 8 bits"))
    }
}

/// `xevm.blockload`：`BlockLoadOp::verify`
pub struct BlockLoad;

impl Constraint<(Ty,)> for BlockLoad {
    fn check(itn: &Interners, (res,): (Ty,)) -> Result<(), String> {
        block_1d(itn, res)
    }
}

/// `xevm.blockstore`：`BlockStoreOp::verify`
pub struct BlockStore;

impl Constraint<(Ty,)> for BlockStore {
    fn check(itn: &Interners, (val,): (Ty,)) -> Result<(), String> {
        block_1d(itn, val)
    }
}

/// `xevm.mma` / `xevm.mma_mx`：`MMAOp::verify` / `MMAMxOp::verify`
pub struct Mma;

impl Constraint<(Option<Ty>, Ty)> for Mma {
    fn check(_: &Interners, (c, d): (Option<Ty>, Ty)) -> Result<(), String> {
        match c {
            Some(c) if c != d => Err(String::from("type of C operand must match result type")),
            _ => Ok(()),
        }
    }
}

/// `xevm.truncf` / `xevm.extf`：`TruncfOp::verify` / `ExtfOp::verify`（`narrow` 为 truncf）
fn convert(itn: &Interners, src: Ty, dst: Ty, narrow: bool) -> Result<(), String> {
    if is_vector(itn, src) != is_vector(itn, dst) {
        return Err(String::from("both src and dst should be vector types or both should be scalar types"));
    }
    let (s, d) = (Shaped::bit_width_of(src, itn).unwrap_or(0), Shaped::bit_width_of(dst, itn).unwrap_or(0));
    if narrow && s <= d {
        return Err(String::from("dst element bitwidth should be less than src element bitwidth"));
    }
    if !narrow && s >= d {
        return Err(String::from("dst element bitwidth should be greater than src element bitwidth"));
    }
    Ok(())
}

/// `xevm.truncf`
pub struct Truncf;

impl Constraint<(Ty, Ty)> for Truncf {
    fn check(itn: &Interners, (src, dst): (Ty, Ty)) -> Result<(), String> {
        convert(itn, src, dst, true)
    }
}

/// `xevm.extf`
pub struct Extf;

impl Constraint<(Ty, Ty)> for Extf {
    fn check(itn: &Interners, (src, dst): (Ty, Ty)) -> Result<(), String> {
        convert(itn, src, dst, false)
    }
}

/// `xevm.memfence`：`scope` 是 `XeVM_MemScopeAttr`，`addrspace` 是 `XeVM_AddrSpaceAttr`
pub struct Memfence;

impl Constraint<(&Attribute<'static>, &Option<Attribute<'static>>)> for Memfence {
    fn check(_: &Interners, (scope, addrspace): (&Attribute<'static>, &Option<Attribute<'static>>)) -> Result<(), String> {
        let case = |a: &Attribute<'_>| a.to_string().rsplit('<').next().unwrap_or("").trim_end_matches('>').trim().to_string();
        if !matches!(case(scope).as_str(), "lane" | "subgroup" | "workgroup" | "cluster" | "device" | "system") {
            return Err(String::from("attribute 'scope' failed to satisfy constraint: Describe memory scopes"));
        }
        if let Some(a) = addrspace
            && !matches!(case(a).as_str(), "private" | "global" | "constant" | "shared" | "generic")
        {
            return Err(String::from("attribute 'addrspace' failed to satisfy constraint: Describe address spaces"));
        }
        Ok(())
    }
}

/// ODS 匿名约束（`BlockLoadOp` 的结果 / `BlockStoreOp` 的值）：标量或一维定长向量，元素 i8 / i16 / i32 / i64
#[allow(non_camel_case_types)]
pub struct XeVM_1DBlockOperand;

impl crate::TypeConstraint for XeVM_1DBlockOperand {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        let ok = |t: Ty| signless(itn, t, &[8, 16, 32, 64]);
        ok(ty) || (vec1(itn, ty) && ok(Shaped::elem_of(ty, itn)))
    }
    fn summary() -> String {
        String::from("8-bit signless integer or 16-bit signless integer or 32-bit signless integer or 64-bit signless integer or fixed-length vector of 8-bit signless integer or 16-bit signless integer or 32-bit signless integer or 64-bit signless integer values of ranks 1")
    }
}

/// ODS 匿名约束（mma 的 a / b / c / d、blockstore2d 的值）：一维定长向量，元素 i8 / i16 / i32 / f32 / tf32 / f16 / bf16
#[allow(non_camel_case_types)]
pub struct XeVM_MatrixElemVector;

impl crate::TypeConstraint for XeVM_MatrixElemVector {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        let e = Shaped::elem_of(ty, itn);
        vec1(itn, ty) && (any_int(itn, e, &[8, 16, 32]) || float(itn, e, &[FloatKind::F32, FloatKind::TF32, FloatKind::F16, FloatKind::BF16]))
    }
    fn summary() -> String {
        String::from("fixed-length vector of 8-bit integer or 16-bit integer or 32-bit integer or 32-bit float or tf32 type or 16-bit float or bfloat16 type values of ranks 1")
    }
}

/// ODS 匿名约束（truncf 的结果 / extf 的源）：i8 / i4 或其一维定长向量
#[allow(non_camel_case_types)]
pub struct XeVM_NarrowInt;

impl crate::TypeConstraint for XeVM_NarrowInt {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        let ok = |t: Ty| signless(itn, t, &[8, 4]);
        ok(ty) || (vec1(itn, ty) && ok(Shaped::elem_of(ty, itn)))
    }
    fn summary() -> String {
        String::from("fixed-length vector of 8-bit signless integer or 4-bit signless integer values of ranks 1 or 8-bit signless integer or 4-bit signless integer")
    }
}

/// ODS 匿名约束（truncf 的源 / extf 的结果）：f16 / bf16 或其一维定长向量
#[allow(non_camel_case_types)]
pub struct XeVM_HalfFloat;

impl crate::TypeConstraint for XeVM_HalfFloat {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        let ok = |t: Ty| float(itn, t, &[FloatKind::F16, FloatKind::BF16]);
        ok(ty) || (vec1(itn, ty) && ok(Shaped::elem_of(ty, itn)))
    }
    fn summary() -> String {
        String::from("fixed-length vector of 16-bit float or bfloat16 type values of ranks 1 or 16-bit float or bfloat16 type")
    }
}

/// ODS 匿名约束（mma_mx 的 scale）：i8 或其一维定长向量
#[allow(non_camel_case_types)]
pub struct XeVM_ScaleOperand;

impl crate::TypeConstraint for XeVM_ScaleOperand {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        let ok = |t: Ty| signless(itn, t, &[8]);
        ok(ty) || (vec1(itn, ty) && ok(Shaped::elem_of(ty, itn)))
    }
    fn summary() -> String {
        String::from("fixed-length vector of 8-bit signless integer values of ranks 1 or 8-bit signless integer")
    }
}
