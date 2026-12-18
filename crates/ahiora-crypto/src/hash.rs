//! Hachage BLAKE3 avec séparation de domaines (SPEC §2).
//!
//! Toute empreinte d'Ahiora est calculée par [`hash`], qui exige un
//! [`Domain`]. Il est donc impossible de hacher « sans domaine » : deux
//! usages différents ne peuvent jamais produire la même empreinte pour les
//! mêmes octets.

use std::fmt;

/// Taille d'une empreinte, en octets.
pub const HASH_LEN: usize = 32;

/// Usage d'une empreinte. Chaque variante a son étiquette de contexte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Domain {
    Address,
    Tx,
    Block,
    Vote,
    State,
    MerkleLeaf,
    MerkleNode,
    Admin,
}

impl Domain {
    /// Étiquette passée à BLAKE3 comme contexte de dérivation.
    ///
    /// Ne jamais modifier une étiquette existante : toutes les empreintes
    /// (adresses, blocs, signatures) changeraient.
    pub const fn context(self) -> &'static str {
        match self {
            Domain::Address => "ahi/address",
            Domain::Tx => "ahi/tx",
            Domain::Block => "ahi/block",
            Domain::Vote => "ahi/vote",
            Domain::State => "ahi/state",
            Domain::MerkleLeaf => "ahi/merkle/leaf",
            Domain::MerkleNode => "ahi/merkle/node",
            Domain::Admin => "ahi/admin",
        }
    }
}

/// Empreinte BLAKE3 de 32 octets.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Hash([u8; HASH_LEN]);

impl Hash {
    /// Empreinte nulle : sert de « bloc précédent » au premier bloc.
    pub const ZERO: Hash = Hash([0; HASH_LEN]);

    /// Construit une empreinte à partir d'octets déjà calculés.
    pub const fn from_bytes(bytes: [u8; HASH_LEN]) -> Self {
        Hash(bytes)
    }

    /// Accès en lecture aux octets.
    pub const fn as_bytes(&self) -> &[u8; HASH_LEN] {
        &self.0
    }
}

/// Affichage en hexadécimal (64 caractères).
impl fmt::Display for Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Hash({self})")
    }
}

/// Empreinte de `data` dans le domaine `domain`.
pub fn hash(domain: Domain, data: &[u8]) -> Hash {
    Hash(blake3::derive_key(domain.context(), data))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Domain; 8] = [
        Domain::Address,
        Domain::Tx,
        Domain::Block,
        Domain::Vote,
        Domain::State,
        Domain::MerkleLeaf,
        Domain::MerkleNode,
        Domain::Admin,
    ];

    #[test]
    fn same_input_same_hash() {
        assert_eq!(hash(Domain::Tx, b"ahiora"), hash(Domain::Tx, b"ahiora"));
    }

    #[test]
    fn different_data_different_hash() {
        assert_ne!(hash(Domain::Tx, b"a"), hash(Domain::Tx, b"b"));
    }

    #[test]
    fn domains_separate_hashes() {
        for (i, a) in ALL.iter().enumerate() {
            for b in &ALL[i + 1..] {
                assert_ne!(a.context(), b.context());
                assert_ne!(hash(*a, b"x"), hash(*b, b"x"), "{a:?} et {b:?}");
            }
        }
    }

    #[test]
    fn differs_from_plain_blake3() {
        assert_ne!(
            hash(Domain::Tx, b"x").as_bytes(),
            blake3::hash(b"x").as_bytes()
        );
    }

    #[test]
    fn display_is_64_hex_chars() {
        let text = hash(Domain::Block, b"").to_string();
        assert_eq!(text.len(), 64);
        assert!(text.chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(Hash::ZERO.to_string(), "0".repeat(64));
    }
}
