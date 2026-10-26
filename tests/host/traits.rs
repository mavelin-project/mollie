use mollie::GcPtr;

use crate::{VALUE_CALLS, run_i32, run_kept};

#[test]
fn host_vtable_dispatch() {
    // The vtable entry of a host function is a wrapper recording the frame of
    // compiled code for the garbage collector.
    VALUE_CALLS.set(0);

    assert_eq!(run_i32("let value: Valued = Coin { cents: 25 };\nvalue.value() + value.value()"), 50);
    assert_eq!(VALUE_CALLS.get(), 2);
}

#[test]
fn mixed_vtable_dispatch() {
    assert_eq!(
        run_i32(
            "struct Note { amount: i32 }

impl Valued for Note {
    func value(self) -> i32 { self.amount * 100 }
}

let coin: Valued = Coin { cents: 5 };
let note: Valued = Note { amount: 2 };

coin.value() + note.value()"
        ),
        205
    );
}

#[test]
fn direct_impl_call() {
    assert_eq!(run_i32("let coin = Coin { cents: 7 };\ncoin.value()"), 7);
}

#[derive(Clone, Copy)]
#[repr(C)]
struct TraitObject {
    data: GcPtr<()>,
    vtable: *const ValuedVTable,
}

#[repr(C)]
struct ValuedVTable {
    hash: u64,
    value: extern "C" fn(GcPtr<()>) -> i32,
}

#[test]
fn host_calls_script_impl() {
    // The compiler and the lock are kept while the object is used: compiled
    // code needs its compiler, and another program could collect the
    // object, since nothing roots it.
    let program = run_kept(
        "struct Note { amount: i32 }

impl Valued for Note {
    func value(self) -> i32 { self.amount * 3 }
}

Note { amount: 14 }",
        |items, _| items.valued_ty,
        false,
    );
    let object: TraitObject = program.value;
    let vtable = unsafe { &*object.vtable };

    assert_ne!(vtable.hash, 0);
    assert_eq!(program.run(|| (vtable.value)(object.data)), 42);
}
