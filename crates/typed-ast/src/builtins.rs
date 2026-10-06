use indexmap::IndexMap;
use mollie_index::{Idx, IndexVec};
use mollie_typing::{ArrayKind, Type, TypeRef, VFuncRef, VTableFunc, VTableGenerator};

use crate::{FunctionBody, TypedASTContext};

fn register_impl(context: &mut TypedASTContext, ty: TypeRef, generics: &[TypeRef], functions: &[(&str, &'static str, &[&str], TypeRef)]) {
    let impl_ref = context.tcx.register_impl(VTableGenerator {
        ty,
        origin_trait: None,
        trait_args: Box::new([]),
        generics: generics.into(),
        bounds: Box::new([]),
        functions: functions
            .iter()
            .map(|&(name, _, arg_names, ty)| VTableFunc {
                trait_func: None,
                name: name.to_owned(),
                arg_names: arg_names.iter().map(|&name| name.to_owned()).collect(),
                generics: 0,
                ty,
                accessor: None,
            })
            .collect::<IndexVec<_, _>>(),
    });

    context.vtables.insert(
        impl_ref,
        functions
            .iter()
            .enumerate()
            .map(|(index, &(_, built_in, ..))| (VFuncRef::new(index), FunctionBody::BuiltIn(built_in)))
            .collect::<IndexMap<_, _>>(),
    );
}

pub fn register(context: &mut TypedASTContext) {
    let types = &mut context.tcx.types;
    let core = types.core_types;
    let (void, bool, usize, isize, i32, i64, u8, u64, f32, f64, string) = (
        core.void,
        core.bool,
        core.usize,
        core.isize,
        core.i32,
        core.i64,
        core.u8,
        core.u64,
        core.f32,
        core.f64,
        core.string,
    );
    let element = types.get_or_add(Type::Generic(0));
    let array = types.get_or_add(Type::Array(element, ArrayKind::Growable));
    // Functions of views are for every array, since any array can be viewed.
    let viewed = types.get_or_add(Type::Array(element, ArrayKind::View { writable: false }));
    let mut func = |params: &[TypeRef], returns: TypeRef| types.get_or_add(Type::Func(params.into(), returns));

    let push_ty = func(&[array, element], void);
    let array_len_ty = func(&[viewed], usize);
    let truncate_ty = func(&[array, usize], void);
    let string_to_usize = func(&[string], usize);
    let slice_ty = func(&[string, usize, usize], string);
    let float_unary = func(&[f32], f32);
    let float_binary = func(&[f32, f32], f32);
    let double_unary = func(&[f64], f64);
    let double_binary = func(&[f64, f64], f64);

    register_impl(context, array, &[element], &[
        ("push", "push", &["self", "item"], push_ty),
        ("truncate", "array_truncate", &["self", "length"], truncate_ty),
    ]);
    register_impl(context, viewed, &[element], &[("len", "array_len", &["self"], array_len_ty)]);
    register_impl(context, string, &[], &[
        ("len", "string_len", &["self"], string_to_usize),
        ("slice", "string_slice", &["self", "start", "end"], slice_ty),
    ]);
    register_impl(context, f32, &[], &[
        ("sqrt", "f32_sqrt", &["self"], float_unary),
        ("floor", "f32_floor", &["self"], float_unary),
        ("ceil", "f32_ceil", &["self"], float_unary),
        ("trunc", "f32_trunc", &["self"], float_unary),
        ("abs", "f32_abs", &["self"], float_unary),
    ]);
    register_impl(context, f64, &[], &[
        ("sqrt", "f64_sqrt", &["self"], double_unary),
        ("floor", "f64_floor", &["self"], double_unary),
        ("ceil", "f64_ceil", &["self"], double_unary),
        ("trunc", "f64_trunc", &["self"], double_unary),
        ("abs", "f64_abs", &["self"], double_unary),
    ]);
}
