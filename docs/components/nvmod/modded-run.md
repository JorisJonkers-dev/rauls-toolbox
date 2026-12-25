<!-- Ported-From: nvmod-rs@141f52e5ab966e10cbb69be7448505de7f4777b0 docs/modded-run.md -->
# Run a modded game natively on Linux

`raul-legacy run` starts nv-rs against the merged Data folder of a profile. No game file is copied and the Steam folder is
only read.

> The page came with the code from the repository `nvmod-rs`. nv-rs is the old engine, a program of its own that is not in
> this repository. You name the program to start.
> The program `nvmod` is gone: `raul` does its work, and the small program `raul-legacy` starts nv-rs. The feature page is
> [run the game or a tool](../../features/launch-and-run.md).

## Steps

1. `raul instance init --instance <name> --folder <dir> --game <game folder>` and set the engine: `raul engine use nv-rs`.
2. Install or import your mods and make a profile (`raul instance import-mo2`, `raul mods install`, `raul profile create`).
3. Order the plugins: `raul sort`. nv-rs orders by file time and this
   sets the times.
4. Name the program to start with `--viewer <path>`, or in `NV_VIEWER`, in steps 5 and 6. There `--instance` takes the folder
   of the Instance, not its name.
5. See the plan: `raul-legacy run nv-rs --instance <dir> --viewer <path> --dry-run`. It names the viewer, the run folder, the user data, the
   environment and the log, and writes nothing.
6. Start: `raul-legacy run nv-rs --instance <dir> --viewer <path> --wait` (without `--wait` the Instance stays locked until the game ends).

On an Instance whose engine is `nv-rs`, `raul-legacy run game` means the same.

## What the run builds

`<instance>/run/<profile>/` holds `Data` (a link to the Staging tree), `FalloutNV.exe` and `Fallout_default.ini` (links
to the base copy), `linux_profile.txt` and `userdata/`. The profile's INIs, `plugins.txt` and `loadorder.txt` are
placed under `userdata/`; what the game changes there is collected back by `raul profile finish` (run with `--wait`,
it is done for you). A profile without a `fallout.ini` gets one from `Fallout_default.ini` on the first start.

## Options and environment

- `--viewer <path>` or `NV_VIEWER`: the program to start. Nothing is searched for: without it the run is refused
  (raul always names its own program).
- `NV_D3D9`, `RUST_LOG` and `RUST_BACKTRACE` default to `wgpu`, `info` and `1`; set them to override.
- Output goes to `~/.local/state/nv-rs/logs/run-<UTC time>.log` (`$XDG_STATE_HOME` is honoured). The first lines say
  which build, profile and folder were used. Follow it with `tail -f`.
- The wayland, xkbcommon and vulkan libraries are loaded at run time; where the system has none (Nix), put them on
  `LD_LIBRARY_PATH` yourself.

Plugins that are external NVSE DLLs are not loaded by nv-rs; `raul doctor` reports which ones are built in.
