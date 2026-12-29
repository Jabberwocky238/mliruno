//! `gpu.dynamic_shared_memory` → 模块里的 `llvm.mlir.global internal @__dynamic_shmem__N() {addr_space = ..} :
//! !llvm.array<0 x 元素>`（同地址空间、同对齐的已有全局直接复用），用处 `addressof` + `getelementptr [0]` 后包成
//! 形状为 0 的 memref 描述符（上游 `GPUDynamicSharedMemoryOpLowering`；rocdl 不指定对齐，nvvm 按 128 位对齐）。

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, TypeData, OpId, Sym, Ty};
use mlirformat::dialects::{builtin, gpu, llvm};
use mlirformat::dialects::llvm::LlvmType;
use mlircontext::{At, StaticSingleAssignment};
use mlirformat::Cursor;

use crate::passes::conversions::{Build, FuncToLlvm, LlvmTypes};
use super::Vendor;
use crate::PassCx;

/// nvvm 共享内存的对齐（位）
const NVVM_SHARED_ALIGN_BITS: i64 = 128;

pub(super) fn lower(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, m: OpId, t: &LlvmTypes, v: Vendor) {
    let ops: Vec<OpId> = ssa.op(m).preorder().filter(|&o| ssa.op(o).is::<gpu::DynamicSharedMemoryOp>()).collect();
    if ops.is_empty() {
        return;
    }
    let Some(&r) = ssa.op(m).regions().first() else { return };
    let Some(&top) = ssa.region(r).blocks().first() else { return };
    // 已有的零长数组全局：（名字，地址空间，类型，对齐）
    let mut globals: Vec<(String, u32, Ty, i64)> = Vec::new();
    let mut names: Vec<String> = ssa
        .block(top)
        .ops()
        .filter_map(|o| ssa.op(o).get::<llvm::GlobalOp>())
        .map(|g| {
            let space = g.addr_space.as_ref().and_then(|a| a.as_i64()).map_or(0, |v| v as u32);
            if g.global_type.llvm_array_len() == Some(0) {
                let align = g.alignment.as_ref().and_then(|a| a.as_i64()).map_or(0, |v| v as i64);
                globals.push((g.sym_name.clone(), space, g.global_type.clone(), align));
            }
            g.sym_name.clone()
        })
        .collect();
    let desc = FuncToLlvm::new(*t);
    let mut b = Build::new(ssa, cx.dialects());
    for o in ops {
        let ty = b.ty(b.ssa.op(o).result(0));
        let Some(space) = t.memref_space(&ty) else { continue };
        let elem = t.convert(ty.element_type());
        let arr = Cursor::fixed_type(&format!("!llvm.array<0 x {elem}>"));
        // 对齐：rocdl 不指定；nvvm 为 128 位（同上游 `kSharedMemoryAlignmentBit`）按元素位宽折成个数
        let align = match v {
            Vendor::Rocdl(_) => 0,
            Vendor::Nvvm => NVVM_SHARED_ALIGN_BITS / i64::from(elem.bit_width().unwrap_or(8).max(1)),
        };
        let name = match globals.iter().find(|(_, s, a, al)| *s == space && *a == arr && *al == align) {
            Some((n, _, _, _)) => n.clone(),
            None => {
                let mut i = 0;
                let n = loop {
                    let n = format!("__dynamic_shmem__{i}");
                    if !names.contains(&n) {
                        break n;
                    }
                    i += 1;
                };
                let linkage = AttrData::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::from("llvm.linkage"), body: Some(Str::from("<internal>")), params: Vec::new() }), ty: None };
                b.op(
                    &llvm::GlobalOp {
                        global_type: arr.clone(),
                        sym_name: n.clone(),
                        linkage,
                        addr_space: Some(Attribute::of_int(i64::from(space).into(), Ty::I32)),
                        alignment: (align != 0).then(|| Attribute::of_int(align.into(), Ty::I64)),
                        ..Default::default()
                    },
                    At::Start(top),
                );
                names.push(n.clone());
                globals.push((n.clone(), space, arr.clone(), align));
                n
            }
        };
        let at = At::Before(o);
        let pty = t.ptr_in(space);
        let h_res = b.ssa.cfg().interners().legacy_ty(&pty);
        let addr = b.value(&llvm::AddressOfOp { global_name: AttrData::SymbolRef(vec![Str::from(name)]), res: h_res, ..Default::default() }, at);
        let zero = Attribute::dense_array(32, &[0]);
        let h_res = b.ssa.cfg().interners().legacy_ty(&pty);
        let p = b.value(&llvm::GEPOp { base: addr, raw_constant_indices: zero, elem_type: AttrData::Type(elem), res: h_res, ..Default::default() }, at);
        let ty0 = Cursor::fixed_type(&ty.to_string().replacen("?x", "0x", 1));
        let d = desc.from_static_shape(&mut b, &ty0, p, at);
        let h_outputs = alloc::vec![b.ssa.cfg().interners().legacy_ty(&ty)];
        let cast = b.op(&builtin::UnrealizedConversionCast { inputs: vec![d], outputs: h_outputs, ..Default::default() }, at);
        let v = b.ssa.op(cast).result(0);
        b.ssa.op_mut(o).replace(&[v]);
    }
}
