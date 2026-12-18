//! Primitives cryptographiques d'Ahiora.
//!
//! Aucune primitive n'est écrite ici : on enveloppe des bibliothèques
//! reconnues (`blake3`, puis `ed25519-dalek`) dans des types qui rendent
//! les erreurs d'usage impossibles.

mod hash;

pub use hash::{Domain, HASH_LEN, Hash, hash};
