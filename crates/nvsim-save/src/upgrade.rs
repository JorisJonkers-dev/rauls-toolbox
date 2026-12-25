// SPDX-License-Identifier: GPL-3.0-only

//! From an older version of a section to the present one, one step at a time.

use std::borrow::Cow;

use nvbase_schema::ReadPolicy;

use crate::{Part, SaveError, SectionReader, SectionWriter, SessionKeys};

/// One step: reads a section of one version and writes the same state in the next version. It has to read every byte.
///
/// It is a function of its own and stays as it is when later versions come, so it uses no type of the present state. It
/// passes a form on as its key, because the plugin of the form can be missing.
pub type Upgrade =
    fn(&mut SectionReader<'_>, SessionKeys<'_>, &mut SectionWriter) -> Result<(), SaveError>;

/// Brings `body` from `version` to the version after the last of `upgrades`, which are all steps since version 1. Every
/// step works on the bytes that the one before it made, so whoever gives the bytes still has them when a step fails.
pub(crate) fn brought_up<'a>(
    part: &Part,
    version: u32,
    body: &'a [u8],
    upgrades: &[Upgrade],
    keys: SessionKeys<'_>,
) -> Result<Cow<'a, [u8]>, SaveError> {
    let current = upgrades.iter().fold(1, |version, _| version + 1);
    ReadPolicy::AllSince(1)
        .steps_behind(version, current)
        .map_err(|refused| SaveError::Version {
            part: part.clone(),
            refused,
        })?;
    let mut body = Cow::Borrowed(body);
    // The first step is that of version 1.
    for upgrade in upgrades.iter().skip(version as usize - 1) {
        let mut input = SectionReader::new(part.clone(), &body);
        let mut out = SectionWriter::default();
        upgrade(&mut input, keys, &mut out)?;
        input.finish()?;
        body = Cow::Owned(out.into_bytes());
    }
    Ok(body)
}
