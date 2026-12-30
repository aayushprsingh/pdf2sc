//! Fields of a file that may be null or missing: serde alone takes the one for the other.
//! Provenance: original code after docs/format.md of this repository.

use serde::{Deserialize, Deserializer};

/// A field that may be null but has to be there.
pub fn given<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
    Option::deserialize(d)
}

/// A field that may be missing, but not null.
pub fn maybe<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

/// A field that came with version 2: whether the file has it, and what it says. In version 1 it says nothing.
#[derive(Clone, Default, PartialEq)]
pub struct New<T> {
    pub is_there: bool,
    says: Option<T>,
}

impl<T> New<T> {
    pub fn says(what: T) -> Self {
        New {
            is_there: true,
            says: Some(what),
        }
    }
}

impl<T> std::ops::Deref for New<T> {
    type Target = Option<T>;

    fn deref(&self) -> &Option<T> {
        &self.says
    }
}

impl<T> std::ops::DerefMut for New<T> {
    fn deref_mut(&mut self) -> &mut Option<T> {
        &mut self.says
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for New<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let says = Option::deserialize(d)?;
        let is_there = true;
        Ok(New { is_there, says })
    }
}

pub fn nothing<T>() -> New<T> {
    let (is_there, says) = (false, None);
    New { is_there, says }
}
