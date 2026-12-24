# nvbase-paths

Relative paths that cannot leave their root.

`RelPath` accepts a path from untrusted input (a mod archive, a plan, a list) only when it stays inside the folder it is joined to: no `..`, no absolute path, no drive in any part.

The strict reading (`parse_strict`, `is_clean`) also refuses every name that cannot be written as it is on Linux, macOS and Windows: control characters, `:`, `<>"|?*`, device names such as `CON`, and a dot or a space at the end of a part, which Windows leaves out. A mod archive is read this way.

No game knowledge. No dependencies.

`tilde(text, home)` writes the home folder as `~` where it is a whole path (it ends at a separator or the end of a word, and does not start inside a longer path). It does no environment access: the caller passes the home folder.
