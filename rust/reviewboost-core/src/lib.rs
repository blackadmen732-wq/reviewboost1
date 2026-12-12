//! Review Boost's pure rules, in Rust: one crate for everything the app ships as WebAssembly.
//!
//! Each module is a crate of its own under `rust/crates`, ported from one TypeScript module
//! in `frontend/`, and must answer exactly as that module does: the same values, the same
//! errors, the same edge cases. The TypeScript originals stay in the app as the reference;
//! `rust/ports/*` replays thousands of recorded calls of each original against these crates
//! (`rust-anything gate`), and `frontend/tests/unit/rust-core-parity.test.ts` replays them
//! against the WebAssembly build the app ships.
//!
//! Nothing here touches secrets, the network, the clock or the environment. Hashing and
//! encryption of phone numbers and names stay in Node (`lib/server/crypto.ts`), on purpose.

pub use reviewboost_cost as cost;
pub use reviewboost_csv as csv;
pub use reviewboost_js as js;
pub use reviewboost_names as names;
pub use reviewboost_phone as phone;
pub use reviewboost_segments as segments;
pub use reviewboost_sender as sender;
