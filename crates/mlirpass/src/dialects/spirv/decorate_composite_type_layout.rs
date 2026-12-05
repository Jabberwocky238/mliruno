//! `decorate-spirv-composite-type-layout` (upstream `DecorateSPIRVCompositeTypeLayoutPass`): the
//! pointee of each `spirv.GlobalVariable` of a storage class with a layout gets the offsets and
//! strides of the Vulkan layout, and the `spirv.mlir.addressof`s of it the new pointer type

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Error, OpId, Type, SSA};
use mlirformat::spirv::{self, SpirvType};
use moremath::Executor;

use super::_layout::{decorate, layout_legal};
use crate::pass::{Options, Pass};

/// The ops the pass looks at
pub(crate) trait LayoutRegistry<'a>: mlirformat::Registry<'a> + Contains<spirv::ModuleOp<'a>> + Contains<spirv::GlobalVariableOp<'a>> + Contains<spirv::AddressOfOp<'a>> {}

impl<'a, O> LayoutRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<spirv::ModuleOp<'a>> + Contains<spirv::GlobalVariableOp<'a>> + Contains<spirv::AddressOfOp<'a>> {}

/// The name a symbol attribute (a string or a reference) holds
fn symbol_text(a: &Attribute<'_>) -> Option<String> {
    match a {
        Attribute::SymbolRef(p) => p.last().map(|s| String::from(&**s)),
        a => mlirformat::str_of(a).map(String::from),
    }
}

/// `decorate-spirv-composite-type-layout`, on a `builtin.module`
pub struct DecorateSpirvCompositeTypeLayout;

impl<'a, O: LayoutRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for DecorateSpirvCompositeTypeLayout {
    const NAME: &'static str = "decorate-spirv-composite-type-layout";
    const ANCHOR: Option<&'static str> = Some("builtin.module");

    fn run(ssa: &mut SSA<'a, O>, module: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let Some(&top) = ssa.regions(module).first().and_then(|r| ssa.blocks(*r).first()) else { return Ok(()) };
        let modules: Vec<OpId> = ssa.block_ops(top).filter(|o| ssa.get::<spirv::ModuleOp<'a>>(*o).is_some()).collect();
        for m in modules {
            let Some(&body) = ssa.regions(m).first().and_then(|r| ssa.blocks(*r).first()) else { continue };
            let mut retyped: Vec<(String, Type<'a>)> = Vec::new();
            let globals: Vec<OpId> = ssa.block_ops(body).collect();
            for g in globals {
                let Some(Attribute::Type(t)) = ssa.get::<spirv::GlobalVariableOp<'a>>(g).map(|v| v.type_.clone()) else { continue };
                if layout_legal(&t) {
                    continue;
                }
                let Ok(SpirvType::Ptr { pointee, storage }) = SpirvType::try_from(&t) else { continue };
                let Some((decorated, ..)) = decorate(&pointee) else {
                    return Err(Error(format!("'spirv.GlobalVariable' op failed to decorate (unsuported pointee type: '{pointee}')")));
                };
                let ty = SpirvType::ptr(decorated, &storage);
                let Some(v) = ssa.get_mut::<spirv::GlobalVariableOp<'a>>(g) else { continue };
                v.type_ = Attribute::Type(ty.clone());
                let name = symbol_text(&v.sym_name).unwrap_or_default();
                retyped.push((name, ty));
            }
            let addrs: Vec<OpId> = ssa.preorder(m).into_iter().filter(|o| ssa.get::<spirv::AddressOfOp<'a>>(*o).is_some()).collect();
            for o in addrs {
                let Some(name) = ssa.get::<spirv::AddressOfOp<'a>>(o).and_then(|a| symbol_text(&a.variable)) else { continue };
                if let Some((_, ty)) = retyped.iter().find(|(n, _)| *n == name) {
                    let r = ssa.result(o, 0);
                    ssa.set_value_type(r, ty.clone());
                }
            }
        }
        Ok(())
    }
}
