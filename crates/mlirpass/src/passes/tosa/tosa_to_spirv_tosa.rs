use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{Attribute, Error, Signedness, Type, func, tosa};

use crate::pass;
use crate::{Body, ConversionConfig, ConversionPatterns, Converter, Mode, OpId, Run, SpirvOptions, SpirvTypes, TargetEnv, TosaSpirvTypes, TosaToSpirvTosa, GRAPH_CONSTANT_ID};

/// The target environment a graph gets where none encloses it
const GRAPH_TARGET_ENV: &str = "<#spirv.vce<v1.5, [VulkanMemoryModel, Shader, Int8, Int16, Int64, Float16, BFloat16TypeKHR, Float8EXT, TensorsARM, GraphARM, ReplicatedCompositesEXT], [SPV_ARM_tensors, SPV_ARM_graph, SPV_KHR_vulkan_memory_model, SPV_EXT_replicated_composites, SPV_KHR_bfloat16, SPV_EXT_float8, SPV_KHR_non_semantic_info]>, #spirv.resource_limits<>>";

#[pass("tosa-to-spirv-tosa")]
pub struct TosaToSpirvTosaPass {
    #[opt("custom-op-domain-to-opcode")]
    custom: Vec<String>,
}

impl TosaToSpirvTosaPass {
    /// `domain:opcode` mappings, later ones overriding earlier ones
    fn opcodes(&self) -> Result<BTreeMap<String, i32>, Error> {
        let mut out = BTreeMap::new();
        for m in &self.custom {
            let Some((domain, code)) = m.rsplit_once(':').filter(|(d, c)| !d.is_empty() && !c.is_empty()) else {
                return Err(format!("custom-op-domain-to-opcode: expected <domain>:<opcode>, found `{m}`").into());
            };
            let parsed = match code.strip_prefix("0x").or_else(|| code.strip_prefix("0X")) {
                Some(h) => i32::from_str_radix(h, 16).ok(),
                None if code.len() > 1 && code.starts_with('0') => i32::from_str_radix(&code[1..], 8).ok(),
                None => code.parse().ok(),
            };
            let Some(code) = parsed else { return Err(format!("invalid opcode in custom op domain mapping: `{m}`").into()) };
            out.insert(String::from(domain), code);
        }
        Ok(out)
    }

    /// The `spirv.target_env` of `op` or the nearest op enclosing it, else the graph default
    fn target_env<'a>(body: &Body<'a>, op: OpId) -> Attribute<'static> {
        let mut at = Some(op);
        while let Some(o) = at {
            if let Some(a) = body[o].get("spirv.target_env") {
                return a.owned();
            }
            at = body.parent_op(o);
        }
        Attribute::dialect("spirv.target_env", GRAPH_TARGET_ENV)
    }

    /// The first op under `op` the conversion does not support, and why
    fn unsupported(body: &Body<'_>, op: OpId) -> Option<(OpId, &'static str)> {
        let mut found = None;
        body.walk(op, &mut |o| {
            if found.is_some() {
                return;
            }
            if body[o].is::<func::Call>() || body[o].is::<func::CallIndirect>() {
                found = Some((o, "is not supported in TOSA to SPIR-V Graph conversion; inline calls before running this pass"));
            } else if body[o].is::<func::FuncOp>() {
                let mut p = body.parent_op(o);
                while let Some(q) = p {
                    if body[q].is::<func::FuncOp>() {
                        found = Some((o, "nesting is not supported in TOSA to SPIR-V Graph conversion"));
                        break;
                    }
                    p = body.parent_op(q);
                }
            } else if (body[o].is::<tosa::ConstOp>() || body[o].is::<tosa::ConstShapeOp>())
                && body[o].get(GRAPH_CONSTANT_ID).is_some_and(|a| !matches!(a, Attribute::Int { ty: Some(Type::Integer { width: 32, signedness: Signedness::Signless }), .. }))
            {
                found = Some((o, "requires `grapharm.graph_constant_id` to be a signless i32 integer attribute"));
            }
        });
        found
    }
}

impl Run for TosaToSpirvTosaPass {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let opcodes = self.opcodes()?;
        let env_attr = Self::target_env(body, op);
        let env = TargetEnv::parse(&format!("{env_attr}")).ok_or_else(|| Error::from(format!("not a target environment: `{env_attr}`")))?;
        if !(env.allows_cap("GraphARM") && env.allows_ext("SPV_ARM_graph") && env.allows_ext("SPV_ARM_tensors")) {
            let m = "requires GraphARM capability and SPV_ARM_graph/SPV_ARM_tensors extensions in spirv.target_env";
            body.emit_error(op, m);
            return Err(m.into());
        }
        if let Some((o, m)) = Self::unsupported(body, op) {
            body.emit_error(o, m);
            return Err(m.into());
        }
        let types = SpirvTypes { env: &env, opts: SpirvOptions::default() };
        let mut tc = types.converter();
        tc.conversion(|t| TosaSpirvTypes::convert(t).map(|c| c.map(|t| vec![t])));
        let mut patterns = ConversionPatterns::default();
        let i = patterns.converter(&tc);
        TosaToSpirvTosa::populate(&mut patterns, i, env_attr, opcodes);
        let mut target = env.conversion_target();
        target.illegal_dialect("tosa").illegal_op(crate::op_key!(func::Call)).illegal_op(crate::op_key!(func::CallIndirect));
        Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)
    }
}

#[pass("tosa-to-spirv-tosa-mark-graph-constants")]
pub struct TosaToSpirvTosaMarkGraphConstantsPass {}

impl Run for TosaToSpirvTosaMarkGraphConstantsPass {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let mut consts = Vec::new();
        body.walk(op, &mut |o| {
            if body[o].is::<tosa::ConstOp>() || body[o].is::<tosa::ConstShapeOp>() {
                consts.push(o);
            }
        });
        let mut next = 0;
        for o in consts {
            if body[o].get(GRAPH_CONSTANT_ID).is_some() {
                let m = "already has `grapharm.graph_constant_id`; this pass assigns graph constant IDs automatically and does not support pre-marked constants";
                body.emit_error(o, m);
                return Err(m.into());
            }
            let (values, limit) = match (body[o].typed::<tosa::ConstOp>(), body[o].typed::<tosa::ConstShapeOp>()) {
                (Some(c), _) => (c.values.clone(), 16),
                (_, Some(c)) => (c.values.clone(), 32),
                _ => continue,
            };
            let count = mlirformat::Const::elements_attr(&values).and_then(|c| if c.is_splat() { c.ty.element_count() } else { Some(c.values.len()) }).unwrap_or(0);
            if body[o].results.iter().all(|r| body[*r].uses.is_empty()) || count <= limit {
                continue;
            }
            body[o].set(GRAPH_CONSTANT_ID, Attribute::i32(next));
            next += 1;
        }
        Ok(())
    }
}
