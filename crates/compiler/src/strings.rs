use std::{mem, ptr, slice, str};

use cranelift::codegen::ir;
use mollie_index::Idx;
use mollie_ir::MollieType;
use mollie_shared::{FormatKind, FormatSpec};
use mollie_typing::AdtVariantRef;

use crate::{
    allocator::{Array, Heap, TypeLayout, TypeLayoutField},
    sandbox::{self, TrapKind},
};

static BYTES: TypeLayout = TypeLayout::of::<u8>();

/// # Safety
///
/// `string` must point to a live string of a program (an array of bytes)
/// that isn't collected or changed while the result lives.
pub const unsafe fn bytes<'a>(string: *const Array) -> &'a [u8] {
    let array = unsafe { &*string };

    if array.length == 0 {
        &[]
    } else {
        unsafe { slice::from_raw_parts(array.ptr.cast::<u8>(), array.length) }
    }
}

/// # Safety
///
/// As for [`bytes`]; the string must be valid UTF-8 (strings of programs
/// are).
pub const unsafe fn as_str<'a>(string: *const Array) -> &'a str {
    // Strings are only created from valid UTF-8, and sliced at char
    // boundaries.
    unsafe { str::from_utf8_unchecked(bytes(string)) }
}

unsafe fn alloc_in(heap: &Heap, keep: &[*const Array], length: usize, may_collect: bool) -> *mut Array {
    for &string in keep {
        heap.root(string.cast());
    }

    let string = unsafe { heap.alloc_array(&BYTES, length, may_collect) }.cast::<Array>();

    for &string in keep {
        heap.unroot(string.cast());
    }

    string
}

unsafe fn alloc(keep: &[*const Array], length: usize) -> *mut Array {
    sandbox::current_heap().map_or_else(
        || {
            sandbox::set_trap(TrapKind::OutOfMemory);

            ptr::null_mut()
        },
        |heap| unsafe { alloc_in(heap, keep, length, true) },
    )
}

unsafe fn fill(string: *mut Array, text: &str) -> *mut Array {
    if !string.is_null() {
        unsafe { ptr::copy_nonoverlapping(text.as_ptr(), (*string).ptr.cast::<u8>(), text.len()) };
    }

    string
}

unsafe fn from_str(text: &str) -> *mut Array {
    unsafe { fill(alloc(&[], text.len()), text) }
}

pub fn new(heap: &Heap, text: &str) -> *mut Array {
    unsafe { fill(alloc_in(heap, &[], text.len(), false), text) }
}

pub(crate) unsafe extern "C" fn eq(a: *const Array, b: *const Array) -> i8 {
    i8::from(unsafe { bytes(a) == bytes(b) })
}

pub(crate) unsafe extern "C" fn concat(a: *const Array, b: *const Array) -> *mut Array {
    let (a_length, b_length) = unsafe { ((*a).length, (*b).length) };
    let string = unsafe { alloc(&[a, b], a_length + b_length) };

    if string.is_null() {
        return string;
    }

    let data = unsafe { (*string).ptr.cast::<u8>() };

    unsafe {
        ptr::copy_nonoverlapping(bytes(a).as_ptr(), data, a_length);
        ptr::copy_nonoverlapping(bytes(b).as_ptr(), data.add(a_length), b_length);
    }

    string
}

pub(crate) unsafe extern "C" fn slice(string: *const Array, start: usize, end: usize) -> *mut Array {
    let text = unsafe { as_str(string) };

    if start > end || end > text.len() || !text.is_char_boundary(start) || !text.is_char_boundary(end) {
        return ptr::null_mut();
    }

    let result = unsafe { alloc(&[string], end - start) };

    if result.is_null() {
        return result;
    }

    unsafe { ptr::copy_nonoverlapping(bytes(string).as_ptr().add(start), (*result).ptr.cast::<u8>(), end - start) };

    result
}

pub(crate) unsafe extern "C" fn from_int(value: i64) -> *mut Array {
    unsafe { from_str(&value.to_string()) }
}

pub(crate) unsafe extern "C" fn from_uint(value: u64) -> *mut Array {
    unsafe { from_str(&value.to_string()) }
}

pub(crate) unsafe extern "C" fn from_f32(value: f32) -> *mut Array {
    unsafe { from_str(&value.to_string()) }
}

pub(crate) unsafe extern "C" fn from_f64(value: f64) -> *mut Array {
    unsafe { from_str(&value.to_string()) }
}

pub(crate) unsafe extern "C" fn format_int(value: i64, spec: u64) -> *mut Array {
    let spec = FormatSpec::unpack(spec);
    let digits = format_digits(value.unsigned_abs(), spec.kind);
    let text = if value < 0 { format!("-{digits}") } else { digits };

    unsafe { from_str(&spec.pad(&text, true)) }
}

pub(crate) unsafe extern "C" fn format_uint(value: u64, spec: u64) -> *mut Array {
    let spec = FormatSpec::unpack(spec);

    unsafe { from_str(&spec.pad(&format_digits(value, spec.kind), true)) }
}

fn format_digits(value: u64, kind: FormatKind) -> String {
    match kind {
        FormatKind::Display => value.to_string(),
        FormatKind::Hex => format!("{value:x}"),
        FormatKind::UpperHex => format!("{value:X}"),
        FormatKind::Binary => format!("{value:b}"),
    }
}

pub(crate) unsafe extern "C" fn format_f32(value: f32, spec: u64) -> *mut Array {
    let spec = FormatSpec::unpack(spec);
    let text = spec
        .precision
        .map_or_else(|| value.to_string(), |precision| format!("{value:.*}", usize::from(precision)));

    unsafe { from_str(&spec.pad(&text, true)) }
}

pub(crate) unsafe extern "C" fn format_f64(value: f64, spec: u64) -> *mut Array {
    let spec = FormatSpec::unpack(spec);
    let text = spec
        .precision
        .map_or_else(|| value.to_string(), |precision| format!("{value:.*}", usize::from(precision)));

    unsafe { from_str(&spec.pad(&text, true)) }
}

pub(crate) unsafe extern "C" fn format_str(string: *const Array, spec: u64) -> *mut Array {
    let spec = FormatSpec::unpack(spec);
    // Copied before allocating, which may collect the string.
    let text = spec.pad(unsafe { as_str(string) }, false);

    unsafe { from_str(&text) }
}

pub(crate) unsafe extern "C" fn from_bool(value: i8) -> *mut Array {
    unsafe { from_str(if value == 0 { "false" } else { "true" }) }
}

static STRING_ELEMENTS: TypeLayout = TypeLayout {
    fields: &[(AdtVariantRef::ZERO, 0, MollieType::Regular(ir::types::I64), TypeLayoutField::Collectable)],
    adt_ty: None,
    size: mem::size_of::<usize>(),
    align: mem::align_of::<usize>(),
    kind: None,
};
