# nvbase-process

Fixed command lines for running other programs, and the one check whether a program runs.

- `CommandLine` holds a program and its arguments as separate values, so nothing is ever passed through a shell.
- `CommandLine::run` runs the program to its end, for no longer and with no more output than the `Limits` of its caller,
  and stops it otherwise. On Linux and macOS it also stops what the program started; on Windows only the program. A
  program that is left behind with the output open does not hold the caller.
- On Windows a console tool opens no console window. It shares the console of the program that starts it; when that is a
  window program, which has none, the tool gets a console without a window. What it writes still arrives, and a game or an
  editor still opens its own windows. `CommandLine::with_console_window` is for a tool that the player is to see or to type
  into.
- `find_named` and `find_pid` answer running, not running or unknown. A caller that guards a write never takes unknown for
  not running.
- `ProcessSource::started` says when a process started, and gives a mark that no later process with the same number has.
  On Windows there is no answer for a program of the system or of another user.
- `ProcessSource` is where the answer comes from: `HostProcesses` on this machine, `ProcFolder` for a folder laid out like
  `/proc`, `FakeProcesses` for tests.

What the check knows about each system:

| System | A program is found by | One that has ended but was not waited for |
| --- | --- | --- |
| Linux | the name the kernel keeps, 15 bytes of it, and the file name in its command line, also of a Windows program that Wine runs | does not run |
| Windows | the file name, whole | is not listed |
| macOS | the file name, whole | does not run by name; still runs by process id |

On Linux the number of a thread is not a running program, although the system answers for it.

No game knowledge. On Linux and macOS it depends on `nix`, on macOS and Windows on `sysinfo`.
