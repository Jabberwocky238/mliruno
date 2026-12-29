//! xevm 方言要看上下文的约束，写在 op 的 `verify(..)` 里（SPEC 6.4）；上游 `XeVMDialect.cpp`。报错同上游。

use alloc::format;
use alloc::string::String;

use mlircontext::{Attr, Context, Interners, OpId, StaticSingleAssignment, Ty, TypeData, ValueId};

use crate::ContextConstraint;
use crate::shaped::Shaped;

/// 上游 `subgroupSize`
const SUBGROUP_SIZE: i64 = 16;

fn flag(itn: &Interners, a: Attr) -> bool {
    itn.attr_data(a).as_bool().unwrap_or(false)
}

/// 整数属性的值，不是整数为 0
fn int(itn: &Interners, a: Attr) -> i64 {
    itn.attr_data(a).as_i64().unwrap_or(0)
}

/// 常量整数操作数（`arith.constant` / `llvm.mlir.constant`）的值
fn const_int(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<i64> {
    let op = ssa.value(v).defining_op()?;
    let o = ssa.op(op);
    if !matches!(o.name(), "arith.constant" | "llvm.mlir.constant") {
        return None;
    }
    let itn = ssa.cfg().interners();
    itn.attr_data(o.data().prop_or_attr(itn, "value")?).as_i64()
}

/// 上游 `verifyMatrixInput`
fn matrix_input(ssa: &StaticSingleAssignment<'_>, width: ValueId, pitch: ValueId, elem: i64, tile_height: i64, v_blocks: Option<i64>) -> Result<(), String> {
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

impl ContextConstraint<(&ValueId, &ValueId, &Attr, &Attr, &Attr, &Attr, &Attr, &Attr, Ty)> for BlockLoad2d {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (width, pitch, &elem, &tw, &th, &vb, &transpose, &pack, res): (&ValueId, &ValueId, &Attr, &Attr, &Attr, &Attr, &Attr, &Attr, Ty)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        let (elem, tw, th, vb, transpose, pack) = (int(itn, elem), int(itn, tw), int(itn, th), int(itn, vb), flag(itn, transpose), flag(itn, pack));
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

impl ContextConstraint<(&ValueId, &ValueId, &Attr, &Attr, &Attr)> for BlockStore2d {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (width, pitch, &elem, &tw, &th): (&ValueId, &ValueId, &Attr, &Attr, &Attr)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        let (elem, tw, th) = (int(itn, elem), int(itn, tw), int(itn, th));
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

impl ContextConstraint<(&ValueId, &ValueId, &Attr, &Attr, &Attr, &Attr)> for BlockPrefetch2d {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (width, pitch, &elem, &tw, &th, &vb): (&ValueId, &ValueId, &Attr, &Attr, &Attr, &Attr)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        let (elem, tw, th, vb) = (int(itn, elem), int(itn, tw), int(itn, th), int(itn, vb));
        matrix_input(ssa, *width, *pitch, elem, th, Some(vb))?;
        match elem {
            8 if tw != 16 && tw != 32 => Err(String::from("tile_width for 8 bit elements should be equal to 16 or 32")),
            16 if tw != 16 => Err(String::from("tile_width for 16 bit elements should be equal to 16")),
            32 if tw != 8 && tw != 16 => Err(String::from("tile_width for 32 bit elements should be equal to 8 or 16")),
            _ => Ok(()),
        }
    }
}
