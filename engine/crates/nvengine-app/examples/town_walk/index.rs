// SPDX-License-Identifier: GPL-3.0-only

//! The page beside the pictures of a game: one picture at a time with its numbers, and the arrow keys go from one to the next.
//! It is one file that asks nothing of the net.

use std::fmt::Write as _;

/// The page for these pictures, each with the name of its file and its lines.
pub fn page(title: &str, all: &[(String, String)]) -> String {
    let mut figures = String::new();
    for (file, lines) in all {
        let (file, lines) = (escaped(file), escaped(lines));
        let _ = writeln!(
            figures,
            "<figure hidden><img src=\"{file}\" alt=\"{file}\"><figcaption>{lines}</figcaption></figure>"
        );
    }
    let title = escaped(title);
    format!("{HEAD}<title>{title}</title>\n{STYLE}<h1>{title}</h1>\n{figures}{SCRIPT}")
}

/// A text as it stands in a page.
fn escaped(text: &str) -> String {
    let text = text.replace('&', "&amp;").replace('<', "&lt;");
    text.replace('>', "&gt;").replace('"', "&quot;")
}

const HEAD: &str = "<!doctype html>\n<html lang=\"en\">\n<meta charset=\"utf-8\">\n";
const STYLE: &str = "<style>
body { margin: 0; background: #14150f; color: #ddd8c8; font: 15px/1.5 system-ui, sans-serif; }
h1 { font-size: 16px; margin: 0; padding: 10px 16px; }
img { display: block; width: 100%; height: auto; }
figure { margin: 0; }
figcaption { padding: 12px 16px; white-space: pre-wrap; font-family: ui-monospace, monospace; font-size: 13px; }
</style>
";
const SCRIPT: &str = "<script>
const all = [...document.querySelectorAll('figure')];
let at = Math.min(Math.max(Number(location.hash.slice(1)) - 1 || 0, 0), Math.max(all.length - 1, 0));
function show(next) {
  if (!all.length) return;
  all[at].hidden = true;
  at = (next + all.length) % all.length;
  all[at].hidden = false;
  history.replaceState(null, '', '#' + (at + 1));
}
addEventListener('keydown', (event) => {
  if (event.key === 'ArrowRight' || event.key === ' ') show(at + 1);
  else if (event.key === 'ArrowLeft') show(at - 1);
  else return;
  event.preventDefault();
});
addEventListener('click', () => show(at + 1));
show(at);
</script>
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_has_every_picture_with_its_lines_and_nothing_of_them_is_code() {
        let pictures = [("01.png", "hour: 10:00"), ("02 \"a\".png", "<b> & more")];
        let pictures = pictures.map(|(file, lines)| (file.to_owned(), lines.to_owned()));
        let page = page("Made & up", &pictures);
        assert_eq!(page.matches("<figure hidden>").count(), 2);
        assert!(page.contains("<title>Made &amp; up</title>"));
        assert!(page.contains("src=\"02 &quot;a&quot;.png\""));
        assert!(page.contains("<figcaption>&lt;b&gt; &amp; more</figcaption>"));
        assert!(!page.contains("http"));
    }
}
