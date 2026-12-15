# nvbase-paths

Relative paths that cannot leave their root.

`RelPath` accepts a path from untrusted input (a mod archive, a plan, a list) only when it stays inside the folder it is joined to: no `..`, no absolute path, no drive prefix.

No game knowledge. No dependencies.

`tilde(text, home)` writes the home folder as `~` where it is a whole path (it ends at a separator or the end of a word, and does not start inside a longer path). It does no environment access: the caller passes the home folder.
