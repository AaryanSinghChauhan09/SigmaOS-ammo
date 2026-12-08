#![forbid(unsafe_code)]
//! SigmaOS-ammo: Ammunition game model.
//!
//! Real implementation: rounds, magazines, validation.
//! Replaces the 31-line stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Round {
    pub id: String,
    pub name: String,
    pub caliber: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Magazine {
    pub id: String,
    pub round_id: String,
    pub capacity: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AmmoError {
    EmptyRoundName,
    DuplicateRound(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for AmmoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRoundName => write!(f, "round name must not be empty"),
            Self::DuplicateRound(id) => write!(f, "duplicate round {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for AmmoError {}

pub struct Ammo {
    pub name: String,
    rounds: BTreeMap<String, Round>,
    magazines: BTreeMap<String, Magazine>,
}

impl Ammo {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            rounds: BTreeMap::new(),
            magazines: BTreeMap::new(),
        }
    }

    pub fn add_round(&mut self, r: Round) -> Result<(), AmmoError> {
        if r.name.trim().is_empty() {
            return Err(AmmoError::EmptyRoundName);
        }
        let id = r.id.clone();
        if self.rounds.contains_key(&id) {
            return Err(AmmoError::DuplicateRound(id.clone()));
        }
        self.rounds.insert(id, r);
        Ok(())
    }

    pub fn round_count(&self) -> usize {
        self.rounds.len()
    }

    pub fn get_round(&self, id: &str) -> Option<&Round> {
        self.rounds.get(id)
    }

    pub fn add_magazine(&mut self, m: Magazine) {
        self.magazines.insert(m.id.clone(), m);
    }

    pub fn get_magazine(&self, id: &str) -> Option<&Magazine> {
        self.magazines.get(id)
    }
    /// Iterate all round entries in id-sorted order.
    pub fn round_items(&self) -> impl Iterator<Item = &Round> {
        self.rounds.values()
    }
    /// Iterate all magazine entries in id-sorted order.
    pub fn magazine_items(&self) -> impl Iterator<Item = &Magazine> {
        self.magazines.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.rounds.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.caliber)].join("\t")
            ));
        }
        for e in self.magazines.values() {
            out.push_str(&format!(
                "T1\t{}\n",
                [flat(&e.id), flat(&e.round_id), flat(&e.capacity)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, AmmoError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(AmmoError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || AmmoError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_round(Round {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        caliber: v[2].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                ["T1", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_magazine(Magazine {
                        id: v[0].to_string(),
                        round_id: v[1].to_string(),
                        capacity: v[2].to_string(),
                    });
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_aaa() {
        let a = Ammo::new("Ammo");
        assert_eq!(a.name, "Ammo");
        assert_eq!(a.round_count(), 0);
    }

    #[test]
    fn test_add_aaa() {
        let mut a = Ammo::new("Ammo");
        let round = Round {
            id: "r1".into(),
            name: "5.56mm".into(),
            caliber: "5.56".into(),
        };
        a.add_round(round).unwrap();
        assert_eq!(a.round_count(), 1);
    }

    #[test]
    fn test_empty_rejected_aaa() {
        let mut a = Ammo::new("Ammo");
        let round = Round {
            id: "x".into(),
            name: "".into(),
            caliber: "x".into(),
        };
        assert!(a.add_round(round).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut a = Ammo::new("Ammo");
        let round = Round {
            id: "x".into(),
            name: "X".into(),
            caliber: "x".into(),
        };
        a.add_round(round).unwrap();
        let round2 = Round {
            id: "x".into(),
            name: "X".into(),
            caliber: "x".into(),
        };
        assert!(a.add_round(round2).is_err());
    }
}
