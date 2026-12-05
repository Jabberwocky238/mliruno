//! `map-memref-spirv-storage-class` (upstream `MapMemRefStorageClassPass`): the numeric memory
//! spaces of the memref types in the op (its values' types, block arguments and attributes) made
//! `#spirv.storage_class<..>`s, by the client API's table (option `client-api`, or what the
//! nearest `spirv.target_env` allows: `Kernel` OpenCL, `Shader` Vulkan)

use alloc::boxed::Box;
use alloc::format;
use alloc::vec::Vec;
use mlircontext::{Attribute, Error, FunctionType, NamedAttr, OpId, Shaped, ShapedKind, Type, ValueId, SSA};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::symbols::is_symbol_table;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ClientApi {
    Vulkan,
    OpenCl,
}

impl ClientApi {
    /// The storage class of numeric memory space `space` (none: the default one)
    fn storage_class(self, space: Option<&Attribute<'_>>) -> Option<&'static str> {
        let Some(space) = space else {
            return Some(match self {
                ClientApi::Vulkan => "StorageBuffer",
                ClientApi::OpenCl => "CrossWorkgroup",
            });
        };
        let Attribute::Int { lit, .. } = space else { return None };
        let n: i64 = lit.parse().ok()?;
        let vulkan = [(0, "StorageBuffer"), (1, "Generic"), (3, "Workgroup"), (4, "Uniform"), (5, "Private"), (6, "Function"), (7, "PushConstant"), (8, "UniformConstant"), (9, "Input"), (10, "Output"), (11, "PhysicalStorageBuffer"), (12, "Image")];
        let opencl = [(0, "CrossWorkgroup"), (1, "Generic"), (3, "Workgroup"), (4, "UniformConstant"), (5, "Private"), (6, "Function"), (7, "Image")];
        let table: &[(i64, &str)] = if self == ClientApi::Vulkan { &vulkan } else { &opencl };
        table.iter().find(|(k, _)| *k == n).map(|(_, s)| *s)
    }

    /// `t` with its memrefs' memory spaces mapped (`None`: one has no storage class)
    fn map_type<'a>(self, t: &Type<'a>) -> Option<Type<'a>> {
        Some(match t {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => {
                if matches!(s.memory_space(), Some(Attribute::Extended { ext, .. }) if ext.name == "spirv.storage_class") {
                    return Some(t.clone());
                }
                let sc = self.storage_class(s.memory_space())?;
                let mut extras: Vec<Attribute<'a>> = s.extras.iter().filter(|a| a.is_layout()).cloned().collect();
                extras.push(Attribute::dialect_with("spirv.storage_class", sc));
                Type::Shaped(Box::new(Shaped { extras, elem: self.map_type(&s.elem)?.into(), ..*s.clone() }))
            }
            Type::Shaped(s) => Type::Shaped(Box::new(Shaped { elem: self.map_type(&s.elem)?.into(), ..*s.clone() })),
            Type::Function(f) => Type::Function(Box::new(FunctionType { inputs: f.inputs.iter().map(|t| self.map_type(t)).collect::<Option<_>>()?, results: f.results.iter().map(|t| self.map_type(t)).collect::<Option<_>>()? })),
            Type::Tuple(ts) => Type::Tuple(ts.iter().map(|t| self.map_type(t)).collect::<Option<_>>()?),
            t => t.clone(),
        })
    }

    fn map_attr<'a>(self, a: &Attribute<'a>) -> Option<Attribute<'a>> {
        Some(match a {
            Attribute::Type(t) => Attribute::Type(self.map_type(t)?),
            Attribute::Array(es) => Attribute::Array(es.iter().map(|e| self.map_attr(e)).collect::<Option<_>>()?),
            Attribute::Dict(es) => Attribute::Dict(
                es.iter()
                    .map(|e| {
                        let value = match &e.value {
                            Some(v) => Some(self.map_attr(v)?),
                            None => None,
                        };
                        Some(NamedAttr { name: e.name.clone(), value })
                    })
                    .collect::<Option<_>>()?,
            ),
            a => a.clone(),
        })
    }
}

/// The types and attributes of the ops in `root` mapped: the ops where one could not be
fn map_memory_spaces<'a, O: mlirformat::Registry<'a>>(api: ClientApi, ssa: &mut SSA<'a, O>, root: OpId) -> Vec<OpId> {
    let mut failed = Vec::new();
    let ops: Vec<OpId> = ssa.preorder(root).into_iter().filter(|o| *o != root).collect();
    for o in ops {
        let mut ok = true;
        let mut values: Vec<ValueId> = ssa.results(o).to_vec();
        for r in ssa.regions(o).to_vec() {
            for b in ssa.blocks(r).to_vec() {
                values.extend(ssa.args(b).iter().copied());
            }
        }
        for v in values {
            match api.map_type(ssa.value_type(v)) {
                Some(t) => ssa.set_value_type(v, t),
                None => ok = false,
            }
        }
        // properties, then discardable attributes
        let names: Vec<&'static str> = mlirformat::Registry::props(ssa.op(o)).map(|ps| ps.into_iter().map(|(n, _)| n).collect()).unwrap_or_default();
        for n in names {
            let Some(a) = mlirformat::Registry::prop(ssa.op(o), n) else { continue };
            match api.map_attr(&a) {
                Some(m) if m != a => {
                    let _ = ssa.update_op(o, |op| mlirformat::Registry::set_prop(op, n, Some(m)));
                }
                Some(_) => {}
                None => ok = false,
            }
        }
        for a in ssa.attrs_mut(o).iter_mut() {
            if let Some(v) = &a.value {
                match api.map_attr(v) {
                    Some(m) => a.value = Some(m),
                    None => ok = false,
                }
            }
        }
        if !ok {
            failed.push(o);
        }
    }
    failed
}

/// The memref memory spaces in `root` made storage classes of OpenCL's map (`kernel`) or
/// Vulkan's (upstream's `convertMemRefTypesAndAttrs`, as gpu-to-spirv runs it): the ops where one
/// could not be
pub(crate) fn map_memref_storage<'a, O: mlirformat::Registry<'a>>(ssa: &mut SSA<'a, O>, root: OpId, kernel: bool) -> Vec<OpId> {
    map_memory_spaces(if kernel { ClientApi::OpenCl } else { ClientApi::Vulkan }, ssa, root)
}

/// The client API of the nearest symbol table's `spirv.target_env`: OpenCL where it allows
/// `Kernel`, Vulkan where `Shader` (its capabilities as written: the implied ones are not added)
fn target_api<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<ClientApi> {
    let mut at = Some(op);
    while let Some(o) = at {
        if is_symbol_table(ssa, o)
            && let Some(env) = ssa.attrs(o).iter().find(|a| &*a.name == "spirv.target_env").and_then(|a| a.value.as_ref())
        {
            let text = format!("{env}");
            let caps = text.split('[').nth(1).and_then(|r| r.split(']').next()).unwrap_or("");
            let has = |c: &str| caps.split(',').any(|x| x.trim() == c);
            return if has("Kernel") {
                Some(ClientApi::OpenCl)
            } else if has("Shader") {
                Some(ClientApi::Vulkan)
            } else {
                None
            };
        }
        at = ssa.parent_op(o);
    }
    None
}

/// `map-memref-spirv-storage-class`, on any op: option `client-api` (`vulkan`, `opencl`)
pub struct MapMemrefSpirvStorageClass;

impl<'a, O: mlirformat::Registry<'a>, X: Executor + Sync> Pass<'a, O, X> for MapMemrefSpirvStorageClass {
    const NAME: &'static str = "map-memref-spirv-storage-class";
    const OPTIONS: &'static [&'static str] = &["client-api"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        let api = match options.get("client-api").unwrap_or("vulkan") {
            "vulkan" => ClientApi::Vulkan,
            "opencl" => ClientApi::OpenCl,
            a => return Err(Error(format!("Invalid clienAPI: {a}"))),
        };
        let api = target_api(ssa, op).unwrap_or(api);
        match map_memory_spaces(api, ssa, op).first() {
            Some(bad) => Err(Error(format!("'{}' op failed to legalize memory space", ssa.name(*bad)))),
            None => Ok(()),
        }
    }
}
