//! Fixed triple-term function tags and declared operand order.
use super::{domain::CanonicalPreimage, sink::PreimageSink};
use crate::TripleTermFunction;
impl CanonicalPreimage for TripleTermFunction {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        sink.tag(match self {
            Self::Triple { .. } => 0,
            Self::Subject(..) => 1,
            Self::Predicate(..) => 2,
            Self::Object(..) => 3,
        });
        for operand in self.operands() {
            operand.write_preimage(sink);
        }
    }
}
