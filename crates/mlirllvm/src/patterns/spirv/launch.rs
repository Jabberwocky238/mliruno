//! ConvertLaunchFuncToLLVMCalls.cpp: `gpu.launch_func` of a kernel a `spirv.module` holds, as
//! copies of its memref operands into globals the kernel's own globals become, a call of the
//! kernel, and copies back

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::any::TypeId;

use mlirformat::llvm_types::LlvmType;
use mlirformat::spirv_types::SpirvType;
use mlirformat::{builtin, gpu, llvm, spirv, Attribute, ShapedKind, Type};

use crate::prelude::*;
use crate::{Body, ConversionRewriter, LlvmOptions, MemrefToLlvm, OpId, ValueId};

/// The prefix of the `spirv.module`s GPU-to-SPIR-V makes of `gpu.module`s
const SPIRV_MODULE: &str = "__spv__";

/// The text of a string attribute
fn string(a: &Attribute<'_>) -> Option<String> {
    match a {
        Attribute::Str { lit, .. } => Some(String::from(&**lit)),
        _ => None,
    }
}

fn int(a: &Option<Attribute<'_>>) -> Option<i64> {
    a.as_ref().and_then(|a| a.int().ok()).and_then(|v| i64::try_from(v).ok())
}

/// The ops of a `spirv.module`'s body
fn module_ops(b: &Body<'_>, m: OpId) -> Vec<OpId> {
    let Some(&r) = b[m].regions().first() else { return Vec::new() };
    b[r].blocks.first().map(|blk| b.block_ops(*blk)).unwrap_or_default()
}

/// `getKernelGlobalVariables`: the globals with a descriptor set and a binding, by binding; `None`
/// unless the module has one entry point
fn kernel_globals(b: &Body<'_>, m: OpId) -> Option<Vec<(i64, OpId)>> {
    let ops = module_ops(b, m);
    if ops.iter().filter(|o| b[**o].is::<spirv::EntryPointOp>()).count() != 1 {
        return None;
    }
    let mut out: Vec<(i64, OpId)> = Vec::new();
    for o in ops {
        let Some(g) = b[o].typed::<spirv::GlobalVariableOp>() else { continue };
        let (Some(_), Some(binding)) = (int(&g.descriptor_set), int(&g.binding)) else { continue };
        out.retain(|(k, _)| *k != binding);
        out.push((binding, o));
    }
    Some(out)
}

/// `encodeKernelName`: the entry point function of `m` named `{module}_{function}`
pub fn encode_kernel_name(b: &mut Body<'_>, m: OpId) -> bool {
    let module_name = b[m].typed::<spirv::ModuleOp>().and_then(|s| s.sym_name.as_ref().and_then(string)).unwrap_or_else(|| String::from(SPIRV_MODULE));
    let entries: Vec<OpId> = module_ops(b, m).into_iter().filter(|o| b[*o].is::<spirv::EntryPointOp>()).collect();
    let [entry] = entries[..] else { return false };
    let Some(Attribute::SymbolRef(parts)) = b[entry].typed::<spirv::EntryPointOp>().map(|e| e.fn_.clone()) else { return false };
    let Some(func) = parts.first().map(|p| String::from(&**p)) else { return false };
    b.rename_symbol(m, &func, &format!("{module_name}_{func}"))
}

/// `GPULaunchLowering`
pub struct GpuLaunchLowering {
    pub opts: LlvmOptions,
}

impl crate::ConversionPattern for GpuLaunchLowering {
    fn name(&self) -> &str {
        "GPULaunchLowering"
    }

    fn root(&self) -> Option<TypeId> {
        Some(mlirpass::op_key!(gpu::LaunchFunc))
    }

    fn rewrite(&self, cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some(launch) = cr.rw.body[op].typed::<gpu::LaunchFunc>().cloned() else { return false };
        let Some(module) = parent_module(cr.rw.body, op) else { return false };
        let Attribute::SymbolRef(parts) = &launch.kernel else { return false };
        let [kernel_module, kernel] = &parts[..] else { return false };
        let spv_name = format!("{SPIRV_MODULE}{kernel_module}");
        let Some(spv) = cr.rw.body.find_symbol(module, &spv_name).filter(|s| cr.rw.body[*s].is::<spirv::ModuleOp>()) else { return false };
        let kernel_name = format!("{spv_name}_{kernel}");
        if cr.llvm_func(module, &kernel_name, Vec::new(), LlvmType::void(), false).is_none() {
            return false;
        }
        let Some(globals) = kernel_globals(cr.rw.body, spv) else { return false };
        let Some(tc) = cr.type_converter() else { return false };
        let n = launch.kernel_operands.len();
        let end = operands.len() - launch.async_object.len();
        let mut copies = Vec::new();
        for (i, k) in (end - n..end).enumerate() {
            let Type::Shaped(s) = cr.rw.body[launch.kernel_operands[i]].ty.clone() else { return false };
            if s.kind != ShapedKind::MemRef || s.shape.is_none() {
                return false;
            }
            let [desc] = operands[k][..] else { return false };
            let Some((_, _, size)) = MemrefToLlvm::desc_sizes(cr, self.opts, &s, &[], true) else { return false };
            let src = cr.extract(desc, &[0]);
            let Some(&(_, g)) = globals.iter().find(|(b, _)| *b == i as i64) else { return false };
            let Some(gv) = cr.rw.body[g].typed::<spirv::GlobalVariableOp>().cloned() else { return false };
            let Attribute::Type(ptr_ty) = &gv.type_ else { return false };
            let Ok(SpirvType::Ptr { pointee, .. }) = SpirvType::try_from(ptr_ty) else { return false };
            let (Some(global_ty), Some(addr_ty)) = (tc.convert(&pointee), tc.convert(ptr_ty)) else { return false };
            let (Some(sym), Some(set), Some(binding)) = (string(&gv.sym_name), int(&gv.descriptor_set), int(&gv.binding)) else { return false };
            let name = format!("{spv_name}_{sym}_descriptor_set{set}_binding{binding}");
            if cr.rw.body.find_symbol(module, &name).is_none() {
                let saved = cr.rw.ip;
                let block = cr.rw.body.top_block(module);
                cr.rw.set_start(block);
                let init = cr.rw.new_region();
                let loc = cr.rw.body[op].loc().clone();
                let new = cr.rw.emit(llvm::GlobalOp {
                    global_type: Attribute::Type(global_ty),
                    sym_name: Attribute::str(&name),
                    linkage: Attribute::dialect("llvm.linkage", "<linkonce>"),
                    addr_space: Some(Attribute::i32(0)),
                    initializer: init,
                    ..Default::default()
                });
                cr.rw.body[new].set_loc(loc);
                cr.rw.ip = saved;
            }
            let dst = cr.emit(llvm::AddressOfOp { global_name: Attribute::SymbolRef(alloc::vec![mlirformat::Str::Owned(name)]), res: addr_ty, ..Default::default() });
            memcpy(cr, dst, src, size);
            copies.push((dst, src, size));
        }
        cr.replace_by(op, crate::call_op(&kernel_name, Vec::new(), Vec::new(), Vec::new()));
        for (dst, src, size) in copies {
            memcpy(cr, src, dst, size);
        }
        true
    }
}

fn memcpy(cr: &mut ConversionRewriter<'_, '_, '_>, dst: ValueId, src: ValueId, len: ValueId) {
    let m = llvm::MemcpyOp { dst, src, len, is_volatile: Attribute::Bool(false), dst_ty: cr.ty(dst), src_ty: cr.ty(src), len_ty: cr.ty(len), ..Default::default() };
    cr.rw.emit(m);
}

fn parent_module(b: &Body<'_>, op: OpId) -> Option<OpId> {
    let mut at = b.parent_op(op);
    while let Some(o) = at {
        if b[o].is::<builtin::ModuleOp>() {
            return Some(o);
        }
        at = b.parent_op(o);
    }
    None
}
