// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! Plain words for a download that failed, so the person reads which address was refused and what to do.

use nvbase_fetch::FetchError;

/// What an answer of `status` to the request for `url` means and what to do about it.
fn refused(url: &str, status: u16) -> String {
    let host = url
        .split("://")
        .nth(1)
        .and_then(|rest| rest.split('/').next())
        .unwrap_or(url);
    let github = host.ends_with("github.com") || host.ends_with("githubusercontent.com");
    match status {
        403 | 429 if github => format!(
            "GitHub refused the request to {url} (HTTP {status}). This is usually its limit on requests \
                 without an account, which lifts within the hour: try again in about 15 to 60 minutes, or use \
                 another network. A masterlist that is already stored on this machine is used without a request."
        ),
        403 | 429 => format!(
            "{host} refused the request to {url} (HTTP {status}), probably because of too many requests: \
                 try again in about 15 to 60 minutes."
        ),
        404 => format!(
            "{url} does not exist any more (HTTP 404). The address this Toolbox pins may be out of date: \
                 update the Toolbox."
        ),
        _ => {
            format!("{host} answered the request to {url} with HTTP {status}: try again later.")
        }
    }
}

/// What failed and what to do about it, for a fetch of `url`.
#[must_use]
pub fn explain_fetch(url: &str, error: &FetchError) -> String {
    match error {
        FetchError::Refused(status) => refused(url, *status),
        FetchError::Offline(_) | FetchError::CutOff(_) => {
            format!("The request to {url} failed: {error}. Check the network and try again.")
        }
        other => format!("The request to {url} failed: {other}."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_fetch_names_the_address_and_what_to_do() {
        let url = "https://raw.githubusercontent.com/o/r/x.yaml";
        let limit = explain_fetch(url, &FetchError::Refused(403));
        assert!(
            limit.contains(url) && limit.contains("GitHub") && limit.contains("try again in about"),
            "{limit}"
        );
        let offline = explain_fetch(url, &FetchError::Offline("no route".to_owned()));
        assert!(
            offline.contains(url)
                && offline.contains("no route")
                && offline.contains("Check the network"),
            "{offline}"
        );
    }

    #[test]
    fn each_refusal_says_what_to_do() {
        let words = |url: &str, status| explain_fetch(url, &FetchError::Refused(status));
        let other = words("https://example.test/a", 403);
        assert!(
            other.contains("example.test") && other.contains("try again in about"),
            "{other}"
        );
        assert!(words("https://example.test/a", 404).contains("update the Toolbox"));
        assert!(words("https://example.test/a", 500).contains("HTTP 500"));
    }
}
