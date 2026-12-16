//! The SDK and the macon-ui API build equivalent trees.
//!
//! Every constructor and every method of `ElementExt` is paired with the same tree written with macon-ui
//! builders. Both run in the macon-ui test harness (no GPU, no fonts) and must give the same layout, the same
//! display list and the same reachable widgets. `docs/FLUENT-GAP.md` explains the choice of what to compare.

mod arguments;
mod builders;
mod constructors;
mod random;
mod support;
