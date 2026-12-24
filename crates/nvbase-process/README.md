# nvbase-process

Fixed command lines for running other programs, and the one check whether a program runs.

- `CommandLine` holds a program and its arguments as separate values, so nothing is ever passed through a shell.
- `find_named` and `find_pid` answer running, not running or unknown. A caller that guards a write never takes unknown for
  not running.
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
