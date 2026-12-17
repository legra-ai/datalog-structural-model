//! Internal exhaustive traversal shared by validation and capability inspection.

mod filter_operand;
mod frame;
mod visitor;

pub(crate) use visitor::Visitor;
