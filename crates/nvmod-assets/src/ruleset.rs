// SPDX-License-Identifier: GPL-3.0-only

//! The rule set: versioned data that says which asset group a file is in.
//!
//! A rule set is a TOML file with `schema_version`. It is the one file of this crate a player may
//! edit, so the loader refuses what it does not know: unknown keys, duplicate groups, a rule
//! without a group, a rule that names a group the file does not define, a pattern that does not
//! compile. A rule set has its own version (`rule_set_version`) and a human title for every group.
//!
//! ```toml
//! schema_version = 1
//! id = "example"
//! rule_set_version = 1
//! title = "An example"
//!
//! [file_kinds]
//! texture = ["dds"]
//! mesh = ["nif"]
//!
//! [[group]]
//! id = "other"
//! title = "Everything else"
//!
//! [[group]]
//! id = "roads"
//! title = "Roads"
//! on_disagreement = "use"        # optional: "path" (the default) or "use"
//!
//! [[rule]]                       # ordered: the first rule that matches decides
//! type = "variant"               # a texture whose name is a base name plus a suffix
//! suffixes = ["_n", "_g"]        # follows its base texture's group
//!
//! [[rule]]
//! group = "roads"                # `type = "path"` is the default
//! folder = "textures/landscape"  # a folder prefix, folded; optional
//! name = "*road*"                # a glob on the file name only, folded; optional
//! file_kind = "texture"          # `texture` or `mesh`; optional
//!
//! [[use_rule]]                   # ordered: the first listed kind that refers to a file decides
//! kind = "weapon"
//! group = "other"
//! ```
//!
//! A player's own file ([`RuleSet::over`]) goes in front of a set and may lean on it: it needs no
//! `[file_kinds]` and no `other`, and its rules may name the groups of that set.

use std::collections::BTreeSet;
use std::fmt;

use globset::{GlobBuilder, GlobMatcher};
use nvbase_schema::{Unsupported, check};
use nvdata_precedence::VPath;
use serde::Deserialize;

use crate::id::{FileKind, GroupId, NameRefused, UseKind};

/// The format version of a rule set file this crate reads. It also reads the one before it, when
/// there is one.
pub const SCHEMA_VERSION: u32 = 1;

/// The largest rule set file the loader reads, in bytes.
pub const MAX_BYTES: usize = 1 << 20;

/// Which side wins when a path rule and a use rule place a file in different groups.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Prefer {
    /// The path rule wins. The default.
    #[default]
    Path,
    /// The use rule wins.
    Use,
}

/// One asset group of a rule set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupDef {
    /// The identifier.
    pub id: GroupId,
    /// What a person reads.
    pub title: String,
    /// Who wins when the path rule that placed a file in this group and a use rule disagree.
    pub on_disagreement: Prefer,
}

/// A rule that places a file by its path.
#[derive(Debug, Clone)]
pub struct PathRule {
    /// The group the rule places a file in.
    pub group: GroupId,
    /// A folded folder prefix: the file is in the folder or below it.
    pub folder: Option<String>,
    /// The folded pattern text, for reports.
    pub name: Option<String>,
    /// The kind of file.
    pub file_kind: Option<FileKind>,
    matcher: Option<GlobMatcher>,
}

impl PathRule {
    fn matches(&self, path: &str, name: &str, kind: FileKind) -> bool {
        if let Some(folder) = &self.folder {
            let inside = path
                .strip_prefix(folder.as_str())
                .is_some_and(|rest| rest.starts_with('/'));
            if !inside {
                return false;
            }
        }
        if let Some(matcher) = &self.matcher
            && !matcher.is_match(name)
        {
            return false;
        }
        self.file_kind.is_none_or(|wanted| wanted == kind)
    }
}

/// A rule for the variants of a texture: a name that is a base name plus a suffix takes the group
/// of the base texture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantRule {
    /// The suffixes, folded, longest first.
    pub suffixes: Vec<String>,
}

/// One rule of the ordered list.
#[derive(Debug, Clone)]
pub enum Rule {
    /// Places a file by folder, name and kind.
    Path(PathRule),
    /// Places a texture variant with its base.
    Variant(VariantRule),
}

/// A rule that maps a kind of record or mesh that refers to a file to a group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UseRule {
    /// The kind that refers to the file.
    pub kind: UseKind,
    /// The group a file it refers to takes.
    pub group: GroupId,
}

/// Where a path rule or a variant rule placed a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    /// The index of the rule in [`RuleSet::rules`].
    pub rule: usize,
    /// The group.
    pub group: GroupId,
    /// For a variant: the base path that was placed and the suffix that was cut.
    pub variant_of: Option<(String, String)>,
}

/// A validated rule set.
#[derive(Debug, Clone)]
pub struct RuleSet {
    id: String,
    version: u32,
    title: String,
    texture_extensions: Vec<String>,
    mesh_extensions: Vec<String>,
    groups: Vec<GroupDef>,
    rules: Vec<Rule>,
    use_rules: Vec<UseRule>,
}

/// Why a rule set was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleSetError {
    /// The file is larger than [`MAX_BYTES`].
    TooLarge(usize),
    /// The text is not valid TOML, has an unknown key or a value of the wrong type.
    Syntax(String),
    /// The `schema_version` is not one this reader accepts.
    Schema(Unsupported),
    /// The `schema_version` is 0.
    SchemaZero,
    /// `id`, `title` or a group title is empty.
    Empty(&'static str),
    /// `rule_set_version` is 0.
    VersionZero,
    /// Two groups have the same id.
    DuplicateGroup(GroupId),
    /// A group id is not a slug.
    BadName {
        /// What was refused.
        text: String,
        /// Why.
        reason: NameRefused,
    },
    /// There is no group `other`.
    NoOtherGroup,
    /// A rule has no `group` (rule numbers count from 1).
    RuleWithoutGroup(usize),
    /// A rule or use rule names a group the file does not define.
    UnknownGroup {
        /// What names it: `rule 3` or `use rule 2`.
        at: String,
        /// The group.
        group: String,
    },
    /// A path rule has none of `folder`, `name` and `file_kind`.
    EmptyRule(usize),
    /// A rule has a key that its `type` does not use.
    WrongKey {
        /// The rule number.
        rule: usize,
        /// The key.
        key: &'static str,
    },
    /// `type` is neither `path` nor `variant`.
    UnknownType {
        /// The rule number.
        rule: usize,
        /// The text.
        text: String,
    },
    /// A folder is not a relative path.
    BadFolder {
        /// The rule number.
        rule: usize,
        /// The folder as written.
        folder: String,
    },
    /// A name pattern does not compile, or has a `/`.
    BadPattern {
        /// The rule number.
        rule: usize,
        /// The pattern as written.
        pattern: String,
        /// Why.
        reason: String,
    },
    /// `file_kind` of a rule is `other`.
    BadFileKind(usize),
    /// A variant rule has no suffix, or an empty one, or one with a `/`.
    BadSuffix(usize),
    /// An extension is empty, has a dot or a `/`, or is both a texture and a mesh extension.
    BadExtension(String),
    /// A use rule names a kind twice.
    DuplicateUseKind(UseKind),
    /// A use rule's kind is not a slug.
    BadUseKind {
        /// What was refused.
        text: String,
        /// Why.
        reason: NameRefused,
    },
}

impl fmt::Display for RuleSetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge(n) => write!(f, "the rule set is {n} bytes; the limit is {MAX_BYTES}"),
            Self::Syntax(text) => write!(f, "the rule set cannot be read: {text}"),
            Self::Schema(error) => write!(f, "{error}"),
            Self::SchemaZero => f.write_str("schema_version is 0; the first version is 1"),
            Self::Empty(what) => write!(f, "{what} is empty"),
            Self::VersionZero => f.write_str("rule_set_version is 0; the first version is 1"),
            Self::DuplicateGroup(id) => write!(f, "the group `{id}` is defined twice"),
            Self::BadName { text, reason } => write!(f, "`{text}` is not a group id: {reason}"),
            Self::NoOtherGroup => {
                f.write_str("the group `other` is missing; every rule set needs it")
            }
            Self::RuleWithoutGroup(n) => write!(f, "rule {n} has no group"),
            Self::UnknownGroup { at, group } => {
                write!(f, "{at} names the group `{group}`, which is not defined")
            }
            Self::EmptyRule(n) => write!(
                f,
                "rule {n} has none of `folder`, `name` and `file_kind`, so it would match every file"
            ),
            Self::WrongKey { rule, key } => {
                write!(f, "rule {rule} has `{key}`, which its type does not use")
            }
            Self::UnknownType { rule, text } => {
                write!(f, "rule {rule} has type `{text}`; use `path` or `variant`")
            }
            Self::BadFolder { rule, folder } => {
                write!(
                    f,
                    "rule {rule} has the folder `{folder}`, which is not a relative path"
                )
            }
            Self::BadPattern {
                rule,
                pattern,
                reason,
            } => {
                write!(f, "rule {rule} has the pattern `{pattern}`: {reason}")
            }
            Self::BadFileKind(n) => {
                write!(f, "rule {n} has file_kind `other`; use `texture` or `mesh`")
            }
            Self::BadSuffix(n) => write!(f, "rule {n} has a missing, empty or unusable suffix"),
            Self::BadExtension(text) => {
                write!(
                    f,
                    "`{text}` is not a usable file extension, or is listed twice"
                )
            }
            Self::DuplicateUseKind(kind) => write!(f, "the use rule for `{kind}` is listed twice"),
            Self::BadUseKind { text, reason } => write!(f, "`{text}` is not a kind: {reason}"),
        }
    }
}

impl std::error::Error for RuleSetError {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawKinds {
    #[serde(default)]
    texture: Vec<String>,
    #[serde(default)]
    mesh: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawGroup {
    id: String,
    title: String,
    #[serde(default)]
    on_disagreement: Prefer,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRule {
    #[serde(default, rename = "type")]
    kind: Option<String>,
    group: Option<String>,
    folder: Option<String>,
    name: Option<String>,
    file_kind: Option<FileKind>,
    suffixes: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawUse {
    kind: String,
    group: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRuleSet {
    schema_version: u32,
    id: String,
    rule_set_version: u32,
    title: String,
    file_kinds: Option<RawKinds>,
    #[serde(default, rename = "group")]
    groups: Vec<RawGroup>,
    #[serde(default, rename = "rule")]
    rules: Vec<RawRule>,
    #[serde(default, rename = "use_rule")]
    use_rules: Vec<RawUse>,
}

fn group_id(text: &str) -> Result<GroupId, RuleSetError> {
    GroupId::new(text).map_err(|reason| RuleSetError::BadName {
        text: text.to_owned(),
        reason,
    })
}

fn extensions(list: Vec<String>) -> Result<Vec<String>, RuleSetError> {
    list.into_iter()
        .map(|text| {
            let folded = text.to_lowercase();
            if folded.is_empty() || folded.contains(['.', '/', '\\']) {
                Err(RuleSetError::BadExtension(text))
            } else {
                Ok(folded)
            }
        })
        .collect()
}

impl RuleSet {
    /// Reads and validates a rule set.
    ///
    /// # Errors
    ///
    /// [`RuleSetError`] for anything the module documentation says is refused.
    pub fn parse(text: &str) -> Result<Self, RuleSetError> {
        Self::read(text, None)
    }

    /// Reads a player's rule file and puts it in front of `base` ([`RuleSet::layered`]). The file
    /// may leave `[file_kinds]` and the group `other` out, and its rules may name the groups of
    /// `base`.
    ///
    /// # Errors
    ///
    /// [`RuleSetError`] as for [`RuleSet::parse`]: the file is refused whole.
    pub fn over(text: &str, base: &Self) -> Result<Self, RuleSetError> {
        Ok(Self::layered(&Self::read(text, Some(base))?, base))
    }

    /// [`RuleSet::parse`], or with a `base` the file that goes in front of it.
    fn read(text: &str, base: Option<&Self>) -> Result<Self, RuleSetError> {
        if text.len() > MAX_BYTES {
            return Err(RuleSetError::TooLarge(text.len()));
        }
        let raw: RawRuleSet =
            toml::from_str(text).map_err(|error| RuleSetError::Syntax(error.to_string()))?;
        if raw.schema_version == 0 {
            return Err(RuleSetError::SchemaZero);
        }
        check(raw.schema_version, SCHEMA_VERSION).map_err(RuleSetError::Schema)?;
        if raw.id.trim().is_empty() {
            return Err(RuleSetError::Empty("id"));
        }
        if raw.title.trim().is_empty() {
            return Err(RuleSetError::Empty("title"));
        }
        if raw.rule_set_version == 0 {
            return Err(RuleSetError::VersionZero);
        }
        let file_kinds = match raw.file_kinds {
            Some(kinds) => kinds,
            None if base.is_some() => RawKinds {
                texture: Vec::new(),
                mesh: Vec::new(),
            },
            None => return Err(RuleSetError::Syntax("missing field `file_kinds`".into())),
        };
        let texture_extensions = extensions(file_kinds.texture)?;
        let mesh_extensions = extensions(file_kinds.mesh)?;
        if let Some(both) = texture_extensions
            .iter()
            .find(|extension| mesh_extensions.contains(extension))
        {
            return Err(RuleSetError::BadExtension(both.clone()));
        }

        let mut groups: Vec<GroupDef> = Vec::new();
        for group in raw.groups {
            let id = group_id(&group.id)?;
            if groups.iter().any(|known| known.id == id) {
                return Err(RuleSetError::DuplicateGroup(id));
            }
            if group.title.trim().is_empty() {
                return Err(RuleSetError::Empty("a group title"));
            }
            groups.push(GroupDef {
                id,
                title: group.title,
                on_disagreement: group.on_disagreement,
            });
        }
        if base.is_none() && !groups.iter().any(|group| group.id.is_other()) {
            return Err(RuleSetError::NoOtherGroup);
        }
        let known = |id: &GroupId| {
            groups.iter().any(|group| &group.id == id)
                || base.is_some_and(|base| base.group(id).is_some())
        };

        let mut rules = Vec::new();
        for (index, raw_rule) in raw.rules.into_iter().enumerate() {
            let number = index + 1;
            rules.push(build_rule(number, raw_rule, &known)?);
        }

        let mut use_rules: Vec<UseRule> = Vec::new();
        for (index, raw_use) in raw.use_rules.into_iter().enumerate() {
            let kind = UseKind::new(&raw_use.kind).map_err(|reason| RuleSetError::BadUseKind {
                text: raw_use.kind.clone(),
                reason,
            })?;
            let group = group_id(&raw_use.group)?;
            if !known(&group) {
                return Err(RuleSetError::UnknownGroup {
                    at: format!("use rule {}", index + 1),
                    group: raw_use.group,
                });
            }
            if use_rules.iter().any(|rule| rule.kind == kind) {
                return Err(RuleSetError::DuplicateUseKind(kind));
            }
            use_rules.push(UseRule { kind, group });
        }

        Ok(Self {
            id: raw.id,
            version: raw.rule_set_version,
            title: raw.title,
            texture_extensions,
            mesh_extensions,
            groups,
            rules,
            use_rules,
        })
    }

    /// The rule set Raul ships for textures and meshes.
    ///
    /// # Panics
    ///
    /// Never, in a build that passed its tests: the shipped file is checked by a unit test.
    #[must_use]
    pub fn shipped() -> Self {
        Self::parse(include_str!("../rules/default.toml"))
            .expect("the shipped rule set is valid; a unit test checks it")
    }

    /// Puts a player's rule set in front of a base one: the player's rules and use rules come
    /// first, so they win; a group of the player's with the id of a base group replaces its title and
    /// policy; new groups are added; the extension lists are joined, and an extension that the
    /// two sides give a different kind has the player's. The result is named after both and takes
    /// the player's version.
    #[must_use]
    pub fn layered(player: &Self, base: &Self) -> Self {
        let mut groups = base.groups.clone();
        for group in &player.groups {
            match groups.iter_mut().find(|known| known.id == group.id) {
                Some(slot) => *slot = group.clone(),
                None => groups.push(group.clone()),
            }
        }
        // The player's extensions of one kind, and those of the base that the player has not made
        // the other kind.
        let join = |mine: &[String], other_kind: &[String], theirs: &[String]| {
            let kept = theirs.iter().filter(|e| !other_kind.contains(e));
            let all: BTreeSet<&String> = mine.iter().chain(kept).collect();
            all.into_iter().cloned().collect::<Vec<_>>()
        };
        let (textures, meshes) = (&player.texture_extensions, &player.mesh_extensions);
        Self {
            id: format!("{}+{}", player.id, base.id),
            version: player.version,
            title: player.title.clone(),
            texture_extensions: join(textures, meshes, &base.texture_extensions),
            mesh_extensions: join(meshes, textures, &base.mesh_extensions),
            groups,
            rules: player.rules.iter().chain(&base.rules).cloned().collect(),
            use_rules: player
                .use_rules
                .iter()
                .chain(&base.use_rules)
                .cloned()
                .collect(),
        }
    }

    /// The rule set's id.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The rule set's own version.
    #[must_use]
    pub fn version(&self) -> u32 {
        self.version
    }

    /// The rule set's title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The groups, in the order the file lists them.
    #[must_use]
    pub fn groups(&self) -> &[GroupDef] {
        &self.groups
    }

    /// One group by id.
    #[must_use]
    pub fn group(&self, id: &GroupId) -> Option<&GroupDef> {
        self.groups.iter().find(|group| &group.id == id)
    }

    /// The ordered rules.
    #[must_use]
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }

    /// The ordered use rules.
    #[must_use]
    pub fn use_rules(&self) -> &[UseRule] {
        &self.use_rules
    }

    /// The kind of a folded path, by its extension.
    #[must_use]
    pub fn kind_of(&self, folded: &str) -> FileKind {
        let name = folded.rsplit('/').next().unwrap_or(folded);
        let Some((_, extension)) = name.rsplit_once('.') else {
            return FileKind::Other;
        };
        if self
            .texture_extensions
            .iter()
            .any(|known| known == extension)
        {
            FileKind::Texture
        } else if self.mesh_extensions.iter().any(|known| known == extension) {
            FileKind::Mesh
        } else {
            FileKind::Other
        }
    }

    /// The first path rule that matches the folded path, not looking at variant rules.
    fn path_only(&self, folded: &str) -> Option<(usize, &PathRule)> {
        let name = folded.rsplit('/').next().unwrap_or(folded);
        let kind = self.kind_of(folded);
        self.rules
            .iter()
            .enumerate()
            .find_map(|(index, rule)| match rule {
                Rule::Path(path_rule) if path_rule.matches(folded, name, kind) => {
                    Some((index, path_rule))
                }
                _ => None,
            })
    }

    /// The base path and suffix of a texture variant under the first variant rule that fits.
    pub(crate) fn variant_split(
        &self,
        folded: &str,
        rule: &VariantRule,
    ) -> Option<(String, String)> {
        if self.kind_of(folded) != FileKind::Texture {
            return None;
        }
        let (dir, name) = folded
            .rsplit_once('/')
            .map_or(("", folded), |(d, n)| (d, n));
        let (stem, extension) = name.rsplit_once('.')?;
        let suffix = rule
            .suffixes
            .iter()
            .find(|suffix| stem.len() > suffix.len() && stem.ends_with(suffix.as_str()))?;
        let base_stem = &stem[..stem.len() - suffix.len()];
        let base = if dir.is_empty() {
            format!("{base_stem}.{extension}")
        } else {
            format!("{dir}/{base_stem}.{extension}")
        };
        Some((base, suffix.clone()))
    }

    /// The first variant rule's split of a path, for use rules that look at the base.
    pub(crate) fn any_variant_split(&self, folded: &str) -> Option<(String, String)> {
        self.rules.iter().find_map(|rule| match rule {
            Rule::Variant(variant) => self.variant_split(folded, variant),
            Rule::Path(_) => None,
        })
    }

    /// Where the ordered path and variant rules place a folded path: the first rule that matches
    /// decides. `None` when none does.
    #[must_use]
    pub fn place(&self, folded: &str) -> Option<Placement> {
        let name = folded.rsplit('/').next().unwrap_or(folded);
        let kind = self.kind_of(folded);
        for (index, rule) in self.rules.iter().enumerate() {
            match rule {
                Rule::Path(path_rule) if path_rule.matches(folded, name, kind) => {
                    return Some(Placement {
                        rule: index,
                        group: path_rule.group.clone(),
                        variant_of: None,
                    });
                }
                Rule::Path(_) => {}
                Rule::Variant(variant) => {
                    if let Some((base, suffix)) = self.variant_split(folded, variant)
                        && let Some((_, base_rule)) = self.path_only(&base)
                    {
                        return Some(Placement {
                            rule: index,
                            group: base_rule.group.clone(),
                            variant_of: Some((base, suffix)),
                        });
                    }
                }
            }
        }
        None
    }

    /// A sentence that says what a rule is, for the conflict view.
    #[must_use]
    pub fn describe_rule(&self, index: usize) -> String {
        match self.rules.get(index) {
            Some(Rule::Path(rule)) => {
                let mut parts = Vec::new();
                if let Some(folder) = &rule.folder {
                    parts.push(format!("in the folder `{folder}`"));
                }
                if let Some(name) = &rule.name {
                    parts.push(format!("with a name like `{name}`"));
                }
                if let Some(kind) = rule.file_kind {
                    parts.push(format!("of kind {kind:?}").to_lowercase());
                }
                format!(
                    "rule {}: files {} go to `{}`",
                    index + 1,
                    parts.join(", "),
                    rule.group
                )
            }
            Some(Rule::Variant(rule)) => format!(
                "rule {}: a texture named like another plus one of {:?} goes with that texture",
                index + 1,
                rule.suffixes
            ),
            None => format!("rule {} is not in this rule set", index + 1),
        }
    }
}

fn build_rule(
    number: usize,
    raw: RawRule,
    known: &dyn Fn(&GroupId) -> bool,
) -> Result<Rule, RuleSetError> {
    match raw.kind.as_deref().unwrap_or("path") {
        "variant" => {
            for (present, key) in [
                (raw.group.is_some(), "group"),
                (raw.folder.is_some(), "folder"),
                (raw.name.is_some(), "name"),
                (raw.file_kind.is_some(), "file_kind"),
            ] {
                if present {
                    return Err(RuleSetError::WrongKey { rule: number, key });
                }
            }
            let list = raw.suffixes.unwrap_or_default();
            if list.is_empty()
                || list
                    .iter()
                    .any(|suffix| suffix.is_empty() || suffix.contains(['/', '\\', '.']))
            {
                return Err(RuleSetError::BadSuffix(number));
            }
            let mut suffixes: Vec<String> = list.iter().map(|s| s.to_lowercase()).collect();
            suffixes.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
            suffixes.dedup();
            Ok(Rule::Variant(VariantRule { suffixes }))
        }
        "path" => {
            if raw.suffixes.is_some() {
                return Err(RuleSetError::WrongKey {
                    rule: number,
                    key: "suffixes",
                });
            }
            let Some(group_text) = raw.group else {
                return Err(RuleSetError::RuleWithoutGroup(number));
            };
            let group = group_id(&group_text)?;
            if !known(&group) {
                return Err(RuleSetError::UnknownGroup {
                    at: format!("rule {number}"),
                    group: group_text,
                });
            }
            if raw.folder.is_none() && raw.name.is_none() && raw.file_kind.is_none() {
                return Err(RuleSetError::EmptyRule(number));
            }
            if raw.file_kind == Some(FileKind::Other) {
                return Err(RuleSetError::BadFileKind(number));
            }
            let folder = match raw.folder {
                Some(text) => Some(
                    VPath::new(&text)
                        .map_err(|_| RuleSetError::BadFolder {
                            rule: number,
                            folder: text.clone(),
                        })?
                        .to_string(),
                ),
                None => None,
            };
            let (name, matcher) = match raw.name {
                Some(pattern) => {
                    let lowered = pattern.to_lowercase();
                    if lowered.contains(['/', '\\']) {
                        return Err(RuleSetError::BadPattern {
                            rule: number,
                            pattern,
                            reason: "a name pattern matches the file name only, not folders".into(),
                        });
                    }
                    let glob = GlobBuilder::new(&lowered)
                        .literal_separator(true)
                        .build()
                        .map_err(|error| RuleSetError::BadPattern {
                            rule: number,
                            pattern: pattern.clone(),
                            reason: error.kind().to_string(),
                        })?;
                    (Some(lowered), Some(glob.compile_matcher()))
                }
                None => (None, None),
            };
            Ok(Rule::Path(PathRule {
                group,
                folder,
                name,
                file_kind: raw.file_kind,
                matcher,
            }))
        }
        other => Err(RuleSetError::UnknownType {
            rule: number,
            text: other.to_owned(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvmod_testkit::{covers, ids};

    const HEAD: &str = r#"
schema_version = 1
id = "t"
rule_set_version = 2
title = "T"
[file_kinds]
texture = ["DDS"]
mesh = ["nif"]
[[group]]
id = "other"
title = "Other"
[[group]]
id = "roads"
title = "Roads"
[[group]]
id = "rocks"
title = "Rocks"
on_disagreement = "use"
"#;

    fn with(rest: &str) -> String {
        format!("{HEAD}{rest}")
    }

    fn set(rest: &str) -> RuleSet {
        RuleSet::parse(&with(rest)).expect("valid")
    }

    fn refused(rest: &str) -> RuleSetError {
        RuleSet::parse(&with(rest)).expect_err("refused")
    }

    fn group_of(set: &RuleSet, path: &str) -> Option<String> {
        set.place(path).map(|placement| placement.group.to_string())
    }

    #[test]
    fn the_shipped_rule_set_is_valid_and_has_the_groups_of_the_adr() {
        let shipped = RuleSet::shipped();
        let ids: Vec<&str> = shipped.groups().iter().map(|g| g.id.as_str()).collect();
        for wanted in [
            "roads",
            "terrain",
            "rocks",
            "architecture",
            "vegetation",
            "sky",
            "water",
            "weapons",
            "armour",
            "creatures",
            "characters",
            "clutter",
            "effects",
            "interface",
            "other",
        ] {
            assert!(ids.contains(&wanted), "{wanted}");
        }
        assert_eq!(shipped.groups().len(), 15);
        assert_eq!(shipped.id(), "raul-default");
        assert_eq!(shipped.version(), 1);
        assert_ne!(shipped.title(), "");
        assert_eq!(shipped.rules().len(), 53);
        assert_eq!(shipped.use_rules().len(), 16);
    }

    #[test]
    fn a_minimal_rule_set_loads_and_its_parts_are_readable() {
        let rules = set("");
        assert_eq!(rules.groups().len(), 3);
        assert_eq!(rules.version(), 2);
        assert!(rules.rules().is_empty());
        assert_eq!(rules.use_rules(), []);
        let rocks = GroupId::new("rocks").unwrap();
        assert_eq!(rules.group(&rocks).unwrap().on_disagreement, Prefer::Use);
        let roads = GroupId::new("roads").unwrap();
        assert_eq!(rules.group(&roads).unwrap().on_disagreement, Prefer::Path);
        assert!(rules.group(&GroupId::new("none").unwrap()).is_none());
    }

    #[test]
    fn file_kind_follows_the_extension_without_case() {
        let rules = set("");
        assert_eq!(rules.kind_of("a/b.dds"), FileKind::Texture);
        assert_eq!(rules.kind_of("a/b.nif"), FileKind::Mesh);
        assert_eq!(rules.kind_of("a/b.wav"), FileKind::Other);
        assert_eq!(rules.kind_of("a/dds"), FileKind::Other);
        assert_eq!(rules.kind_of("dds.txt"), FileKind::Other);
    }

    #[test]
    fn a_folder_rule_matches_the_folder_and_below_but_not_a_longer_name() {
        let rules = set("[[rule]]\ngroup = \"roads\"\nfolder = \"Textures\\\\Made\"\n");
        assert_eq!(
            group_of(&rules, "textures/made/a.dds").as_deref(),
            Some("roads")
        );
        assert_eq!(
            group_of(&rules, "textures/made/deep/er/a.dds").as_deref(),
            Some("roads")
        );
        assert_eq!(group_of(&rules, "textures/madeup/a.dds"), None);
        assert_eq!(group_of(&rules, "textures/made"), None);
        assert_eq!(group_of(&rules, "other/textures/made/a.dds"), None);
    }

    #[test]
    fn a_name_rule_matches_the_file_name_only_and_without_case() {
        let rules = set("[[rule]]\ngroup = \"roads\"\nname = \"*ROAD*\"\n");
        assert_eq!(
            group_of(&rules, "any/where/main_road_2.dds").as_deref(),
            Some("roads")
        );
        assert_eq!(group_of(&rules, "road/folder/plain.dds"), None);
        assert_eq!(group_of(&rules, "a/b.dds"), None);
    }

    #[test]
    fn a_file_kind_rule_matches_only_that_kind() {
        let rules = set("[[rule]]\ngroup = \"rocks\"\nfolder = \"x\"\nfile_kind = \"mesh\"\n");
        assert_eq!(group_of(&rules, "x/a.nif").as_deref(), Some("rocks"));
        assert_eq!(group_of(&rules, "x/a.dds"), None);
        assert_eq!(group_of(&rules, "x/a.txt"), None);
    }

    #[test]
    fn a_rule_with_several_keys_needs_all_of_them() {
        let rules = set(
            "[[rule]]\ngroup = \"roads\"\nfolder = \"x\"\nname = \"a*\"\nfile_kind = \"texture\"\n",
        );
        assert_eq!(group_of(&rules, "x/ab.dds").as_deref(), Some("roads"));
        assert_eq!(group_of(&rules, "y/ab.dds"), None);
        assert_eq!(group_of(&rules, "x/ba.dds"), None);
        assert_eq!(group_of(&rules, "x/ab.nif"), None);
    }

    #[test]
    fn the_first_matching_rule_decides_and_says_which() {
        let rules = set(
            "[[rule]]\ngroup = \"rocks\"\nfolder = \"x\"\nname = \"*rock*\"\n[[rule]]\ngroup = \"roads\"\nfolder = \"x\"\n",
        );
        let first = rules.place("x/rock1.dds").unwrap();
        assert_eq!((first.rule, first.group.as_str()), (0, "rocks"));
        let second = rules.place("x/plain.dds").unwrap();
        assert_eq!((second.rule, second.group.as_str()), (1, "roads"));
        assert!(first.variant_of.is_none());
    }

    const VARIANTS: &str = "[[rule]]\ntype = \"variant\"\nsuffixes = [\"_n\", \"_NG\", \"_g\"]\n[[rule]]\ngroup = \"roads\"\nfolder = \"x\"\nname = \"road.dds\"\n";

    #[test]
    fn a_variant_follows_its_base_and_names_the_cut() {
        let rules = set(VARIANTS);
        let placed = rules.place("x/road_n.dds").unwrap();
        assert_eq!(placed.group.as_str(), "roads");
        assert_eq!(placed.rule, 0);
        assert_eq!(
            placed.variant_of,
            Some(("x/road.dds".to_owned(), "_n".to_owned()))
        );
    }

    #[test]
    fn a_variant_without_a_placed_base_is_not_placed_by_the_variant_rule() {
        let rules = set(VARIANTS);
        assert_eq!(group_of(&rules, "x/other_n.dds"), None);
        // A mesh is never a variant, whatever its name.
        assert_eq!(group_of(&rules, "x/road_n.nif"), None);
    }

    #[test]
    fn a_name_that_is_only_a_suffix_is_not_a_variant() {
        let rules = set(VARIANTS);
        assert!(
            rules
                .variant_split(
                    "x/_n.dds",
                    match &rules.rules()[0] {
                        Rule::Variant(v) => v,
                        Rule::Path(_) => unreachable!(),
                    }
                )
                .is_none()
        );
    }

    #[test]
    fn the_longest_suffix_is_tried_first() {
        let rules = set("[[rule]]\ntype = \"variant\"\nsuffixes = [\"_n\", \"x_n\"]\n");
        let Rule::Variant(variant) = &rules.rules()[0] else {
            panic!("variant");
        };
        assert_eq!(variant.suffixes, ["x_n", "_n"]);
        let (base, suffix) = rules.variant_split("d/abx_n.dds", variant).unwrap();
        assert_eq!((base.as_str(), suffix.as_str()), ("d/ab.dds", "x_n"));
        let (base, _) = rules.variant_split("abx_n.dds", variant).unwrap();
        assert_eq!(base, "ab.dds");
        assert!(rules.variant_split("d/ab.dds", variant).is_none());
        assert!(rules.variant_split("d/ab_n", variant).is_none());
    }

    #[test]
    fn any_variant_split_uses_the_first_variant_rule_that_fits() {
        let rules = set(
            "[[rule]]\ntype = \"variant\"\nsuffixes = [\"_n\"]\n[[rule]]\ntype = \"variant\"\nsuffixes = [\"_g\"]\n",
        );
        assert_eq!(rules.any_variant_split("a_g.dds").unwrap().1, "_g");
        assert_eq!(rules.any_variant_split("a_n.dds").unwrap().1, "_n");
        assert!(rules.any_variant_split("a.dds").is_none());
        assert!(set("").any_variant_split("a_n.dds").is_none());
    }

    #[test]
    fn rules_are_described_in_a_sentence() {
        let rules = set(&format!(
            "{VARIANTS}[[rule]]\ngroup = \"rocks\"\nfolder = \"y\"\nname = \"a*\"\nfile_kind = \"mesh\"\n"
        ));
        assert!(rules.describe_rule(0).contains("goes with that texture"));
        let text = rules.describe_rule(2);
        assert!(text.contains("rule 3"), "{text}");
        assert!(text.contains("`y`") && text.contains("`a*`") && text.contains("mesh"));
        assert!(text.contains("`rocks`"));
        assert!(rules.describe_rule(9).contains("not in this rule set"));
    }

    #[test]
    fn a_player_rule_set_goes_in_front_of_the_base() {
        let base = set(
            "[[rule]]\ngroup = \"roads\"\nfolder = \"x\"\n[[use_rule]]\nkind = \"a\"\ngroup = \"roads\"\n",
        );
        let player = RuleSet::parse(
            r#"
schema_version = 1
id = "mine"
rule_set_version = 7
title = "Mine"
[file_kinds]
texture = ["png"]
[[group]]
id = "rocks"
title = "Better rocks"
[[group]]
id = "other"
title = "Misc"
[[group]]
id = "extra"
title = "Extra"
[[rule]]
group = "extra"
folder = "x/special"
[[use_rule]]
kind = "b"
group = "extra"
"#,
        )
        .unwrap();
        let layered = RuleSet::layered(&player, &base);
        assert_eq!(layered.id(), "mine+t");
        assert_eq!(layered.version(), 7);
        assert_eq!(layered.title(), "Mine");
        assert_eq!(
            group_of(&layered, "x/special/a.dds").as_deref(),
            Some("extra")
        );
        assert_eq!(group_of(&layered, "x/a.dds").as_deref(), Some("roads"));
        let rocks = layered.group(&GroupId::new("rocks").unwrap()).unwrap();
        assert_eq!(rocks.title, "Better rocks");
        assert_eq!(rocks.on_disagreement, Prefer::Path);
        assert!(layered.group(&GroupId::new("extra").unwrap()).is_some());
        assert_eq!(layered.groups().len(), 4);
        assert_eq!(layered.kind_of("a.png"), FileKind::Texture);
        assert_eq!(layered.kind_of("a.dds"), FileKind::Texture);
        assert_eq!(layered.kind_of("a.nif"), FileKind::Mesh);
        let kinds: Vec<&str> = layered
            .use_rules()
            .iter()
            .map(|r| r.kind.as_str())
            .collect();
        assert_eq!(kinds, ["b", "a"]);
    }

    /// The head of a player's file, which names no kinds of file and no groups.
    const MINE: &str =
        "schema_version = 1\nid = \"mine\"\nrule_set_version = 1\ntitle = \"My rules\"\n";

    #[test]
    fn a_file_over_a_set_may_name_its_groups_and_its_rules_come_first() {
        covers(&[ids::staging::asset_groups::PLAYER_RULES]);
        let base = set("[[rule]]\ngroup = \"roads\"\nfolder = \"x\"\n");
        let text = format!("{MINE}[[rule]]\ngroup = \"rocks\"\nfolder = \"x/odd\"\n");
        let rules = RuleSet::over(&text, &base).unwrap();
        assert_eq!(group_of(&rules, "x/odd/a.dds").as_deref(), Some("rocks"));
        assert_eq!(group_of(&rules, "x/a.dds").as_deref(), Some("roads"));
        assert_eq!(rules.kind_of("a.dds"), FileKind::Texture);
        assert_eq!(rules.groups().len(), base.groups().len());
        // Alone the same text is no rule set.
        assert!(matches!(
            RuleSet::parse(&text),
            Err(RuleSetError::Syntax(why)) if why.contains("file_kinds")
        ));
    }

    #[test]
    fn the_example_of_the_feature_page_is_a_file_that_raul_reads() {
        let page = include_str!("../../../docs/features/asset-groups-and-picks.md");
        let (_, rest) = page.split_once("```toml\n").unwrap();
        let (example, _) = rest.split_once("```").unwrap();
        let rules = RuleSet::over(example, &RuleSet::shipped()).unwrap();
        for (path, group) in [
            ("textures/made-up/tarmac/a.dds", "roads"),
            ("textures/any/big_sign_2.dds", "signs"),
        ] {
            assert_eq!(group_of(&rules, path).as_deref(), Some(group), "{path}");
        }
    }

    #[test]
    fn a_file_over_a_set_is_refused_whole_for_one_bad_rule() {
        let base = set("");
        let text = format!(
            "{MINE}[[rule]]\ngroup = \"rocks\"\nfolder = \"x\"\n[[rule]]\ngroup = \"nogroup\"\nfolder = \"y\"\n"
        );
        assert_eq!(
            RuleSet::over(&text, &base).unwrap_err(),
            RuleSetError::UnknownGroup {
                at: "rule 2".into(),
                group: "nogroup".into()
            }
        );
    }

    #[test]
    fn the_kind_a_player_gives_an_extension_replaces_that_of_the_base() {
        let text = format!("{MINE}[file_kinds]\nmesh = [\"dds\"]\n");
        let rules = RuleSet::over(&text, &set("")).unwrap();
        assert_eq!(rules.kind_of("a.dds"), FileKind::Mesh);
        assert_eq!(rules.kind_of("a.nif"), FileKind::Mesh);
    }

    #[test]
    fn a_file_over_the_limit_is_refused() {
        let text = "#".repeat(MAX_BYTES + 1);
        assert_eq!(
            RuleSet::parse(&text).unwrap_err(),
            RuleSetError::TooLarge(MAX_BYTES + 1)
        );
    }

    #[test]
    fn text_that_is_not_a_rule_set_is_a_syntax_error() {
        assert!(matches!(
            RuleSet::parse("not toml ["),
            Err(RuleSetError::Syntax(_))
        ));
        assert!(matches!(RuleSet::parse(""), Err(RuleSetError::Syntax(_))));
    }

    #[test]
    fn unknown_keys_are_refused_everywhere() {
        covers(&[ids::staging::asset_groups::RULE_SET_LOADER]);
        let bad = [
            with("surprise = 1\n"),
            HEAD.replace("[file_kinds]", "[file_kinds]\nsound = [\"wav\"]"),
            HEAD.replace("title = \"Roads\"", "title = \"Roads\"\ncolour = \"red\""),
            with("[[rule]]\ngroup = \"roads\"\nfolder = \"x\"\nregex = \"a\"\n"),
            with("[[use_rule]]\nkind = \"a\"\ngroup = \"roads\"\nmore = 1\n"),
        ];
        for text in bad {
            assert!(
                matches!(RuleSet::parse(&text), Err(RuleSetError::Syntax(_))),
                "{text}"
            );
        }
    }

    #[test]
    fn a_missing_required_key_is_a_syntax_error() {
        let text = HEAD.replace("rule_set_version = 2\n", "");
        assert!(matches!(
            RuleSet::parse(&text),
            Err(RuleSetError::Syntax(_))
        ));
    }

    #[test]
    fn the_schema_version_is_checked() {
        let zero = HEAD.replace("schema_version = 1", "schema_version = 0");
        assert_eq!(RuleSet::parse(&zero).unwrap_err(), RuleSetError::SchemaZero);
        let newer = HEAD.replace("schema_version = 1", "schema_version = 2");
        assert!(matches!(
            RuleSet::parse(&newer),
            Err(RuleSetError::Schema(_))
        ));
        let far = HEAD.replace("schema_version = 1", "schema_version = 9");
        assert!(
            RuleSet::parse(&far)
                .unwrap_err()
                .to_string()
                .contains("not supported")
        );
    }

    #[test]
    fn empty_names_and_a_zero_version_are_refused() {
        let id = HEAD.replace("id = \"t\"", "id = \" \"");
        assert_eq!(RuleSet::parse(&id).unwrap_err(), RuleSetError::Empty("id"));
        let title = HEAD.replace("title = \"T\"", "title = \"\"");
        assert_eq!(
            RuleSet::parse(&title).unwrap_err(),
            RuleSetError::Empty("title")
        );
        let version = HEAD.replace("rule_set_version = 2", "rule_set_version = 0");
        assert_eq!(
            RuleSet::parse(&version).unwrap_err(),
            RuleSetError::VersionZero
        );
        let group = HEAD.replace("title = \"Roads\"", "title = \"\"");
        assert_eq!(
            RuleSet::parse(&group).unwrap_err(),
            RuleSetError::Empty("a group title")
        );
    }

    #[test]
    fn groups_must_be_slugs_unique_and_include_other() {
        covers(&[ids::staging::asset_groups::RULE_SET_LOADER]);
        let dup = with("[[group]]\nid = \"roads\"\ntitle = \"Again\"\n");
        assert_eq!(
            RuleSet::parse(&dup).unwrap_err(),
            RuleSetError::DuplicateGroup(GroupId::new("roads").unwrap())
        );
        let bad = with("[[group]]\nid = \"Big Name\"\ntitle = \"X\"\n");
        assert!(matches!(
            RuleSet::parse(&bad),
            Err(RuleSetError::BadName { .. })
        ));
        let no_other = HEAD.replace("[[group]]\nid = \"other\"\ntitle = \"Other\"\n", "");
        assert_eq!(
            RuleSet::parse(&no_other).unwrap_err(),
            RuleSetError::NoOtherGroup
        );
    }

    #[test]
    fn extensions_must_be_plain_and_not_shared() {
        for text in [
            HEAD.replace("[\"DDS\"]", "[\"\"]"),
            HEAD.replace("[\"DDS\"]", "[\".dds\"]"),
            HEAD.replace("[\"DDS\"]", "[\"a/b\"]"),
            HEAD.replace("[\"nif\"]", "[\"dds\"]"),
        ] {
            assert!(
                matches!(RuleSet::parse(&text), Err(RuleSetError::BadExtension(_))),
                "{text}"
            );
        }
    }

    #[test]
    fn a_path_rule_needs_a_known_group_and_a_condition() {
        assert_eq!(
            refused("[[rule]]\nfolder = \"x\"\n"),
            RuleSetError::RuleWithoutGroup(1)
        );
        assert_eq!(
            refused("[[rule]]\ngroup = \"roads\"\n"),
            RuleSetError::EmptyRule(1)
        );
        assert_eq!(
            refused("[[rule]]\ngroup = \"nope\"\nfolder = \"x\"\n"),
            RuleSetError::UnknownGroup {
                at: "rule 1".into(),
                group: "nope".into()
            }
        );
        assert!(matches!(
            refused("[[rule]]\ngroup = \"BAD\"\nfolder = \"x\"\n"),
            RuleSetError::BadName { .. }
        ));
        assert_eq!(
            refused("[[rule]]\ngroup = \"roads\"\nfile_kind = \"other\"\n"),
            RuleSetError::BadFileKind(1)
        );
        assert!(matches!(
            refused("[[rule]]\ngroup = \"roads\"\nfile_kind = \"sound\"\n"),
            RuleSetError::Syntax(_)
        ));
    }

    #[test]
    fn folders_and_patterns_that_cannot_work_are_refused() {
        covers(&[ids::staging::asset_groups::RULE_SET_LOADER]);
        for folder in ["../x", "/x", "", "c:/x"] {
            let text = format!("[[rule]]\ngroup = \"roads\"\nfolder = {folder:?}\n");
            assert!(
                matches!(refused(&text), RuleSetError::BadFolder { rule: 1, .. }),
                "{folder}"
            );
        }
        for pattern in ["a/b", "a\\b"] {
            let text = format!("[[rule]]\ngroup = \"roads\"\nname = {pattern:?}\n");
            assert!(
                matches!(refused(&text), RuleSetError::BadPattern { rule: 1, .. }),
                "{pattern}"
            );
        }
        let broken = refused("[[rule]]\ngroup = \"roads\"\nname = \"[abc\"\n");
        assert!(
            matches!(broken, RuleSetError::BadPattern { rule: 1, .. }),
            "{broken}"
        );
    }

    #[test]
    fn rule_numbers_count_from_one_across_both_kinds() {
        let error = refused(
            "[[rule]]\ntype = \"variant\"\nsuffixes = [\"_n\"]\n[[rule]]\ngroup = \"roads\"\n",
        );
        assert_eq!(error, RuleSetError::EmptyRule(2));
    }

    #[test]
    fn a_variant_rule_needs_suffixes_and_nothing_else() {
        for suffixes in ["[]", "[\"\"]", "[\"a/b\"]", "[\"a.b\"]", "[\"a\\\\b\"]"] {
            let text = format!("[[rule]]\ntype = \"variant\"\nsuffixes = {suffixes}\n");
            assert_eq!(refused(&text), RuleSetError::BadSuffix(1), "{suffixes}");
        }
        assert_eq!(
            refused("[[rule]]\ntype = \"variant\"\n"),
            RuleSetError::BadSuffix(1)
        );
        for (key, line) in [
            ("group", "group = \"roads\""),
            ("folder", "folder = \"x\""),
            ("name", "name = \"a\""),
            ("file_kind", "file_kind = \"mesh\""),
        ] {
            let text = format!("[[rule]]\ntype = \"variant\"\nsuffixes = [\"_n\"]\n{line}\n");
            assert_eq!(refused(&text), RuleSetError::WrongKey { rule: 1, key });
        }
    }

    #[test]
    fn a_path_rule_may_not_carry_suffixes_and_the_type_must_be_known() {
        assert_eq!(
            refused("[[rule]]\ngroup = \"roads\"\nfolder = \"x\"\nsuffixes = [\"_n\"]\n"),
            RuleSetError::WrongKey {
                rule: 1,
                key: "suffixes"
            }
        );
        assert_eq!(
            refused("[[rule]]\ntype = \"regex\"\ngroup = \"roads\"\nfolder = \"x\"\n"),
            RuleSetError::UnknownType {
                rule: 1,
                text: "regex".into()
            }
        );
        assert!(
            RuleSet::parse(&with(
                "[[rule]]\ntype = \"path\"\ngroup = \"roads\"\nfolder = \"x\"\n"
            ))
            .is_ok()
        );
    }

    #[test]
    fn use_rules_need_a_slug_kind_a_known_group_and_no_repeat() {
        assert_eq!(
            set("[[use_rule]]\nkind = \"tree\"\ngroup = \"rocks\"\n")
                .use_rules()
                .len(),
            1
        );
        assert!(matches!(
            refused("[[use_rule]]\nkind = \"Tree\"\ngroup = \"rocks\"\n"),
            RuleSetError::BadUseKind { .. }
        ));
        assert!(matches!(
            refused("[[use_rule]]\nkind = \"tree\"\ngroup = \"Rocks\"\n"),
            RuleSetError::BadName { .. }
        ));
        assert_eq!(
            refused("[[use_rule]]\nkind = \"tree\"\ngroup = \"nope\"\n"),
            RuleSetError::UnknownGroup {
                at: "use rule 1".into(),
                group: "nope".into()
            }
        );
        assert_eq!(
            refused(
                "[[use_rule]]\nkind = \"tree\"\ngroup = \"rocks\"\n[[use_rule]]\nkind = \"tree\"\ngroup = \"roads\"\n"
            ),
            RuleSetError::DuplicateUseKind(UseKind::new("tree").unwrap())
        );
    }

    #[test]
    fn every_refusal_reads_as_a_sentence() {
        let errors = [
            RuleSetError::TooLarge(5),
            RuleSetError::Syntax("x".into()),
            RuleSetError::Schema(Unsupported {
                found: 3,
                supported: 1,
            }),
            RuleSetError::SchemaZero,
            RuleSetError::Empty("id"),
            RuleSetError::VersionZero,
            RuleSetError::DuplicateGroup(GroupId::other()),
            RuleSetError::BadName {
                text: "X".into(),
                reason: NameRefused::Empty,
            },
            RuleSetError::NoOtherGroup,
            RuleSetError::RuleWithoutGroup(2),
            RuleSetError::UnknownGroup {
                at: "rule 1".into(),
                group: "g".into(),
            },
            RuleSetError::EmptyRule(3),
            RuleSetError::WrongKey {
                rule: 4,
                key: "name",
            },
            RuleSetError::UnknownType {
                rule: 5,
                text: "t".into(),
            },
            RuleSetError::BadFolder {
                rule: 6,
                folder: "f".into(),
            },
            RuleSetError::BadPattern {
                rule: 7,
                pattern: "p".into(),
                reason: "r".into(),
            },
            RuleSetError::BadFileKind(8),
            RuleSetError::BadSuffix(9),
            RuleSetError::BadExtension("e".into()),
            RuleSetError::DuplicateUseKind(UseKind::new("k").unwrap()),
            RuleSetError::BadUseKind {
                text: "K".into(),
                reason: NameRefused::TooLong,
            },
        ];
        for error in errors {
            assert!(error.to_string().len() > 8, "{error:?}");
        }
        assert!(RuleSetError::EmptyRule(3).to_string().contains('3'));
    }
}
