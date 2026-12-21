//! 二维块读写：`xevm.blockload2d` / `blockstore2d` / `blockprefetch2d` → `intel_sub_group_2d_block_{read,write,prefetch}`
//! （上游 `LoadStorePrefetchToOCLPattern`）。
//!
//! 坐标 (x, y) 装进 `vector<2xi32>`；读写经栈上缓冲（`llvm.alloca`）：读完再 `llvm.load` 出结果，写前先 `llvm.store` 进去。
//! 8 位元素、宽 32 的块按 16 位元素、个数减半处理。名字为
//! `_Z<长度>intel_sub_group_2d_block_<种类>_<位宽>b_<高>r<宽>x<块数>cPU3AS1viiiDv2_i[P<元素>]`。

use crate::consts::IrBuild;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attribute, IntoStatic, OpId, Type, ValueId};
use mlirformat::At;
use mlirformat::dialects::{llvm, xevm};

use crate::passes::conversions::Build;
use super::cache::Annotator;
use super::{FuncAttrs, device_call, ext, type_mangling};

fn int(a: &Attribute<'_>) -> i64 {
    a.as_i64().unwrap_or(0)
}

fn flag(a: &Attribute<'_>) -> bool {
    a.as_bool() == Some(true)
}

/// 三种 op 共同的部分
struct Block2d {
    ptr: ValueId,
    base: [ValueId; 3],
    x: ValueId,
    y: ValueId,
    elem_bits: i64,
    width: i64,
    height: i64,
    v_blocks: i64,
    cc: Option<Attribute<'static>>,
}

enum Kind {
    /// 结果向量类型、`pack_register`、`transpose`
    Load(Type<'static>, bool, bool),
    /// 写入的值
    Store(ValueId),
    Prefetch,
}

fn i32t() -> Type<'static> {
    Type::int(32)
}

/// 换掉了就返回 `true`
pub(super) fn lower(b: &mut Build<'_, '_>, o: OpId, ann: &mut Annotator) -> bool {
    let (blk, kind) = if let Some(r) = b.ssa.op(o).get::<xevm::BlockLoad2dOp>() {
        let blk = Block2d { ptr: r.ptr, base: [r.base_width, r.base_height, r.base_pitch], x: r.x, y: r.y, elem_bits: int(&r.elem_size_in_bits), width: int(&r.tile_width), height: int(&r.tile_height), v_blocks: int(&r.v_blocks), cc: r.cache_control.clone() };
        (blk, Kind::Load(b.ssa.interners().legacy_type(r.res).clone(), flag(&r.pack_register), flag(&r.transpose)))
    } else if let Some(r) = b.ssa.op(o).get::<xevm::BlockStore2dOp>() {
        let blk = Block2d { ptr: r.ptr, base: [r.base_width, r.base_height, r.base_pitch], x: r.x, y: r.y, elem_bits: int(&r.elem_size_in_bits), width: int(&r.tile_width), height: int(&r.tile_height), v_blocks: 1, cc: r.cache_control.clone() };
        (blk, Kind::Store(r.stored_val))
    } else if let Some(r) = b.ssa.op(o).get::<xevm::BlockPrefetch2dOp>() {
        let blk = Block2d { ptr: r.ptr, base: [r.base_width, r.base_height, r.base_pitch], x: r.x, y: r.y, elem_bits: int(&r.elem_size_in_bits), width: int(&r.tile_width), height: int(&r.tile_height), v_blocks: int(&r.v_blocks), cc: r.cache_control.clone() };
        (blk, Kind::Prefetch)
    } else {
        return false;
    };
    let at = At::Before(o);
    let v2 = Type::vector(&[2], &[], i32t());
    let h_res = b.ssa.interners().legacy_ty(&v2);
    let mut coord = b.value(&llvm::UndefOp { res: h_res, ..Default::default() }, at);
    let zero = b.llvm_const_bits(32, (0) as u64, at);
    let one = b.llvm_const_bits(32, (1) as u64, at);
    coord = b.value(&llvm::InsertElementOp { vector: coord, value: blk.x, position: zero, res: b.ssa.interners().legacy_ty(&v2), ..Default::default() }, at);
    coord = b.value(&llvm::InsertElementOp { vector: coord, value: blk.y, position: one, res: b.ssa.interners().legacy_ty(&v2), ..Default::default() }, at);
    let ptr = ann.annotate(b, o, blk.ptr, blk.cc.as_ref(), !matches!(kind, Kind::Store(_)), at);
    let mut args = vec![ptr, blk.base[0], blk.base[1], blk.base[2], coord];
    let mut name = String::from("intel_sub_group_2d_block_");
    let mut elem_id = String::new();
    let mut fa = FuncAttrs { no_unwind: true, will_return: true, ..Default::default() };
    let mut dst = None;
    let params: Vec<(usize, &str)>;
    let vec_ty = match &kind {
        Kind::Load(t, _, _) => Some(t.clone()),
        Kind::Store(v) => Some(b.ty(*v)),
        Kind::Prefetch => None,
    };
    if let Some(vt) = &vec_ty {
        let mut elem = vt.element_type().clone();
        let mut bits = elem.bit_width().unwrap_or(0);
        let mut n: i64 = vt.shape().map_or(1, |s| s.iter().map(|d| if let mlircontext::Dim::Static(k) = d { *k } else { 1 }).product());
        if blk.elem_bits == 8 && blk.width == 32 {
            bits = 16;
            elem = Type::int(16);
            n /= 2;
        }
        let num = b.llvm_const_bits(32, (n) as u64, at);
        let h_res = b.ssa.interners().legacy_ty(&crate::passes::conversions::LlvmTypes::new(0).ptr());
        let buf = b.value(&llvm::AllocaOp { array_size: num, elem_type: Attribute::Type(elem.clone().into_static()), res: h_res, ..Default::default() }, at);
        args.push(buf);
        dst = Some(buf);
        match &kind {
            Kind::Load(_, pack, transpose) => {
                name.push_str("read");
                elem_id = type_mangling(&elem, true);
                if *pack {
                    name.push_str("_transform");
                } else if *transpose {
                    name.push_str("_transpose");
                }
                params = vec![(0, "llvm.nonnull"), (0, "llvm.readonly"), (5, "llvm.nonnull"), (5, "llvm.writeonly")];
            }
            Kind::Store(v) => {
                name.push_str("write");
                elem_id = String::from(match bits {
                    32 => "j",
                    16 => "t",
                    _ => "h",
                });
                b.op(&llvm::StoreOp { value: *v, addr: buf, ..Default::default() }, at);
                params = vec![(0, "llvm.nonnull"), (0, "llvm.writeonly"), (5, "llvm.nonnull"), (5, "llvm.readonly")];
            }
            Kind::Prefetch => unreachable!(),
        }
    } else {
        name.push_str("prefetch");
        params = vec![(0, "llvm.nonnull")];
        fa = FuncAttrs { no_unwind: true, mem: Some(ext("llvm.memory_effects", "<other = none, argMem = read, inaccessibleMem = none, errnoMem = none, targetMem0 = none, targetMem1 = none>")), ..Default::default() };
    }
    let name = format!("{name}_{}b_{}r{}x{}c", blk.elem_bits, blk.height, blk.width, blk.v_blocks);
    let p = if dst.is_some() { "P" } else { "" };
    let name = format!("_Z{}{name}PU3AS1viiiDv2_i{p}{elem_id}", name.len());
    let arg_tys: Vec<Type<'static>> = args.iter().map(|&a| b.ty(a)).collect();
    if device_call(b, o, &name, None, &arg_tys, args, &params, fa, false).is_none() {
        return false;
    }
    match (kind, dst) {
        (Kind::Load(t, _, _), Some(buf)) => {
            let h_res = b.ssa.interners().legacy_ty(&t);
            let v = b.value(&llvm::LoadOp { addr: buf, res: h_res, ..Default::default() }, at);
            b.ssa.op_mut(o).replace(&[v]);
        }
        _ => b.ssa.op_mut(o).erase(),
    }
    true
}
