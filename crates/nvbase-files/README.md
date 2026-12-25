# nvbase-files

Folders and files behind one trait.

- `FileSystem`: the outside world, as three questions (list a folder, stat a path, stat a link). `OsFs`
  answers them from the disk; `MemFs` answers them from memory, for tests of any crate.
- `Walk`: one recursive walk with an explicit link rule, error rule, depth and count caps, and an extension
  filter. Results are sorted by name, so they do not depend on the order the disk lists entries in.
  A walk that follows links passes over one that leads back to where it is, so it always ends.
- `Atomic`: writing a file whole or not at all: a unique temporary file next to it, flushed, renamed over it; options for a
  private file (mode 0600 from the start), a backup, flushing the folder, and skipping a write that changes nothing.
  The new file and the backup have the permissions of the file they come from. A read-only file is refused. A link is
  replaced by a file, and what it pointed to is not touched. `over_read_only` replaces a read-only file too.
  The new content is on the disk before the backup is touched, so a full disk costs neither the file nor its backup.
  A program that is killed between the write and the rename leaves its temporary file. The first write of a later program into
  the folder removes it, and a `Walk` never finds one.
- `SystemLock`: a lock between programs that the system drops with the program that holds it, also after a crash.
- `FileSystem::copy_new`: a copy of a file under a new name, flushed: for what an undo needs. Flush the folder too
  (`sync_dir`) before the original changes.
- `move_to`: moves a file or a folder, also to another drive: there it copies under a temporary name, flushes, compares the
  size and renames, and removes the original last. On a failure the original stays and the copy goes.
- `FileSystem` also carries the write calls, and `MemFs` can fail any of them on demand, can be a full disk, can have a second
  drive, and says what a power cut now would leave (`power_cut`: a file that was not flushed is empty). On Windows `OsFs` waits about a second
  for a file that another program holds, such as a virus scanner, before a read, a rename or a removal is an error.
- `find_ci`, `resolve_ci`, `find_path_ci`: case-insensitive lookup of a name, a relative path or a whole path.
  An exact-case match always wins; otherwise the first name in sorted order.

No game knowledge. It depends on `nvbase-process` only, to know whether the program that made a temporary file still runs.

The crate changes rarely: every change rebuilds the families above it. Keep its public surface small.
