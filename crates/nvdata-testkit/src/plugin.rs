// SPDX-License-Identifier: GPL-3.0-only

//! A generator for the smallest plugin file that `nvdata-esm` reads: a header record with one `HEDR` field and the
//! masters, nothing else. Use it for tests of the reader, and wherever a test needs a plugin whose size and header
//! values it controls: the record count the header claims, the master flag, the masters (`master(name)`).
//!
//! Tests of the mod manager, which need a plugin that looks like one a tool wrote (author field, script records, the
//! `master()` and `requires()` shorthands), use [`crate::plugin_builder`] instead. The two write different bytes (the
//! `HEDR` version, the author field) and have different methods, so neither replaces the other.
//!
//! The layout written here is documented in `nvdata-esm`, which reads it.

/// Builds the bytes of a plugin file that holds only a file header.
#[derive(Debug, Clone, Default)]
pub struct PluginBuilder {
    master_flag: bool,
    record_count: u32,
    masters: Vec<String>,
}

impl PluginBuilder {
    /// A plugin with no masters, no records and the master flag unset.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets or clears the flag that marks the plugin as a master file.
    #[must_use]
    pub fn master_flag(mut self, set: bool) -> Self {
        self.master_flag = set;
        self
    }

    /// Sets the record count the header claims.
    #[must_use]
    pub fn record_count(mut self, count: u32) -> Self {
        self.record_count = count;
        self
    }

    /// Adds a master file name. Masters keep the order they are added in.
    #[must_use]
    pub fn master(mut self, name: &str) -> Self {
        self.masters.push(name.to_owned());
        self
    }

    /// The bytes of the plugin file.
    ///
    /// # Panics
    ///
    /// Panics when the header data would not fit the format's size fields. A test that asks
    /// for such a file is wrong.
    #[must_use]
    pub fn build(&self) -> Vec<u8> {
        let mut data = Vec::new();
        let mut header_fields = Vec::new();
        header_fields.extend_from_slice(&1.0_f32.to_le_bytes());
        header_fields.extend_from_slice(&self.record_count.to_le_bytes());
        header_fields.extend_from_slice(&0x800_u32.to_le_bytes());
        push_field(&mut data, *b"HEDR", &header_fields);
        for master in &self.masters {
            let mut name = master.as_bytes().to_vec();
            name.push(0);
            push_field(&mut data, *b"MAST", &name);
            push_field(&mut data, *b"DATA", &[0; 8]);
        }

        let mut file = Vec::new();
        file.extend_from_slice(b"TES4");
        let size = u32::try_from(data.len()).expect("header data fits in 32 bits");
        file.extend_from_slice(&size.to_le_bytes());
        file.extend_from_slice(&u32::from(self.master_flag).to_le_bytes());
        file.extend_from_slice(&[0; 12]);
        file.extend_from_slice(&data);
        file
    }
}

fn push_field(out: &mut Vec<u8>, kind: [u8; 4], data: &[u8]) {
    out.extend_from_slice(&kind);
    let size = u16::try_from(data.len()).expect("field data fits in 16 bits");
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(data);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_plugin_is_a_header_record_with_one_field() {
        let bytes = PluginBuilder::new().build();
        // 24 bytes of record header, then one field: 6 bytes of field header and 12 of data.
        assert_eq!(bytes.len(), 24 + 6 + 12);
        assert_eq!(&bytes[..4], b"TES4");
        assert_eq!(bytes[4..8], 18_u32.to_le_bytes());
    }
}
