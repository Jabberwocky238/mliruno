//! The `test` dialect's ops, as upstream's `TestOps.td` and `TestOpsSyntax.td` define them.
#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use mlirformat::{mlir, __Vec as Vec};
use mlircontext::{Attribute, BlockId, RegionId, Str, Type, ValueId};
use mlirformat::{OdsAttr as C, OdsElem as Elem, OdsKind as K, OdsOrder as Order, OdsPick as Pick, OdsSign as Sign, OdsTypeOf as TypeOf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum MultiResultOpEnum {
    #[doc(hidden)]
    #[serde(rename = "__0")]
    __0,
    #[serde(rename = "kind1")]
    Kind1,
    #[serde(rename = "kind2")]
    Kind2,
    #[serde(rename = "kind3")]
    Kind3,
    #[serde(rename = "kind4")]
    Kind4,
    #[serde(rename = "kind5")]
    Kind5,
    #[serde(rename = "kind6")]
    Kind6,
}

/// `test.affine_scope`: affine scope operation
///
/// Test op that defines a new affine scope.
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "test.affine_scope",
    custom,
    traits(AffineScope)
)]
pub struct AffineScopeOp<'a> {
    pub region: RegionId,
}

#[mlir::op(
    "test.alloca_scope_region",
    format = "attr-dict-with-keyword $region",
    traits(AutomaticAllocationScope)
)]
pub struct AllocaScopeRegionOp<'a> {
    pub region: RegionId,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.another_three_result",
    results(
        result1,
        result2,
        result3
    ),
    ods("kind" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: Some(&[
            1,
            2,
            3,
            4,
            5,
            6
        ])
    }),
    kinds(results = [
        K::Integer,
        K::Float,
        K::Float
    ])
)]
pub struct AnotherThreeResultOp<'a> {
    #[attr(int = "i64")]
    pub kind: MultiResultOpEnum,
    #[dtype(is = i32)]
    pub result1: Type<'a>,
    #[dtype(is = f32)]
    pub result2: Type<'a>,
    #[dtype(is = f32)]
    pub result3: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.another_two_result",
    results(
        result1,
        result2
    ),
    ods("kind" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: Some(&[
            1,
            2,
            3,
            4,
            5,
            6
        ])
    }),
    kinds(results = [
        K::Float,
        K::Float
    ])
)]
pub struct AnotherTwoResultOp<'a> {
    #[attr(int = "i64")]
    pub kind: MultiResultOpEnum,
    #[dtype(is = f32)]
    pub result1: Type<'a>,
    #[dtype(is = f32)]
    pub result2: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.any_attr_of_i32_str",
    ods("attr" = C::AnyOf(&[
        C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        C::Str
    ]))
)]
pub struct AnyAttrOfOp<'a> {
    pub attr: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.any_cond",
    results(results),
    traits(HasRecursiveMemoryEffects)
)]
pub struct AnyCondOp<'a> {
    pub region: RegionId,
    pub results: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.arg_and_res_have_fixed_element_types",
    results(res)
)]
pub struct ArgAndResHaveFixedElementTypesOp<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(y_ty)]
    pub y: ValueId,
    pub x_ty: Type<'a>,
    pub y_ty: Type<'a>,
    pub res: Type<'a>,
}

#[mlir::op(
    "test.array_of_attr_op",
    format = "`a` `=` $a `,` `b` `=` $b `,` `c` `=` $c attr-dict"
)]
pub struct ArrayOfAttrOp<'a> {
    #[attr(dialect = "test.array_of_ugly")]
    pub a: Attribute<'a>,
    #[attr(dialect = "test.array_of_ints")]
    pub b: Attribute<'a>,
    #[attr(dialect = "test.array_of_enums")]
    pub c: Attribute<'a>,
}

#[mlir::op(
    "test.block_names",
    format = "$body attr-dict-with-keyword"
)]
pub struct AsmBlockNameOp<'a> {
    pub body: RegionId,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.asm_dialect_interface_op",
    results(result)
)]
pub struct AsmDialectInterfaceOp<'a> {
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.asm_interface_op",
    results(
        first,
        middle_results,
        result2
    )
)]
pub struct AsmInterfaceOp<'a> {
    pub first: Type<'a>,
    pub middle_results: Vec<Type<'a>>,
    pub result2: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.attr_sized_operands",
    traits(AttrSizedOperandSegments)
)]
pub struct AttrSizedOperandOp<'a> {
    #[slot(a_ty)]
    pub a: Vec<ValueId>,
    #[slot(b_ty)]
    pub b: Vec<ValueId>,
    #[slot(c_ty)]
    pub c: ValueId,
    #[slot(d_ty)]
    pub d: Vec<ValueId>,
    #[dtype(is = i32)]
    pub a_ty: Type<'a>,
    #[dtype(is = i32)]
    pub b_ty: Type<'a>,
    #[dtype(is = i32)]
    pub c_ty: Type<'a>,
    #[dtype(is = i32)]
    pub d_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.attr_sized_results_compile_test",
    results(
        a,
        b,
        c
    ),
    segments = "results",
    traits(AttrSizedResultSegments)
)]
pub struct AttrSizedResultCompileTestOp<'a> {
    #[dtype(is = i32)]
    pub a: Vec<Type<'a>>,
    #[dtype(is = i32)]
    pub b: Type<'a>,
    #[dtype(is = i32)]
    pub c: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.attr_sized_results",
    results(
        a,
        b,
        c,
        d
    ),
    segments = "results",
    traits(AttrSizedResultSegments)
)]
pub struct AttrSizedResultOp<'a> {
    #[dtype(is = i32)]
    pub a: Vec<Type<'a>>,
    #[dtype(is = i32)]
    pub b: Vec<Type<'a>>,
    #[dtype(is = i32)]
    pub c: Type<'a>,
    #[dtype(is = i32)]
    pub d: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.attr_with_trait")]
pub struct AttrWithTraitOp<'a> {
    pub attr: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.blackhole")]
pub struct BlackHoleOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
}

#[mlir::op(
    "test.block_argument_name_from_type_interface",
    format = "$body attr-dict-with-keyword"
)]
pub struct BlockArgumentNameFromTypeInterfaceOp<'a> {
    pub body: RegionId,
}

#[mlir::op(
    "test.block_argument_name_from_type",
    format = "$body attr-dict-with-keyword"
)]
pub struct BlockArgumentNameFromTypeOp<'a> {
    pub body: RegionId,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.broadcastable",
    results(result),
    traits(ResultsBroadcastableShape),
    kinds(results = [K::Tensor])
)]
pub struct BroadcastableOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub operand_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

///
/// A buffer based operation, that uses memRefs as input and output.
#[mlir::op(
    "test.buffer_based",
    format = "`in` `(` $input`:` type($input) `)` `out` `(` $output`:` type($output) `)` attr-dict",
    effects(
        read(operand = 0),
        write(operand = 1)
    ),
    kinds(operands = [
        K::MemRef,
        K::MemRef
    ])
)]
pub struct BufferBasedOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(output_ty)]
    pub output: ValueId,
    pub input_ty: Type<'a>,
    pub output_ty: Type<'a>,
}

/// `test.call_with_segments`: test call op with segmented args
#[mlir::op(
    "test.call_with_segments",
    format = "$callee `(` $prefix `:` type($prefix) `)` `(` $args `:` type($args) `)` `(` $suffix `:` type($suffix) `)` attr-dict",
    traits(AttrSizedOperandSegments),
    ods("callee" = C::FlatSymbolRef)
)]
pub struct CallWithSegmentsOp<'a> {
    #[slot(prefix_ty)]
    pub prefix: Vec<ValueId>,
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[slot(suffix_ty)]
    pub suffix: Vec<ValueId>,
    pub callee: Attribute<'a>,
    pub prefix_ty: Vec<Type<'a>>,
    pub args_ty: Vec<Type<'a>>,
    pub suffix_ty: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.child",
    traits(HasParent = [ParentOp])
)]
pub struct ChildOp<'a> {
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.child_with_ancestor",
    traits(HasAncestor = ParentOp)
)]
pub struct ChildWithAncestor<'a> {
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.child_with_ancestor_one_of",
    traits(HasAncestor = ParentOp)
)]
pub struct ChildWithAncestorOneOf<'a> {
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.child_with_parent_one_of",
    traits(HasParent = [
        ParentOp,
        ParentOp1
    ])
)]
pub struct ChildWithParentOneOf<'a> {
}

///
/// Compare `lhs` and `rhs`. A remark is emitted which indicates whether the
/// specified comparison operator was proven to hold. The remark also indicates
/// whether the opposite comparison operator was proven to hold.
///
/// `var_operands` must have exactly two operands: one for the LHS operand and
/// one for the RHS operand. If `lhs_map` is specified, as many operands as
/// `lhs_map` has inputs are expected instead of the first operand. If `rhs_map`
/// is specified, as many operands as `rhs_map` has inputs are expected instead
/// of the second operand.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.compare",
    ods(
        "cmp" = C::Str,
        "compose" = C::Unit
    )
)]
pub struct CompareOp<'a> {
    #[slot(var_operands_ty)]
    pub var_operands: Vec<ValueId>,
    pub cmp: Option<Attribute<'a>>,
    pub lhs_map: Option<Attribute<'a>>,
    pub rhs_map: Option<Attribute<'a>>,
    pub compose: bool,
    #[dtype(is = index)]
    pub var_operands_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.complex_f64",
    results(result)
)]
pub struct ComplexOp<'a> {
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.complex_f64_tensor",
    results(result),
    kinds(results = [K::Tensor])
)]
pub struct ComplexTensorOp<'a> {
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.conditional_side_effect_op",
    results(result),
    effects(custom),
    ods("has_effects" = C::Bool)
)]
pub struct ConditionalSideEffectOp<'a> {
    pub has_effects: Attribute<'a>,
    pub result: Type<'a>,
}

///
/// Op used to test conditional speculation.  This op can be speculatively
/// executed if the input to it is an `arith.constant`.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.conditionally_speculatable_op",
    results(result),
    traits(ConditionallySpeculatable),
    effects(),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct ConditionallySpeculatableOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(is = i32)]
    pub input_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.confined_dense_array_attr",
    ods(
        "emptyattr" = C::DenseArray {
            elem: Elem::Int(16),
            order: Some(Order::Increasing),
            min: None
        },
        "i32attr" = C::DenseArray {
            elem: Elem::Int(32),
            order: Some(Order::NonDecreasing),
            min: None
        },
        "i64attr" = C::DenseArray {
            elem: Elem::Int(64),
            order: Some(Order::Increasing),
            min: None
        }
    )
)]
pub struct ConfinedDenseArrayAttrOp<'a> {
    #[attr(dense = "i16")]
    pub emptyattr: Attribute<'a>,
    #[attr(dense = "i32")]
    pub i32attr: Attribute<'a>,
    #[attr(dense = "i64")]
    pub i64attr: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.conversion_call_op",
    results(result),
    ods("callee" = C::SymbolRef)
)]
pub struct ConversionCallOp<'a> {
    #[slot(arg_operands_ty)]
    pub arg_operands: Vec<ValueId>,
    pub callee: Attribute<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub arg_operands_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "test.conversion_func_op",
    ods(
        "sym_name" = C::Str,
        "function_type" = C::Type(Some(TypeOf::Function)),
        "sym_visibility" = C::Str
    )
)]
pub struct ConversionFuncOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub function_type: Attribute<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub sym_visibility: Option<Attribute<'a>>,
    pub body: RegionId,
}

#[mlir::op(
    "test.convert_block_args",
    format = "$val (`is_legal` $is_legal^)? (`duplicate` $duplicate^)? (`replace_with_operand` $replace_with_operand^)? $body attr-dict `:` functional-type($val,)",
    traits(SingleBlock),
    ods(
        "is_legal" = C::Unit,
        "replace_with_operand" = C::Unit,
        "duplicate" = C::Unit
    )
)]
pub struct ConvertBlockArgsOp<'a> {
    #[slot(val_ty)]
    pub val: Vec<ValueId>,
    pub is_legal: bool,
    pub replace_with_operand: bool,
    pub duplicate: bool,
    pub body: RegionId,
    pub val_ty: Vec<Type<'a>>,
}

///
/// Represents a copy operation.
#[mlir::op(
    "test.copy",
    format = "`(` $source `,` $target `)` `:` `(` type($source) `,` type($target) `)` attr-dict",
    effects(
        read(operand = 0),
        write(operand = 1)
    )
)]
pub struct CopyOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(target_ty)]
    pub target: ValueId,
    pub source_ty: Type<'a>,
    pub target_ty: Type<'a>,
}

///
/// Test printing/parsing of dimension list attribute.
#[mlir::op(
    "test.custom_dimension_list_attr",
    format = "`dimension_list` `=` custom<DimensionList>($dimension_list) attr-dict",
    ods("dimension_list" = C::DenseArray {
        elem: Elem::Int(64),
        order: None,
        min: None
    })
)]
pub struct CustomDimensionListAttrOp<'a> {
    #[attr(dense = "i64")]
    pub dimension_list: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.custom_result_name",
    results(r),
    asm_names = super::test_ops::custom_names
)]
pub struct CustomResultsNameOp<'a> {
    #[slot(optional_ty)]
    pub optional: Vec<ValueId>,
    pub names: Attribute<'a>,
    pub optional_ty: Vec<Type<'a>>,
    pub r: Vec<Type<'a>>,
}

/// `test.data_layout_query`: A token op recognized by data layout query test pass
///
/// The data layout query pass pattern-matches this op and attaches to it an
/// array attribute containing the result of data layout query of the result
/// type of this op.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.data_layout_query",
    results(res)
)]
pub struct DataLayoutQueryOp<'a> {
    pub res: Type<'a>,
}

#[mlir::op(
    "test.default_dialect",
    format = "$body attr-dict-with-keyword"
)]
pub struct DefaultDialectOp<'a> {
    pub body: RegionId,
}

#[mlir::op(
    "test.dense_array_attr",
    format = "`i1attr` `=` $i1attr `i8attr` `=` $i8attr `i16attr` `=` $i16attr `i32attr` `=` $i32attr `i64attr` `=` $i64attr `f32attr` `=` $f32attr `f64attr` `=` $f64attr `emptyattr` `=` $emptyattr attr-dict",
    ods(
        "i1attr" = C::DenseArray {
            elem: Elem::Int(1),
            order: None,
            min: None
        },
        "i8attr" = C::DenseArray {
            elem: Elem::Int(8),
            order: None,
            min: None
        },
        "i16attr" = C::DenseArray {
            elem: Elem::Int(16),
            order: None,
            min: None
        },
        "i32attr" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: None
        },
        "i64attr" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "f32attr" = C::DenseArray {
            elem: Elem::Float(32),
            order: None,
            min: None
        },
        "f64attr" = C::DenseArray {
            elem: Elem::Float(64),
            order: None,
            min: None
        },
        "emptyattr" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: None
        }
    )
)]
pub struct DenseArrayAttrOp<'a> {
    #[attr(dense = "i1")]
    pub i1attr: Attribute<'a>,
    #[attr(dense = "i8")]
    pub i8attr: Attribute<'a>,
    #[attr(dense = "i16")]
    pub i16attr: Attribute<'a>,
    #[attr(dense = "i32")]
    pub i32attr: Attribute<'a>,
    #[attr(dense = "i64")]
    pub i64attr: Attribute<'a>,
    #[attr(dense = "f32")]
    pub f32attr: Attribute<'a>,
    #[attr(dense = "f64")]
    pub f64attr: Attribute<'a>,
    #[attr(dense = "i32")]
    pub emptyattr: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.confined_non_negative_attr",
    ods(
        "i8attr" = C::DenseArray {
            elem: Elem::Int(8),
            order: None,
            min: Some(0)
        },
        "i16attr" = C::DenseArray {
            elem: Elem::Int(16),
            order: None,
            min: Some(0)
        },
        "i32attr" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: Some(0)
        },
        "i64attr" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: Some(0)
        },
        "emptyattr" = C::DenseArray {
            elem: Elem::Int(16),
            order: None,
            min: Some(0)
        }
    )
)]
pub struct DenseArrayNonNegativeOp<'a> {
    #[attr(dense = "i8")]
    pub i8attr: Attribute<'a>,
    #[attr(dense = "i16")]
    pub i16attr: Attribute<'a>,
    #[attr(dense = "i32")]
    pub i32attr: Attribute<'a>,
    #[attr(dense = "i64")]
    pub i64attr: Attribute<'a>,
    #[attr(dense = "f32")]
    pub f32attr: Attribute<'a>,
    #[attr(dense = "f64")]
    pub f64attr: Attribute<'a>,
    #[attr(dense = "i16")]
    pub emptyattr: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.confined_strictly_positive_attr",
    ods(
        "i8attr" = C::DenseArray {
            elem: Elem::Int(8),
            order: None,
            min: Some(1)
        },
        "i16attr" = C::DenseArray {
            elem: Elem::Int(16),
            order: None,
            min: Some(1)
        },
        "i32attr" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: Some(1)
        },
        "i64attr" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: Some(1)
        },
        "emptyattr" = C::DenseArray {
            elem: Elem::Int(16),
            order: None,
            min: Some(1)
        }
    )
)]
pub struct DenseArrayStrictlyPositiveAttrOp<'a> {
    #[attr(dense = "i8")]
    pub i8attr: Attribute<'a>,
    #[attr(dense = "i16")]
    pub i16attr: Attribute<'a>,
    #[attr(dense = "i32")]
    pub i32attr: Attribute<'a>,
    #[attr(dense = "i64")]
    pub i64attr: Attribute<'a>,
    #[attr(dense = "f32")]
    pub f32attr: Attribute<'a>,
    #[attr(dense = "f64")]
    pub f64attr: Attribute<'a>,
    #[attr(dense = "i16")]
    pub emptyattr: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.derived_type_attr",
    results(output),
    kinds(results = [K::Tensor])
)]
pub struct DerivedTypeAttrOp<'a> {
    pub output: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.elementwise_mappable",
    results(result),
    traits(
        Elementwise,
        Scalarizable,
        Tensorizable,
        Vectorizable
    )
)]
pub struct ElementwiseMappableOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub operand_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.float_attrs")]
pub struct FloatAttrOp<'a> {
    pub float_attr: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.float_elements_attr",
    ods(
        "scalar_f32_attr" = C::Elements {
            elem: Elem::Float(32),
            shape: Some(&[2])
        },
        "tensor_f64_attr" = C::Elements {
            elem: Elem::Float(64),
            shape: Some(&[
                4,
                8
            ])
        }
    )
)]
pub struct FloatElementsAttrOp<'a> {
    pub scalar_f32_attr: Attribute<'a>,
    pub tensor_f64_attr: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.fold_to_call_op",
    ods("callee" = C::FlatSymbolRef)
)]
pub struct FoldToCallOp<'a> {
    pub callee: Attribute<'a>,
}

///
/// A pure operation that takes a buffer and returns a buffer. This op does not
/// have any side effects, so it cannot allocate or read a buffer from memory.
/// It must return the input buffer (or a view thereof). This op purposely does
/// does not implement any interface.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.forward_buffer",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::MemRef],
        results = [K::MemRef]
    )
)]
pub struct ForwardBufferOp<'a> {
    #[slot(buffer_ty)]
    pub buffer: ValueId,
    pub buffer_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.four_equals_five")]
pub struct FourEqualsFive<'a> {
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.functional_region_op",
    results(result)
)]
pub struct FunctionalRegionOp<'a> {
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub body: RegionId,
    pub result: Type<'a>,
}

///
/// Test op that returns a specified element of the tuple.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.get_tuple_element",
    results(result),
    ods("index" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct GetTupleElementOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[attr(int = "i32")]
    pub index: Attribute<'a>,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

/// `test.graph_region`: operation with a graph region
///
/// Test op that defines a graph region.
#[mlir::op(
    "test.graph_region",
    format = "attr-dict-with-keyword $region"
)]
pub struct GraphRegionOp<'a> {
    pub region: RegionId,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.i32ElementsAttr",
    ods("attr" = C::Elements {
        elem: Elem::Int(32),
        shape: None
    })
)]
pub struct I32ElementsAttrOp<'a> {
    pub attr: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.i32_enum_attr",
    results(val),
    ods("attr" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: Some(&[
            5,
            10,
            2147483648,
            4294967295
        ])
    }),
    kinds(results = [K::Integer])
)]
pub struct I32EnumAttrOp<'a> {
    pub attr: Attribute<'a>,
    #[dtype(is = i32)]
    pub val: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.i64_enum_attr",
    results(val),
    ods("attr" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: Some(&[
            5,
            10,
            4294967296
        ])
    }),
    kinds(results = [K::Integer])
)]
pub struct I64EnumAttrOp<'a> {
    pub attr: Attribute<'a>,
    #[dtype(is = i32)]
    pub val: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.illegal_op_a",
    results(result),
    kinds(results = [K::Integer])
)]
pub struct ILLegalOpA<'a> {
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.illegal_op_b",
    results(result),
    kinds(results = [K::Integer])
)]
pub struct ILLegalOpB<'a> {
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.illegal_op_c",
    results(result),
    kinds(results = [K::Integer])
)]
pub struct ILLegalOpC<'a> {
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.illegal_op_d",
    results(result),
    kinds(results = [K::Integer])
)]
pub struct ILLegalOpD<'a> {
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.illegal_op_e",
    results(result),
    kinds(results = [K::Integer])
)]
pub struct ILLegalOpE<'a> {
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.illegal_op_f",
    results(result),
    kinds(results = [K::Integer])
)]
pub struct ILLegalOpF<'a> {
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.illegal_op_g",
    results(result),
    kinds(results = [K::Integer])
)]
pub struct ILLegalOpG<'a> {
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.if_first_operand_is_none_then_so_is_second")]
pub struct IfFirstOperandIsNoneThenSoIsSecond<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(y_ty)]
    pub y: ValueId,
    pub x_ty: Type<'a>,
    pub y_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.illegal_op_terminator",
    traits(IsTerminator)
)]
pub struct IllegalOpTerminator<'a> {
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.illegal_op_with_region")]
pub struct IllegalOpWithRegion<'a> {
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.illegal_op_with_region_anchor")]
pub struct IllegalOpWithRegionAnchor<'a> {
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.indexElementsAttr",
    ods("attr" = C::Elements {
        elem: Elem::Index,
        shape: None
    })
)]
pub struct IndexElementsAttrOp<'a> {
    pub attr: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.int_attrs",
    ods(
        "any_i32_attr" = C::Int {
            width: 32,
            sign: Sign::Any,
            min: None,
            cases: None
        },
        "index_attr" = C::Index,
        "ui32_attr" = C::Int {
            width: 32,
            sign: Sign::Unsigned,
            min: None,
            cases: None
        },
        "si32_attr" = C::Int {
            width: 32,
            sign: Sign::Signed,
            min: None,
            cases: None
        }
    )
)]
pub struct IntAttrOp<'a> {
    pub any_i32_attr: Attribute<'a>,
    #[attr(int = "index")]
    pub index_attr: Attribute<'a>,
    pub ui32_attr: Attribute<'a>,
    pub si32_attr: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.int_elements_attr",
    ods(
        "any_i32_attr" = C::Elements {
            elem: Elem::AnyInt(32),
            shape: None
        },
        "i32_attr" = C::Elements {
            elem: Elem::Int(32),
            shape: None
        }
    )
)]
pub struct IntElementsAttrOp<'a> {
    pub any_i32_attr: Attribute<'a>,
    pub i32_attr: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.int_types",
    results(
        any_i16,
        si32,
        ui64,
        any_int
    ),
    kinds(results = [
        K::Any,
        K::Integer,
        K::Integer,
        K::Integer
    ])
)]
pub struct IntTypesOp<'a> {
    pub any_i16: Type<'a>,
    #[dtype(is = si32)]
    pub si32: Type<'a>,
    #[dtype(is = ui64)]
    pub ui64: Type<'a>,
    pub any_int: Type<'a>,
}

/// `test.isolated_graph_region`: isolated from above operation with a graph region
///
/// Test op that defines a graph region which is isolated from above.
#[mlir::op(
    "test.isolated_graph_region",
    format = "attr-dict-with-keyword $region",
    traits(IsIsolatedFromAbove)
)]
pub struct IsolatedGraphRegionOp<'a> {
    pub region: RegionId,
}

#[mlir::op(
    "test.isolated_one_region_op",
    format = "attr-dict-with-keyword $operands $my_region `:` type($operands) `->` type($results)",
    results(results),
    traits(IsIsolatedFromAbove)
)]
pub struct IsolatedOneRegionOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub my_region: RegionId,
    pub operands_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

/// `test.isolated_region`: isolated region operation
///
/// Test op with an isolated region, to test passthrough region arguments. Each
/// argument is of index type.
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "test.isolated_region",
    traits(IsIsolatedFromAbove),
    kinds(operands = [K::Index])
)]
pub struct IsolatedRegionOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub region: RegionId,
    #[dtype(is = index)]
    pub operand_ty: Type<'a>,
}

#[mlir::op(
    "test.isolated_regions",
    format = "attr-dict-with-keyword $regions",
    traits(IsIsolatedFromAbove)
)]
pub struct IsolatedRegionsOp<'a> {
    pub regions: Vec<RegionId>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.legal_op_a",
    results(result),
    ods("status" = C::Str),
    kinds(results = [K::Integer])
)]
pub struct LegalOpA<'a> {
    pub status: Attribute<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.legal_op_b",
    results(result),
    kinds(results = [K::Integer])
)]
pub struct LegalOpB<'a> {
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.legal_op_c",
    results(result),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct LegalOpC<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.legal_op_d")]
pub struct LegalOpD<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
}

#[mlir::op(
    "test.less_than",
    format = "$lhs `,` $rhs attr-dict `:` functional-type($lhs $rhs, $result)",
    results(result),
    traits(SameOperandsAndResultShape),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor
        ],
        results = [K::Tensor]
    )
)]
pub struct LessThanOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op(
    "test.loop_block",
    format = "$init `:` functional-type($init, $floatResult) $body attr-dict-with-keyword",
    results(float_result),
    traits(HasRecursiveMemoryEffects),
    kinds(
        operands = [K::Integer],
        results = [K::Float]
    )
)]
pub struct LoopBlockOp<'a> {
    #[slot(init_ty)]
    pub init: ValueId,
    pub body: RegionId,
    #[dtype(is = i32)]
    pub init_ty: Type<'a>,
    #[dtype(name = "floatResult", is = f32)]
    pub float_result: Type<'a>,
}

#[mlir::op(
    "test.loop_block_term",
    format = "`iter` $nextIterArg `exit` $exitArg attr-dict",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects(),
    kinds(operands = [
        K::Integer,
        K::Float
    ])
)]
pub struct LoopBlockTerminatorOp<'a> {
    #[slot(next_iter_arg_ty, name = "nextIterArg")]
    pub next_iter_arg: ValueId,
    #[slot(exit_arg_ty, name = "exitArg")]
    pub exit_arg: ValueId,
    #[dtype(is = i32)]
    pub next_iter_arg_ty: Type<'a>,
    #[dtype(is = f32)]
    pub exit_arg_ty: Type<'a>,
}

///
/// Test op that creates a tuple value from a list of values.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.make_tuple",
    results(result)
)]
pub struct MakeTupleOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub inputs_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.many_arguments",
    ods(
        "attr1" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "attr2" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "attr3" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "attr4" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "attr5" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "attr6" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "attr7" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "attr8" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "attr9" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    kinds(operands = [
        K::Integer,
        K::Integer,
        K::Integer,
        K::Integer,
        K::Integer,
        K::Integer,
        K::Integer,
        K::Integer,
        K::Integer
    ])
)]
pub struct ManyArgsOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[slot(input3_ty)]
    pub input3: ValueId,
    #[slot(input4_ty)]
    pub input4: ValueId,
    #[slot(input5_ty)]
    pub input5: ValueId,
    #[slot(input6_ty)]
    pub input6: ValueId,
    #[slot(input7_ty)]
    pub input7: ValueId,
    #[slot(input8_ty)]
    pub input8: ValueId,
    #[slot(input9_ty)]
    pub input9: ValueId,
    #[attr(int = "i64")]
    pub attr1: Attribute<'a>,
    #[attr(int = "i64")]
    pub attr2: Attribute<'a>,
    #[attr(int = "i64")]
    pub attr3: Attribute<'a>,
    #[attr(int = "i64")]
    pub attr4: Attribute<'a>,
    #[attr(int = "i64")]
    pub attr5: Attribute<'a>,
    #[attr(int = "i64")]
    pub attr6: Attribute<'a>,
    #[attr(int = "i64")]
    pub attr7: Attribute<'a>,
    #[attr(int = "i64")]
    pub attr8: Attribute<'a>,
    #[attr(int = "i64")]
    pub attr9: Attribute<'a>,
    #[dtype(is = i32)]
    pub input1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input2_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input3_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input4_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input5_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input6_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input7_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input8_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input9_ty: Type<'a>,
}

/// `test.many_regions`: operation created with move-only objects
///
/// Test op with multiple regions with a `create` function that
/// takes parameters containing move-only objects.
///
/// Generic form only (no assembly format).
#[mlir::op("test.many_regions")]
pub struct ManyRegionsOp<'a> {
    pub regions: Vec<RegionId>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.mixed_normal_variadic_operand",
    segments = "none"
)]
pub struct MixedNormalVariadicOperandOp<'a> {
    #[slot(input1_ty)]
    pub input1: Vec<ValueId>,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[slot(input3_ty)]
    pub input3: Vec<ValueId>,
    pub input1_ty: Vec<Type<'a>>,
    pub input2_ty: Type<'a>,
    pub input3_ty: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.mixed_normal_variadic_result",
    results(
        output1,
        output2,
        output3
    )
)]
pub struct MixedNormalVariadicResults<'a> {
    pub output1: Vec<Type<'a>>,
    pub output2: Type<'a>,
    pub output3: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.mixed_variadic_in_out_i32",
    results(output),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct MixedVOperandInOutI32Op<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(is = i32)]
    pub input_ty: Type<'a>,
    #[dtype(is = i32)]
    pub output: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.mixed_variadic_in1",
    segments = "none"
)]
pub struct MixedVOperandOp1<'a> {
    #[slot(input1_ty)]
    pub input1: Vec<ValueId>,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[slot(input3_ty)]
    pub input3: Vec<ValueId>,
    #[dtype(is = i32)]
    pub input1_ty: Type<'a>,
    #[dtype(is = f32)]
    pub input2_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input3_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.mixed_variadic_in2",
    segments = "none"
)]
pub struct MixedVOperandOp2<'a> {
    #[slot(input1_ty)]
    pub input1: Vec<ValueId>,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[slot(input3_ty)]
    pub input3: Vec<ValueId>,
    #[dtype(is = i32)]
    pub input1_ty: Type<'a>,
    #[dtype(is = f32)]
    pub input2_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input3_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.mixed_variadic_in3",
    results(result),
    segments = "none",
    ods("count" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(results = [K::Integer])
)]
pub struct MixedVOperandOp3<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: Vec<ValueId>,
    #[slot(input3_ty)]
    pub input3: Vec<ValueId>,
    #[attr(int = "i32")]
    pub count: Attribute<'a>,
    #[dtype(is = i32)]
    pub input1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input2_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input3_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.mixed_variadic_in4",
    ods("attr1" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct MixedVOperandOp4<'a> {
    #[slot(input1_ty)]
    pub input1: Vec<ValueId>,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[attr(int = "i32")]
    pub attr1: Attribute<'a>,
    #[dtype(is = i32)]
    pub input1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input2_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.mixed_variadic_in5",
    ods(
        "attr1" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "pattern_name" = C::Str
    ),
    kinds(operands = [
        K::Integer,
        K::Integer,
        K::Integer
    ])
)]
pub struct MixedVOperandOp5<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[slot(input3_ty)]
    pub input3: ValueId,
    #[attr(int = "i32")]
    pub attr1: Attribute<'a>,
    pub pattern_name: Attribute<'a>,
    #[dtype(is = i32)]
    pub input1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input2_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input3_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.mixed_variadic_in6",
    segments = "none",
    ods("attr1" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct MixedVOperandOp6<'a> {
    #[slot(input1_ty)]
    pub input1: Vec<ValueId>,
    #[slot(input2_ty)]
    pub input2: Vec<ValueId>,
    #[attr(int = "i32")]
    pub attr1: Attribute<'a>,
    #[dtype(is = i32)]
    pub input1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input2_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.mixed_variadic_optional_in7",
    traits(AttrSizedOperandSegments),
    ods("attr1" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct MixedVOperandOp7<'a> {
    #[slot(input1_ty)]
    pub input1: Vec<ValueId>,
    #[slot(input2_ty)]
    pub input2: Vec<ValueId>,
    #[attr(int = "i32")]
    pub attr1: Attribute<'a>,
    #[dtype(is = i32)]
    pub input1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input2_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.mixed_variadic_out1",
    results(
        output1,
        output2,
        output3
    )
)]
pub struct MixedVResultOp1<'a> {
    #[dtype(is = i32)]
    pub output1: Vec<Type<'a>>,
    #[dtype(is = f32)]
    pub output2: Type<'a>,
    #[dtype(is = i32)]
    pub output3: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.mixed_variadic_out2",
    results(
        output1,
        output2,
        output3
    )
)]
pub struct MixedVResultOp2<'a> {
    #[dtype(is = i32)]
    pub output1: Vec<Type<'a>>,
    #[dtype(is = f32)]
    pub output2: Type<'a>,
    #[dtype(is = i32)]
    pub output3: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.mixed_variadic_out3",
    results(
        output1,
        output2,
        output3
    ),
    ods("count" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct MixedVResultOp3<'a> {
    #[attr(int = "i32")]
    pub count: Attribute<'a>,
    #[dtype(is = i32)]
    pub output1: Type<'a>,
    #[dtype(is = i32)]
    pub output2: Vec<Type<'a>>,
    #[dtype(is = i32)]
    pub output3: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.multi_tensor_rank_of",
    kinds(operands = [K::Tensor])
)]
pub struct MultiTensorRankOf<'a> {
    #[slot(arg0_ty)]
    pub arg0: ValueId,
    pub arg0_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.nd_tensor_of",
    kinds(operands = [
        K::Tensor,
        K::Tensor,
        K::Tensor,
        K::Tensor,
        K::Tensor
    ])
)]
pub struct NDTensorOfOp<'a> {
    #[slot(arg0_ty)]
    pub arg0: ValueId,
    #[slot(arg1_ty)]
    pub arg1: ValueId,
    #[slot(arg2_ty)]
    pub arg2: ValueId,
    #[slot(arg3_ty)]
    pub arg3: ValueId,
    #[slot(arg4_ty)]
    pub arg4: ValueId,
    pub arg0_ty: Type<'a>,
    pub arg1_ty: Type<'a>,
    pub arg2_ty: Type<'a>,
    pub arg3_ty: Type<'a>,
    pub arg4_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.nested_tuple_32_bit",
    results(result)
)]
pub struct NestedTupleOp<'a> {
    pub result: Type<'a>,
}

///
/// Op used to test conditional speculation.  This op can never be
/// speculatively executed.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.never_speculatable_op",
    results(result),
    traits(ConditionallySpeculatable),
    kinds(results = [K::Integer])
)]
pub struct NeverSpeculatableOp<'a> {
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.non_negative_int_attr",
    ods(
        "i32attr" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: Some(0),
            cases: None
        },
        "i64attr" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: Some(0),
            cases: None
        }
    )
)]
pub struct NonNegIntAttrOp<'a> {
    #[attr(int = "i32")]
    pub i32attr: Attribute<'a>,
    #[attr(int = "i64")]
    pub i64attr: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.one_i32_out",
    results(result),
    kinds(results = [K::Integer])
)]
pub struct OneI32ResultOp<'a> {
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.one_region_op")]
pub struct OneRegionOp<'a> {
    pub region: RegionId,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.one_region_with_operands_op")]
pub struct OneRegionWithOperandsOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub region: RegionId,
    pub operands_ty: Vec<Type<'a>>,
}

///
/// Op that has one region and recursive side effects. The
/// RegionBranchOpInterface is not implemented on this op.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.one_region_with_recursive_memory_effects",
    results(result),
    traits(HasRecursiveMemoryEffects)
)]
pub struct OneRegionWithRecursiveMemoryEffectsOp<'a> {
    pub body: RegionId,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.one_result1",
    results(result1),
    ods("kind" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: Some(&[
            1,
            2,
            3,
            4,
            5,
            6
        ])
    }),
    kinds(results = [K::Float])
)]
pub struct OneResultOp1<'a> {
    #[attr(int = "i64")]
    pub kind: MultiResultOpEnum,
    #[dtype(is = f32)]
    pub result1: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.one_result2",
    results(result1),
    ods("kind" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: Some(&[
            1,
            2,
            3,
            4,
            5,
            6
        ])
    }),
    kinds(results = [K::Integer])
)]
pub struct OneResultOp2<'a> {
    #[attr(int = "i64")]
    pub kind: MultiResultOpEnum,
    #[dtype(is = i32)]
    pub result1: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.one_result3",
    results(result1),
    kinds(
        operands = [K::Float],
        results = [K::Integer]
    )
)]
pub struct OneResultOp3<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = f32)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result1: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.one_to_two",
    results(
        result0,
        result1
    ),
    kinds(
        operands = [K::Integer],
        results = [
            K::Integer,
            K::Integer
        ]
    )
)]
pub struct OneToTwo<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result0: Type<'a>,
    pub result1: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.one_variadic_out_one_variadic_in1",
    results(result)
)]
pub struct OneVResOneVOperandOp1<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.one_variadic_out_one_variadic_in2",
    results(result)
)]
pub struct OneVResOneVOperandOp2<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_a",
    results(result),
    ods("attr" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct OpA<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[attr(int = "i32")]
    pub attr: Attribute<'a>,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.all_attr_constraint_of1",
    results(result),
    kinds(results = [K::Integer])
)]
pub struct OpAllAttrConstraint1<'a> {
    pub attr: Attribute<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.all_attr_constraint_of2",
    results(result),
    kinds(results = [K::Integer])
)]
pub struct OpAllAttrConstraint2<'a> {
    pub attr: Attribute<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.match_op_attribute1",
    results(result),
    ods(
        "required_attr" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "optional_attr" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "default_valued_attr" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "more_attr" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    kinds(results = [K::Integer])
)]
pub struct OpAttrMatch1<'a> {
    #[attr(int = "i32")]
    pub required_attr: Attribute<'a>,
    #[attr(int = "i32")]
    pub optional_attr: Option<Attribute<'a>>,
    #[attr(int = "i32", default = "42")]
    pub default_valued_attr: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub more_attr: Attribute<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.match_op_attribute2",
    results(result),
    ods(
        "required_attr" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "optional_attr" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "default_valued_attr" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "more_attr" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    kinds(results = [K::Integer])
)]
pub struct OpAttrMatch2<'a> {
    #[attr(int = "i32")]
    pub required_attr: Attribute<'a>,
    #[attr(int = "i32")]
    pub optional_attr: Option<Attribute<'a>>,
    #[attr(int = "i32", default = "42")]
    pub default_valued_attr: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub more_attr: Attribute<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.match_op_attribute3",
    results(result),
    ods("attr" = C::Unit),
    kinds(results = [K::Integer])
)]
pub struct OpAttrMatch3<'a> {
    pub attr: bool,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.match_op_attribute4",
    results(result),
    ods(
        "attr1" = C::Unit,
        "attr2" = C::Unit
    ),
    kinds(results = [K::Integer])
)]
pub struct OpAttrMatch4<'a> {
    pub attr1: bool,
    pub attr2: bool,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_b",
    results(result),
    ods("attr" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct OpB<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[attr(int = "i32")]
    pub attr: Attribute<'a>,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_c",
    results(result),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct OpC<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_crash_long",
    results(result),
    kinds(
        operands = [
            K::Integer,
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    )
)]
pub struct OpCrashLong<'a> {
    #[slot(operand0_ty)]
    pub operand0: ValueId,
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand2_ty)]
    pub operand2: ValueId,
    #[dtype(is = i32)]
    pub operand0_ty: Type<'a>,
    #[dtype(is = i32)]
    pub operand1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub operand2_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_crash_short",
    results(result),
    kinds(results = [K::Integer])
)]
pub struct OpCrashShort<'a> {
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_d",
    results(result),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct OpD<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_e",
    results(result),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct OpE<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_f",
    results(result),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct OpF<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

/// `test.op_funcref`: Test op with a reference to a function symbol
///
/// The "test.op_funcref" is a test op with a reference to a function symbol.
///
/// Generic form only (no assembly format).
#[mlir::op("test.op_funcref")]
pub struct OpFuncRef<'a> {
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_g",
    results(result),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct OpG<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_h",
    kinds(operands = [K::Integer])
)]
pub struct OpH<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_i",
    kinds(operands = [K::Integer])
)]
pub struct OpI<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.interleaved_operand_attr1",
    ods(
        "attr1" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "attr2" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    kinds(operands = [
        K::Integer,
        K::Integer
    ])
)]
pub struct OpInterleavedOperandAttribute1<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[attr(int = "i64")]
    pub attr1: Attribute<'a>,
    #[attr(int = "i64")]
    pub attr2: Attribute<'a>,
    #[dtype(is = i32)]
    pub input1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input2_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.interleaved_operand_attr2",
    ods(
        "attr1" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "attr2" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    kinds(operands = [
        K::Integer,
        K::Integer
    ])
)]
pub struct OpInterleavedOperandAttribute2<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[attr(int = "i64")]
    pub attr1: Attribute<'a>,
    #[attr(int = "i64")]
    pub attr2: Attribute<'a>,
    #[dtype(is = i32)]
    pub input1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input2_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_j",
    results(result),
    kinds(results = [K::Integer])
)]
pub struct OpJ<'a> {
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_k",
    results(result),
    kinds(results = [K::Integer])
)]
pub struct OpK<'a> {
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_m",
    results(result),
    ods("optional_attr" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct OpM<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[attr(int = "i32")]
    pub optional_attr: Option<Attribute<'a>>,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_n",
    results(result),
    kinds(
        operands = [
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    )
)]
pub struct OpN<'a> {
    #[slot(operand0_ty)]
    pub operand0: ValueId,
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[dtype(is = i32)]
    pub operand0_ty: Type<'a>,
    #[dtype(is = i32)]
    pub operand1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.native_code_call1",
    results(result),
    ods(
        "choice" = C::Bool,
        "attr1" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "attr2" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    kinds(
        operands = [
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    )
)]
pub struct OpNativeCodeCall1<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    pub choice: Attribute<'a>,
    #[attr(int = "i64")]
    pub attr1: Attribute<'a>,
    #[attr(int = "i64")]
    pub attr2: Attribute<'a>,
    #[dtype(is = i32)]
    pub input1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input2_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.native_code_call2",
    results(result),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct OpNativeCodeCall2<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub attr: Attribute<'a>,
    #[dtype(is = i32)]
    pub input_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.native_code_call3",
    results(result),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct OpNativeCodeCall3<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(is = i32)]
    pub input_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.native_code_call4",
    results(
        output1,
        output2
    ),
    kinds(results = [
        K::Integer,
        K::Integer
    ])
)]
pub struct OpNativeCodeCall4<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub input1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub output1: Type<'a>,
    #[dtype(is = i32)]
    pub output2: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.native_code_call5",
    results(
        output1,
        output2
    ),
    kinds(
        operands = [
            K::Integer,
            K::Integer
        ],
        results = [
            K::Integer,
            K::Integer
        ]
    )
)]
pub struct OpNativeCodeCall5<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[dtype(is = i32)]
    pub input1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input2_ty: Type<'a>,
    #[dtype(is = i32)]
    pub output1: Type<'a>,
    #[dtype(is = i32)]
    pub output2: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.native_code_call6",
    results(
        output1,
        output2
    ),
    kinds(
        operands = [
            K::Integer,
            K::Integer
        ],
        results = [
            K::Integer,
            K::Integer
        ]
    )
)]
pub struct OpNativeCodeCall6<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[dtype(is = i32)]
    pub input1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input2_ty: Type<'a>,
    #[dtype(is = i32)]
    pub output1: Type<'a>,
    #[dtype(is = i32)]
    pub output2: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.native_code_call7",
    results(result),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct OpNativeCodeCall7<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(is = i32)]
    pub input_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_nonnorm",
    kinds(operands = [
        K::MemRef,
        K::MemRef
    ])
)]
pub struct OpNonNorm<'a> {
    #[slot(x_ty, name = "X")]
    pub x: ValueId,
    #[slot(y_ty, name = "Y")]
    pub y: ValueId,
    pub x_ty: Type<'a>,
    pub y_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_norm",
    traits(MemRefsNormalizable),
    kinds(operands = [
        K::MemRef,
        K::MemRef
    ])
)]
pub struct OpNorm<'a> {
    #[slot(x_ty, name = "X")]
    pub x: ValueId,
    #[slot(y_ty, name = "Y")]
    pub y: ValueId,
    pub x_ty: Type<'a>,
    pub y_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_norm_ret",
    results(
        y,
        z
    ),
    traits(MemRefsNormalizable),
    kinds(
        operands = [K::MemRef],
        results = [
            K::MemRef,
            K::MemRef
        ]
    )
)]
pub struct OpNormRet<'a> {
    #[slot(x_ty, name = "X")]
    pub x: ValueId,
    pub x_ty: Type<'a>,
    pub y: Type<'a>,
    pub z: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_o",
    results(result),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct OpO<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_p",
    results(result),
    kinds(
        operands = [
            K::Integer,
            K::Integer,
            K::Integer,
            K::Integer,
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    )
)]
pub struct OpP<'a> {
    #[slot(operand0_ty)]
    pub operand0: ValueId,
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand2_ty)]
    pub operand2: ValueId,
    #[slot(operand3_ty)]
    pub operand3: ValueId,
    #[slot(operand4_ty)]
    pub operand4: ValueId,
    #[slot(operand5_ty)]
    pub operand5: ValueId,
    #[dtype(is = i32)]
    pub operand0_ty: Type<'a>,
    #[dtype(is = i32)]
    pub operand1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub operand2_ty: Type<'a>,
    #[dtype(is = i32)]
    pub operand3_ty: Type<'a>,
    #[dtype(is = i32)]
    pub operand4_ty: Type<'a>,
    #[dtype(is = i32)]
    pub operand5_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_q",
    results(result)
)]
pub struct OpQ<'a> {
    #[slot(operand0_ty)]
    pub operand0: ValueId,
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    pub operand0_ty: Type<'a>,
    pub operand1_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_r",
    results(result),
    kinds(
        operands = [
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    )
)]
pub struct OpR<'a> {
    #[slot(operand0_ty)]
    pub operand0: ValueId,
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    pub operand0_ty: Type<'a>,
    pub operand1_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_s",
    results(result),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct OpS<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub value: Attribute<'a>,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.symbol_binding_a",
    results(result),
    ods("attr" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct OpSymbolBindingA<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[attr(int = "i64")]
    pub attr: Attribute<'a>,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.symbol_binding_b",
    results(result),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct OpSymbolBindingB<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.symbol_binding_c",
    results(result),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct OpSymbolBindingC<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.symbol_binding_d",
    results(result),
    ods("attr" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(
        operands = [
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    )
)]
pub struct OpSymbolBindingD<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[attr(int = "i64")]
    pub attr: Attribute<'a>,
    #[dtype(is = i32)]
    pub input1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub input2_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.symbol_binding_no_result",
    kinds(operands = [K::Integer])
)]
pub struct OpSymbolBindingNoResult<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
}

#[mlir::op(
    "test.op_with_bit_enum",
    format = "$value (`tag` $tag^)? attr-dict",
    ods("value" = C::Dialect("test.bit_enum"))
)]
pub struct OpWithBitEnum<'a> {
    #[attr(dialect = "test.bit_enum")]
    pub value: Attribute<'a>,
    pub tag: Option<Attribute<'a>>,
}

#[mlir::op(
    "test.op_with_bit_enum_prop_named",
    format = "$value1 ($value2^)? attr-dict"
)]
pub struct OpWithBitEnumPropNamed<'a> {
    #[attr(int = "i32", default = "1", bits = "bit_enum/, /read=1;write=2;execute=4")]
    pub value1: Option<Attribute<'a>>,
    #[attr(int = "i32", default = "1", bits = "bit_enum/, /read=1;write=2;execute=4")]
    pub value2: Option<Attribute<'a>>,
}

#[mlir::op(
    "test.op_with_bit_enum_vbar",
    format = "$value (`tag` $tag^)? attr-dict",
    ods("value" = C::Dialect("test.bit_enum_vbar"))
)]
pub struct OpWithBitEnumVerticalBar<'a> {
    #[attr(dialect = "test.bit_enum_vbar")]
    pub value: Attribute<'a>,
    pub tag: Option<Attribute<'a>>,
}

/// `test.op_with_data_layout`: An op that uses DataLayout implementation from the Target dialect
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_with_data_layout",
    traits(
        HasDefaultDLTIDataLayout,
        IsIsolatedFromAbove
    )
)]
pub struct OpWithDataLayoutOp<'a> {
    pub regions: Vec<RegionId>,
}

#[mlir::op(
    "test.op_with_enum",
    format = "$value (`tag` $tag^)? attr-dict",
    ods("value" = C::DialectCases(
        "test.enum",
        Pick::OneOf(&[
            "first",
            "second",
            "third"
        ])
    ))
)]
pub struct OpWithEnum<'a> {
    #[attr(dialect = "test<enum")]
    pub value: Attribute<'a>,
    pub tag: Option<Attribute<'a>>,
}

#[mlir::op(
    "test.op_with_enum_prop",
    format = "$value attr-dict"
)]
pub struct OpWithEnumProp<'a> {
    pub value: Attribute<'a>,
}

#[mlir::op(
    "test.op_with_enum_prop_attr_form",
    format = "prop-dict attr-dict"
)]
pub struct OpWithEnumPropAttrForm<'a> {
    pub value: Attribute<'a>,
}

#[mlir::op(
    "test.op_with_enum_prop_attr_form_always",
    format = "prop-dict attr-dict"
)]
pub struct OpWithEnumPropAttrFormAlways<'a> {
    pub value: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_with_infer_type_adaptor_if",
    results(result),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor
        ],
        results = [K::Tensor]
    )
)]
pub struct OpWithInferTypeAdaptorInterfaceOp<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(y_ty)]
    pub y: ValueId,
    pub x_ty: Type<'a>,
    pub y_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_with_infer_type_if",
    results(result),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor
        ],
        results = [K::Tensor]
    )
)]
pub struct OpWithInferTypeInterfaceOp<'a> {
    #[slot(operand0_ty)]
    pub operand0: ValueId,
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    pub operand0_ty: Type<'a>,
    pub operand1_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op(
    "test.op_with_property_predicates",
    format = "attr-dict prop-dict",
    ods(
        "scalar" = C::AnyInt,
        "defaulted" = C::AnyInt,
        "more_constrained" = C::AnyInt,
        "array" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "non_empty_unconstrained" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "non_empty_constrained" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "unconstrained" = C::AnyInt
    )
)]
pub struct OpWithPropertyPredicates<'a> {
    #[attr(prop = "i64")]
    pub scalar: Attribute<'a>,
    #[attr(prop = "?i64", default = "[]")]
    pub optional: Option<Attribute<'a>>,
    #[attr(prop = "i64", default = "0")]
    pub defaulted: Option<Attribute<'a>>,
    #[attr(prop = "i64")]
    pub more_constrained: Attribute<'a>,
    #[attr(prop = "[i64]")]
    pub array: Attribute<'a>,
    #[attr(prop = "[i64]")]
    pub non_empty_unconstrained: Attribute<'a>,
    #[attr(prop = "[i64]")]
    pub non_empty_constrained: Attribute<'a>,
    #[attr(prop = "?[i64]", default = "[]")]
    pub non_empty_optional: Option<Attribute<'a>>,
    #[attr(prop = "i64")]
    pub unconstrained: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_with_refine_type_if",
    results(result),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor
        ],
        results = [K::Tensor]
    )
)]
pub struct OpWithRefineTypeInterfaceOp<'a> {
    #[slot(operand0_ty)]
    pub operand0: ValueId,
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    pub operand0_ty: Type<'a>,
    pub operand1_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_with_result_shape_interface",
    results(
        result1,
        result2
    ),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor
        ],
        results = [
            K::Tensor,
            K::Tensor
        ]
    )
)]
pub struct OpWithResultShapeInterfaceOp<'a> {
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand2_ty)]
    pub operand2: ValueId,
    pub operand1_ty: Type<'a>,
    pub operand2_ty: Type<'a>,
    pub result1: Type<'a>,
    pub result2: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_with_shaped_type_infer_type_adaptor_if",
    results(result),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor
        ],
        results = [K::Tensor]
    )
)]
pub struct OpWithShapedTypeInferTypeAdaptorInterfaceOp<'a> {
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand2_ty)]
    pub operand2: ValueId,
    pub operand1_ty: Type<'a>,
    pub operand2_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_with_shaped_type_infer_type_if",
    results(result),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor
        ],
        results = [K::Tensor]
    )
)]
pub struct OpWithShapedTypeInferTypeInterfaceOp<'a> {
    #[slot(operand0_ty)]
    pub operand0: ValueId,
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    pub operand0_ty: Type<'a>,
    pub operand1_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op(
    "test.op_with_simple_enum_16_prop",
    format = "$value attr-dict"
)]
pub struct OpWithSimpleEnum16Prop<'a> {
    pub value: Attribute<'a>,
}

#[mlir::op(
    "test.op_with_simple_enum_8_prop",
    format = "$value attr-dict"
)]
pub struct OpWithSimpleEnum8Prop<'a> {
    pub value: Attribute<'a>,
}

#[mlir::op(
    "test.op_with_bit_enum_prop",
    format = "$value1 ($value2^)? attr-dict `:` `(``)`"
)]
pub struct OpWithTestBitEnum<'a> {
    #[attr(int = "i32", default = "1", bits = "/, /read=1;write=2;execute=4")]
    pub value1: Option<Attribute<'a>>,
    #[attr(int = "i32", default = "1", bits = "/, /read=1;write=2;execute=4")]
    pub value2: Option<Attribute<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_x",
    results(result),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct OpX<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.operand_and_result_have_same_element_count_any_type",
    results(res)
)]
pub struct OperandAndResultHaveSameElementCountAnyType<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    pub x_ty: Type<'a>,
    pub res: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.operand_rank_equals_result_size",
    results(result)
)]
pub struct OperandRankEqualsResultSize<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.operand0_and_result_have_same_element_count",
    results(res)
)]
pub struct OperandZeroAndResultHaveSameElementCount<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(y_ty)]
    pub y: ValueId,
    pub x_ty: Type<'a>,
    pub y_ty: Type<'a>,
    pub res: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.operand0_and_result_have_same_element_type",
    results(res)
)]
pub struct OperandZeroAndResultHaveSameElementType<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(y_ty)]
    pub y: ValueId,
    pub x_ty: Type<'a>,
    pub y_ty: Type<'a>,
    pub res: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.operand0_and_result_have_same_rank",
    results(res)
)]
pub struct OperandZeroAndResultHaveSameRank<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(y_ty)]
    pub y: ValueId,
    pub x_ty: Type<'a>,
    pub y_ty: Type<'a>,
    pub res: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.operand0_and_result_have_same_shape",
    results(res)
)]
pub struct OperandZeroAndResultHaveSameShape<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(y_ty)]
    pub y: ValueId,
    pub x_ty: Type<'a>,
    pub y_ty: Type<'a>,
    pub res: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.operand0_and_result_have_same_type",
    results(res)
)]
pub struct OperandZeroAndResultHaveSameType<'a> {
    #[slot(res)]
    pub x: ValueId,
    #[slot(y_ty)]
    pub y: ValueId,
    pub y_ty: Type<'a>,
    pub res: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.operands_and_result_have_same_rank",
    results(res),
    traits(SameOperandsAndResultRank)
)]
pub struct OperandsAndResultHaveSameRank<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(y_ty)]
    pub y: ValueId,
    pub x_ty: Type<'a>,
    pub y_ty: Type<'a>,
    pub res: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.operands_have_same_element_type")]
pub struct OperandsHaveSameElementType<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(y_ty)]
    pub y: ValueId,
    pub x_ty: Type<'a>,
    pub y_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.operands_have_same_rank")]
pub struct OperandsHaveSameRank<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(y_ty)]
    pub y: ValueId,
    pub x_ty: Type<'a>,
    pub y_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.operands_have_same_type")]
pub struct OperandsHaveSameType<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(x_ty)]
    pub y: ValueId,
    pub x_ty: Type<'a>,
}

///
/// Test using a custom directive as the optional group anchor and the first
/// element to parse. It is expected to return an `OptionalParseResult`.
#[mlir::op(
    "test.optional_custom_attr",
    format = "attr-dict (custom<OptionalCustomParser>($attr)^) : (`bar`)?",
    ods("attr" = C::Int {
        width: 1,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct OptionalCustomAttrOp<'a> {
    #[attr(int = "i1")]
    pub attr: Option<Attribute<'a>>,
}

/// `test.overridden_symbol_visibility`: operation overridden symbol visibility accessors
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.overridden_symbol_visibility",
    ods("sym_name" = C::Str)
)]
pub struct OverriddenSymbolVisibilityOp<'a> {
    pub sym_name: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.parent")]
pub struct ParentOp<'a> {
    pub region: RegionId,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.parent1")]
pub struct ParentOp1<'a> {
    pub region: RegionId,
}

///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "test.parse_b64",
    ods("b64" = C::Str)
)]
pub struct ParseB64BytesOp<'a> {
    pub b64: Attribute<'a>,
}

///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "test.parse_integer_literal",
    results(results)
)]
pub struct ParseIntegerLiteralOp<'a> {
    #[dtype(is = index)]
    pub results: Type<'a>,
}

///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "test.parse_wrapped_keyword",
    ods("keyword" = C::Str)
)]
pub struct ParseWrappedKeywordOp<'a> {
    pub keyword: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.positive_int_attr",
    ods(
        "i32attr" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: Some(1),
            cases: None
        },
        "i64attr" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: Some(1),
            cases: None
        }
    )
)]
pub struct PositiveIntAttrOp<'a> {
    #[attr(int = "i32")]
    pub i32attr: Attribute<'a>,
    #[attr(int = "i64")]
    pub i64attr: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.promised_interfaces")]
pub struct PromisedInterfacesOp<'a> {
    #[slot(promised_type_ty, name = "promisedType")]
    pub promised_type: ValueId,
    #[attr(name = "promisedAttr")]
    pub promised_attr: Attribute<'a>,
    pub promised_type_ty: Type<'a>,
}

///
/// Op used to test conditional speculation.  This op can always be
/// speculatively executed.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.always_speculatable_op",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Integer])
)]
pub struct PureOp<'a> {
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.rank_less_than_2_I8_F32_memref",
    results(result),
    kinds(results = [K::MemRef])
)]
pub struct RankLessThan2I8F32MemRefOp<'a> {
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.ranked_int_elements_attr",
    ods(
        "vector_i32_attr" = C::Elements {
            elem: Elem::Int(32),
            shape: Some(&[2])
        },
        "matrix_i64_attr" = C::Elements {
            elem: Elem::Int(64),
            shape: Some(&[
                4,
                8
            ])
        }
    )
)]
pub struct RankedIntElementsAttrOp<'a> {
    pub vector_i32_attr: Attribute<'a>,
    pub matrix_i64_attr: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.ranked_tensor_op",
    kinds(operands = [K::Tensor])
)]
pub struct RankedTensorOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
}

///
/// An operation that reads the buffer operand and dumps its contents.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.read_buffer",
    effects(custom),
    kinds(operands = [K::MemRef])
)]
pub struct ReadBufferOp<'a> {
    #[slot(buffer_ty)]
    pub buffer: ValueId,
    pub buffer_ty: Type<'a>,
}

///
/// Op used to test conditional speculation.  This op can be speculatively
/// executed only if all the ops in the attached region can be.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.recursively_speculatable_op",
    results(result),
    traits(
        ConditionallySpeculatable,
        HasRecursiveMemoryEffects,
        RecursivelySpeculatableImplTrait
    ),
    kinds(results = [K::Integer])
)]
pub struct RecursivelySpeculatableOp<'a> {
    pub body: RegionId,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// A buffer based operation, that uses memRefs as input and output.
#[mlir::op(
    "test.region_buffer_based",
    format = "`in` `(` $input`:` type($input) `)` `out` `(` $output`:` type($output) `)` $region attr-dict",
    traits(
        SingleBlock,
        SingleBlockImplicitTerminator = RegionYieldOp
    ),
    effects(
        read(operand = 0),
        write(operand = 1)
    ),
    kinds(operands = [
        K::MemRef,
        K::MemRef
    ])
)]
pub struct RegionBufferBasedOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(output_ty)]
    pub output: ValueId,
    pub region: RegionId,
    pub input_ty: Type<'a>,
    pub output_ty: Type<'a>,
}

#[mlir::op(
    "test.region_if_yield",
    format = "$results `:` type($results) attr-dict",
    traits(
        IsTerminator,
        ReturnLike
    ),
    effects()
)]
pub struct RegionIfYieldOp<'a> {
    #[slot(results_ty)]
    pub results: Vec<ValueId>,
    pub results_ty: Vec<Type<'a>>,
}

///
/// This operation is used in a region and yields the corresponding type for
/// that operation.
#[mlir::op(
    "test.region_yield",
    format = "$result `:` type($result) attr-dict",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator,
        ReturnLike
    ),
    effects()
)]
pub struct RegionYieldOp<'a> {
    #[slot(result_ty)]
    pub result: ValueId,
    pub result_ty: Type<'a>,
}

///
/// Reify a bound for the given index-typed value or dimension size of a shaped
/// value. "LB", "EQ" and "UB" bounds are supported. If `scalable` is set,
/// `vscale_min` and `vscale_max` must be provided, which allows computing
/// a bound in terms of "vector.vscale" for a given range of vscale.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.reify_bound",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "dim" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "type" = C::Str,
        "constant" = C::Unit,
        "allow_integer_type" = C::Unit,
        "scalable" = C::Unit,
        "vscale_min" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "vscale_max" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    kinds(results = [K::Index])
)]
pub struct ReifyBoundOp<'a> {
    #[slot(var_ty)]
    pub var: ValueId,
    #[attr(int = "i64")]
    pub dim: Option<Attribute<'a>>,
    #[attr(name = "type")]
    pub type_: Option<Attribute<'a>>,
    pub constant: bool,
    pub allow_integer_type: bool,
    pub scalable: bool,
    #[attr(int = "i64")]
    pub vscale_min: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub vscale_max: Option<Attribute<'a>>,
    pub var_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

///
/// Test that when resolving a single dimension of a result for an operation
/// that implements `reifyDimOfResult`, which is used to get the required value.
/// `reifyResultShapes` and `reifyShapeOfResult` are implemented as failures
/// to ensure they are not called. The op semantics is that the first result has
/// the same shape as the second operand and the second result has the same shape
/// as the first operand.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.reify_shaped_type_using_reify_dim_of_result",
    results(
        result1,
        result2
    ),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor
        ],
        results = [
            K::Tensor,
            K::Tensor
        ]
    )
)]
pub struct ReifyShapedTypeUsingReifyDimOfResultOp<'a> {
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand2_ty)]
    pub operand2: ValueId,
    pub operand1_ty: Type<'a>,
    pub operand2_ty: Type<'a>,
    pub result1: Type<'a>,
    pub result2: Type<'a>,
}

///
/// Test that when resolving a single dimension of a result for an operation
/// that doesnt implement `reifyShapeOfResult` nor implements `reifyDimOfResult`
/// calls into the implementation of `reifyResultShapes` to get the required value.
/// The op semantics is that the first result has the same shape as the second operand
/// and the second result has the same shape as the first operand.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.reify_shaped_type_using_reify_result_shapes",
    results(
        result1,
        result2
    ),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor
        ],
        results = [
            K::Tensor,
            K::Tensor
        ]
    )
)]
pub struct ReifyShapedTypeUsingReifyResultShapesOp<'a> {
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand2_ty)]
    pub operand2: ValueId,
    pub operand1_ty: Type<'a>,
    pub operand2_ty: Type<'a>,
    pub result1: Type<'a>,
    pub result2: Type<'a>,
}

///
/// Test that when resolving a single dimension of a result for an operation
/// that doesnt implement `reifyDimOfResult` but implements `reifyShapeOfResult`, which
/// is used to get the required value. `reifyResultShapes` is implemented as a failure
/// (which is also the default implementation) to ensure it is not called.
/// The op semantics is that the first result has the same shape as the second operand
/// and the second result has the same shape as the first operand.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.reify_shaped_type_using_reify_shape_of_result",
    results(
        result1,
        result2
    ),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor
        ],
        results = [
            K::Tensor,
            K::Tensor
        ]
    )
)]
pub struct ReifyShapedTypeUsingReifyShapeOfResultOp<'a> {
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand2_ty)]
    pub operand2: ValueId,
    pub operand1_ty: Type<'a>,
    pub operand2_ty: Type<'a>,
    pub result1: Type<'a>,
    pub result2: Type<'a>,
}

#[mlir::op(
    "test.result_has_same_type_as_attr",
    format = "$attr `->` type($result) attr-dict",
    results(result)
)]
pub struct ResultHasSameTypeAsAttr<'a> {
    pub attr: Attribute<'a>,
    #[dtype(of = attr)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.result_name_from_type_interface",
    results(r)
)]
pub struct ResultNameFromTypeInterfaceOp<'a> {
    pub r: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.result_name_from_type",
    results(r)
)]
pub struct ResultNameFromTypeOp<'a> {
    pub r: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.result_type_with_trait",
    results(result)
)]
pub struct ResultTypeWithTraitOp<'a> {
    pub result: Type<'a>,
}

/// `test.ssacfg_region`: operation with an SSACFG region
///
/// Test op that defines an SSACFG region.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.ssacfg_region",
    results(result)
)]
pub struct SSACFGRegionOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub regions: Vec<RegionId>,
    pub operand_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.same_operand_and_result_element_type",
    results(result),
    traits(SameOperandsAndResultElementType)
)]
pub struct SameOperandAndResultElementTypeOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub operand_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.same_operand_and_result_shape",
    results(result),
    traits(SameOperandsAndResultShape)
)]
pub struct SameOperandAndResultShapeOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub operand_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.same_operand_and_result_type",
    results(result)
)]
pub struct SameOperandAndResultTypeOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub operand_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.same_operand_element_type",
    results(result),
    traits(SameOperandsElementType)
)]
pub struct SameOperandElementTypeOp<'a> {
    #[slot(operand0_ty)]
    pub operand0: ValueId,
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    pub operand0_ty: Type<'a>,
    pub operand1_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.same_operand_shape",
    traits(SameOperandsShape)
)]
pub struct SameOperandShapeOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub operand_ty: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.same_operand_result_type",
    results(result),
    traits(SameOperandsAndResultType),
    kinds(
        operands = [K::Tensor],
        results = [K::Tensor]
    )
)]
pub struct SameOperandsResultType<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.side_effect_op",
    results(result),
    effects(custom)
)]
pub struct SideEffectOp<'a> {
    pub result: Type<'a>,
}

#[mlir::op(
    "test.side_effect_with_region_op",
    format = "`(` $operand`)` $region attr-dict `:` type($operand) `->` type($result)",
    results(result),
    effects(custom)
)]
pub struct SideEffectWithRegionOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub region: RegionId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op(
    "test.sign",
    format = "$operand attr-dict `:` functional-type($operand, $result)",
    results(result),
    traits(SameOperandsAndResultShape),
    kinds(
        operands = [K::Tensor],
        results = [K::Tensor]
    )
)]
pub struct SignOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.signless_like_variadic")]
pub struct SignlessLikeVariadic<'a> {
    #[slot(x_ty)]
    pub x: Vec<ValueId>,
    pub x_ty: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.SingleBlockImplicitTerminator",
    traits(
        SingleBlock,
        SingleBlockImplicitTerminator = TerminatorOp
    )
)]
pub struct SingleBlockImplicitTerminatorOp<'a> {
    pub region: RegionId,
}

///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "test.single_no_terminator_custom_asm_op",
    custom,
    traits(
        NoTerminator,
        SingleBlock
    )
)]
pub struct SingleNoTerminatorCustomAsmOp<'a> {
    pub region: RegionId,
}

#[mlir::op(
    "test.single_no_terminator_op",
    format = "attr-dict `:` $my_region",
    traits(
        HasOnlyGraphRegion,
        NoTerminator,
        SingleBlock
    )
)]
pub struct SingleNoTerminatorOp<'a> {
    pub my_region: RegionId,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.sized_region_op")]
pub struct SizedRegionOp<'a> {
    pub my_region: RegionId,
    pub region1: RegionId,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.slash_attr")]
pub struct SlashAttrOp<'a> {
    #[attr(dialect = "test.slash_attr")]
    pub attr: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.source_op",
    results(result),
    ods("tag" = C::Int {
        width: 32,
        sign: Sign::Any,
        min: None,
        cases: None
    }),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct SourceOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub tag: Attribute<'a>,
    pub arg_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "test.string_attr_pretty_name",
    custom,
    results(r),
    asm_names = super::test_ops::pretty_names
)]
pub struct StringAttrPrettyNameOp<'a> {
    pub names: Attribute<'a>,
    pub r: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.string_elements_attr")]
pub struct StringElementsAttrOp<'a> {
    pub scalar_string_attr: Attribute<'a>,
}

/// `test.symbol`: operation which defines a new symbol
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.symbol",
    effects(),
    ods(
        "sym_name" = C::Str,
        "sym_visibility" = C::Str
    )
)]
pub struct SymbolOp<'a> {
    pub sym_name: Attribute<'a>,
    pub sym_visibility: Option<Attribute<'a>>,
}

/// `test.symbol_scope_isolated`: operation which defines a new symbol table that is IsolatedFromAbove
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.symbol_scope_isolated",
    traits(
        IsIsolatedFromAbove,
        SingleBlock,
        SingleBlockImplicitTerminator = TerminatorOp,
        SymbolTable
    )
)]
pub struct SymbolScopeIsolatedOp<'a> {
    pub region: RegionId,
}

/// `test.symbol_scope`: operation which defines a new symbol table
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.symbol_scope",
    traits(
        SingleBlock,
        SingleBlockImplicitTerminator = TerminatorOp,
        SymbolTable
    )
)]
pub struct SymbolScopeOp<'a> {
    pub region: RegionId,
}

/// `test.symbol_table_region`: operation which defines a new symbol table without a restriction on a terminator
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.symbol_table_region",
    traits(SymbolTable)
)]
pub struct SymbolTableRegionOp<'a> {
    pub region: RegionId,
}

/// `test.symbol_with_result`: invalid symbol operation that produces an SSA result
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.symbol_with_result",
    results(result),
    ods(
        "sym_name" = C::Str,
        "sym_visibility" = C::Str
    )
)]
pub struct SymbolWithResultOp<'a> {
    pub sym_name: Attribute<'a>,
    pub sym_visibility: Option<Attribute<'a>>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.tblgen_build_0",
    results(result)
)]
pub struct TableGenBuildOp0<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.tblgen_build_1",
    results(results)
)]
pub struct TableGenBuildOp1<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub inputs_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.tblgen_build_2",
    results(result)
)]
pub struct TableGenBuildOp2<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub inputs_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.tblgen_build_3",
    results(
        result_a,
        result_b
    )
)]
pub struct TableGenBuildOp3<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub inputs_ty: Vec<Type<'a>>,
    pub result_a: Vec<Type<'a>>,
    pub result_b: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.tblgen_build_4",
    results(result),
    traits(SameOperandsAndResultType)
)]
pub struct TableGenBuildOp4<'a> {
    #[slot(result)]
    pub inputs: Vec<ValueId>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.tblgen_build_5",
    results(result)
)]
pub struct TableGenBuildOp5<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub body: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.tblgen_build_6",
    results(result),
    traits(AttrSizedOperandSegments),
    kinds(results = [K::Float])
)]
pub struct TableGenBuildOp6<'a> {
    #[slot(a_ty)]
    pub a: Vec<ValueId>,
    #[slot(b_ty)]
    pub b: Vec<ValueId>,
    pub a_ty: Vec<Type<'a>>,
    pub b_ty: Vec<Type<'a>>,
    #[dtype(is = f32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.tblgen_build_7",
    ods("attr0" = C::Bool)
)]
pub struct TableGenBuildOp7<'a> {
    pub attr0: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.tblgen_constant",
    results(result)
)]
pub struct TableGenConstant<'a> {
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.takes_static_memref",
    kinds(operands = [K::MemRef])
)]
pub struct TakesStaticMemRefOp<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    pub x_ty: Type<'a>,
}

///
/// A tensor based operation, that uses a tensor as an input and results in a
/// tensor again.
#[mlir::op(
    "test.tensor_based",
    format = "`in` `(` $input`:` type($input) `)` `->` type($result) attr-dict",
    results(result),
    kinds(
        operands = [K::Tensor],
        results = [K::Tensor]
    )
)]
pub struct TensorBasedOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.finish",
    traits(IsTerminator)
)]
pub struct TerminatorOp<'a> {
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.addi",
    results(result)
)]
pub struct TestAddIOp<'a> {
    #[slot(op1_ty)]
    pub op1: ValueId,
    #[slot(op2_ty)]
    pub op2: ValueId,
    pub op1_ty: Type<'a>,
    pub op2_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op(
    "test.alloc_with_multiple_results",
    format = "attr-dict `:` type($index) `,` type($memref)",
    results(
        index,
        memref
    ),
    effects(alloc(result = 1)),
    kinds(results = [K::Index])
)]
pub struct TestAllocWithMultipleResults<'a> {
    #[dtype(is = index)]
    pub index: Type<'a>,
    pub memref: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.another_type_producer",
    results(result)
)]
pub struct TestAnotherTypeProducerOp<'a> {
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.br",
    traits(IsTerminator)
)]
pub struct TestBranchOp<'a> {
    #[slot(target_operands_ty, name = "targetOperands")]
    pub target_operands: Vec<ValueId>,
    #[successor]
    pub target: BlockId,
    pub target_operands_ty: Vec<Type<'a>>,
}

#[mlir::op(
    "test.cse_of_single_block_op",
    format = "attr-dict `inputs` `(` $inputs `)` $region `:` type($inputs) `->` type($outputs)",
    results(outputs),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SingleBlock,
        SingleBlockImplicitTerminator = RegionYieldOp
    ),
    effects()
)]
pub struct TestCSEOfSingleBlockOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs: Vec<Type<'a>>,
}

#[mlir::op(
    "test.call_and_store",
    format = "$callee `(` $callee_operands `)` `,` $address attr-dict `:` functional-type($address $callee_operands, $results)",
    results(results),
    effects(write(operand = 1)),
    ods(
        "callee" = C::SymbolRef,
        "store_before_call" = C::Bool
    )
)]
pub struct TestCallAndStoreOp<'a> {
    #[slot(address_ty)]
    pub address: ValueId,
    #[slot(callee_operands_ty)]
    pub callee_operands: Vec<ValueId>,
    pub callee: Attribute<'a>,
    pub store_before_call: Attribute<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub address_ty: Type<'a>,
    pub callee_operands_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

#[mlir::op(
    "test.call_on_device",
    format = "$callee `(` $forwarded_operands `)` `,` $non_forwarded_device_operand attr-dict `:` functional-type($forwarded_operands $non_forwarded_device_operand, $results)",
    results(results),
    ods("callee" = C::SymbolRef)
)]
pub struct TestCallOnDeviceOp<'a> {
    #[slot(forwarded_operands_ty)]
    pub forwarded_operands: Vec<ValueId>,
    #[slot(non_forwarded_device_operand_ty)]
    pub non_forwarded_device_operand: ValueId,
    pub callee: Attribute<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub forwarded_operands_ty: Vec<Type<'a>>,
    pub non_forwarded_device_operand_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

#[mlir::op(
    "test.call",
    format = "$callee `(` $operands `)` attr-dict `:` functional-type($operands, $result)",
    results(result),
    ods("callee" = C::FlatSymbolRef)
)]
pub struct TestCallOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub callee: Attribute<'a>,
    pub operands_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.cast",
    results(result)
)]
pub struct TestCastOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub operand_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_commutative2",
    results(result),
    traits(IsCommutative),
    kinds(
        operands = [
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    )
)]
pub struct TestCommutative2Op<'a> {
    #[slot(op1_ty)]
    pub op1: ValueId,
    #[slot(op2_ty)]
    pub op2: ValueId,
    #[dtype(is = i32)]
    pub op1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub op2_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_commutative",
    results(result),
    traits(IsCommutative),
    kinds(
        operands = [
            K::Integer,
            K::Integer,
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    )
)]
pub struct TestCommutativeOp<'a> {
    #[slot(op1_ty)]
    pub op1: ValueId,
    #[slot(op2_ty)]
    pub op2: ValueId,
    #[slot(op3_ty)]
    pub op3: ValueId,
    #[slot(op4_ty)]
    pub op4: ValueId,
    #[dtype(is = i32)]
    pub op1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub op2_ty: Type<'a>,
    #[dtype(is = i32)]
    pub op3_ty: Type<'a>,
    #[dtype(is = i32)]
    pub op4_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

#[mlir::op(
    "test.crashing_return",
    format = "($args^ `:` type($args))? attr-dict",
    traits(IsTerminator),
    ods("valid" = C::Unit)
)]
pub struct TestCrashingReturnOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub valid: bool,
    pub args_ty: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.create_memref_op",
    results(output)
)]
pub struct TestCreateMemrefOp<'a> {
    pub output: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.create_tensor_op",
    results(output)
)]
pub struct TestCreateTensorOp<'a> {
    pub output: Type<'a>,
}

#[mlir::op(
    "test.default_value_print",
    format = "attr-dict $operand",
    ods("value_with_default" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(operands = [K::Integer])
)]
pub struct TestDefaultAttrPrintOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[attr(int = "i32", default = "0")]
    pub value_with_default: Option<Attribute<'a>>,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
}

#[mlir::op(
    "test.has_str_value",
    format = "attr-dict",
    ods("value" = C::Str)
)]
pub struct TestDefaultStrAttrHasValueOp<'a> {
    pub value: Option<Attribute<'a>>,
}

#[mlir::op(
    "test.no_str_value",
    format = "attr-dict",
    ods("value" = C::Str)
)]
pub struct TestDefaultStrAttrNoValueOp<'a> {
    pub value: Attribute<'a>,
}

#[mlir::op(
    "test.destination_style_op",
    format = "attr-dict (`ins` `(` $inputs^ `:` type($inputs) `)`)? (`outs` `(` $outputs^ `:` type($outputs) `)`)? (`(` $other_operands^ `:` type($other_operands) `)`)? (`->` type($results)^)?",
    results(results),
    traits(AttrSizedOperandSegments)
)]
pub struct TestDestinationStyleOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    #[slot(other_operands_ty)]
    pub other_operands: Vec<ValueId>,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub other_operands_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.dialect_canonicalizable",
    results(result),
    kinds(results = [K::Integer])
)]
pub struct TestDialectCanonicalizerOp<'a> {
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

#[mlir::op(
    "test.dummy_cast_op",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    results(dest)
)]
pub struct TestDummyCastOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub dest: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.dummy_memref_op",
    results(output)
)]
pub struct TestDummyMemrefOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.dummy_tensor_op",
    results(output)
)]
pub struct TestDummyTensorOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_with_effects_a",
    results(result),
    effects(
        read(operand = 0),
        read(operand = 1),
        write(operand = 2),
        read(operand = 3),
        alloc(
            result = 0,
            resource = "TestResource"
        )
    ),
    ods(
        "first" = C::FlatSymbolRef,
        "second" = C::SymbolRef,
        "optional_symbol" = C::SymbolRef
    )
)]
pub struct TestEffectsOpA<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub first: Attribute<'a>,
    pub second: Attribute<'a>,
    pub optional_symbol: Option<Attribute<'a>>,
    pub operand_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_with_effects_b",
    effects(write(
        op,
        resource = "TestResource"
    ))
)]
pub struct TestEffectsOpB<'a> {
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_with_memread",
    results(result),
    effects(read(op)),
    kinds(results = [K::Integer])
)]
pub struct TestEffectsRead<'a> {
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.test_effects_result",
    results(result),
    effects(
        alloc(result = 0),
        write(result = 0)
    )
)]
pub struct TestEffectsResult<'a> {
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_with_memwrite",
    effects(write(op))
)]
pub struct TestEffectsWrite<'a> {
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.either_helper_op_a",
    results(output),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct TestEitherHelperOpA<'a> {
    #[slot(arg0_ty)]
    pub arg0: ValueId,
    #[dtype(is = i32)]
    pub arg0_ty: Type<'a>,
    #[dtype(is = i32)]
    pub output: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.either_helper_op_b",
    results(output),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct TestEitherHelperOpB<'a> {
    #[slot(arg0_ty)]
    pub arg0: ValueId,
    #[dtype(is = i32)]
    pub arg0_ty: Type<'a>,
    #[dtype(is = i32)]
    pub output: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.either_op_a",
    results(output),
    kinds(
        operands = [
            K::Integer,
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    )
)]
pub struct TestEitherOpA<'a> {
    #[slot(arg0_ty)]
    pub arg0: ValueId,
    #[slot(arg1_ty)]
    pub arg1: ValueId,
    #[slot(arg2_ty)]
    pub arg2: ValueId,
    pub arg0_ty: Type<'a>,
    pub arg1_ty: Type<'a>,
    pub arg2_ty: Type<'a>,
    #[dtype(is = i32)]
    pub output: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.either_op_b",
    results(output),
    kinds(
        operands = [
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    )
)]
pub struct TestEitherOpB<'a> {
    #[slot(arg0_ty)]
    pub arg0: ValueId,
    #[slot(arg1_ty)]
    pub arg1: ValueId,
    pub arg0_ty: Type<'a>,
    pub arg1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub output: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.either_op_c",
    results(output),
    ods("attr" = C::Int {
        width: 32,
        sign: Sign::Any,
        min: None,
        cases: None
    }),
    kinds(
        operands = [
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    )
)]
pub struct TestEitherOpC<'a> {
    #[slot(arg0_ty)]
    pub arg0: ValueId,
    #[slot(arg1_ty)]
    pub arg1: ValueId,
    pub attr: Attribute<'a>,
    pub arg0_ty: Type<'a>,
    pub arg1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub output: Type<'a>,
}

/// `test.fallthrough_br`: branch whose successors are constrained by predicates
#[mlir::op(
    "test.fallthrough_br",
    format = "$target `forward` `[` $forwardTargets `]` attr-dict",
    traits(IsTerminator)
)]
pub struct TestFallthroughBranchOp<'a> {
    #[successor]
    pub target: BlockId,
    #[successor(name = "forwardTargets")]
    pub forward_targets: Vec<BlockId>,
}

///
/// A tensor operation that modifies a pre-existing value and then forces a
/// specific `TestMemRefLayoutAttr` to be set during bufferization into a
/// memref. In tensor world, this op does nothing encoding/layout wise. It is
/// similar to TestTensorWithFutureLayoutOp, but it keeps the IR values
/// "connected" which can be particularly useful in e.g. SCF loop's body (one
/// can modify an initArg's layout and yield the new-layout value).
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.force_new_layout",
    results(output)
)]
pub struct TestForceNewLayoutOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[attr(dialect = "test.memref_layout")]
    pub layout: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}

#[mlir::op(
    "test.graph_loop",
    format = "$args $body attr-dict `:` functional-type($args, $rets)",
    results(rets),
    traits(
        ConditionallySpeculatable,
        HasOnlyGraphRegion,
        RecursivelySpeculatableImplTrait,
        SingleBlock
    ),
    effects()
)]
pub struct TestGraphLoopOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub body: RegionId,
    pub args_ty: Vec<Type<'a>>,
    pub rets: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_idempotent_trait_binary",
    results(result),
    traits(
        IsIdempotent,
        SameOperandsAndResultType
    ),
    effects(),
    kinds(
        operands = [
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    )
)]
pub struct TestIdempotentTraitBinaryOp<'a> {
    #[slot(result)]
    pub op1: ValueId,
    #[slot(result)]
    pub op2: ValueId,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_idempotent_trait",
    results(result),
    traits(
        IsIdempotent,
        SameOperandsAndResultType
    ),
    effects(),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct TestIdempotentTraitOp<'a> {
    #[slot(result)]
    pub op1: ValueId,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.ignore_arg_match_dst")]
pub struct TestIgnoreArgMatchDstOp<'a> {
    #[slot(b_ty)]
    pub b: ValueId,
    pub f: Attribute<'a>,
    pub b_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.ignore_arg_match_src")]
pub struct TestIgnoreArgMatchSrcOp<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    pub d: Attribute<'a>,
    pub e: Attribute<'a>,
    pub f: Attribute<'a>,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub c_ty: Type<'a>,
}

#[mlir::op(
    "test.increment",
    format = "attr-dict $value `:` type($result)",
    results(result),
    effects()
)]
pub struct TestIncrementOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.internal_br",
    traits(
        AttrSizedOperandSegments,
        IsTerminator
    )
)]
pub struct TestInternalBranchOp<'a> {
    #[slot(success_operands_ty, name = "successOperands")]
    pub success_operands: Vec<ValueId>,
    #[slot(error_operands_ty, name = "errorOperands")]
    pub error_operands: Vec<ValueId>,
    #[successor(name = "successPath")]
    pub success_path: BlockId,
    #[successor(name = "errorPath")]
    pub error_path: BlockId,
    pub success_operands_ty: Vec<Type<'a>>,
    pub error_operands_ty: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.invalid",
    traits(IsTerminator)
)]
pub struct TestInvalidOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub operand_ty: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_involution_trait_failing_operation_fold",
    results(result),
    traits(
        IsInvolution,
        SameOperandsAndResultType
    ),
    effects(),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct TestInvolutionTraitFailingOperationFolderOp<'a> {
    #[slot(result)]
    pub op1: ValueId,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_involution_trait_no_operation_fold",
    results(result),
    traits(
        IsInvolution,
        SameOperandsAndResultType
    ),
    effects(),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct TestInvolutionTraitNoOperationFolderOp<'a> {
    #[slot(result)]
    pub op1: ValueId,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_involution_trait_succesful_operation_fold",
    results(result),
    traits(
        IsInvolution,
        SameOperandsAndResultType
    ),
    effects(),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct TestInvolutionTraitSuccesfulOperationFolderOp<'a> {
    #[slot(result)]
    pub op1: ValueId,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_large_commutative",
    results(result),
    traits(IsCommutative),
    kinds(
        operands = [
            K::Integer,
            K::Integer,
            K::Integer,
            K::Integer,
            K::Integer,
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    )
)]
pub struct TestLargeCommutativeOp<'a> {
    #[slot(op1_ty)]
    pub op1: ValueId,
    #[slot(op2_ty)]
    pub op2: ValueId,
    #[slot(op3_ty)]
    pub op3: ValueId,
    #[slot(op4_ty)]
    pub op4: ValueId,
    #[slot(op5_ty)]
    pub op5: ValueId,
    #[slot(op6_ty)]
    pub op6: ValueId,
    #[slot(op7_ty)]
    pub op7: ValueId,
    #[dtype(is = i32)]
    pub op1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub op2_ty: Type<'a>,
    #[dtype(is = i32)]
    pub op3_ty: Type<'a>,
    #[dtype(is = i32)]
    pub op4_ty: Type<'a>,
    #[dtype(is = i32)]
    pub op5_ty: Type<'a>,
    #[dtype(is = i32)]
    pub op6_ty: Type<'a>,
    #[dtype(is = i32)]
    pub op7_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

#[mlir::op(
    "test.linalg_conv_op",
    format = "attr-dict (`ins` `(` $inputs^ `:` type($inputs) `)`)? `outs` `(` $outputs `:` type($outputs) `)` $region (`->` type($results)^)?",
    results(results),
    traits(
        AttrSizedOperandSegments,
        LinalgOp,
        SingleBlock
    )
)]
pub struct TestLinalgConvOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.conv_op_not_linalg_op",
    results(result),
    kinds(results = [K::Tensor])
)]
pub struct TestLinalgConvOpNotLinalgOp<'a> {
    #[slot(image_ty)]
    pub image: ValueId,
    #[slot(filter_ty)]
    pub filter: ValueId,
    #[slot(output_ty)]
    pub output: ValueId,
    pub image_ty: Type<'a>,
    pub filter_ty: Type<'a>,
    pub output_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op(
    "test.linalg_fill_op",
    format = "attr-dict (`ins` `(` $inputs^ `:` type($inputs) `)`)? `outs` `(` $outputs `:` type($outputs) `)` $region (`->` type($results)^)?",
    results(results),
    traits(
        AttrSizedOperandSegments,
        LinalgOp,
        SingleBlock
    )
)]
pub struct TestLinalgFillOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.fill_op_not_linalg_op",
    results(result),
    kinds(results = [K::Tensor])
)]
pub struct TestLinalgFillOpNotLinalgOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(output_ty)]
    pub output: ValueId,
    pub value_ty: Type<'a>,
    pub output_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op(
    "test.op_with_loc_attr",
    format = "$loc_attr attr-dict"
)]
pub struct TestLocationAttrOp<'a> {
    pub loc_attr: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.loc_dst_no_res",
    kinds(operands = [K::Integer])
)]
pub struct TestLocationDstNoResOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(is = i32)]
    pub input_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.loc_dst",
    results(output),
    traits(SameOperandsAndResultType),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct TestLocationDstOp<'a> {
    #[slot(output)]
    pub input: ValueId,
    #[dtype(is = i32)]
    pub output: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.loc_src_no_res",
    kinds(operands = [K::Integer])
)]
pub struct TestLocationSrcNoResOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(is = i32)]
    pub input_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.loc_src",
    results(output),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct TestLocationSrcOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(is = i32)]
    pub input_ty: Type<'a>,
    #[dtype(is = i32)]
    pub output: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.loop_types_compat",
    results(results),
    traits(
        HasRecursiveMemoryEffects,
        SingleBlock,
        SingleBlockImplicitTerminator = TestTypesCompatYieldOp
    )
)]
pub struct TestLoopTypesCompatOp<'a> {
    #[slot(init_args_ty)]
    pub init_args: Vec<ValueId>,
    pub body: RegionId,
    pub init_args_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

/// `test.merge_blocks`: merge_blocks operation
///
/// Test op with multiple blocks that are merged with Dialect Conversion
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.merge_blocks",
    results(result)
)]
pub struct TestMergeBlocksOp<'a> {
    pub body: RegionId,
    pub result: Vec<Type<'a>>,
}

#[mlir::op(
    "test.multi_slot_alloca",
    format = "attr-dict `:` functional-type(, $results)",
    results(results)
)]
pub struct TestMultiSlotAlloca<'a> {
    pub results: Vec<Type<'a>>,
}

#[mlir::op(
    "test.nvvm_requires_sm_90a",
    format = "attr-dict"
)]
pub struct TestNVVMRequiresSMArchCondOp<'a> {
}

#[mlir::op(
    "test.nvvm_requires_sm_90a_or_sm_100f",
    format = "attr-dict"
)]
pub struct TestNVVMRequiresSMArchOrFamilyCondOp<'a> {
}

#[mlir::op(
    "test.nvvm_requires_sm_103f",
    format = "attr-dict"
)]
pub struct TestNVVMRequiresSMFamilyCondHigherOp<'a> {
}

#[mlir::op(
    "test.nvvm_requires_sm_100f_or_sm_120f",
    format = "attr-dict"
)]
pub struct TestNVVMRequiresSMFamilyCondMultiOp<'a> {
}

#[mlir::op(
    "test.nvvm_requires_sm_100f",
    format = "attr-dict"
)]
pub struct TestNVVMRequiresSMFamilyCondOp<'a> {
}

#[mlir::op(
    "test.nvvm_requires_sm_80",
    format = "attr-dict"
)]
pub struct TestNVVMRequiresSMOp<'a> {
}

#[mlir::op(
    "test.nvvm_requires_sm_90a_or_sm_100a",
    format = "attr-dict"
)]
pub struct TestNVVMRequirestSMArchCondMultiOp<'a> {
}

///
/// Generic form only (directive `custom<SwitchCases>`).
#[mlir::op(
    "test.switch_with_no_break",
    traits(NoTerminator),
    ods("cases" = C::DenseArray {
        elem: Elem::Int(64),
        order: None,
        min: None
    }),
    kinds(operands = [K::Index])
)]
pub struct TestNoTerminatorOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[attr(dense = "i64")]
    pub cases: Attribute<'a>,
    #[region(name = "caseRegions")]
    pub case_regions: Vec<RegionId>,
    #[dtype(is = index)]
    pub arg_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.constant",
    results(result),
    traits(ConstantLike),
    effects()
)]
pub struct TestOpConstant<'a> {
    pub value: Attribute<'a>,
    pub result: Type<'a>,
}

#[mlir::op(
    "test.fold_with_fold_adaptor",
    format = "$op `,` `[` $variadic `]` `,` `{` $var_of_var `}` $body attr-dict-with-keyword",
    results(res),
    traits(
        AttrSizedOperandSegments,
        NoTerminator
    ),
    ods("attr" = C::DenseArray {
        elem: Elem::Int(32),
        order: None,
        min: None
    }),
    kinds(results = [K::Integer])
)]
pub struct TestOpFoldWithFoldAdaptor<'a> {
    #[slot(op_ty)]
    pub op: ValueId,
    #[slot(variadic_ty)]
    pub variadic: Vec<ValueId>,
    #[slot(var_of_var_ty, groups = "attr")]
    pub var_of_var: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub attr: Attribute<'a>,
    pub body: RegionId,
    #[dtype(is = i32)]
    pub op_ty: Type<'a>,
    #[dtype(is = i32)]
    pub variadic_ty: Type<'a>,
    #[dtype(is = i32)]
    pub var_of_var_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_in_place_fold",
    results(result),
    ods("attr" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct TestOpInPlaceFold<'a> {
    #[slot(op_ty)]
    pub op: ValueId,
    #[attr(int = "i32")]
    pub attr: Option<Attribute<'a>>,
    #[dtype(is = i32)]
    pub op_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_in_place_fold_anchor",
    results(result),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct TestOpInPlaceFoldAnchor<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_in_place_fold_success",
    results(result)
)]
pub struct TestOpInPlaceFoldSuccess<'a> {
    #[dtype(is = i1)]
    pub result: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_in_place_self_fold",
    results(result),
    ods("folded" = C::Unit),
    kinds(results = [K::Integer])
)]
pub struct TestOpInPlaceSelfFold<'a> {
    pub folded: bool,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_optionally_implementing_interface",
    ods("implementsInterface" = C::Bool)
)]
pub struct TestOpOptionallyImplementingInterface<'a> {
    #[attr(name = "implementsInterface")]
    pub implements_interface: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.using_int_property_with_worse_bytecode",
    ods("value" = C::AnyInt)
)]
pub struct TestOpUsingIntPropertyWithWorseBytecode<'a> {
    #[attr(prop = "i64")]
    pub value: Attribute<'a>,
}

#[mlir::op(
    "test.using_property_in_custom",
    format = "custom<UsingPropertyInCustom>($prop) attr-dict",
    ods("prop" = C::DenseArray {
        elem: Elem::Int(64),
        order: None,
        min: None
    })
)]
pub struct TestOpUsingPropertyInCustom<'a> {
    #[attr(prop = "dense<i64>")]
    pub prop: Attribute<'a>,
}

#[mlir::op(
    "test.using_property_in_custom_and_other",
    format = "custom<UsingPropertyInCustom>($prop) prop-dict attr-dict",
    ods(
        "prop" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "other" = C::AnyInt
    )
)]
pub struct TestOpUsingPropertyInCustomAndOther<'a> {
    #[attr(prop = "dense<i64>")]
    pub prop: Attribute<'a>,
    #[attr(prop = "i64")]
    pub other: Attribute<'a>,
}

#[mlir::op(
    "test.using_property_ref_in_custom",
    format = "custom<IntProperty>($first) `+` custom<SumProperty>($second, ref($first)) attr-dict",
    ods(
        "first" = C::AnyInt,
        "second" = C::AnyInt
    )
)]
pub struct TestOpUsingPropertyRefInCustom<'a> {
    #[attr(prop = "i64")]
    pub first: Attribute<'a>,
    #[attr(prop = "i64")]
    pub second: Attribute<'a>,
}

#[mlir::op(
    "test.with_array_properties",
    format = "`ints` `=` $ints `strings` `=` $strings `nested` `=` $nested `opt` `=` $opt `explicitOptions` `=` $explicitOptions `explicitUnits` `=` $explicitUnits ($hasDefault^ `thats_has_default`)? attr-dict",
    ods(
        "ints" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "hasDefault" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        }
    )
)]
pub struct TestOpWithArrayProperties<'a> {
    #[attr(prop = "[i64]")]
    pub ints: Attribute<'a>,
    #[attr(prop = "[str]")]
    pub strings: Attribute<'a>,
    #[attr(prop = "[[i32]]")]
    pub nested: Attribute<'a>,
    #[attr(prop = "?[i32]", default = "[]")]
    pub opt: Option<Attribute<'a>>,
    #[attr(name = "explicitOptions", prop = "[?i64]")]
    pub explicit_options: Attribute<'a>,
    #[attr(name = "explicitUnits", prop = "[unit]")]
    pub explicit_units: Attribute<'a>,
    #[attr(name = "hasDefault", prop = "[i64]", default = "[]")]
    pub has_default: Option<Attribute<'a>>,
}

#[mlir::op(
    "test.with_default_valued_properties",
    format = "($a^) : (`na`)? ($b^)? ($c^)? ($unit^)? attr-dict",
    ods(
        "a" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "b" = C::Str,
        "c" = C::AnyInt,
        "unit" = C::Unit
    )
)]
pub struct TestOpWithDefaultValuedProperties<'a> {
    #[attr(int = "i32", default = "0")]
    pub a: Option<Attribute<'a>>,
    #[attr(prop = "str", default = "\"\"")]
    pub b: Option<Attribute<'a>>,
    #[attr(prop = "i32", default = "-1")]
    pub c: Option<Attribute<'a>>,
    #[attr(unit_prop)]
    pub unit: bool,
}

#[mlir::op(
    "test.empty_properties",
    format = "prop-dict attr-dict"
)]
pub struct TestOpWithEmptyProperties<'a> {
}

#[mlir::op(
    "test.with_nice_properties",
    custom
)]
pub struct TestOpWithNiceProperties<'a> {
    pub prop: Attribute<'a>,
}

#[mlir::op(
    "test.with_optional_properties",
    format = "(`anAttr` `=` $anAttr^)? (`simple` `=` $simple^)? (`simplei8` `=` $simplei8^)? (`simpleui8` `=` $simpleui8^)? (`nonTrivialStorage` `=` $nonTrivialStorage^)? (`hasDefault` `=` $hasDefault^)? (`nested` `=` $nested^)? (`longSyntax` `=` $longSyntax^)? (`hasUnit` $hasUnit^)? (`maybeUnit` `=` $maybeUnit^)? attr-dict",
    ods(
        "anAttr" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "hasUnit" = C::Unit
    )
)]
pub struct TestOpWithOptionalProperties<'a> {
    #[attr(name = "anAttr", int = "i32")]
    pub an_attr: Option<Attribute<'a>>,
    #[attr(prop = "?i64", default = "[]")]
    pub simple: Option<Attribute<'a>>,
    #[attr(prop = "?i8", default = "[]")]
    pub simplei8: Option<Attribute<'a>>,
    #[attr(prop = "?u8", default = "[]")]
    pub simpleui8: Option<Attribute<'a>>,
    #[attr(name = "nonTrivialStorage", prop = "?str", default = "[]")]
    pub non_trivial_storage: Option<Attribute<'a>>,
    #[attr(name = "hasDefault", prop = "?!i64", default = "[]")]
    pub has_default: Option<Attribute<'a>>,
    #[attr(prop = "?!?i64", default = "[]")]
    pub nested: Option<Attribute<'a>>,
    #[attr(name = "longSyntax", prop = "?!str", default = "[]")]
    pub long_syntax: Option<Attribute<'a>>,
    #[attr(name = "hasUnit", unit_prop)]
    pub has_unit: bool,
    #[attr(name = "maybeUnit", prop = "?!unit", default = "[]")]
    pub maybe_unit: Option<Attribute<'a>>,
}

#[mlir::op(
    "test.with_properties",
    format = "`a` `=` $a `,` `b` `=` $b `,` `c` `=` $c `,` `flag` `=` $flag `,` `array` `=` $array `,` `array32` `=` $array32 attr-dict",
    ods(
        "a" = C::AnyInt,
        "b" = C::Str,
        "c" = C::Str,
        "flag" = C::Bool,
        "array" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "array32" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: None
        }
    )
)]
pub struct TestOpWithProperties<'a> {
    #[attr(prop = "i64")]
    pub a: Attribute<'a>,
    pub b: Attribute<'a>,
    #[attr(prop = "str")]
    pub c: Attribute<'a>,
    #[attr(prop = "bool")]
    pub flag: Attribute<'a>,
    #[attr(prop = "dense<i64>")]
    pub array: Attribute<'a>,
    #[attr(prop = "dense<i32>")]
    pub array32: Attribute<'a>,
}

#[mlir::op(
    "test.with_properties_and_attr",
    format = "$lhs prop-dict attr-dict",
    ods(
        "lhs" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "rhs" = C::AnyInt
    )
)]
pub struct TestOpWithPropertiesAndAttr<'a> {
    #[attr(int = "i32")]
    pub lhs: Attribute<'a>,
    #[attr(prop = "i64")]
    pub rhs: Attribute<'a>,
}

///
/// Generic form only (result type `result` inferred in C++).
#[mlir::op(
    "test.with_properties_and_inferred_type",
    results(result),
    ods(
        "lhs" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "rhs" = C::AnyInt,
        "packed" = C::Unit
    )
)]
pub struct TestOpWithPropertiesAndInferredType<'a> {
    #[attr(int = "i32")]
    pub lhs: Attribute<'a>,
    #[attr(prop = "i64")]
    pub rhs: Attribute<'a>,
    pub packed: bool,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_with_region_fold",
    results(result)
)]
pub struct TestOpWithRegionFold<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub region: RegionId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_with_region_fold_no_side_effect",
    effects()
)]
pub struct TestOpWithRegionFoldNoMemoryEffect<'a> {
    pub region: RegionId,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.op_with_region_pattern")]
pub struct TestOpWithRegionPattern<'a> {
    pub region: RegionId,
}

#[mlir::op(
    "test.dummy_op_with_region_ref",
    format = "$body attr-dict custom<DummyRegionRef>(ref($body))",
    traits(NoTerminator)
)]
pub struct TestOpWithRegionRef<'a> {
    pub body: RegionId,
}

///
/// Generic form only (directive `custom<DummySuccessorRef>`).
#[mlir::op("test.dummy_op_with_successor_ref")]
pub struct TestOpWithSuccessorRef<'a> {
    #[successor]
    pub successor: BlockId,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.op_with_variadic_results_and_folder",
    results(result)
)]
pub struct TestOpWithVariadicResultsAndFolder<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Vec<Type<'a>>,
}

#[mlir::op(
    "test.variadic_segment_prop",
    format = "$a1 `:` $a2 `:` type($b1) `:` type($b2) prop-dict attr-dict `end`",
    results(
        b1,
        b2
    ),
    segments = "both",
    traits(
        AttrSizedOperandSegments,
        AttrSizedResultSegments
    )
)]
pub struct TestOpWithVariadicSegmentProperties<'a> {
    #[slot(a1_ty)]
    pub a1: Vec<ValueId>,
    #[slot(a2_ty)]
    pub a2: Vec<ValueId>,
    #[dtype(is = i64)]
    pub a1_ty: Type<'a>,
    #[dtype(is = i64)]
    pub a2_ty: Type<'a>,
    #[dtype(is = i64)]
    pub b1: Vec<Type<'a>>,
    #[dtype(is = i64)]
    pub b2: Vec<Type<'a>>,
}

#[mlir::op(
    "test.with_versioned_properties",
    format = "prop-dict attr-dict"
)]
pub struct TestOpWithVersionedProperties<'a> {
    pub prop: Attribute<'a>,
}

#[mlir::op(
    "test.with_wrapped_properties",
    format = "prop-dict attr-dict"
)]
pub struct TestOpWithWrappedProperties<'a> {
    pub prop: Attribute<'a>,
}

#[mlir::op(
    "test.with_wrapped_properties2",
    format = "prop-dict attr-dict"
)]
pub struct TestOpWithWrappedProperties2<'a> {
    pub prop: Attribute<'a>,
}

#[mlir::op(
    "test.partial_alias",
    format = "$source attr-dict `:` functional-type($source, $result)",
    results(result),
    kinds(
        operands = [K::MemRef],
        results = [K::MemRef]
    )
)]
pub struct TestPartialAlias<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.producing_br",
    results(dummy),
    traits(
        AttrSizedOperandSegments,
        IsTerminator
    ),
    kinds(results = [K::Integer])
)]
pub struct TestProducingBranchOp<'a> {
    #[slot(first_operands_ty, name = "firstOperands")]
    pub first_operands: Vec<ValueId>,
    #[slot(second_operands_ty, name = "secondOperands")]
    pub second_operands: Vec<ValueId>,
    #[successor]
    pub first: BlockId,
    #[successor]
    pub second: BlockId,
    pub first_operands_ty: Vec<Type<'a>>,
    pub second_operands_ty: Vec<Type<'a>>,
    #[dtype(is = i32)]
    pub dummy: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.prop",
    results(results),
    ods("transforms" = C::Elements {
        elem: Elem::Int(32),
        shape: None
    })
)]
pub struct TestPropOp<'a> {
    #[slot(upper_inits_ty, name = "upperInits")]
    pub upper_inits: Vec<ValueId>,
    pub transforms: Attribute<'a>,
    #[dtype(is = index)]
    pub upper_inits_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

#[mlir::op(
    "test.prop_pattern_op_1",
    format = "$tag $val $cond attr-dict",
    results(results),
    ods(
        "tag" = C::Str,
        "val" = C::AnyInt,
        "cond" = C::Bool
    ),
    kinds(results = [K::Integer])
)]
pub struct TestPropPatternOp1<'a> {
    #[attr(prop = "str")]
    pub tag: Attribute<'a>,
    #[attr(prop = "i64")]
    pub val: Attribute<'a>,
    #[attr(prop = "bool")]
    pub cond: Attribute<'a>,
    #[dtype(is = i32)]
    pub results: Type<'a>,
}

#[mlir::op(
    "test.prop_pattern_op_2",
    format = "$input $tag attr-dict",
    ods("tag" = C::Str),
    kinds(operands = [K::Integer])
)]
pub struct TestPropPatternOp2<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[attr(prop = "str")]
    pub tag: Attribute<'a>,
    #[dtype(is = i32)]
    pub input_ty: Type<'a>,
}

#[mlir::op(
    "test.recursive_rewrite",
    format = "$depth attr-dict",
    ods("depth" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct TestRecursiveRewriteOp<'a> {
    #[attr(int = "i64")]
    pub depth: Attribute<'a>,
}

///
/// Integer range analysis will update this op to reflect inferred integer range
/// of the input, so it can be checked with FileCheck
///
/// Example:
///
/// ```mlir
/// CHECK: test.reflect_bounds {smax = 7 : index, smin = 0 : index, umax = 7 : index, umin = 0 : index}
/// %1 = test.reflect_bounds %0 : index
/// ```
#[mlir::op(
    "test.reflect_bounds",
    format = "attr-dict $value `:` type($result)",
    results(result)
)]
pub struct TestReflectBoundsOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    pub umin: Option<Attribute<'a>>,
    pub umax: Option<Attribute<'a>>,
    pub smin: Option<Attribute<'a>>,
    pub smax: Option<Attribute<'a>>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.region_builder")]
pub struct TestRegionBuilderOp<'a> {
}

#[mlir::op(
    "test.region_type_changer",
    format = "`(` $entries `)` $body `:` functional-type($entries, $results) attr-dict",
    results(results),
    traits(HasRecursiveMemoryEffects)
)]
pub struct TestRegionTypeChangerOp<'a> {
    #[slot(entries_ty)]
    pub entries: Vec<ValueId>,
    pub body: RegionId,
    pub entries_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.region_types_compat",
    results(results),
    traits(
        HasRecursiveMemoryEffects,
        SingleBlock,
        SingleBlockImplicitTerminator = TestTypesCompatYieldOp
    )
)]
pub struct TestRegionTypesCompatOp<'a> {
    #[slot(entries_ty)]
    pub entries: Vec<ValueId>,
    pub body: RegionId,
    pub entries_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

/// `test.remapped_value_region`: remapped_value_region operation
///
/// Test op that remaps values that haven't yet been converted in Dialect
/// Conversion.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.remapped_value_region",
    results(result),
    traits(SingleBlock)
)]
pub struct TestRemappedValueRegionOp<'a> {
    pub body: RegionId,
    pub result: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.return",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator,
        ReturnLike
    ),
    effects()
)]
pub struct TestReturnOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub operand_ty: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.return_with_ignored_value",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator,
        ReturnLike
    ),
    effects()
)]
pub struct TestReturnWithIgnoredValueOp<'a> {
    #[slot(values_ty)]
    pub values: Vec<ValueId>,
    #[slot(unwanted_value_ty)]
    pub unwanted_value: ValueId,
    pub values_ty: Vec<Type<'a>>,
    pub unwanted_value_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.rewrite",
    results(result)
)]
pub struct TestRewriteOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.signature_conversion_no_converter")]
pub struct TestSignatureConversionNoConverterOp<'a> {
    pub region: RegionId,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.signature_conversion_undo")]
pub struct TestSignatureConversionUndoOp<'a> {
    pub region: RegionId,
}

#[mlir::op(
    "test.slot_tracker",
    format = "$source `,` $name attr-dict `:` type($source)",
    ods("name" = C::Str),
    kinds(operands = [K::MemRef])
)]
pub struct TestSlotTracker<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub name: Attribute<'a>,
    pub source_ty: Type<'a>,
}

#[mlir::op(
    "test.store_with_a_loop_region",
    format = "$address attr-dict-with-keyword $body `:` type($address)",
    traits(SingleBlock),
    effects(write(operand = 0)),
    ods("store_before_region" = C::Bool),
    kinds(operands = [K::MemRef])
)]
pub struct TestStoreWithALoopRegion<'a> {
    #[slot(address_ty)]
    pub address: ValueId,
    pub store_before_region: Attribute<'a>,
    pub body: RegionId,
    pub address_ty: Type<'a>,
}

#[mlir::op(
    "test.store_with_a_region",
    format = "$address attr-dict-with-keyword $body `:` type($address)",
    traits(SingleBlock),
    effects(write(operand = 0)),
    ods("store_before_region" = C::Bool),
    kinds(operands = [K::MemRef])
)]
pub struct TestStoreWithARegion<'a> {
    #[slot(address_ty)]
    pub address: ValueId,
    pub store_before_region: Attribute<'a>,
    pub body: RegionId,
    pub address_ty: Type<'a>,
}

#[mlir::op(
    "test.store_with_a_region_terminator",
    format = "attr-dict",
    traits(
        IsTerminator,
        ReturnLike
    ),
    effects()
)]
pub struct TestStoreWithARegionTerminator<'a> {
}

///
/// A tensor operation that creates a new value and then forces a specific
/// `TestMemRefLayoutAttr` layout during bufferization into a memref. In tensor
/// world, this op does nothing encoding/layout wise.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.tensor_with_future_layout",
    results(output)
)]
pub struct TestTensorWithFutureLayoutOp<'a> {
    #[attr(dialect = "test.memref_layout")]
    pub layout: Attribute<'a>,
    pub output: Type<'a>,
}

#[mlir::op(
    "test.token.any_type",
    format = "$value attr-dict `:` type($value)",
    traits(TokenConsumerTrait)
)]
pub struct TestTokenAnyTypeOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'a>,
}

#[mlir::op(
    "test.token.consume",
    format = "$token attr-dict"
)]
pub struct TestTokenConsumeOp<'a> {
    #[slot(token_ty)]
    pub token: ValueId,
    #[dtype(is = token)]
    pub token_ty: Type<'a>,
}

#[mlir::op(
    "test.token.consume_without_trait",
    format = "$token attr-dict `:` type($token)"
)]
pub struct TestTokenConsumeWithoutTraitOp<'a> {
    #[slot(token_ty)]
    pub token: ValueId,
    pub token_ty: Type<'a>,
}

#[mlir::op(
    "test.token.produce",
    format = "attr-dict",
    results(token)
)]
pub struct TestTokenProduceOp<'a> {
    #[dtype(is = token)]
    pub token: Type<'a>,
}

#[mlir::op(
    "test.token.produce_without_trait",
    format = "attr-dict `:` type($token)",
    results(token)
)]
pub struct TestTokenProduceWithoutTraitOp<'a> {
    pub token: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.token.region",
    traits(TokenProducerTrait)
)]
pub struct TestTokenRegionOp<'a> {
    pub body: RegionId,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.token.region_without_trait")]
pub struct TestTokenRegionWithoutTraitOp<'a> {
    pub body: RegionId,
}

#[mlir::op(
    "test.tracked_value",
    format = "$value `,` $name attr-dict `:` type($value)",
    ods("name" = C::Str)
)]
pub struct TestTrackedValue<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub name: Attribute<'a>,
    pub value_ty: Type<'a>,
}

#[mlir::op(
    "test.transparent_alias",
    format = "$source attr-dict `:` functional-type($source, $result)",
    results(result),
    kinds(
        operands = [K::MemRef],
        results = [K::MemRef]
    )
)]
pub struct TestTransparentAlias<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op(
    "test.transparent_cast_alias",
    format = "$source attr-dict `:` functional-type($source, $result)",
    results(result),
    kinds(
        operands = [K::MemRef],
        results = [K::MemRef]
    )
)]
pub struct TestTransparentCastAlias<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op(
    "test.transparent_dual_alias",
    format = "$source attr-dict `:` functional-type($source, $result_signed $result_unsigned)",
    results(
        result_signed,
        result_unsigned
    ),
    kinds(
        operands = [K::MemRef],
        results = [
            K::MemRef,
            K::MemRef
        ]
    )
)]
pub struct TestTransparentDualAlias<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub result_signed: Type<'a>,
    pub result_unsigned: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.type_changer",
    results(result)
)]
pub struct TestTypeChangerOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.type_consumer")]
pub struct TestTypeConsumerOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.type_producer",
    results(result)
)]
pub struct TestTypeProducerOp<'a> {
    pub result: Type<'a>,
}

#[mlir::op(
    "test.types_compat_yield",
    format = "($args^ `:` type($args))? attr-dict",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator,
        ReturnLike
    ),
    effects()
)]
pub struct TestTypesCompatYieldOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub args_ty: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.valid_consumer")]
pub struct TestValidConsumerOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.valid",
    traits(IsTerminator)
)]
pub struct TestValidOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub operand_ty: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.valid_producer",
    results(result)
)]
pub struct TestValidProducerOp<'a> {
    pub result: Type<'a>,
}

///
/// Creates a value with specified [min, max] range for value bounds analysis.
///
/// Example:
///
/// ```mlir
/// %0 = test.value_with_bounds { min = 4 : index, max = 5 : index}
/// ```
#[mlir::op(
    "test.value_with_bounds",
    format = "attr-dict",
    results(result),
    ods(
        "min" = C::Index,
        "max" = C::Index
    ),
    kinds(results = [K::Index])
)]
pub struct TestValueWithBoundsOp<'a> {
    #[attr(int = "index")]
    pub min: Attribute<'a>,
    #[attr(int = "index")]
    pub max: Attribute<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.variadic_rewrite_dst_op",
    traits(AttrSizedOperandSegments)
)]
pub struct TestVariadicRewriteDstOp<'a> {
    #[slot(brg_ty)]
    pub brg: ValueId,
    #[slot(crg_ty)]
    pub crg: Vec<ValueId>,
    #[slot(arg_ty)]
    pub arg: Vec<ValueId>,
    pub brg_ty: Type<'a>,
    pub crg_ty: Vec<Type<'a>>,
    pub arg_ty: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.variadic_rewrite_src_op",
    traits(AttrSizedOperandSegments)
)]
pub struct TestVariadicRewriteSrcOp<'a> {
    #[slot(arg_ty)]
    pub arg: Vec<ValueId>,
    #[slot(brg_ty)]
    pub brg: ValueId,
    #[slot(crg_ty)]
    pub crg: Vec<ValueId>,
    pub arg_ty: Vec<Type<'a>>,
    pub brg_ty: Type<'a>,
    pub crg_ty: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.verifiers",
    traits(
        IsIsolatedFromAbove,
        NoTerminator,
        SingleBlock
    ),
    kinds(operands = [K::Integer])
)]
pub struct TestVerifiersOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub region: RegionId,
    #[dtype(is = i32)]
    pub input_ty: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.versionedA",
    ods(
        "dims" = C::Int {
            width: 64,
            sign: Sign::Any,
            min: None,
            cases: None
        },
        "modifier" = C::Bool
    )
)]
pub struct TestVersionedOpA<'a> {
    pub dims: Attribute<'a>,
    pub modifier: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.versionedB")]
pub struct TestVersionedOpB<'a> {
    #[attr(dialect = "test.attr_params")]
    pub attribute: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.versionedC")]
pub struct TestVersionedOpC<'a> {
    pub attribute: Attribute<'a>,
}

///
/// Creates a value with specified [min, max] range for integer range analysis.
///
/// Example:
///
/// ```mlir
/// %0 = test.with_bounds { umin = 4 : index, umax = 5 : index, smin = 4 : index, smax = 5 : index } : index
/// ```
#[mlir::op(
    "test.with_bounds",
    format = "attr-dict `:` type($fakeVal)",
    results(fake_val),
    effects()
)]
pub struct TestWithBoundsOp<'a> {
    pub umin: Attribute<'a>,
    pub umax: Attribute<'a>,
    pub smin: Attribute<'a>,
    pub smax: Attribute<'a>,
    #[dtype(name = "fakeVal")]
    pub fake_val: Type<'a>,
}

///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "test.with_bounds_region",
    custom,
    traits(
        NoTerminator,
        SingleBlock
    )
)]
pub struct TestWithBoundsRegionOp<'a> {
    pub umin: Attribute<'a>,
    pub umax: Attribute<'a>,
    pub smin: Attribute<'a>,
    pub smax: Attribute<'a>,
    pub region: RegionId,
}

///
/// Creates a value with uninitialized range for integer range analysis tests.
///
/// Example:
///
/// ```mlir
/// %0 = test.without_bounds : index
/// ```
#[mlir::op(
    "test.without_bounds",
    format = "attr-dict `:` type($result)",
    results(result),
    effects()
)]
pub struct TestWithoutBoundsOp<'a> {
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.tiling_no_dps_op",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor
        ],
        results = [K::Tensor]
    )
)]
pub struct TilingNoDpsOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.three_result",
    results(
        result1,
        result2,
        result3
    ),
    ods("kind" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: Some(&[
            1,
            2,
            3,
            4,
            5,
            6
        ])
    }),
    kinds(results = [
        K::Integer,
        K::Float,
        K::Float
    ])
)]
pub struct ThreeResultOp<'a> {
    #[attr(int = "i64")]
    pub kind: MultiResultOpEnum,
    #[dtype(is = i32)]
    pub result1: Type<'a>,
    #[dtype(is = f32)]
    pub result2: Type<'a>,
    #[dtype(is = f32)]
    pub result3: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.tuple_32_bit",
    results(result)
)]
pub struct TupleOp<'a> {
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op("test.two_region_op")]
pub struct TwoRegionOp<'a> {
    pub region0: RegionId,
    pub region1: RegionId,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.two_result",
    results(
        result1,
        result2
    ),
    ods("kind" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: Some(&[
            1,
            2,
            3,
            4,
            5,
            6
        ])
    }),
    kinds(results = [
        K::Integer,
        K::Float
    ])
)]
pub struct TwoResultOp<'a> {
    #[attr(int = "i64")]
    pub kind: MultiResultOpEnum,
    #[dtype(is = i32)]
    pub result1: Type<'a>,
    #[dtype(is = f32)]
    pub result2: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.two_to_one",
    results(result),
    kinds(
        operands = [
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    )
)]
pub struct TwoToOne<'a> {
    #[slot(operand0_ty)]
    pub operand0: ValueId,
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    pub operand0_ty: Type<'a>,
    pub operand1_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.type_array_attr",
    ods("attr" = C::TypeArray)
)]
pub struct TypeArrayAttrOp<'a> {
    pub attr: Attribute<'a>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.type_array_attr_with_default",
    ods("attr" = C::TypeArray)
)]
pub struct TypeArrayAttrWithDefaultOp<'a> {
    #[attr(default = "[]")]
    pub attr: Option<Attribute<'a>>,
}

#[mlir::op(
    "test.type_attr_of",
    format = "attr-dict $type"
)]
pub struct TypeAttrOfOp<'a> {
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
}

///
/// Generic form only (directive `custom<AttrElideType>`).
#[mlir::op(
    "test.typed_attr",
    ods("type" = C::Type(None))
)]
pub struct TypedAttrOp<'a> {
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub attr: Attribute<'a>,
}

#[mlir::op(
    "test.string_attr_with_mixed_type",
    format = "$attr attr-dict"
)]
pub struct TypedStringAttrWithMixedTypeOp<'a> {
    pub attr: Attribute<'a>,
}

#[mlir::op(
    "test.string_attr_with_type",
    format = "$attr attr-dict"
)]
pub struct TypedStringAttrWithTypeOp<'a> {
    pub attr: Attribute<'a>,
}

///
/// Test handling of case where some dimension of the result cannot be
/// reified. This tests the path when `reifyDimOfResult` is implemented,
/// and `reifyDimOfResult` with `reifyResultShapes` are implemented as a failure.
///
/// Expected that dim 0 of `result` is reifable as dim 0 of `operand`, but
/// dim 1 of `result` is not reifiable.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.unreifiable_dim_of_result_shape",
    results(result),
    kinds(
        operands = [K::Tensor],
        results = [K::Tensor]
    )
)]
pub struct UnreifiableDimOfResultShapeOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Test handling of case where some dimension of the result cannot be
/// reified. This tests the path when `reifyShapeOfResult` is implemented,
/// but not `reifyDimOfResult` with `reifyResultShapes` implemented as a failure.
///
/// Expected that dim 0 of `result` is reifable as dim 0 of `operand`, but
/// dim 1 of `result` is not reifiable.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.unreifiable_result_shape",
    results(result),
    kinds(
        operands = [K::Tensor],
        results = [K::Tensor]
    )
)]
pub struct UnreifiableResultShapeOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

///
/// Test handling of case where some dimension of the result cannot be
/// reified. This tests the path when `reifyResultShapes` is implemented.
///
/// Expected that dim 0 of `result` is reifable as dim 0 of `operand`, but
/// dim 1 of `result` is not reifiable.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.unreifiable_result_shapes",
    results(result),
    kinds(
        operands = [K::Tensor],
        results = [K::Tensor]
    )
)]
pub struct UnreifiableResultShapesOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op(
    "test.variadic_no_terminator_op",
    format = "attr-dict `:` $my_regions",
    traits(
        HasOnlyGraphRegion,
        NoTerminator,
        SingleBlock
    )
)]
pub struct VariadicNoTerminatorOp<'a> {
    pub my_regions: Vec<RegionId>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.variadic_region_inferred",
    results(result)
)]
pub struct VariadicRegionInferredTypesOp<'a> {
    pub bodies: Vec<RegionId>,
    pub result: Vec<Type<'a>>,
}

///
/// Generic form only (no assembly format).
#[mlir::op(
    "test.variadic_with_same_operand_results",
    results(result),
    traits(SameOperandsAndResultType),
    kinds(results = [K::Integer])
)]
pub struct VariadicWithSameOperandsResult<'a> {
    #[slot(result)]
    pub operand: Vec<ValueId>,
    pub result: Type<'a>,
}

pub use super::test_ops::RegionIfOp;

///
/// Generic form only (no assembly format).
#[mlir::op("test.dialect_custom_format_fallback")]
pub struct CustomFormatFallbackOp<'a> {
}

///
/// Generic form only (ElseAnchorOp: format: a group needs an anchor `$x^`).
#[mlir::op("test.else_anchor")]
pub struct ElseAnchorOp<'a> {
    #[slot(a_ty)]
    pub a: Vec<ValueId>,
    pub a_ty: Vec<Type<'a>>,
}

#[mlir::op(
    "test.format_all_types_match_attr",
    format = "attr-dict $value1 `,` $value2",
    results(result)
)]
pub struct FormatAllTypesMatchAttrOp<'a> {
    #[slot(result)]
    pub value2: ValueId,
    pub value1: Attribute<'a>,
    #[dtype(of = value1)]
    pub result: Type<'a>,
}

#[mlir::op(
    "test.format_all_types_match_var",
    format = "attr-dict $value1 `,` $value2 `:` type($value1)",
    results(result)
)]
pub struct FormatAllTypesMatchVarOp<'a> {
    #[slot(result)]
    pub value1: ValueId,
    #[slot(result)]
    pub value2: ValueId,
    pub result: Type<'a>,
}

#[mlir::op(
    "test.format_attr_dict_w_keyword",
    format = "attr-dict-with-keyword",
    ods(
        "attr" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "opt_attr" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    )
)]
pub struct FormatAttrDictWithKeywordOp<'a> {
    #[attr(int = "i64")]
    pub attr: Attribute<'a>,
    #[attr(int = "i64")]
    pub opt_attr: Option<Attribute<'a>>,
}

#[mlir::op(
    "test.format_attr_op",
    format = "$attr attr-dict",
    ods("attr" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct FormatAttrOp<'a> {
    #[attr(int = "i64")]
    pub attr: Attribute<'a>,
}

#[mlir::op(
    "test.format_buildable_type_op",
    format = "$buildable attr-dict",
    results(buildable_res),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    )
)]
pub struct FormatBuildableTypeOp<'a> {
    #[slot(buildable_ty)]
    pub buildable: ValueId,
    #[dtype(is = i64)]
    pub buildable_ty: Type<'a>,
    #[dtype(is = i64)]
    pub buildable_res: Type<'a>,
}

#[mlir::op(
    "test.format_compound_attr",
    format = "$compound attr-dict-with-keyword"
)]
pub struct FormatCompoundAttr<'a> {
    #[attr(dialect = "test.cmpnd_a")]
    pub compound: Attribute<'a>,
}

///
/// Generic form only (directive `custom<CustomDirectiveAttrDict>`).
#[mlir::op(
    "test.format_custom_directive_attrdict",
    ods(
        "attr" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "optAttr" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    )
)]
pub struct FormatCustomDirectiveAttrDict<'a> {
    #[attr(int = "i64")]
    pub attr: Attribute<'a>,
    #[attr(name = "optAttr", int = "i64")]
    pub opt_attr: Option<Attribute<'a>>,
}

///
/// Generic form only (directive `custom<CustomDirectiveAttributes>`).
#[mlir::op(
    "test.format_custom_directive_attributes",
    ods(
        "attr" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "optAttr" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    )
)]
pub struct FormatCustomDirectiveAttributes<'a> {
    #[attr(int = "i64")]
    pub attr: Attribute<'a>,
    #[attr(name = "optAttr", int = "i64")]
    pub opt_attr: Option<Attribute<'a>>,
}

///
/// Generic form only (directive `custom<CustomDirectiveOperands>`).
#[mlir::op(
    "test.format_custom_directive_operands",
    traits(AttrSizedOperandSegments)
)]
pub struct FormatCustomDirectiveOperands<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[slot(opt_operand_ty, name = "optOperand")]
    pub opt_operand: Vec<ValueId>,
    #[slot(var_operands_ty, name = "varOperands")]
    pub var_operands: Vec<ValueId>,
    #[dtype(is = i64)]
    pub operand_ty: Type<'a>,
    #[dtype(is = i64)]
    pub opt_operand_ty: Type<'a>,
    #[dtype(is = i64)]
    pub var_operands_ty: Type<'a>,
}

///
/// Generic form only (directive `custom<CustomDirectiveOperandsAndTypes>`).
#[mlir::op(
    "test.format_custom_directive_operands_and_types",
    traits(AttrSizedOperandSegments)
)]
pub struct FormatCustomDirectiveOperandsAndTypes<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[slot(opt_operand_ty, name = "optOperand")]
    pub opt_operand: Vec<ValueId>,
    #[slot(var_operands_ty, name = "varOperands")]
    pub var_operands: Vec<ValueId>,
    pub operand_ty: Type<'a>,
    pub opt_operand_ty: Vec<Type<'a>>,
    pub var_operands_ty: Vec<Type<'a>>,
}

///
/// Generic form only (directive `custom<CustomDirectiveRegions>`).
#[mlir::op("test.format_custom_directive_regions")]
pub struct FormatCustomDirectiveRegions<'a> {
    pub region: RegionId,
    pub other_regions: Vec<RegionId>,
}

///
/// Generic form only (directive `custom<CustomDirectiveResults>`).
#[mlir::op(
    "test.format_custom_directive_results",
    results(
        result,
        opt_result,
        var_results
    ),
    segments = "results",
    traits(AttrSizedResultSegments)
)]
pub struct FormatCustomDirectiveResults<'a> {
    pub result: Type<'a>,
    pub opt_result: Vec<Type<'a>>,
    pub var_results: Vec<Type<'a>>,
}

///
/// Generic form only (directive `custom<CustomDirectiveResults>`).
#[mlir::op(
    "test.format_custom_directive_results_with_type_refs",
    results(
        result,
        opt_result,
        var_results
    ),
    segments = "results",
    traits(AttrSizedResultSegments)
)]
pub struct FormatCustomDirectiveResultsWithTypeRefs<'a> {
    pub result: Type<'a>,
    pub opt_result: Vec<Type<'a>>,
    pub var_results: Vec<Type<'a>>,
}

///
/// Generic form only (directive `custom<CustomDirectiveSpacing>`).
#[mlir::op(
    "test.format_custom_directive_spacing",
    ods(
        "attr1" = C::Str,
        "attr2" = C::Str
    )
)]
pub struct FormatCustomDirectiveSpacing<'a> {
    pub attr1: Attribute<'a>,
    pub attr2: Attribute<'a>,
}

///
/// Generic form only (directive `custom<CustomDirectiveSuccessors>`).
#[mlir::op(
    "test.format_custom_directive_successors",
    traits(IsTerminator)
)]
pub struct FormatCustomDirectiveSuccessors<'a> {
    #[successor]
    pub successor: BlockId,
    #[successor]
    pub successors: Vec<BlockId>,
}

///
/// Generic form only (directive `custom<CustomDirectiveOptionalOperandRef>`).
#[mlir::op("test.format_custom_directive_with_optional_operand_ref")]
pub struct FormatCustomDirectiveWithOptionalOperandRef<'a> {
    #[slot(opt_operand_ty, name = "optOperand")]
    pub opt_operand: Vec<ValueId>,
    #[dtype(is = i64)]
    pub opt_operand_ty: Type<'a>,
}

#[mlir::op(
    "test.format_implicit_terminator_region_a_op",
    format = "$region attr-dict",
    traits(
        SingleBlock,
        SingleBlockImplicitTerminator = TestReturnOp
    )
)]
pub struct FormatFormatRegionImplicitTerminatorAOp<'a> {
    pub region: RegionId,
}

///
/// Generic form only (result type `result` inferred in C++).
#[mlir::op(
    "test.format_infer_type2",
    results(result)
)]
pub struct FormatInferType2Op<'a> {
    pub result: Type<'a>,
}

///
/// Generic form only (result type `outs` inferred in C++).
#[mlir::op(
    "test.format_infer_type_all_types_one_operand",
    results(outs)
)]
pub struct FormatInferTypeAllOperandsAndTypesOneOperandOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub args_ty: Vec<Type<'a>>,
    pub outs: Vec<Type<'a>>,
}

///
/// Generic form only (result type `outs` inferred in C++).
#[mlir::op(
    "test.format_infer_type_all_operands_and_types",
    results(outs)
)]
pub struct FormatInferTypeAllOperandsAndTypesOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub args_ty: Vec<Type<'a>>,
    pub outs: Vec<Type<'a>>,
}

///
/// Generic form only (result type `outs` inferred in C++).
#[mlir::op(
    "test.format_infer_type_all_types_two_operands",
    results(outs),
    segments = "none"
)]
pub struct FormatInferTypeAllOperandsAndTypesTwoOperandsOp<'a> {
    #[slot(args0_ty)]
    pub args0: Vec<ValueId>,
    #[slot(args1_ty)]
    pub args1: Vec<ValueId>,
    pub args0_ty: Vec<Type<'a>>,
    pub args1_ty: Vec<Type<'a>>,
    pub outs: Vec<Type<'a>>,
}

///
/// Generic form only (result type `outs` inferred in C++).
#[mlir::op(
    "test.format_infer_type_all_types",
    results(outs)
)]
pub struct FormatInferTypeAllTypesOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub args_ty: Vec<Type<'a>>,
    pub outs: Vec<Type<'a>>,
}

///
/// Generic form only (result type `result` inferred in C++).
#[mlir::op(
    "test.format_infer_type",
    results(result)
)]
pub struct FormatInferTypeOp<'a> {
    pub result: Type<'a>,
}

///
/// Generic form only (result type `outs` inferred in C++).
#[mlir::op(
    "test.format_infer_type_regions",
    results(outs)
)]
pub struct FormatInferTypeRegionsOp<'a> {
    pub region: RegionId,
    pub outs: Vec<Type<'a>>,
}

///
/// Generic form only (result type `outs` inferred in C++).
#[mlir::op(
    "test.format_infer_type_variadic_operands",
    results(outs),
    traits(AttrSizedOperandSegments)
)]
pub struct FormatInferTypeVariadicOperandsOp<'a> {
    #[slot(a_ty)]
    pub a: Vec<ValueId>,
    #[slot(b_ty)]
    pub b: Vec<ValueId>,
    #[dtype(is = i32)]
    pub a_ty: Type<'a>,
    #[dtype(is = i64)]
    pub b_ty: Type<'a>,
    pub outs: Vec<Type<'a>>,
}

#[mlir::op(
    "test.format_infer_variadic_type_from_non_variadic",
    format = "$args attr-dict `:` type($result)",
    results(result),
    traits(SameOperandsAndResultType)
)]
pub struct FormatInferVariadicTypeFromNonVariadic<'a> {
    #[slot(result)]
    pub args: Vec<ValueId>,
    pub result: Type<'a>,
}

#[mlir::op(
    "test.format_literal_following_optional_group",
    format = "(`(` $value^ `)`)? `:` $type attr-dict",
    ods("type" = C::Type(None))
)]
pub struct FormatLiteralFollowingOptionalGroup<'a> {
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub value: Option<Attribute<'a>>,
}

#[mlir::op(
    "test.format_literal_op",
    format = "`keyword_$.` `->` `:` `,` `=` `<` `>` `(` `)` `[` `]` `` `(` ` ` `)` `?` `+` `*` `{` `\\n` `}` attr-dict"
)]
pub struct FormatLiteralOp<'a> {
}

#[mlir::op(
    "test.format_maybe_empty_type",
    format = "$in `:` type($in) attr-dict"
)]
pub struct FormatMaybeEmptyType<'a> {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    #[dtype(strip = "test.optional_value_type")]
    pub in_ty: Type<'a>,
}

#[mlir::op(
    "test.format_multiple_variadic_operands",
    format = "` ` `(` $operand0 `)` `,` `(` $operand1 `:` type($operand1) `)` attr-dict",
    traits(AttrSizedOperandSegments)
)]
pub struct FormatMultipleVariadicOperands<'a> {
    #[slot(operand0_ty)]
    pub operand0: Vec<ValueId>,
    #[slot(operand1_ty)]
    pub operand1: Vec<ValueId>,
    #[dtype(is = i64)]
    pub operand0_ty: Type<'a>,
    pub operand1_ty: Vec<Type<'a>>,
}

#[mlir::op(
    "test.format_multiple_variadic_results",
    format = "`:` `(` type($result0) `)` `,` `(` type($result1) `)` attr-dict",
    results(
        result0,
        result1
    ),
    segments = "results",
    traits(AttrSizedResultSegments)
)]
pub struct FormatMultipleVariadicResults<'a> {
    #[dtype(is = i64)]
    pub result0: Vec<Type<'a>>,
    pub result1: Vec<Type<'a>>,
}

#[mlir::op(
    "test.format_nested_attr",
    format = "$nested attr-dict-with-keyword"
)]
pub struct FormatNestedAttr<'a> {
    #[attr(dialect = "test.cmpnd_nested")]
    pub nested: Attribute<'a>,
}

#[mlir::op(
    "test.format_cpmd_nested_attr",
    format = "`nested` $nested attr-dict-with-keyword"
)]
pub struct FormatNestedCompoundAttr<'a> {
    #[attr(dialect = "test.cmpnd_nested_outer")]
    pub nested: Attribute<'a>,
}

#[mlir::op(
    "test.format_cpmd_nested_type",
    format = "$nested `nested` type($nested) attr-dict-with-keyword"
)]
pub struct FormatNestedType<'a> {
    #[slot(nested_ty)]
    pub nested: ValueId,
    #[dtype(strip = "test.cmpnd_nested_outer")]
    pub nested_ty: Type<'a>,
}

#[mlir::op(
    "test.format_operand_a_op",
    format = "$buildable `,` $operand `:` qualified(type($buildable)) `,` qualified(type($operand)) attr-dict",
    kinds(operands = [
        K::Integer,
        K::MemRef
    ])
)]
pub struct FormatOperandAOp<'a> {
    #[slot(buildable_ty)]
    pub buildable: ValueId,
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i64)]
    pub buildable_ty: Type<'a>,
    pub operand_ty: Type<'a>,
}

#[mlir::op(
    "test.format_operand_b_op",
    format = "$buildable `,` $operand `:` type($operand) attr-dict",
    kinds(operands = [
        K::Integer,
        K::MemRef
    ])
)]
pub struct FormatOperandBOp<'a> {
    #[slot(buildable_ty)]
    pub buildable: ValueId,
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i64)]
    pub buildable_ty: Type<'a>,
    pub operand_ty: Type<'a>,
}

#[mlir::op(
    "test.format_operand_c_op",
    format = "$buildable `,` $operand `:` qualified(type($buildable)) `,` qualified(type($operand)) attr-dict",
    kinds(operands = [
        K::Integer,
        K::MemRef
    ])
)]
pub struct FormatOperandCOp<'a> {
    #[slot(buildable_ty)]
    pub buildable: ValueId,
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i64)]
    pub buildable_ty: Type<'a>,
    pub operand_ty: Type<'a>,
}

#[mlir::op(
    "test.format_operand_d_op",
    format = "$buildable `,` $operand `:` type($operand) attr-dict",
    kinds(operands = [
        K::Integer,
        K::MemRef
    ])
)]
pub struct FormatOperandDOp<'a> {
    #[slot(buildable_ty)]
    pub buildable: ValueId,
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i64)]
    pub buildable_ty: Type<'a>,
    pub operand_ty: Type<'a>,
}

#[mlir::op(
    "test.format_operand_e_op",
    format = "$buildable `,` $operand `:` type($buildable) `,` type($operand) attr-dict",
    kinds(operands = [
        K::Integer,
        K::MemRef
    ])
)]
pub struct FormatOperandEOp<'a> {
    #[slot(buildable_ty)]
    pub buildable: ValueId,
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i64)]
    pub buildable_ty: Type<'a>,
    pub operand_ty: Type<'a>,
}

#[mlir::op(
    "test.format_opt_attr_op_a",
    format = "(`(` $opt_attr^ `)`)? attr-dict",
    ods("opt_attr" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct FormatOptAttrAOp<'a> {
    #[attr(int = "i64")]
    pub opt_attr: Option<Attribute<'a>>,
}

#[mlir::op(
    "test.format_opt_attr_op_b",
    format = "($opt_attr^)? attr-dict",
    ods("opt_attr" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct FormatOptAttrBOp<'a> {
    #[attr(int = "i64")]
    pub opt_attr: Option<Attribute<'a>>,
}

#[mlir::op(
    "test.format_opt_symbol_name_attr_op",
    format = "($opt_attr^)? attr-dict",
    ods("opt_attr" = C::Str)
)]
pub struct FormatOptSymbolNameAttrOp<'a> {
    #[attr(symbol)]
    pub opt_attr: Option<Attribute<'a>>,
}

#[mlir::op(
    "test.format_opt_symbol_ref_attr_op",
    format = "($opt_attr^)? attr-dict",
    ods("opt_attr" = C::SymbolRef)
)]
pub struct FormatOptSymbolRefAttrOp<'a> {
    pub opt_attr: Option<Attribute<'a>>,
}

#[mlir::op(
    "test.format_optional_default_attrs",
    format = "($str^)? ($sym^)? ($e^)? attr-dict",
    ods(
        "str" = C::Str,
        "sym" = C::Str,
        "e" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: Some(&[
                5,
                10,
                4294967296
            ])
        }
    )
)]
pub struct FormatOptionalDefaultAttrs<'a> {
    pub str: Option<Attribute<'a>>,
    #[attr(symbol)]
    pub sym: Option<Attribute<'a>>,
    pub e: Option<Attribute<'a>>,
}

#[mlir::op(
    "test.format_optional_default_enum_attr",
    format = "($e^)? attr-dict",
    ods("e" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: Some(&[
            5,
            10,
            4294967296
        ])
    })
)]
pub struct FormatOptionalDefaultEnumAttrs<'a> {
    pub e: Option<Attribute<'a>>,
}

#[mlir::op(
    "test.format_optional_enum_attr",
    format = "($attr^)? attr-dict",
    ods("attr" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: Some(&[
            5,
            10,
            4294967296
        ])
    })
)]
pub struct FormatOptionalEnumAttr<'a> {
    pub attr: Option<Attribute<'a>>,
}

#[mlir::op(
    "test.format_optional_operand_result_a_op",
    format = "`(` $optional `:` type($optional) `)` `:` type($optional_res) (`[` $variadic^ `]`)? attr-dict",
    results(optional_res),
    traits(AttrSizedOperandSegments)
)]
pub struct FormatOptionalOperandResultAOp<'a> {
    #[slot(optional_ty)]
    pub optional: Vec<ValueId>,
    #[slot(variadic_ty)]
    pub variadic: Vec<ValueId>,
    #[dtype(is = i64)]
    pub optional_ty: Type<'a>,
    #[dtype(is = i64)]
    pub variadic_ty: Type<'a>,
    #[dtype(is = i64)]
    pub optional_res: Vec<Type<'a>>,
}

#[mlir::op(
    "test.format_optional_operand_result_b_op",
    format = "(`(` $optional^ `:` type($optional) `)`)? `:` type($optional_res) (`[` $variadic^ `]`)? attr-dict",
    results(optional_res),
    traits(AttrSizedOperandSegments)
)]
pub struct FormatOptionalOperandResultBOp<'a> {
    #[slot(optional_ty)]
    pub optional: Vec<ValueId>,
    #[slot(variadic_ty)]
    pub variadic: Vec<ValueId>,
    #[dtype(is = i64)]
    pub optional_ty: Type<'a>,
    #[dtype(is = i64)]
    pub variadic_ty: Type<'a>,
    #[dtype(is = i64)]
    pub optional_res: Vec<Type<'a>>,
}

#[mlir::op(
    "test.format_optional_prop_dict",
    format = "prop-dict attr-dict",
    ods("b" = C::AnyInt)
)]
pub struct FormatOptionalPropDict<'a> {
    #[attr(prop = "?str", default = "[]")]
    pub a: Option<Attribute<'a>>,
    #[attr(prop = "i32", default = "1")]
    pub b: Option<Attribute<'a>>,
}

#[mlir::op(
    "test.format_optional_result_a_op",
    format = "(`:` type($optional)^ `->` type($variadic))? attr-dict",
    results(
        optional,
        variadic
    ),
    segments = "results",
    traits(AttrSizedResultSegments)
)]
pub struct FormatOptionalResultAOp<'a> {
    #[dtype(is = i64)]
    pub optional: Vec<Type<'a>>,
    #[dtype(is = i64)]
    pub variadic: Vec<Type<'a>>,
}

#[mlir::op(
    "test.format_optional_result_b_op",
    format = "(`:` type($optional) `->` type($variadic)^)? attr-dict",
    results(
        optional,
        variadic
    ),
    segments = "results",
    traits(AttrSizedResultSegments)
)]
pub struct FormatOptionalResultBOp<'a> {
    #[dtype(is = i64)]
    pub optional: Vec<Type<'a>>,
    #[dtype(is = i64)]
    pub variadic: Vec<Type<'a>>,
}

///
/// Generic form only (FormatOptionalResultCOp: format: unexpected `^)? attr-dict`).
#[mlir::op(
    "test.format_optional_result_c_op",
    results(
        optional,
        variadic
    ),
    segments = "results",
    traits(AttrSizedResultSegments)
)]
pub struct FormatOptionalResultCOp<'a> {
    #[dtype(is = i64)]
    pub optional: Vec<Type<'a>>,
    #[dtype(is = i64)]
    pub variadic: Vec<Type<'a>>,
}

#[mlir::op(
    "test.format_optional_result_d_op",
    format = "(`:` type($optional)^)? attr-dict",
    results(optional)
)]
pub struct FormatOptionalResultDOp<'a> {
    pub optional: Vec<Type<'a>>,
}

#[mlir::op(
    "test.format_optional_unit_attribute",
    format = "(`is_optional` $is_optional^)? attr-dict",
    ods("is_optional" = C::Unit)
)]
pub struct FormatOptionalUnitAttr<'a> {
    pub is_optional: bool,
}

#[mlir::op(
    "test.format_optional_unit_attribute_no_elide",
    format = "($is_optional^)? attr-dict",
    ods("is_optional" = C::Unit)
)]
pub struct FormatOptionalUnitAttrNoElide<'a> {
    pub is_optional: bool,
}

#[mlir::op(
    "test.format_optional_unit_property",
    format = "(`is_optional` $is_optional^)? attr-dict",
    ods("is_optional" = C::Unit)
)]
pub struct FormatOptionalUnitProperty<'a> {
    #[attr(unit_prop)]
    pub is_optional: bool,
}

#[mlir::op(
    "test.format_optional_unit_property_no_elide",
    format = "($is_optional^)? attr-dict",
    ods("is_optional" = C::Unit)
)]
pub struct FormatOptionalUnitPropertyNoElide<'a> {
    #[attr(unit_prop)]
    pub is_optional: bool,
}

#[mlir::op(
    "test.format_optional_else",
    format = "(`then` $isFirstBranchPresent^):(`else`)? attr-dict",
    ods("isFirstBranchPresent" = C::Unit)
)]
pub struct FormatOptionalWithElse<'a> {
    #[attr(name = "isFirstBranchPresent")]
    pub is_first_branch_present: bool,
}

#[mlir::op(
    "test.format_qual_cpmd_nested_attr",
    format = "`nested` qualified($nested) attr-dict-with-keyword"
)]
pub struct FormatQualifiedCompoundAttr<'a> {
    #[attr(dialect = "test.cmpnd_nested_outer")]
    pub nested: Attribute<'a>,
}

#[mlir::op(
    "test.format_qual_cpmd_nested_type",
    format = "$nested `nested` qualified(type($nested)) attr-dict-with-keyword"
)]
pub struct FormatQualifiedNestedType<'a> {
    #[slot(nested_ty)]
    pub nested: ValueId,
    #[dtype(strip = "test.cmpnd_nested_outer")]
    pub nested_ty: Type<'a>,
}

#[mlir::op(
    "test.format_region_a_op",
    format = "$region attr-dict"
)]
pub struct FormatRegionAOp<'a> {
    pub region: RegionId,
}

#[mlir::op(
    "test.format_region_b_op",
    format = "$region attr-dict"
)]
pub struct FormatRegionBOp<'a> {
    pub region: RegionId,
}

#[mlir::op(
    "test.format_region_c_op",
    format = "(`region` $region^)? attr-dict"
)]
pub struct FormatRegionCOp<'a> {
    pub region: RegionId,
}

#[mlir::op(
    "test.format_result_a_op",
    format = "type($result) attr-dict",
    results(
        buildable_res,
        result
    ),
    kinds(results = [
        K::Integer,
        K::MemRef
    ])
)]
pub struct FormatResultAOp<'a> {
    #[dtype(is = i64)]
    pub buildable_res: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op(
    "test.format_result_b_op",
    format = "qualified(type($buildable_res)) `,` qualified(type($result)) attr-dict",
    results(
        buildable_res,
        result
    ),
    kinds(results = [
        K::Integer,
        K::MemRef
    ])
)]
pub struct FormatResultBOp<'a> {
    #[dtype(is = i64)]
    pub buildable_res: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op(
    "test.format_result_c_op",
    format = "functional-type($buildable_res, $result) attr-dict",
    results(
        buildable_res,
        result
    ),
    kinds(results = [
        K::Integer,
        K::MemRef
    ])
)]
pub struct FormatResultCOp<'a> {
    #[dtype(is = i64)]
    pub buildable_res: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op(
    "test.format_successor_a_op",
    format = "$targets attr-dict",
    traits(IsTerminator)
)]
pub struct FormatSuccessorAOp<'a> {
    #[successor]
    pub targets: Vec<BlockId>,
}

#[mlir::op(
    "test.format_symbol_name_attr_op",
    format = "$attr attr-dict",
    ods("attr" = C::Str)
)]
pub struct FormatSymbolNameAttrOp<'a> {
    #[attr(symbol)]
    pub attr: Attribute<'a>,
}

#[mlir::op(
    "test.format_two_variadic_operands_no_buildable_type_op",
    format = "`(` $a `:` type($a) `)` `->` `(` $b `:` type($b) `)` attr-dict",
    traits(AttrSizedOperandSegments)
)]
pub struct FormatTwoVariadicOperandsNoBuildableTypeOp<'a> {
    #[slot(a_ty)]
    pub a: Vec<ValueId>,
    #[slot(b_ty)]
    pub b: Vec<ValueId>,
    pub a_ty: Vec<Type<'a>>,
    pub b_ty: Vec<Type<'a>>,
}

///
/// Generic form only (result type `result` inferred in C++).
#[mlir::op(
    "test.format_types_match_attr",
    results(result)
)]
pub struct FormatTypesMatchAttrOp<'a> {
    pub value: Attribute<'a>,
    pub result: Type<'a>,
}

///
/// Generic form only (result type `result` inferred in C++).
#[mlir::op(
    "test.format_types_match_context",
    results(result)
)]
pub struct FormatTypesMatchContextOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'a>,
    pub result: Type<'a>,
}

#[mlir::op(
    "test.format_types_match_optional",
    format = "(`(` $optional^ `:` type($result) `)`)? attr-dict",
    results(result)
)]
pub struct FormatTypesMatchOptionalOp<'a> {
    #[slot(optional_ty)]
    pub optional: Vec<ValueId>,
    pub optional_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

#[mlir::op(
    "test.format_types_match_var",
    format = "attr-dict $value `:` type($value)",
    results(result)
)]
pub struct FormatTypesMatchVarOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    pub result: Type<'a>,
}

///
/// Generic form only (result type `result` inferred in C++).
#[mlir::op(
    "test.format_types_match_variadic",
    results(result)
)]
pub struct FormatTypesMatchVariadicOp<'a> {
    #[slot(value_ty)]
    pub value: Vec<ValueId>,
    pub value_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

#[mlir::op(
    "test.format_variadic_of_variadic_operand",
    format = "$operand `:` type($operand) attr-dict",
    ods("operand_segments" = C::DenseArray {
        elem: Elem::Int(32),
        order: None,
        min: None
    })
)]
pub struct FormatVariadicOfVariadicOperand<'a> {
    #[slot(operand_ty, groups = "operand_segments")]
    pub operand: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub operand_segments: Attribute<'a>,
    #[dtype(is = i64)]
    pub operand_ty: Type<'a>,
}

#[mlir::op(
    "test.format_variadic_operand",
    format = "$operand `:` type($operand) attr-dict"
)]
pub struct FormatVariadicOperand<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    #[dtype(is = i64)]
    pub operand_ty: Type<'a>,
}

#[mlir::op(
    "test.format_variadic_region_a_op",
    format = "$regions attr-dict"
)]
pub struct FormatVariadicRegionAOp<'a> {
    pub regions: Vec<RegionId>,
}

#[mlir::op(
    "test.format_variadic_region_b_op",
    format = "($regions^ `found_regions`)? attr-dict"
)]
pub struct FormatVariadicRegionBOp<'a> {
    pub regions: Vec<RegionId>,
}

#[mlir::op(
    "test.format_variadic_result",
    format = "`:` type($result) attr-dict",
    results(result)
)]
pub struct FormatVariadicResult<'a> {
    #[dtype(is = i64)]
    pub result: Vec<Type<'a>>,
}

///
/// Generic form only (OIListAllowedLiteral: format: oilist: a clause without a variable).
#[mlir::op("test.oilist_allowed_literal")]
pub struct OIListAllowedLiteral<'a> {
}

#[mlir::op(
    "test.oilist_custom",
    format = "oilist(`private` `(` $arg0 `:` type($arg0) `)` | `reduction` custom<CustomOptionalOperand>($optOperand) | `nowait` $nowait) attr-dict",
    traits(AttrSizedOperandSegments),
    ods("nowait" = C::Unit)
)]
pub struct OIListCustom<'a> {
    #[slot(arg0_ty)]
    pub arg0: Vec<ValueId>,
    #[slot(opt_operand_ty, name = "optOperand")]
    pub opt_operand: Vec<ValueId>,
    pub nowait: bool,
    pub arg0_ty: Vec<Type<'a>>,
    #[dtype(is = i32)]
    pub opt_operand_ty: Type<'a>,
}

#[mlir::op(
    "test.oilist_with_simple_args",
    format = "oilist(`keyword` $arg0 `:` type($arg0) | `otherKeyword` $arg1 `:` type($arg1) | `thirdKeyword` $arg2 `:` type($arg2)) attr-dict",
    traits(AttrSizedOperandSegments)
)]
pub struct OIListSimple<'a> {
    #[slot(arg0_ty)]
    pub arg0: Vec<ValueId>,
    #[slot(arg1_ty)]
    pub arg1: Vec<ValueId>,
    #[slot(arg2_ty)]
    pub arg2: Vec<ValueId>,
    pub arg0_ty: Vec<Type<'a>>,
    pub arg1_ty: Vec<Type<'a>>,
    pub arg2_ty: Vec<Type<'a>>,
}

#[mlir::op(
    "test.oilist_with_keywords_only",
    format = "oilist(`keyword` $keyword | `otherKeyword` $otherKeyword | `thirdKeyword` $diffNameUnitAttrKeyword) attr-dict",
    ods(
        "keyword" = C::Unit,
        "otherKeyword" = C::Unit,
        "diffNameUnitAttrKeyword" = C::Unit
    )
)]
pub struct OIListTrivial<'a> {
    pub keyword: bool,
    #[attr(name = "otherKeyword")]
    pub other_keyword: bool,
    #[attr(name = "diffNameUnitAttrKeyword")]
    pub diff_name_unit_attr_keyword: bool,
}

#[mlir::op(
    "test.oilist_with_keywords_only_properties",
    format = "oilist(`keyword` $keyword | `otherKeyword` $otherKeyword | `thirdKeyword` $diffNameUnitPropKeyword) attr-dict",
    ods(
        "keyword" = C::Unit,
        "otherKeyword" = C::Unit,
        "diffNameUnitPropKeyword" = C::Unit
    )
)]
pub struct OIListTrivialProperties<'a> {
    #[attr(unit_prop)]
    pub keyword: bool,
    #[attr(name = "otherKeyword", unit_prop)]
    pub other_keyword: bool,
    #[attr(name = "diffNameUnitPropKeyword", unit_prop)]
    pub diff_name_unit_prop_keyword: bool,
}

#[mlir::op(
    "test.oilist_variadic_with_parens",
    format = "oilist(`keyword` `(` $arg0 `:` type($arg0) `)` | `otherKeyword` `(` $arg1 `:` type($arg1) `)` | `thirdKeyword` `(` $arg2 `:` type($arg2) `)`) attr-dict",
    traits(AttrSizedOperandSegments)
)]
pub struct OIListVariadic<'a> {
    #[slot(arg0_ty)]
    pub arg0: Vec<ValueId>,
    #[slot(arg1_ty)]
    pub arg1: Vec<ValueId>,
    #[slot(arg2_ty)]
    pub arg2: Vec<ValueId>,
    pub arg0_ty: Vec<Type<'a>>,
    pub arg1_ty: Vec<Type<'a>>,
    pub arg2_ty: Vec<Type<'a>>,
}

#[mlir::op(
    "test.op.with_dot_in_name",
    format = "attr-dict"
)]
pub struct OpWithDotInNameOp<'a> {
}

#[mlir::op(
    "test.op_with_two_default_bit_enum_props",
    format = "($value1^)? ($value2^)? attr-dict"
)]
pub struct OpWithTwoDefaultBitEnumProps<'a> {
    #[attr(int = "i32", default = "1", bits = "/, /read=1;write=2;execute=4")]
    pub value1: Option<Attribute<'a>>,
    #[attr(int = "i32", default = "1", bits = "/ | /user=1;group=2;other=4")]
    pub value2: Option<Attribute<'a>>,
}

#[mlir::op(
    "test.op_with_two_default_enum_props",
    format = "($value1^)? ($value2^)? attr-dict"
)]
pub struct OpWithTwoDefaultEnumProps<'a> {
    pub value1: Option<Attribute<'a>>,
    pub value2: Option<Attribute<'a>>,
}

/// `test.parse_custom_operation_name_api`: noop that exercises the parseCustomOperationName API
///
/// Generic form only (directive `custom<CustomOperationNameEntry>`).
#[mlir::op(
    "test.parse_custom_operation_name_api",
    ods("name" = C::Str)
)]
pub struct ParseCustomOperationNameAPI<'a> {
    pub name: Attribute<'a>,
}

/// `test.polyfor`: polyfor operation
///
/// Test op with multiple region arguments, each argument of index type.
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "test.polyfor",
    custom
)]
pub struct PolyForOp<'a> {
    pub region: RegionId,
}

/// `test.pretty_printed_region`: pretty_printed_region operation
///
/// Test-op can be printed either in a "pretty" or "non-pretty" way based on
/// some criteria. The custom parser parsers both the versions while testing
/// APIs: parseCustomOperationName & parseGenericOperationAfterOpName.
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "test.pretty_printed_region",
    custom,
    results(result),
    traits(
        SingleBlock,
        SingleBlockImplicitTerminator = TestReturnOp
    )
)]
pub struct PrettyPrintedRegionOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    pub region: RegionId,
    pub input1_ty: Type<'a>,
    pub input2_ty: Type<'a>,
    pub result: Type<'a>,
}

/// `test.attr_with_loc`: op's attribute has a location
///
/// Generic form only (directive `custom<OptionalLoc>`).
#[mlir::op("test.attr_with_loc")]
pub struct TestAttrWithLoc<'a> {
    #[attr(name = "loc")]
    pub loc_: Attribute<'a>,
    pub value: Attribute<'a>,
}

#[mlir::op(
    "test.ellipsis",
    format = "`(` $operands (`...` $variadic^)? `)` attr-dict `:` type($operands) `...`",
    ods("variadic" = C::Unit)
)]
pub struct TestEllipsisOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub variadic: bool,
    pub operands_ty: Vec<Type<'a>>,
}

#[mlir::op(
    "test.variadic_args_types_split",
    format = "$str (`,` $args^)? attr-dict (`:` type($args)^)?",
    ods("str" = C::Str)
)]
pub struct VariadicArgsTypesSplit<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub str: Attribute<'a>,
    pub args_ty: Vec<Type<'a>>,
}

/// `test.wrapping_region`: wrapping region operation
///
/// Test op wrapping another op in a region, to test calling
/// parseGenericOperation from the custom parser.
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "test.wrapping_region",
    custom,
    results(result),
    traits(
        SingleBlock,
        SingleBlockImplicitTerminator = TestReturnOp
    )
)]
pub struct WrappingRegionOp<'a> {
    pub region: RegionId,
    pub result: Vec<Type<'a>>,
}

/// The `test` dialect.
#[mlir::dialect(
    "test",
    ops = [
        AffineScopeOp<'a>,
        AllocaScopeRegionOp<'a>,
        AnotherThreeResultOp<'a>,
        AnotherTwoResultOp<'a>,
        AnyAttrOfOp<'a>,
        AnyCondOp<'a>,
        ArgAndResHaveFixedElementTypesOp<'a>,
        ArrayOfAttrOp<'a>,
        AsmBlockNameOp<'a>,
        AsmDialectInterfaceOp<'a>,
        AsmInterfaceOp<'a>,
        AttrSizedOperandOp<'a>,
        AttrSizedResultCompileTestOp<'a>,
        AttrSizedResultOp<'a>,
        AttrWithTraitOp<'a>,
        BlackHoleOp<'a>,
        BlockArgumentNameFromTypeInterfaceOp<'a>,
        BlockArgumentNameFromTypeOp<'a>,
        BroadcastableOp<'a>,
        BufferBasedOp<'a>,
        CallWithSegmentsOp<'a>,
        ChildOp<'a>,
        ChildWithAncestor<'a>,
        ChildWithAncestorOneOf<'a>,
        ChildWithParentOneOf<'a>,
        CompareOp<'a>,
        ComplexOp<'a>,
        ComplexTensorOp<'a>,
        ConditionalSideEffectOp<'a>,
        ConditionallySpeculatableOp<'a>,
        ConfinedDenseArrayAttrOp<'a>,
        ConversionCallOp<'a>,
        ConversionFuncOp<'a>,
        ConvertBlockArgsOp<'a>,
        CopyOp<'a>,
        CustomDimensionListAttrOp<'a>,
        CustomFormatFallbackOp<'a>,
        CustomResultsNameOp<'a>,
        DataLayoutQueryOp<'a>,
        DefaultDialectOp<'a>,
        DenseArrayAttrOp<'a>,
        DenseArrayNonNegativeOp<'a>,
        DenseArrayStrictlyPositiveAttrOp<'a>,
        DerivedTypeAttrOp<'a>,
        ElementwiseMappableOp<'a>,
        ElseAnchorOp<'a>,
        FloatAttrOp<'a>,
        FloatElementsAttrOp<'a>,
        FoldToCallOp<'a>,
        FormatAllTypesMatchAttrOp<'a>,
        FormatAllTypesMatchVarOp<'a>,
        FormatAttrDictWithKeywordOp<'a>,
        FormatAttrOp<'a>,
        FormatBuildableTypeOp<'a>,
        FormatCompoundAttr<'a>,
        FormatCustomDirectiveAttrDict<'a>,
        FormatCustomDirectiveAttributes<'a>,
        FormatCustomDirectiveOperands<'a>,
        FormatCustomDirectiveOperandsAndTypes<'a>,
        FormatCustomDirectiveRegions<'a>,
        FormatCustomDirectiveResults<'a>,
        FormatCustomDirectiveResultsWithTypeRefs<'a>,
        FormatCustomDirectiveSpacing<'a>,
        FormatCustomDirectiveSuccessors<'a>,
        FormatCustomDirectiveWithOptionalOperandRef<'a>,
        FormatFormatRegionImplicitTerminatorAOp<'a>,
        FormatInferType2Op<'a>,
        FormatInferTypeAllOperandsAndTypesOneOperandOp<'a>,
        FormatInferTypeAllOperandsAndTypesOp<'a>,
        FormatInferTypeAllOperandsAndTypesTwoOperandsOp<'a>,
        FormatInferTypeAllTypesOp<'a>,
        FormatInferTypeOp<'a>,
        FormatInferTypeRegionsOp<'a>,
        FormatInferTypeVariadicOperandsOp<'a>,
        FormatInferVariadicTypeFromNonVariadic<'a>,
        FormatLiteralFollowingOptionalGroup<'a>,
        FormatLiteralOp<'a>,
        FormatMaybeEmptyType<'a>,
        FormatMultipleVariadicOperands<'a>,
        FormatMultipleVariadicResults<'a>,
        FormatNestedAttr<'a>,
        FormatNestedCompoundAttr<'a>,
        FormatNestedType<'a>,
        FormatOperandAOp<'a>,
        FormatOperandBOp<'a>,
        FormatOperandCOp<'a>,
        FormatOperandDOp<'a>,
        FormatOperandEOp<'a>,
        FormatOptAttrAOp<'a>,
        FormatOptAttrBOp<'a>,
        FormatOptSymbolNameAttrOp<'a>,
        FormatOptSymbolRefAttrOp<'a>,
        FormatOptionalDefaultAttrs<'a>,
        FormatOptionalDefaultEnumAttrs<'a>,
        FormatOptionalEnumAttr<'a>,
        FormatOptionalOperandResultAOp<'a>,
        FormatOptionalOperandResultBOp<'a>,
        FormatOptionalPropDict<'a>,
        FormatOptionalResultAOp<'a>,
        FormatOptionalResultBOp<'a>,
        FormatOptionalResultCOp<'a>,
        FormatOptionalResultDOp<'a>,
        FormatOptionalUnitAttr<'a>,
        FormatOptionalUnitAttrNoElide<'a>,
        FormatOptionalUnitProperty<'a>,
        FormatOptionalUnitPropertyNoElide<'a>,
        FormatOptionalWithElse<'a>,
        FormatQualifiedCompoundAttr<'a>,
        FormatQualifiedNestedType<'a>,
        FormatRegionAOp<'a>,
        FormatRegionBOp<'a>,
        FormatRegionCOp<'a>,
        FormatResultAOp<'a>,
        FormatResultBOp<'a>,
        FormatResultCOp<'a>,
        FormatSuccessorAOp<'a>,
        FormatSymbolNameAttrOp<'a>,
        FormatTwoVariadicOperandsNoBuildableTypeOp<'a>,
        FormatTypesMatchAttrOp<'a>,
        FormatTypesMatchContextOp<'a>,
        FormatTypesMatchOptionalOp<'a>,
        FormatTypesMatchVarOp<'a>,
        FormatTypesMatchVariadicOp<'a>,
        FormatVariadicOfVariadicOperand<'a>,
        FormatVariadicOperand<'a>,
        FormatVariadicRegionAOp<'a>,
        FormatVariadicRegionBOp<'a>,
        FormatVariadicResult<'a>,
        ForwardBufferOp<'a>,
        FourEqualsFive<'a>,
        FunctionalRegionOp<'a>,
        GetTupleElementOp<'a>,
        GraphRegionOp<'a>,
        I32ElementsAttrOp<'a>,
        I32EnumAttrOp<'a>,
        I64EnumAttrOp<'a>,
        ILLegalOpA<'a>,
        ILLegalOpB<'a>,
        ILLegalOpC<'a>,
        ILLegalOpD<'a>,
        ILLegalOpE<'a>,
        ILLegalOpF<'a>,
        ILLegalOpG<'a>,
        IfFirstOperandIsNoneThenSoIsSecond<'a>,
        IllegalOpTerminator<'a>,
        IllegalOpWithRegion<'a>,
        IllegalOpWithRegionAnchor<'a>,
        IndexElementsAttrOp<'a>,
        IntAttrOp<'a>,
        IntElementsAttrOp<'a>,
        IntTypesOp<'a>,
        IsolatedGraphRegionOp<'a>,
        IsolatedOneRegionOp<'a>,
        IsolatedRegionOp<'a>,
        IsolatedRegionsOp<'a>,
        LegalOpA<'a>,
        LegalOpB<'a>,
        LegalOpC<'a>,
        LegalOpD<'a>,
        LessThanOp<'a>,
        LoopBlockOp<'a>,
        LoopBlockTerminatorOp<'a>,
        MakeTupleOp<'a>,
        ManyArgsOp<'a>,
        ManyRegionsOp<'a>,
        MixedNormalVariadicOperandOp<'a>,
        MixedNormalVariadicResults<'a>,
        MixedVOperandInOutI32Op<'a>,
        MixedVOperandOp1<'a>,
        MixedVOperandOp2<'a>,
        MixedVOperandOp3<'a>,
        MixedVOperandOp4<'a>,
        MixedVOperandOp5<'a>,
        MixedVOperandOp6<'a>,
        MixedVOperandOp7<'a>,
        MixedVResultOp1<'a>,
        MixedVResultOp2<'a>,
        MixedVResultOp3<'a>,
        MultiTensorRankOf<'a>,
        NDTensorOfOp<'a>,
        NestedTupleOp<'a>,
        NeverSpeculatableOp<'a>,
        NonNegIntAttrOp<'a>,
        OIListAllowedLiteral<'a>,
        OIListCustom<'a>,
        OIListSimple<'a>,
        OIListTrivial<'a>,
        OIListTrivialProperties<'a>,
        OIListVariadic<'a>,
        OneI32ResultOp<'a>,
        OneRegionOp<'a>,
        OneRegionWithOperandsOp<'a>,
        OneRegionWithRecursiveMemoryEffectsOp<'a>,
        OneResultOp1<'a>,
        OneResultOp2<'a>,
        OneResultOp3<'a>,
        OneToTwo<'a>,
        OneVResOneVOperandOp1<'a>,
        OneVResOneVOperandOp2<'a>,
        OpA<'a>,
        OpAllAttrConstraint1<'a>,
        OpAllAttrConstraint2<'a>,
        OpAttrMatch1<'a>,
        OpAttrMatch2<'a>,
        OpAttrMatch3<'a>,
        OpAttrMatch4<'a>,
        OpB<'a>,
        OpC<'a>,
        OpCrashLong<'a>,
        OpCrashShort<'a>,
        OpD<'a>,
        OpE<'a>,
        OpF<'a>,
        OpFuncRef<'a>,
        OpG<'a>,
        OpH<'a>,
        OpI<'a>,
        OpInterleavedOperandAttribute1<'a>,
        OpInterleavedOperandAttribute2<'a>,
        OpJ<'a>,
        OpK<'a>,
        OpM<'a>,
        OpN<'a>,
        OpNativeCodeCall1<'a>,
        OpNativeCodeCall2<'a>,
        OpNativeCodeCall3<'a>,
        OpNativeCodeCall4<'a>,
        OpNativeCodeCall5<'a>,
        OpNativeCodeCall6<'a>,
        OpNativeCodeCall7<'a>,
        OpNonNorm<'a>,
        OpNorm<'a>,
        OpNormRet<'a>,
        OpO<'a>,
        OpP<'a>,
        OpQ<'a>,
        OpR<'a>,
        OpS<'a>,
        OpSymbolBindingA<'a>,
        OpSymbolBindingB<'a>,
        OpSymbolBindingC<'a>,
        OpSymbolBindingD<'a>,
        OpSymbolBindingNoResult<'a>,
        OpWithBitEnum<'a>,
        OpWithBitEnumPropNamed<'a>,
        OpWithBitEnumVerticalBar<'a>,
        OpWithDataLayoutOp<'a>,
        OpWithDotInNameOp<'a>,
        OpWithEnum<'a>,
        OpWithEnumProp<'a>,
        OpWithEnumPropAttrForm<'a>,
        OpWithEnumPropAttrFormAlways<'a>,
        OpWithInferTypeAdaptorInterfaceOp<'a>,
        OpWithInferTypeInterfaceOp<'a>,
        OpWithPropertyPredicates<'a>,
        OpWithRefineTypeInterfaceOp<'a>,
        OpWithResultShapeInterfaceOp<'a>,
        OpWithShapedTypeInferTypeAdaptorInterfaceOp<'a>,
        OpWithShapedTypeInferTypeInterfaceOp<'a>,
        OpWithSimpleEnum16Prop<'a>,
        OpWithSimpleEnum8Prop<'a>,
        OpWithTestBitEnum<'a>,
        OpWithTwoDefaultBitEnumProps<'a>,
        OpWithTwoDefaultEnumProps<'a>,
        OpX<'a>,
        OperandAndResultHaveSameElementCountAnyType<'a>,
        OperandRankEqualsResultSize<'a>,
        OperandZeroAndResultHaveSameElementCount<'a>,
        OperandZeroAndResultHaveSameElementType<'a>,
        OperandZeroAndResultHaveSameRank<'a>,
        OperandZeroAndResultHaveSameShape<'a>,
        OperandZeroAndResultHaveSameType<'a>,
        OperandsAndResultHaveSameRank<'a>,
        OperandsHaveSameElementType<'a>,
        OperandsHaveSameRank<'a>,
        OperandsHaveSameType<'a>,
        OptionalCustomAttrOp<'a>,
        OverriddenSymbolVisibilityOp<'a>,
        ParentOp<'a>,
        ParentOp1<'a>,
        ParseB64BytesOp<'a>,
        ParseCustomOperationNameAPI<'a>,
        ParseIntegerLiteralOp<'a>,
        ParseWrappedKeywordOp<'a>,
        PolyForOp<'a>,
        PositiveIntAttrOp<'a>,
        PrettyPrintedRegionOp<'a>,
        PromisedInterfacesOp<'a>,
        PureOp<'a>,
        RankLessThan2I8F32MemRefOp<'a>,
        RankedIntElementsAttrOp<'a>,
        RankedTensorOp<'a>,
        ReadBufferOp<'a>,
        RecursivelySpeculatableOp<'a>,
        RegionBufferBasedOp<'a>,
        RegionIfYieldOp<'a>,
        RegionYieldOp<'a>,
        ReifyBoundOp<'a>,
        ReifyShapedTypeUsingReifyDimOfResultOp<'a>,
        ReifyShapedTypeUsingReifyResultShapesOp<'a>,
        ReifyShapedTypeUsingReifyShapeOfResultOp<'a>,
        ResultHasSameTypeAsAttr<'a>,
        ResultNameFromTypeInterfaceOp<'a>,
        ResultNameFromTypeOp<'a>,
        ResultTypeWithTraitOp<'a>,
        SSACFGRegionOp<'a>,
        SameOperandAndResultElementTypeOp<'a>,
        SameOperandAndResultShapeOp<'a>,
        SameOperandAndResultTypeOp<'a>,
        SameOperandElementTypeOp<'a>,
        SameOperandShapeOp<'a>,
        SameOperandsResultType<'a>,
        SideEffectOp<'a>,
        SideEffectWithRegionOp<'a>,
        SignOp<'a>,
        SignlessLikeVariadic<'a>,
        SingleBlockImplicitTerminatorOp<'a>,
        SingleNoTerminatorCustomAsmOp<'a>,
        SingleNoTerminatorOp<'a>,
        SizedRegionOp<'a>,
        SlashAttrOp<'a>,
        SourceOp<'a>,
        StringAttrPrettyNameOp<'a>,
        StringElementsAttrOp<'a>,
        SymbolOp<'a>,
        SymbolScopeIsolatedOp<'a>,
        SymbolScopeOp<'a>,
        SymbolTableRegionOp<'a>,
        SymbolWithResultOp<'a>,
        TableGenBuildOp0<'a>,
        TableGenBuildOp1<'a>,
        TableGenBuildOp2<'a>,
        TableGenBuildOp3<'a>,
        TableGenBuildOp4<'a>,
        TableGenBuildOp5<'a>,
        TableGenBuildOp6<'a>,
        TableGenBuildOp7<'a>,
        TableGenConstant<'a>,
        TakesStaticMemRefOp<'a>,
        TensorBasedOp<'a>,
        TerminatorOp<'a>,
        TestAddIOp<'a>,
        TestAllocWithMultipleResults<'a>,
        TestAnotherTypeProducerOp<'a>,
        TestAttrWithLoc<'a>,
        TestBranchOp<'a>,
        TestCSEOfSingleBlockOp<'a>,
        TestCallAndStoreOp<'a>,
        TestCallOnDeviceOp<'a>,
        TestCallOp<'a>,
        TestCastOp<'a>,
        TestCommutative2Op<'a>,
        TestCommutativeOp<'a>,
        TestCrashingReturnOp<'a>,
        TestCreateMemrefOp<'a>,
        TestCreateTensorOp<'a>,
        TestDefaultAttrPrintOp<'a>,
        TestDefaultStrAttrHasValueOp<'a>,
        TestDefaultStrAttrNoValueOp<'a>,
        TestDestinationStyleOp<'a>,
        TestDialectCanonicalizerOp<'a>,
        TestDummyCastOp<'a>,
        TestDummyMemrefOp<'a>,
        TestDummyTensorOp<'a>,
        TestEffectsOpA<'a>,
        TestEffectsOpB<'a>,
        TestEffectsRead<'a>,
        TestEffectsResult<'a>,
        TestEffectsWrite<'a>,
        TestEitherHelperOpA<'a>,
        TestEitherHelperOpB<'a>,
        TestEitherOpA<'a>,
        TestEitherOpB<'a>,
        TestEitherOpC<'a>,
        TestEllipsisOp<'a>,
        TestFallthroughBranchOp<'a>,
        TestForceNewLayoutOp<'a>,
        TestGraphLoopOp<'a>,
        TestIdempotentTraitBinaryOp<'a>,
        TestIdempotentTraitOp<'a>,
        TestIgnoreArgMatchDstOp<'a>,
        TestIgnoreArgMatchSrcOp<'a>,
        TestIncrementOp<'a>,
        TestInternalBranchOp<'a>,
        TestInvalidOp<'a>,
        TestInvolutionTraitFailingOperationFolderOp<'a>,
        TestInvolutionTraitNoOperationFolderOp<'a>,
        TestInvolutionTraitSuccesfulOperationFolderOp<'a>,
        TestLargeCommutativeOp<'a>,
        TestLinalgConvOp<'a>,
        TestLinalgConvOpNotLinalgOp<'a>,
        TestLinalgFillOp<'a>,
        TestLinalgFillOpNotLinalgOp<'a>,
        TestLocationAttrOp<'a>,
        TestLocationDstNoResOp<'a>,
        TestLocationDstOp<'a>,
        TestLocationSrcNoResOp<'a>,
        TestLocationSrcOp<'a>,
        TestLoopTypesCompatOp<'a>,
        TestMergeBlocksOp<'a>,
        TestMultiSlotAlloca<'a>,
        TestNVVMRequiresSMArchCondOp<'a>,
        TestNVVMRequiresSMArchOrFamilyCondOp<'a>,
        TestNVVMRequiresSMFamilyCondHigherOp<'a>,
        TestNVVMRequiresSMFamilyCondMultiOp<'a>,
        TestNVVMRequiresSMFamilyCondOp<'a>,
        TestNVVMRequiresSMOp<'a>,
        TestNVVMRequirestSMArchCondMultiOp<'a>,
        TestNoTerminatorOp<'a>,
        TestOpConstant<'a>,
        TestOpFoldWithFoldAdaptor<'a>,
        TestOpInPlaceFold<'a>,
        TestOpInPlaceFoldAnchor<'a>,
        TestOpInPlaceFoldSuccess<'a>,
        TestOpInPlaceSelfFold<'a>,
        TestOpOptionallyImplementingInterface<'a>,
        TestOpUsingIntPropertyWithWorseBytecode<'a>,
        TestOpUsingPropertyInCustom<'a>,
        TestOpUsingPropertyInCustomAndOther<'a>,
        TestOpUsingPropertyRefInCustom<'a>,
        TestOpWithArrayProperties<'a>,
        TestOpWithDefaultValuedProperties<'a>,
        TestOpWithEmptyProperties<'a>,
        TestOpWithNiceProperties<'a>,
        TestOpWithOptionalProperties<'a>,
        TestOpWithProperties<'a>,
        TestOpWithPropertiesAndAttr<'a>,
        TestOpWithPropertiesAndInferredType<'a>,
        TestOpWithRegionFold<'a>,
        TestOpWithRegionFoldNoMemoryEffect<'a>,
        TestOpWithRegionPattern<'a>,
        TestOpWithRegionRef<'a>,
        TestOpWithSuccessorRef<'a>,
        TestOpWithVariadicResultsAndFolder<'a>,
        TestOpWithVariadicSegmentProperties<'a>,
        TestOpWithVersionedProperties<'a>,
        TestOpWithWrappedProperties<'a>,
        TestOpWithWrappedProperties2<'a>,
        TestPartialAlias<'a>,
        TestProducingBranchOp<'a>,
        TestPropOp<'a>,
        TestPropPatternOp1<'a>,
        TestPropPatternOp2<'a>,
        TestRecursiveRewriteOp<'a>,
        TestReflectBoundsOp<'a>,
        TestRegionBuilderOp<'a>,
        TestRegionTypeChangerOp<'a>,
        TestRegionTypesCompatOp<'a>,
        TestRemappedValueRegionOp<'a>,
        TestReturnOp<'a>,
        TestReturnWithIgnoredValueOp<'a>,
        TestRewriteOp<'a>,
        TestSignatureConversionNoConverterOp<'a>,
        TestSignatureConversionUndoOp<'a>,
        TestSlotTracker<'a>,
        TestStoreWithALoopRegion<'a>,
        TestStoreWithARegion<'a>,
        TestStoreWithARegionTerminator<'a>,
        TestTensorWithFutureLayoutOp<'a>,
        TestTokenAnyTypeOp<'a>,
        TestTokenConsumeOp<'a>,
        TestTokenConsumeWithoutTraitOp<'a>,
        TestTokenProduceOp<'a>,
        TestTokenProduceWithoutTraitOp<'a>,
        TestTokenRegionOp<'a>,
        TestTokenRegionWithoutTraitOp<'a>,
        TestTrackedValue<'a>,
        TestTransparentAlias<'a>,
        TestTransparentCastAlias<'a>,
        TestTransparentDualAlias<'a>,
        TestTypeChangerOp<'a>,
        TestTypeConsumerOp<'a>,
        TestTypeProducerOp<'a>,
        TestTypesCompatYieldOp<'a>,
        TestValidConsumerOp<'a>,
        TestValidOp<'a>,
        TestValidProducerOp<'a>,
        TestValueWithBoundsOp<'a>,
        TestVariadicRewriteDstOp<'a>,
        TestVariadicRewriteSrcOp<'a>,
        TestVerifiersOp<'a>,
        TestVersionedOpA<'a>,
        TestVersionedOpB<'a>,
        TestVersionedOpC<'a>,
        TestWithBoundsOp<'a>,
        TestWithBoundsRegionOp<'a>,
        TestWithoutBoundsOp<'a>,
        ThreeResultOp<'a>,
        TilingNoDpsOp<'a>,
        TupleOp<'a>,
        TwoRegionOp<'a>,
        TwoResultOp<'a>,
        TwoToOne<'a>,
        TypeArrayAttrOp<'a>,
        TypeArrayAttrWithDefaultOp<'a>,
        TypeAttrOfOp<'a>,
        TypedAttrOp<'a>,
        TypedStringAttrWithMixedTypeOp<'a>,
        TypedStringAttrWithTypeOp<'a>,
        UnreifiableDimOfResultShapeOp<'a>,
        UnreifiableResultShapeOp<'a>,
        UnreifiableResultShapesOp<'a>,
        VariadicArgsTypesSplit<'a>,
        VariadicNoTerminatorOp<'a>,
        VariadicRegionInferredTypesOp<'a>,
        VariadicWithSameOperandsResult<'a>,
        WrappingRegionOp<'a>,
        super::test_ops::RegionIfOp<'a>,
    ],
    interfaces = [
        RegionBranchOpInterface(RegionIfOp),
        ConditionallySpeculatable(ConditionallySpeculatableOp),
        LoopLikeOpInterface(TestGraphLoopOp)
    ],
    directives = [
        CustomOptionalOperand = (
            super::plugin::optional_operand_parse,
            super::plugin::optional_operand_print,
        ),
        OptionalCustomParser = (
            super::plugin::foo_parse,
            super::plugin::foo_print,
            super::plugin::foo_ahead,
        ),
        UsingPropertyInCustom = (
            super::plugin::int_list_parse,
            super::plugin::int_list_print,
        ),
        IntProperty = (
            super::plugin::int_parse,
            super::plugin::int_print,
        ),
        SumProperty = (
            super::plugin::sum_parse,
            super::plugin::sum_print,
        ),
        DummyRegionRef = (
            super::plugin::nothing_parse,
            super::plugin::nothing_print,
        ),
    ],
    verifier
)]
pub enum TestDialect<'a> {}
