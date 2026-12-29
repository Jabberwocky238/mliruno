//! arm SME 部分的约束（上游 `ArmSME.td` / `ArmSMEOps.td`）：类型约束 `SMETile` / `SVEVector` / `SVEPredicate`，以及各 op 的
//! `TypesMatchWith` / `PredOpTrait`（报错 "failed to verify that <说明>"，同上游）。

#![allow(non_camel_case_types)]

use alloc::format;
use alloc::boxed::Box;
use alloc::string::String;

use mlircontext::{Dim, Interners, ShapedKind, Ty, TypeData};

use crate::shaped::Shaped;
use crate::{Constraint, TypeConstraint};

/// 一维或二维、各维都可伸缩的 vector：（各维基数，元素类型）
fn scalable(itn: &Interners, ty: Ty) -> Option<(alloc::vec::Vec<i64>, Ty)> {
    let s = Shaped::vector(ty, itn)?;
    let dims = s.shape?.iter().map(|d| if let Dim::Scalable(n) = d { Some(*n) } else { None }).collect::<Option<_>>()?;
    Some((dims, s.elem))
}

/// 各维都可伸缩的 vector
fn scalable_vector(itn: &Interners, dims: &[i64], elem: Ty) -> Ty {
    itn.ty(TypeData::Shaped { kind: ShapedKind::Vector, shape: Some(dims.iter().map(|&n| Dim::Scalable(n)).collect()), elem, extras: Box::default() })
}

/// 元素类型的位宽（整数、浮点）
fn bits(itn: &Interners, t: Ty) -> Option<u32> {
    Shaped::bit_width_of(t, itn)
}

/// SVE / SME 允许的元素类型：i8 / i16 / i32 / i64 / i128 / f16 / bf16 / f32 / f64
fn sve_elem(itn: &Interners, t: Ty) -> bool {
    matches!(itn.ty_data(t), TypeData::Integer { width: 8 | 16 | 32 | 64 | 128, signedness: mlircontext::Signedness::Signless }) || matches!(itn.ty_data(t), TypeData::Float(k) if matches!(k, mlircontext::FloatKind::F16 | mlircontext::FloatKind::BF16 | mlircontext::FloatKind::F32 | mlircontext::FloatKind::F64))
}

/// `SMETile`：`vector<[N]x[N]xT>`，N × 位宽 = 128（i8 16、i16 / f16 / bf16 8、i32 / f32 4、i64 / f64 2、i128 1）
pub struct SMETile;

impl TypeConstraint for SMETile {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        scalable(itn, ty).is_some_and(|(d, e)| d.len() == 2 && d[0] == d[1] && sve_elem(itn, e) && bits(itn, e).is_some_and(|b| i64::from(b) * d[0] == 128))
    }

    fn summary() -> String {
        String::from("a vector type that fits into a SME tile")
    }
}

/// `SVEVector`：一维可伸缩 vector，基数是 16 / 8 / 4 / 2 / 1 之一，元素是 SVE 的元素类型
pub struct SVEVector;

impl TypeConstraint for SVEVector {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        scalable(itn, ty).is_some_and(|(d, e)| d.len() == 1 && matches!(d[0], 16 | 8 | 4 | 2 | 1) && sve_elem(itn, e))
    }

    fn summary() -> String {
        String::from("a vector type that matches the size of a SVE vector")
    }
}

/// `SVEPredicate`（ArmSME.td 的那个）：一维可伸缩的 i1 vector，基数是 16 / 8 / 4 / 2 / 1 之一
pub struct SVEPredicate;

impl TypeConstraint for SVEPredicate {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        scalable(itn, ty).is_some_and(|(d, e)| d.len() == 1 && matches!(d[0], 16 | 8 | 4 | 2 | 1) && e == Ty::I1)
    }

    fn summary() -> String {
        String::from("a vector type that matches the size of a SVE predicate")
    }
}

/// 宽化外积的输入：一维可伸缩、基数 `n`、元素满足 `elem` 的 vector（上游 `ScalableVectorOfRankAndLengthAndType<[1], [n], [..]>`，
/// summary 照上游的拼法：" of ranks 1" 紧接 "scalable vector of .. values"，再接 " of length n"）
fn sve_in(itn: &Interners, ty: Ty, n: i64, elem: impl Fn(Ty) -> bool) -> bool {
    scalable(itn, ty).is_some_and(|(d, e)| d == [n] && elem(e))
}

/// `ScalableVectorOfRankAndLengthAndType<[1], [8], [F16, BF16]>`
pub struct SveF16BF16x8;

impl TypeConstraint for SveF16BF16x8 {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        sve_in(itn, ty, 8, |e| matches!(itn.ty_data(e), TypeData::Float(mlircontext::FloatKind::F16 | mlircontext::FloatKind::BF16)))
    }

    fn summary() -> String {
        String::from(" of ranks 1scalable vector of 16-bit float or bfloat16 type values of length 8")
    }
}

/// `ScalableVectorOfRankAndLengthAndType<[1], [8], [I16]>`
pub struct SveI16x8;

impl TypeConstraint for SveI16x8 {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        sve_in(itn, ty, 8, |e| e == Ty::I16)
    }

    fn summary() -> String {
        String::from(" of ranks 1scalable vector of 16-bit signless integer values of length 8")
    }
}

/// `ScalableVectorOfRankAndLengthAndType<[1], [16], [I8]>`
pub struct SveI8x16;

impl TypeConstraint for SveI8x16 {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        sve_in(itn, ty, 16, |e| e == Ty::I8)
    }

    fn summary() -> String {
        String::from(" of ranks 1scalable vector of 8-bit signless integer values of length 16")
    }
}

/// `SMETileType<elem, [n, n], "vector<[n]x[n]xT>">`：summary 是描述接 " of <元素> values"
fn tile_of(itn: &Interners, ty: Ty, n: i64, elem: Ty) -> bool {
    scalable(itn, ty).is_some_and(|(d, e)| d == [n, n] && e == elem)
}

/// `nxnxv4f32`
pub struct Tile4xF32;

impl TypeConstraint for Tile4xF32 {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        tile_of(itn, ty, 4, Ty::F32)
    }

    fn summary() -> String {
        String::from("vector<[4]x[4]xf32> of 32-bit float values")
    }
}

/// `nxnxv4i32`
pub struct Tile4xI32;

impl TypeConstraint for Tile4xI32 {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        tile_of(itn, ty, 4, Ty::I32)
    }

    fn summary() -> String {
        String::from("vector<[4]x[4]xi32> of 32-bit signless integer values")
    }
}

/// `nxnxv2i64`
pub struct Tile2xI64;

impl TypeConstraint for Tile2xI64 {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        tile_of(itn, ty, 2, Ty::I64)
    }

    fn summary() -> String {
        String::from("vector<[2]x[2]xi64> of 64-bit signless integer values")
    }
}

fn fail(what: &str) -> Result<(), String> {
    Err(format!("failed to verify that {what}"))
}

/// `vec` 的类型换成 i1 元素
fn with_i1(itn: &Interners, ty: Ty) -> Option<Ty> {
    let s = Shaped::of(ty, itn)?;
    Some(itn.ty(TypeData::Shaped { kind: s.kind, shape: s.shape.map(Box::from), elem: Ty::I1, extras: Box::default() }))
}

/// `HasMatchingMaskTypeConstraint<vector, mask>`：有掩码时，它是 `vector` 的形状换成 i1 元素
fn mask_matches(itn: &Interners, vector: Ty, mask: Option<Ty>, names: (&str, &str)) -> Result<(), String> {
    let Some(m) = mask else { return Ok(()) };
    if with_i1(itn, vector) == Some(m) {
        return Ok(());
    }
    fail(&format!("{} has i1 element type and same shape as {}", names.1, names.0))
}

/// `outerproduct` 与宽化外积：`lhsMask` / `rhsMask` 同形状、同时有无（两条 `HasMatchingMaskTypeConstraint` 与一条 `PredOpTrait`）
pub struct OuterProductMasks;

impl Constraint<(Ty, Ty, Option<Ty>, Option<Ty>)> for OuterProductMasks {
    fn check(itn: &Interners, (lhs, rhs, lm, rm): (Ty, Ty, Option<Ty>, Option<Ty>)) -> Result<(), String> {
        mask_matches(itn, lhs, lm, ("lhs", "lhsMask"))?;
        mask_matches(itn, rhs, rm, ("rhs", "rhsMask"))?;
        if lm.is_some() != rm.is_some() {
            return fail("both `lhsMask` and `rhsMask` should be provided or neither");
        }
        Ok(())
    }
}

/// `OuterProductResultTileTypeConstraint`：结果与累加器是 `vector<[n]x[n]xT>`（`lhs` 的基数 n、元素 T）。说明文字照上游（字段名与 "type" 之间没有空格）
pub struct OuterProductTile;

impl Constraint<(Ty, Option<Ty>, Ty)> for OuterProductTile {
    fn check(itn: &Interners, (lhs, acc, result): (Ty, Option<Ty>, Ty)) -> Result<(), String> {
        let Some((d, e)) = scalable(itn, lhs) else { return Ok(()) };
        let Some(&n) = d.first() else { return Ok(()) };
        let want = scalable_vector(itn, &[n, n], e);
        if result != want {
            return fail("resulttype is derived from `lhs` and `rhs`");
        }
        if acc.is_some_and(|a| a != want) {
            return fail("acctype is derived from `lhs` and `rhs`");
        }
        Ok(())
    }
}

/// 宽化外积：累加器类型同结果；结果元素位宽 = 输入元素位宽 × `n`
fn widening(itn: &Interners, lhs: Ty, acc: Option<Ty>, result: Ty, n: u32) -> Result<(), String> {
    if acc.is_some_and(|a| a != result) {
        return fail("`result` and `acc` have the same type");
    }
    let (Some(tb), Some(ib)) = (bits(itn, Shaped::elem_of(result, itn)), bits(itn, Shaped::elem_of(lhs, itn))) else { return Ok(()) };
    if tb != ib * n {
        return fail(&format!("tile element size equals input element size * {n}"));
    }
    Ok(())
}

/// 2way 宽化外积（`OuterProduct2Way`）
pub struct Widening2Way;

impl Constraint<(Ty, Option<Ty>, Ty)> for Widening2Way {
    fn check(itn: &Interners, (lhs, acc, result): (Ty, Option<Ty>, Ty)) -> Result<(), String> {
        widening(itn, lhs, acc, result, 2)
    }
}

/// 4way 宽化外积（`OuterProduct4Way`）
pub struct Widening4Way;

impl Constraint<(Ty, Option<Ty>, Ty)> for Widening4Way {
    fn check(itn: &Interners, (lhs, acc, result): (Ty, Option<Ty>, Ty)) -> Result<(), String> {
        widening(itn, lhs, acc, result, 4)
    }
}

/// `tile_load`：填充值类型是结果的元素类型、掩码同形状、填充值与掩码同时有无
pub struct TileLoad;

impl Constraint<(Option<Ty>, Option<Ty>, Ty)> for TileLoad {
    fn check(itn: &Interners, (padding, mask, result): (Option<Ty>, Option<Ty>, Ty)) -> Result<(), String> {
        if padding.is_some_and(|p| p != Shaped::elem_of(result, itn)) {
            return fail("padding type matches element type of result");
        }
        mask_matches(itn, result, mask, ("result", "mask"))?;
        if padding.is_some() != mask.is_some() {
            return fail("both `padding` and `mask` should be provided or neither");
        }
        Ok(())
    }
}

/// `tile_store`：掩码同要存的 tile 的形状
pub struct TileStore;

impl Constraint<(Ty, Option<Ty>)> for TileStore {
    fn check(itn: &Interners, (value, mask): (Ty, Option<Ty>)) -> Result<(), String> {
        mask_matches(itn, value, mask, ("valueToStore", "mask"))
    }
}

/// tile 去掉第 0 维（一个切片），元素换成 `elem`（`None` 为原元素）
fn slice_of(itn: &Interners, tile: Ty, elem: Option<Ty>) -> Option<Ty> {
    let (d, e) = scalable(itn, tile)?;
    Some(scalable_vector(itn, d.get(1..)?, elem.unwrap_or(e)))
}

/// `TileSliceMaskConstraint<tile, "mask">`：掩码是 tile 的一个切片换成 i1 元素；`name` 是说明里 tile 的名字
fn tile_slice_mask(itn: &Interners, tile: Ty, mask: Ty, name: &str) -> Result<(), String> {
    if slice_of(itn, tile, Some(Ty::I1)) == Some(mask) {
        return Ok(());
    }
    fail(&format!("`mask` has i1 element type and the shape is a slice of `{name}`"))
}

/// `load_tile_slice` 的 `TileSliceMaskConstraint<"result", "mask">`（结果与 tile 同类型）
pub struct LoadSliceMask;

impl Constraint<(Ty, Ty)> for LoadSliceMask {
    fn check(itn: &Interners, (tile, mask): (Ty, Ty)) -> Result<(), String> {
        tile_slice_mask(itn, tile, mask, "result")
    }
}

/// `store_tile_slice` 的 `TileSliceMaskConstraint<"tile", "mask">`
pub struct StoreSliceMask;

impl Constraint<(Ty, Ty)> for StoreSliceMask {
    fn check(itn: &Interners, (tile, mask): (Ty, Ty)) -> Result<(), String> {
        tile_slice_mask(itn, tile, mask, "tile")
    }
}

/// `insert_tile_slice`：`vector` 的类型是 tile 的一个切片
pub struct InsertSlice;

impl Constraint<(Ty, Ty)> for InsertSlice {
    fn check(itn: &Interners, (tile, vector): (Ty, Ty)) -> Result<(), String> {
        if slice_of(itn, tile, None) == Some(vector) {
            return Ok(());
        }
        fail("type of 'vector' matches type of 'tile' slice")
    }
}

/// `extract_tile_slice`：结果类型是 tile 的一个切片
pub struct ExtractSlice;

impl Constraint<(Ty, Ty)> for ExtractSlice {
    fn check(itn: &Interners, (tile, result): (Ty, Ty)) -> Result<(), String> {
        if slice_of(itn, tile, None) == Some(result) {
            return Ok(());
        }
        fail("type of 'result' matches type of 'tile' slice")
    }
}
