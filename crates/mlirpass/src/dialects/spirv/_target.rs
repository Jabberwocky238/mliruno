//! The SPIR-V target environment (`#spirv.target_env<#spirv.vce<..>, ..>`, upstream
//! `spirv::TargetEnv`): the version, capabilities (with those they imply) and extensions (with
//! those the version brings) a module may use, from the nearest symbol table's
//! `spirv.target_env`; what a type needs of them (`getCapabilities` / `getExtensions` of upstream's
//! SPIR-V types), through mlirformat's SPIR-V enum availability

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use mlircontext::{Dim, FloatKind, OpId, ShapedKind, Type, SSA};
use mlirformat::spirv::{availability, implied_capabilities, SpirvType};

use crate::symbols::is_symbol_table;

/// Needs of capabilities or extensions: every inner list met by one of it
pub(crate) type Needs = Vec<Vec<String>>;

/// A SPIR-V target environment
#[derive(Debug, Clone)]
pub(crate) struct TargetEnv {
    /// Its version, 1.x: x
    pub(crate) version: u8,
    /// Its capabilities as written
    pub(crate) given_caps: Vec<String>,
    caps: BTreeSet<String>,
    exts: BTreeSet<String>,
    /// The attribute's text
    pub(crate) text: String,
}

/// The extensions each version takes in
const IMPLIED_EXTS: &[(u8, &[&str])] = &[
    (3, &["SPV_KHR_shader_draw_parameters", "SPV_KHR_16bit_storage", "SPV_KHR_device_group", "SPV_KHR_multiview", "SPV_KHR_storage_buffer_storage_class", "SPV_KHR_variable_pointers"]),
    (4, &["SPV_KHR_no_integer_wrap_decoration", "SPV_GOOGLE_decorate_string", "SPV_GOOGLE_hlsl_functionality1", "SPV_KHR_float_controls"]),
    (5, &["SPV_KHR_8bit_storage", "SPV_EXT_descriptor_indexing", "SPV_EXT_shader_viewport_index_layer", "SPV_EXT_physical_storage_buffer", "SPV_KHR_physical_storage_buffer", "SPV_KHR_vulkan_memory_model"]),
    (6, &["SPV_KHR_non_semantic_info", "SPV_KHR_integer_dot_product", "SPV_KHR_terminate_invocation", "SPV_EXT_demote_to_helper_invocation"]),
];

/// upstream's `spirv::getDefaultTargetEnv`
const DEFAULT_TARGET_ENV: &str = "#spirv.target_env<#spirv.vce<v1.0, [Shader], []>, #spirv.resource_limits<>>";

impl TargetEnv {
    /// The version, capabilities and extensions of the `#spirv.vce<..>` in `text`
    fn vce(text: &str) -> Option<(u8, Vec<String>, Vec<String>)> {
        let at = text.find("#spirv.vce<")? + "#spirv.vce<".len();
        let (version, rest) = text[at..].split_once(',')?;
        let minor = version.trim().strip_prefix("v1.")?.parse().ok()?;
        let mut lists = rest.split(']').filter_map(|l| l.trim_start_matches([',', ' ']).strip_prefix('[')).map(|l| l.split(',').map(str::trim).filter(|s| !s.is_empty()).map(String::from).collect::<Vec<_>>());
        Some((minor, lists.next()?, lists.next()?))
    }

    /// The environment `text` (a `#spirv.target_env<..>`) describes
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let (version, given_caps, given_exts) = Self::vce(text)?;
        let mut exts: BTreeSet<String> = given_exts.into_iter().collect();
        for (v, es) in IMPLIED_EXTS {
            if *v <= version {
                exts.extend(es.iter().map(|e| String::from(*e)));
            }
        }
        let mut caps = BTreeSet::new();
        let mut work = given_caps.clone();
        while let Some(c) = work.pop() {
            if !caps.contains(&c) {
                work.extend(implied_capabilities(&c).iter().map(|i| String::from(*i)));
                caps.insert(c);
            }
        }
        Some(Self { version, given_caps, caps, exts, text: String::from(text) })
    }

    /// upstream's default environment (Vulkan 1.0, `Shader`)
    pub(crate) fn default_env() -> Self {
        Self::parse(DEFAULT_TARGET_ENV).unwrap_or_else(|| unreachable!("the default target env parses"))
    }

    /// The `spirv.target_env` of the nearest symbol table around (or at) `op`
    pub(crate) fn find<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<Self> {
        let mut at = Some(op);
        while let Some(o) = at {
            if is_symbol_table(ssa, o)
                && let Some(env) = ssa.attrs(o).iter().find(|a| &*a.name == "spirv.target_env").and_then(|a| a.value.as_ref())
            {
                return Self::parse(&format!("{env}"));
            }
            at = ssa.parent_op(o);
        }
        None
    }

    /// `find`, else the default environment (upstream's `spirv::lookupTargetEnvOrDefault`)
    pub(crate) fn lookup<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Self {
        Self::find(ssa, op).unwrap_or_else(Self::default_env)
    }

    /// The capabilities `cap` implies, through their implications
    pub(crate) fn implied(cap: &str) -> Vec<String> {
        let mut all: Vec<String> = implied_capabilities(cap).iter().map(|c| String::from(*c)).collect();
        let mut i = 0;
        while i < all.len() {
            for c in implied_capabilities(&all[i]) {
                if !all.iter().any(|a| a == c) {
                    all.push(String::from(*c));
                }
            }
            i += 1;
        }
        all
    }

    /// Its resource limits' subgroup size (32 when not written)
    pub(crate) fn subgroup_size(&self) -> u32 {
        self.text.split("subgroup_size").nth(1).and_then(|r| r.trim_start_matches([' ', '=']).split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()).unwrap_or(32)
    }

    pub(crate) fn allows_cap(&self, c: &str) -> bool {
        self.caps.contains(c)
    }

    pub(crate) fn allows_ext(&self, e: &str) -> bool {
        self.exts.contains(e)
    }

    /// The first of `ors` it allows
    pub(crate) fn first_cap<'s>(&self, ors: &'s [String]) -> Option<&'s String> {
        ors.iter().find(|c| self.allows_cap(c))
    }

    pub(crate) fn first_ext<'s>(&self, ors: &'s [String]) -> Option<&'s String> {
        ors.iter().find(|e| self.allows_ext(e))
    }

    pub(crate) fn satisfies(&self, caps: &Needs, exts: &Needs) -> bool {
        caps.iter().all(|ors| ors.iter().any(|c| self.allows_cap(c))) && exts.iter().all(|ors| ors.iter().any(|e| self.allows_ext(e)))
    }

    /// Whether it is a Vulkan (`Shader`) rather than an OpenCL (`Kernel`) one
    pub(crate) fn shader(&self) -> bool {
        self.given_caps.iter().find(|c| *c == "Kernel" || *c == "Shader").is_some_and(|c| c == "Shader")
    }

    /// upstream's `getAddressingModel`
    pub(crate) fn addressing_model(&self, index64: bool) -> &str {
        for c in &self.given_caps {
            match &**c {
                "Kernel" => return if index64 { "Physical64" } else { "Physical32" },
                "PhysicalStorageBufferAddresses" => return "PhysicalStorageBuffer64",
                _ => {}
            }
        }
        "Logical"
    }

    /// A SPIR-V scalar type
    pub(crate) fn is_scalar(t: &Type<'_>) -> bool {
        match t {
            Type::Integer { width, .. } => matches!(width, 1 | 8 | 16 | 32 | 64),
            Type::Float(k) => matches!(k, FloatKind::F8E4M3FN | FloatKind::F8E5M2 | FloatKind::F16 | FloatKind::BF16 | FloatKind::F32 | FloatKind::F64),
            _ => false,
        }
    }

    /// A SPIR-V vector type: of 2, 3, 4, 8 or 16 scalars
    pub(crate) fn is_valid_vector(t: &Type<'_>) -> bool {
        matches!(t, Type::Shaped(s) if s.kind == ShapedKind::Vector && matches!(s.shape.as_deref(), Some([Dim::Static(2 | 3 | 4 | 8 | 16)])) && Self::is_scalar(&s.elem))
    }

    pub(crate) fn is_spirv_type(t: &Type<'_>) -> bool {
        Self::is_scalar(t) || Self::is_valid_vector(t) || matches!(t, Type::Extended(e) if e.name.starts_with("spirv."))
    }

    /// What case `name` of enum `class` needs
    fn case_needs(class: &str, name: &str, caps: &mut Needs, exts: &mut Needs) {
        if let Some(a) = availability(class, name) {
            caps.extend(a.capabilities.iter().map(|g| g.iter().map(|c| String::from(*c)).collect()));
            exts.extend(a.extensions.iter().map(|g| g.iter().map(|e| String::from(*e)).collect()));
        }
    }

    /// What `t` needs, in storage class `storage` (upstream's `SPIRVType::getCapabilities` /
    /// `getExtensions`)
    pub(crate) fn type_needs(t: &Type<'_>, storage: Option<&str>, caps: &mut Needs, exts: &mut Needs) {
        let one = |v: &[&str]| v.iter().map(|s| String::from(*s)).collect::<Vec<_>>();
        match t {
            Type::Integer { .. } | Type::Float(_) => {
                let w = t.bit_width().unwrap_or(32);
                if matches!(t, Type::Float(FloatKind::BF16)) {
                    exts.push(one(&["SPV_KHR_bfloat16"]));
                }
                if matches!(t, Type::Float(FloatKind::F8E4M3FN | FloatKind::F8E5M2)) {
                    exts.push(one(&["SPV_EXT_float8"]));
                }
                match storage {
                    Some("PushConstant" | "StorageBuffer" | "Uniform") if w == 8 => exts.push(one(&["SPV_KHR_8bit_storage"])),
                    Some("PushConstant" | "StorageBuffer" | "Uniform" | "Input" | "Output") if w == 16 => exts.push(one(&["SPV_KHR_16bit_storage"])),
                    _ => {}
                }
                let storage_cap = match (storage, w) {
                    (Some("PushConstant"), 8) => Some("StoragePushConstant8"),
                    (Some("PushConstant"), 16) => Some("StoragePushConstant16"),
                    (Some("StorageBuffer"), 8) => Some("StorageBuffer8BitAccess"),
                    (Some("StorageBuffer"), 16) => Some("StorageBuffer16BitAccess"),
                    (Some("Uniform"), 8) => Some("UniformAndStorageBuffer8BitAccess"),
                    (Some("Uniform"), 16) => Some("StorageUniform16"),
                    (Some("Input" | "Output"), 16) => Some("StorageInputOutput16"),
                    _ => None,
                };
                if let Some(c) = storage_cap {
                    caps.push(one(&[c]));
                    return;
                }
                let cap = match (t, w) {
                    (Type::Integer { .. }, 8) => Some("Int8"),
                    (Type::Integer { .. }, 16) => Some("Int16"),
                    (Type::Integer { .. }, 64) => Some("Int64"),
                    (Type::Float(FloatKind::BF16), _) => Some("BFloat16TypeKHR"),
                    (Type::Float(FloatKind::F8E4M3FN | FloatKind::F8E5M2), _) => Some("Float8EXT"),
                    (Type::Float(_), 16) => Some("Float16"),
                    (Type::Float(_), 64) => Some("Float64"),
                    _ => None,
                };
                caps.extend(cap.map(|c| one(&[c])));
            }
            Type::Shaped(s) if s.kind == ShapedKind::Vector => {
                Self::type_needs(&s.elem, storage, caps, exts);
                if matches!(t.element_count(), Some(8 | 16)) {
                    caps.push(one(&["Vector16"]));
                }
            }
            t => match SpirvType::try_from(t) {
                Ok(SpirvType::Array { elem, .. }) => Self::type_needs(&elem, storage, caps, exts),
                Ok(SpirvType::RuntimeArray { elem, .. }) => {
                    Self::type_needs(&elem, storage, caps, exts);
                    caps.push(one(&["Shader"]));
                }
                Ok(SpirvType::Matrix { column, .. }) => {
                    Self::type_needs(&column, storage, caps, exts);
                    caps.push(one(&["Matrix"]));
                }
                Ok(SpirvType::Struct { members: Some(ms), .. }) => ms.iter().for_each(|m| Self::type_needs(&m.ty, storage, caps, exts)),
                Ok(SpirvType::Ptr { pointee, storage: sc }) => {
                    Self::type_needs(&pointee, Some(&sc), caps, exts);
                    Self::case_needs("StorageClass", &sc, caps, exts);
                }
                Ok(SpirvType::SampledImage(i)) => Self::type_needs(&i, storage, caps, exts),
                Ok(SpirvType::Image { elem, params }) => {
                    let p = |i: usize| params.get(i).map(|x| x.trim()).unwrap_or("");
                    let (multisampled, arrayed) = (p(3) == "MultiSampled", p(2) == "Arrayed");
                    let (no_sampler, need_sampler) = (p(4) == "NoSampler", p(4) == "NeedSampler");
                    let mut push = |c: &[&str]| caps.push(one(c));
                    match p(0) {
                        "Dim1D" if need_sampler => push(&["Sampled1D"]),
                        "Dim1D" if no_sampler => push(&["Image1D"]),
                        "Dim1D" => push(&["Image1D", "Sampled1D"]),
                        "Dim2D" => {
                            if multisampled && no_sampler {
                                push(&["StorageImageMultisample"]);
                            }
                            if multisampled && arrayed {
                                push(&["ImageMSArray"]);
                            }
                        }
                        "Cube" => {
                            push(&["Shader"]);
                            if arrayed {
                                push(&["ImageCubeArray"]);
                            }
                        }
                        "Rect" => push(&["ImageRect", "SampledRect"]),
                        "Buffer" if need_sampler => push(&["SampledBuffer"]),
                        "Buffer" if no_sampler => push(&["ImageBuffer"]),
                        "Buffer" => push(&["ImageBuffer", "SampledBuffer"]),
                        "SubpassData" => push(&["InputAttachment"]),
                        _ => {}
                    }
                    let mut ignored = Needs::new();
                    Self::case_needs("ImageFormat", p(5), caps, &mut ignored);
                    if matches!(*elem, Type::Integer { width: 64, .. }) {
                        caps.push(one(&["Int64ImageEXT"]));
                        exts.push(one(&["SPV_EXT_shader_image_int64"]));
                    }
                    Self::type_needs(&elem, storage, caps, exts);
                }
                Ok(SpirvType::CoopMatrix { elem, .. }) => {
                    Self::type_needs(&elem, storage, caps, exts);
                    exts.push(one(&["SPV_KHR_cooperative_matrix"]));
                    caps.push(one(&["CooperativeMatrixKHR"]));
                    match &*elem {
                        Type::Float(FloatKind::BF16) => caps.push(one(&["BFloat16CooperativeMatrixKHR"])),
                        Type::Float(FloatKind::F8E4M3FN | FloatKind::F8E5M2) => caps.push(one(&["Float8CooperativeMatrixEXT"])),
                        _ => {}
                    }
                }
                Ok(SpirvType::TensorArm { elem, .. }) => {
                    Self::type_needs(&elem, storage, caps, exts);
                    exts.push(one(&["SPV_ARM_tensors"]));
                    caps.push(one(&["TensorsARM"]));
                }
                _ => {}
            },
        }
    }

    /// Whether it allows `t` in storage class `storage`
    pub(crate) fn allows_type(&self, t: &Type<'_>, storage: Option<&str>) -> bool {
        let (mut caps, mut exts) = (Needs::new(), Needs::new());
        Self::type_needs(t, storage, &mut caps, &mut exts);
        self.satisfies(&caps, &exts)
    }
}
