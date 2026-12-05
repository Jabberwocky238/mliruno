//! LLVM IR's types (LLVM's `Type`): `void`, integers of any width, the float kinds, opaque
//! pointers of an address space, arrays, vectors, literal and named structs, function types.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use super::print::quote_name;

/// A float kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FloatKind {
    Half,
    BFloat,
    Float,
    Double,
    X86Fp80,
    Fp128,
    /// PowerPC's double-double: two doubles, the low 64 bits the high one's, the high 64 bits
    /// the low one's. Not folded.
    PpcFp128,
}

impl FloatKind {
    /// Its width in bits.
    pub fn bits(self) -> u32 {
        match self {
            Self::Half | Self::BFloat => 16,
            Self::Float => 32,
            Self::Double => 64,
            Self::X86Fp80 => 80,
            Self::Fp128 | Self::PpcFp128 => 128,
        }
    }

    /// Its keyword.
    pub fn keyword(self) -> &'static str {
        match self {
            Self::Half => "half",
            Self::BFloat => "bfloat",
            Self::Float => "float",
            Self::Double => "double",
            Self::X86Fp80 => "x86_fp80",
            Self::Fp128 => "fp128",
            Self::PpcFp128 => "ppc_fp128",
        }
    }
}

/// A type.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Type {
    #[default]
    Void,
    Int(u32),
    Float(FloatKind),
    /// `ptr addrspace(n)`
    Ptr(u32),
    Label,
    Token,
    Metadata,
    Array(u64, Box<Type>),
    Vector { len: u32, scalable: bool, elem: Box<Type> },
    Struct { packed: bool, fields: Vec<Type> },
    /// `%struct.S`: its body is the module's ([`super::Module::types`]).
    Named(String),
    Function(Box<FunctionType>),
    /// `target("name", T..., N...)`: a target's own type, opaque here.
    Target(Box<TargetType>),
}

/// A target extension type: its name, its type parameters, its integer parameters.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TargetType {
    pub name: String,
    pub types: Vec<Type>,
    pub ints: Vec<u32>,
}

/// `ret (params, ...)`
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FunctionType {
    pub ret: Type,
    pub params: Vec<Type>,
    pub vararg: bool,
}

impl Type {
    pub const I1: Type = Type::Int(1);
    pub const I8: Type = Type::Int(8);
    pub const I32: Type = Type::Int(32);
    pub const I64: Type = Type::Int(64);
    pub const PTR: Type = Type::Ptr(0);

    pub fn is_void(&self) -> bool {
        matches!(self, Self::Void)
    }

    /// Whether it is or holds a scalable vector (LLVM's `isScalableTy`; a named struct's body is
    /// not looked at).
    pub fn is_scalable(&self) -> bool {
        match self {
            Type::Vector { scalable, .. } => *scalable,
            Type::Array(_, e) => e.is_scalable(),
            Type::Struct { fields, .. } => fields.iter().any(Type::is_scalable),
            _ => false,
        }
    }

    pub fn is_int(&self) -> bool {
        matches!(self, Self::Int(_))
    }

    pub fn is_float(&self) -> bool {
        matches!(self, Self::Float(_))
    }

    pub fn is_ptr(&self) -> bool {
        matches!(self, Self::Ptr(_))
    }

    /// The width of an integer.
    pub fn int_bits(&self) -> Option<u32> {
        match self {
            Self::Int(n) => Some(*n),
            _ => None,
        }
    }

    /// The element of a vector, else the type itself (what a scalar op of a vector works on).
    pub fn scalar(&self) -> &Type {
        match self {
            Self::Vector { elem, .. } => elem,
            t => t,
        }
    }

    /// `ret (params)`
    pub fn function(ret: Type, params: Vec<Type>, vararg: bool) -> Type {
        Type::Function(Box::new(FunctionType { ret, params, vararg }))
    }

    /// A vector of `len` `elem`s.
    pub fn vector(len: u32, elem: Type) -> Type {
        Type::Vector { len, scalable: false, elem: Box::new(elem) }
    }
}

impl fmt::Display for Type {
    /// The type in LLVM IR's syntax.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Void => f.write_str("void"),
            Self::Int(n) => write!(f, "i{n}"),
            Self::Float(k) => f.write_str(k.keyword()),
            Self::Ptr(0) => f.write_str("ptr"),
            Self::Ptr(n) => write!(f, "ptr addrspace({n})"),
            Self::Label => f.write_str("label"),
            Self::Token => f.write_str("token"),
            Self::Metadata => f.write_str("metadata"),
            Self::Target(t) => {
                write!(f, "target(\"{}\"", super::print::escape_str(t.name.as_bytes()))?;
                for x in &t.types {
                    write!(f, ", {x}")?;
                }
                for n in &t.ints {
                    write!(f, ", {n}")?;
                }
                f.write_str(")")
            }
            Self::Array(n, e) => write!(f, "[{n} x {e}]"),
            Self::Vector { len, scalable, elem } => write!(f, "<{}{len} x {elem}>", if *scalable { "vscale x " } else { "" }),
            Self::Struct { packed, fields } => {
                if *packed {
                    f.write_str("<")?;
                }
                if fields.is_empty() {
                    f.write_str("{}")?;
                } else {
                    f.write_str("{ ")?;
                    for (i, t) in fields.iter().enumerate() {
                        if i > 0 {
                            f.write_str(", ")?;
                        }
                        write!(f, "{t}")?;
                    }
                    f.write_str(" }")?;
                }
                if *packed {
                    f.write_str(">")?;
                }
                Ok(())
            }
            Self::Named(n) => write!(f, "%{}", quote_name(n)),
            Self::Function(ft) => {
                write!(f, "{} (", ft.ret)?;
                for (i, t) in ft.params.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{t}")?;
                }
                if ft.vararg {
                    f.write_str(if ft.params.is_empty() { "..." } else { ", ..." })?;
                }
                f.write_str(")")
            }
        }
    }
}
