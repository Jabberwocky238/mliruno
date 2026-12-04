use alloc::format;
use alloc::vec::Vec;
use mlirformat::spirv_types::SpirvType;
use mlirformat::{Attribute, Error};
use crate::VulkanLayout;
use crate::{Body, OpId};
use mlirformat::spirv;

#[crate::pass("decorate-spirv-composite-type-layout", on = "builtin.module")]
pub fn decorate_spirv_composite_type_layout<'a>(body: &mut Body<'a>, module: OpId) -> Result<(), Error> {
    let modules: Vec<OpId> = body.ops(body.top_block(module)).filter(|o| body[*o].is::<spirv::ModuleOp>()).collect();
    for m in modules {
        let mut retyped = Vec::new();
        for g in body.block_ops(body.top_block(m)) {
            let Some(Attribute::Type(t)) = body[g].get("type").filter(|_| body[g].is::<spirv::GlobalVariableOp>()) else { continue };
            if VulkanLayout::is_legal(&t) {
                continue;
            }
            let Ok(SpirvType::Ptr { pointee, storage }) = SpirvType::try_from(&t) else { continue };
            let Some((decorated, ..)) = VulkanLayout::decorate(&pointee) else {
                return Err(Error(format!("'spirv.GlobalVariable' op failed to decorate (unsuported pointee type: '{pointee}')")));
            };
            let ty = SpirvType::ptr(decorated, &storage);
            body[g].set("type", Attribute::Type(ty.clone()));
            let name = body[g].get("sym_name").as_ref().and_then(crate::spirv_symbol_text).unwrap_or_default();
            retyped.push((name, ty));
        }
        let mut addrs = Vec::new();
        body.walk(m, &mut |o| addrs.push(o));
        for o in addrs {
            if !body[o].is::<spirv::AddressOfOp>() {
                continue;
            }
            let Some(name) = body[o].get("variable").as_ref().and_then(crate::spirv_symbol_text) else { continue };
            if let Some((_, ty)) = retyped.iter().find(|(n, _)| *n == name) {
                let r = body[o].results[0];
                body[r].ty = ty.clone();
            }
        }
    }
    Ok(())
}
