// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! Plain words for a `curl` request that failed, so the person reads which address was refused and what to do,
//! not `curl failed: exit code 56`.

use nvbase_fetch::FetchError;

/// The HTTP status `curl` reports in its message (`The requested URL returned error: 403`), when it does.
#[must_use]
pub fn http_status(stderr: &str) -> Option<u16> {
    let (_, rest) = stderr.split_once("returned error:")?;
    rest.split_whitespace().next()?.parse().ok()
}

/// Whether a retry could help: not for an answer that says no (403, 404 and the like), yes for a busy server,
/// a rate limit that lifts and every network trouble.
#[must_use]
pub fn worth_retrying(stderr: &str) -> bool {
    match http_status(stderr) {
        Some(status) => status == 429 || status >= 500,
        None => true,
    }
}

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

/// What failed and what to do about it, for a `curl` run of `url` that ended with `exit_code` and `stderr`.
#[must_use]
pub fn explain(url: &str, exit_code: i32, stderr: &str) -> String {
    if let Some(status) = http_status(stderr) {
        return refused(url, status);
    }
    let cause = match exit_code {
        6 => "its name could not be looked up, so the computer seems to be offline",
        7 => {
            "no connection could be made, so the computer seems to be offline or the server is down"
        }
        28 => "it took too long",
        35 | 51 | 58 | 60 => "the secure connection could not be set up",
        _ => "the transfer failed",
    };
    let first = stderr.lines().next().unwrap_or("").trim();
    if first.is_empty() {
        format!(
            "The request to {url} failed: {cause} (curl exit code {exit_code}). Check the network and try again."
        )
    } else {
        format!(
            "The request to {url} failed: {cause} (curl exit code {exit_code}: {first}). Check the network and try again."
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORBIDDEN: &str = "curl: (56) The requested URL returned error: 403";

    #[test]
    fn the_status_is_read_from_the_curl_message() {
        assert_eq!(http_status(FORBIDDEN), Some(403));
        assert_eq!(
            http_status("curl: (22) The requested URL returned error: 404\n"),
            Some(404)
        );
        assert_eq!(http_status("curl: (6) Could not resolve host"), None);
    }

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
    fn a_refusal_is_not_retried_but_a_busy_server_or_a_lost_network_is() {
        assert!(!worth_retrying(FORBIDDEN));
        assert!(!worth_retrying("returned error: 404"));
        assert!(worth_retrying("returned error: 429"));
        assert!(worth_retrying("returned error: 503"));
        assert!(worth_retrying("curl: (7) Failed to connect"));
    }

    #[test]
    fn a_github_403_names_the_url_the_rate_limit_and_the_wait() {
        let url = "https://api.github.com/repos/o/r/releases";
        let said = explain(url, 56, FORBIDDEN);
        assert!(said.contains(url), "{said}");
        assert!(said.contains("limit"), "{said}");
        assert!(said.contains("try again in about"), "{said}");
        assert!(!said.contains("exit code"), "{said}");
    }

    #[test]
    fn other_answers_and_network_failures_each_say_what_to_do() {
        let other = explain("https://example.test/a", 22, "returned error: 403");
        assert!(
            other.contains("example.test") && other.contains("try again in about"),
            "{other}"
        );
        assert!(
            explain("https://example.test/a", 22, "returned error: 404")
                .contains("update the Toolbox")
        );
        assert!(explain("https://example.test/a", 22, "returned error: 500").contains("HTTP 500"));
        assert!(explain("https://example.test/a", 6, "Could not resolve host").contains("offline"));
        assert!(explain("https://example.test/a", 28, "").contains("too long"));
        assert!(explain("https://example.test/a", 60, "").contains("secure connection"));
        assert!(explain("https://example.test/a", 99, "").contains("transfer failed"));
    }
}
