use mollie_ir::Symbol;

use crate::{allocator, sandbox, strings};

pub fn symbols() -> impl Iterator<Item = Symbol> {
    [
        ("molstr_eq", strings::eq as *const u8),
        ("molstr_concat", strings::concat as *const u8),
        ("molstr_slice", strings::slice as *const u8),
        ("molstr_from_int", strings::from_int as *const u8),
        ("molstr_from_uint", strings::from_uint as *const u8),
        ("molstr_from_f32", strings::from_f32 as *const u8),
        ("molstr_from_f64", strings::from_f64 as *const u8),
        ("molstr_from_bool", strings::from_bool as *const u8),
        ("molstr_format_int", strings::format_int as *const u8),
        ("molstr_format_uint", strings::format_uint as *const u8),
        ("molstr_format_f32", strings::format_f32 as *const u8),
        ("molstr_format_f64", strings::format_f64 as *const u8),
        ("molstr_format_str", strings::format_str as *const u8),
        ("molalloc", allocator::compiled_alloc as *const u8),
        ("molalloc_arr", allocator::compiled_alloc_array as *const u8),
        ("molrealloc_arr", allocator::realloc_array as *const u8),
        ("molexit_push", allocator::exit_push as *const u8),
        ("molvm_out_of_fuel", sandbox::out_of_fuel as *const u8),
        ("molvm_panic", sandbox::panic as *const u8),
        ("molexit_pop", allocator::exit_pop as *const u8),
        ("molstack_push", allocator::stack_array_push as *const u8),
        ("molstack_pop", allocator::stack_array_pop as *const u8),
    ]
    .into_iter()
}
