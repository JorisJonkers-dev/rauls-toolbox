// SPDX-License-Identifier: GPL-3.0-only

//! Reads the GitHub API with `curl`. `gh` would be shorter, but it asks for a login even for
//! what everybody may read.

use std::io::Write;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use serde_json::Value;

/// How many entries GitHub gives at most for each page.
const PER_PAGE: usize = 100;

/// What answers a request, so that the tests need no net.
pub trait Api {
    /// The answer to a path below `repos/<owner>/<name>/`.
    fn get(&self, path: &str) -> Result<Value>;
}

/// Every entry of a list, whatever the number of its pages.
pub fn pages(api: &dyn Api, path: &str) -> Result<Vec<Value>> {
    let sign = if path.contains('?') { '&' } else { '?' };
    let mut all = Vec::new();
    for page in 1.. {
        let path = format!("{path}{sign}per_page={PER_PAGE}&page={page}");
        let Value::Array(entries) = api.get(&path)? else {
            bail!("GitHub did not answer {path} with a list");
        };
        let last = entries.len() < PER_PAGE;
        all.extend(entries);
        if last {
            break;
        }
    }
    Ok(all)
}

/// The token of the environment, which only raises the number of requests that GitHub allows.
pub fn token() -> Option<String> {
    ["GH_TOKEN", "GITHUB_TOKEN"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|token| !token.is_empty())
}

/// GitHub itself.
pub struct Curl {
    base: String,
    /// What curl reads from its standard input. The token is in here and not in an argument,
    /// which every program of the machine can read.
    config: String,
}

impl Curl {
    /// Reads the repository `owner/name`.
    pub fn new(repo: &str, token: Option<String>) -> Result<Self> {
        let plain = |text: &str| {
            !text.is_empty()
                && text
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
        };
        if !repo
            .split_once('/')
            .is_some_and(|(owner, name)| plain(owner) && plain(name))
        {
            bail!("`{repo}` is no repository: write `owner/name`");
        }
        let mut config = "header = \"Accept: application/vnd.github+json\"\n\
                          header = \"X-GitHub-Api-Version: 2022-11-28\"\n"
            .to_owned();
        if let Some(token) = token {
            if !plain(&token) {
                bail!("the token in GH_TOKEN or GITHUB_TOKEN holds a character that no token has");
            }
            config.push_str("header = \"Authorization: Bearer ");
            config.push_str(&token);
            config.push_str("\"\n");
        }
        Ok(Self {
            base: format!("https://api.github.com/repos/{repo}/"),
            config,
        })
    }

    /// The arguments for a path. No redirect is followed: it could take the token elsewhere.
    fn arguments(&self, path: &str) -> Vec<String> {
        let url = format!("{}{path}", self.base);
        [
            "--disable",
            "--silent",
            "--show-error",
            "--fail",
            "--proto",
            "=https",
            "--max-time",
            "60",
            "--retry",
            "3",
            "--config",
            "-",
            &url,
        ]
        .map(str::to_owned)
        .to_vec()
    }
}

impl Api for Curl {
    fn get(&self, path: &str) -> Result<Value> {
        let mut child = Command::new("curl")
            .args(self.arguments(path))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("cannot run curl")?;
        child
            .stdin
            .take()
            .context("curl has no standard input")?
            .write_all(self.config.as_bytes())
            .context("curl did not read its settings")?;
        let output = child.wait_with_output().context("curl did not end")?;
        if !output.status.success() {
            bail!(
                "GitHub did not answer {}{path}: {} (without a token in GH_TOKEN it allows 60 \
                 requests an hour)",
                self.base,
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        serde_json::from_slice(&output.stdout).context("GitHub sent no JSON")
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    /// A list of `count` numbers, in pages, and what was asked.
    struct Numbers {
        count: usize,
        asked: RefCell<Vec<String>>,
    }

    impl Api for Numbers {
        fn get(&self, path: &str) -> Result<Value> {
            let page = self.asked.borrow().len();
            self.asked.borrow_mut().push(path.to_owned());
            let numbers = (0..self.count).skip(page * PER_PAGE).take(PER_PAGE);
            Ok(numbers.map(Value::from).collect())
        }
    }

    fn read(count: usize) -> (usize, Vec<String>) {
        let api = Numbers {
            count,
            asked: RefCell::default(),
        };
        let all = pages(&api, "issues?state=all").unwrap();
        (all.len(), api.asked.into_inner())
    }

    #[test]
    fn every_page_is_read_until_one_is_not_full() {
        assert_eq!(read(0).1, ["issues?state=all&per_page=100&page=1"]);
        assert_eq!(read(99), (99, read(0).1));
        let (count, asked) = read(250);
        assert_eq!((count, asked.len()), (250, 3));
        assert_eq!(asked[2], "issues?state=all&per_page=100&page=3");
        assert_eq!(read(100).1.len(), 2);
    }

    #[test]
    fn an_answer_that_is_no_list_is_an_error() {
        struct Sorry;
        impl Api for Sorry {
            fn get(&self, _: &str) -> Result<Value> {
                Ok(serde_json::json!({"message": "no"}))
            }
        }
        assert!(pages(&Sorry, "releases").is_err());
    }

    #[test]
    fn the_token_is_in_no_argument() {
        let curl = Curl::new("o/r", Some("ghp_secret".to_owned())).unwrap();
        let arguments = curl.arguments("releases").join(" ");
        assert!(arguments.ends_with("--config - https://api.github.com/repos/o/r/releases"));
        assert!(!arguments.contains("secret"));
        assert!(curl.config.contains("Bearer ghp_secret\"\n"));
        assert!(!Curl::new("o/r", None).unwrap().config.contains("Bearer"));
    }

    #[test]
    fn a_token_that_would_change_the_settings_of_curl_is_refused_without_naming_it() {
        let error = Curl::new("o/r", Some("a\"\nurl = b".to_owned()))
            .err()
            .unwrap();
        assert!(!error.to_string().contains("url"));
    }

    #[test]
    fn a_repository_is_an_owner_and_a_name() {
        for wrong in ["", "one", "a/", "a/b/c", "a/b?c", "a b/c"] {
            assert!(Curl::new(wrong, None).is_err(), "{wrong}");
        }
    }
}
