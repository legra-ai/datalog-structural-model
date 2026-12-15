//! Flat variable inspection needs no heap-backed traversal frontier.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use datalog_structural_model::{Atom, ConstantSymbol, PredicateSymbol, Term, VariableSymbol};

thread_local! {
    static ALLOCATIONS: Cell<Option<usize>> = const { Cell::new(None) };
}

struct ObservedSystem;

// SAFETY: every allocation and deallocation is forwarded to the system allocator.
unsafe impl GlobalAlloc for ObservedSystem {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // TLS can already be destroyed during test-thread teardown, outside measurement.
        let _ = ALLOCATIONS.try_with(|counter| {
            if let Some(count) = counter.get() {
                counter.set(Some(count + 1));
            }
        });
        // SAFETY: preserve the caller's layout and the system allocation contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: the pointer/layout pair comes from the forwarded system allocation.
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: ObservedSystem = ObservedSystem;

#[test]
fn leaf_variable_inspection_does_not_allocate_a_pending_stack() {
    let leaves = [
        Term::Variable(VariableSymbol::new("x")),
        Term::Constant(ConstantSymbol::new("value")),
        Term::TripleTerm(Box::new(Atom {
            predicate: PredicateSymbol::new("empty"),
            terms: vec![],
        })),
        Term::Skolem {
            name: ConstantSymbol::new("empty"),
            args: vec![],
        },
    ];
    let mut visited = 0;
    ALLOCATIONS.with(|counter| counter.set(Some(0)));
    for leaf in &leaves {
        leaf.visit_variables(&mut |_| visited += 1);
    }
    let allocations = ALLOCATIONS.with(|counter| counter.replace(None).unwrap());
    assert_eq!(visited, 1);
    assert_eq!(
        allocations, 0,
        "A leaf has no pending descendants to allocate"
    );
}
