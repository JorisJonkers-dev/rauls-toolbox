// SPDX-License-Identifier: GPL-3.0-only

//! `releases.json`: the published releases of the repository, the newest first.

use serde::Serialize;
use serde_json::Value;

use super::issue::one_line;
use super::version;

/// A published release.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Release {
    /// Its tag.
    tag: String,
    /// Its title, or the tag.
    title: String,
    /// The id of the product, when the tag names one.
    #[serde(skip_serializing_if = "Option::is_none")]
    product: Option<&'static str>,
    /// The version of that product.
    #[serde(skip_serializing_if = "Option::is_none")]
    version: Option<String>,
    /// Whether GitHub marks it as not ready for everybody.
    prerelease: bool,
    /// The day of its publication, `YYYY-MM-DD`.
    date: String,
    /// The notes, in Markdown.
    notes: String,
    /// What can be downloaded.
    files: Vec<File>,
}

/// A file of a release.
#[derive(Debug, Serialize, PartialEq, Eq)]
struct File {
    name: String,
    bytes: u64,
    url: String,
    /// What GitHub computed of it, such as `sha256:…`.
    #[serde(skip_serializing_if = "Option::is_none")]
    digest: Option<String>,
}

/// The releases of the list that GitHub gives. A draft is not published. A file is listed only
/// when it lies at this repository.
pub fn build(repo: &str, entries: &[Value]) -> Vec<Release> {
    let home = format!("https://github.com/{repo}/releases/download/");
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    let mut releases: Vec<Release> = entries
        .iter()
        .filter(|entry| entry["draft"] != true)
        .filter_map(|entry| {
            let tag = one_line(entry["tag_name"].as_str()?);
            let title = one_line(entry["name"].as_str().unwrap_or_default());
            let named = version::of_tag(&tag);
            Some(Release {
                product: named.map(|(product, _)| product),
                version: named.map(|(_, version)| version.to_owned()),
                title: if title.is_empty() { tag.clone() } else { title },
                prerelease: entry["prerelease"] == true,
                date: text(&entry["published_at"]).chars().take(10).collect(),
                notes: text(&entry["body"]).replace("\r\n", "\n"),
                files: entry["assets"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|file| File {
                        name: one_line(&text(&file["name"])),
                        bytes: file["size"].as_u64().unwrap_or_default(),
                        url: text(&file["browser_download_url"]),
                        digest: file["digest"].as_str().map(str::to_owned),
                    })
                    .filter(|file| file.url.starts_with(&home))
                    .collect(),
                tag,
            })
        })
        .collect();
    releases.sort_by(|a, b| (&b.date, &b.tag).cmp(&(&a.date, &a.tag)));
    releases
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn release(tag: &str, day: &str) -> Value {
        json!({
            "tag_name": tag, "name": "", "draft": false, "prerelease": true,
            "published_at": format!("{day}T10:00:00Z"), "body": "- one\r\n- two", "assets": []
        })
    }

    #[test]
    fn no_release_is_an_empty_list() {
        assert_eq!(serde_json::to_string(&build("o/r", &[])).unwrap(), "[]");
    }

    #[test]
    fn the_newest_release_is_first_and_a_draft_is_not_listed() {
        let mut draft = release("raul-v9.0.0", "2027-01-01");
        draft["draft"] = json!(true);
        let entries = [
            release("raul-v0.1.0", "2026-12-01"),
            draft,
            release("nvengine-v0.2.0", "2026-12-24"),
        ];
        let built = build("o/r", &entries);
        let tags: Vec<&str> = built.iter().map(|one| one.tag.as_str()).collect();
        assert_eq!(tags, ["nvengine-v0.2.0", "raul-v0.1.0"]);
        assert_eq!(built[0].title, "nvengine-v0.2.0");
        assert_eq!(
            (built[0].product, built[0].version.as_deref()),
            (Some("engine"), Some("0.2.0"))
        );
        assert_eq!(built[0].notes, "- one\n- two");
        assert_eq!(built[1].date, "2026-12-01");
    }

    #[test]
    fn a_file_from_elsewhere_is_not_listed() {
        let mut one = release("raul-v0.1.0", "2026-12-01");
        let file = |url: &str| json!({"name": "raul.zip", "size": 5, "browser_download_url": url});
        one["assets"] = json!([
            file("https://github.com/o/r/releases/download/raul-v0.1.0/raul.zip"),
            file("https://example.org/raul.zip"),
            file("javascript:alert(1)"),
        ]);
        let built = build("o/r", &[one]);
        assert_eq!(built[0].files.len(), 1);
        assert_eq!(built[0].files[0].bytes, 5);
    }
}
