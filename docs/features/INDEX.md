<!-- Generated from the pages by `cargo xtask features`. Do not edit. -->

# Feature pages

One line per page, sorted by title.

- [A first picture of the engine](engine-first-picture.md): open a window on made-up hills, a village with people and a room that the engine draws under the real sky, and fly through them (`cargo run -p nvengine-render-wgpu --example first_picture`).
- [Asset groups and picks](asset-groups-and-picks.md): choose parts of mods per Profile (partly built).
- [Backups of a profile](backups.md): snapshots of a Profile's lists and INIs, made by yourself or by Raul before a change, with restore and prune.
- [Bug report bundle](bug-report.md): write one zip with the versions, system, folders, Mod and plugin lists, Doctor report and recent logs for a bug report, and see where to report it (`raul report bundle`, `raul report bug`).
- [Checking a launch plan with the engine](engine-check.md): ask the engine whether it can start a game from a launch plan, and which plugins or records it would leave out, with `nvengine check`.
- [Checking generated LOD](lod-inspection.md): check a generated LOD folder against the game's formats and inspect single files with `raul lod verify`, `probe`, `landmarks`, `bands` and `heightmap`.
- [Contributor checks](contributor-checks.md): the `cargo xtask` commands that check a change to this repository before and in a pull request.
- [Damaged files](damaged-files.md): what the readers of game files, plugins, saves, textures, meshes and lists do with a file that is damaged, cut off or made to do harm.
- [Development lab](lab.md): commands (`cargo xtask lab`) and tools for contributors that make synthetic plugins and check an engine, keeping results outside the repository.
- [Editing the Plugin list by hand](plugin-order.md): list the Plugins of a Profile, turn them on and off, move one, or hold one at a place in the Load order.
- [Engines, saved versions and stable points](engines-and-versions.md): save and restore versions of a Profile and mark a stable point (`raul profile versions`, `raul profile stable`); get, change and remove versions of the engine nv-rs (`raul engine update`, `rollback`, `remove`, `channel`).
- [Feature catalogues](feature-catalogues.md): list what each program must do, tag the tests that prove it, and count how far each product is.
- [Finding the game and the Toolbox settings](game-discovery.md): find the game copies on this machine, check the free space, and keep the folders Raul needs (`raul game find`, `raul game space`, `raul config`).
- [Game display and options settings](game-settings.md): show and change a Profile's display settings and game options in the INI files the game reads (`raul settings display`, `raul settings game`).
- [Generating LOD](lod-generation.md): build the distant view (terrain, water, objects, trees) for a Profile, or for plugins in a folder, with `raul lod`.
- [Import from Mod Organizer 2](mo2-import.md): build a new Instance from one Mod Organizer 2 profile, and bring over its custom executables, without writing to the MO2 instance.
- [Installer packages](installer-packages.md): install an MPI package with `raul ttw install`, in a safe order, with a check before the first write and a marker for an unfinished install.
- [Installing a Mod from an archive](mod-install.md): install a Mod from a zip, 7z, rar or tar archive (or a folder) into a Profile, with FOMOD installers, and undo it.
- [Installing Tale of Two Wastelands](ttw-install.md): install an MPI package such as Tale of Two Wastelands from the player's own game copies with `raul ttw`.
- [Instances and profiles](profiles.md): make an Instance from a game copy, then make, list, copy, rename, delete and select its Profiles, and choose what it runs on.
- [Ledger of ported pieces](ledger.md): record every piece taken from another project, and check the record against the repository.
- [Load order sorting](load-order-sorting.md): sort the plugins of a Profile by the masterlist, with no limit on their number.
- [Mod lists and Nexus collections](mod-lists-and-collections.md): read, plan, export, get and install a Mod list or a Nexus collection with `raul modlist`.
- [Names in an archive](archive-names.md): one rule spells the path of every file of a BSA archive, in every reader of `nvdata-bsa`, and `get_bsa_file_sizes` reads through the same reader.
- [Overwrite and sweep](overwrite-folder.md): take what a program wrote into the Staging tree into the Overwrite folder, then keep it, give it to a Mod or delete it.
- [Pinned tools](pinned-tools.md): list, fetch, verify, trust and run the external tools and data files that `tools.lock.toml` pins, each checked by SHA-256, with `raul tools`; make the small add-on Mods of Raul with `raul addons`.
- [Placing a profile for a launch](profile-launch.md): place a Profile in a Wine prefix before a launch, collect afterwards, edit its switches.
- [Raul's window](desktop-window.md): a window (`raul-desktop`) with the pages of Raul over the same jobs as the commands, to be built from source today: its pages work on your own Instance, from the first setup over the mods and the load order to LOD and playing.
- [Reading textures](texture-reading.md): read the header and every mip level of a DDS texture, block-compressed or uncompressed (16, 24 and 32 bits), with `nvdata-dds`.
- [Run logs](run-logs.md): show, filter and count what the programs wrote while they ran, with `raul logs`.
- [Run the game or a tool](launch-and-run.md): start the game or a tool on a Profile with `raul play` and `raul run`, choose the engine of an Instance, and see how the program ended and which saves changed.
- [Saves: list, back up, restore, transfer, check, delete](saves.md): list the saves of a Profile, back them up with hashes, restore, copy them to another Profile, check their Plugins, and move old ones to the trash.
- [Setting up an Instance in one run](setup-pipeline.md): make an Instance that is ready to play with `raul setup`, and go on after a stop or start again.
- [Settings and keys of the engine](engine-settings.md): change what the new engine lets you choose, and which key does what; it keeps your choices in `engine-settings.toml`.
- [Staging a profile](staging.md): build the merged `Data` folder of a Profile with `raul profile stage`.
- [Synthetic worlds](synthetic-worlds.md): write a made-up game install, mod archives and an installer package to try the programs on by hand.
- [The clickable design demo](front-end-demo.md): the Vue front end of Raul, built as a clickable demo with mock data: every page and dialog of the design is shown, and the sidebar, the dialogs and the gallery work, but the actions only partly do what the real app does.
- [The conflicts view and the virtual Data tree](mod-conflicts-view.md): see which Mod wins each contested file of a Profile, and which Mod provides each path of the Data folder.
- [The Doctor](doctor.md): check a base copy, an Instance or a Mod Organizer 2 folder for what is wrong, read only, and say it as findings with a severity and an id (`raul doctor`).
- [The downloads library](downloads.md): list the archives in the downloads folder with their Mod Organizer 2 state, match them to Mods, install and tidy them.
- [The menus of the engine](engine-menus.md): see the first screen, the pause and the settings of the new engine in the look of New Vegas and of Fallout 3, go through them with a keyboard, a mouse or a controller, and see how the menu of a mod looks (`cargo run -p nvengine-ui-bevy --example menus`).
- [The Mod list and its priority](mod-list-and-priority.md): list the Mods of a Profile, turn them on and off, move them, group them with separators, and manage their folders.
- [The Nexus Mods key](nexus-key.md): save, check and remove the API key with which Raul asks Nexus Mods, with `raul account nexus-key` or on the Settings page of the window.
- [The nvdata inspector](nvdata-inspector.md): look inside programs, DLLs and scripts with `raul inspect`; dump and verify plugin, archive and mesh files for mod authors (planned).
- [The Raul program and its commands](raul-commands.md): the commands of `raul`, the player's one program, and how they behave alike; and the small program that still drives the engine nv-rs.
- [The Raul tool server](raul-mcp.md): `raul mcp` serves the jobs of the registry to an assistant over the Model Context Protocol, read and plan only, never a file path.
- [The real sky](engine-sky.md): the engine shows the sun, the moon, the planets and the stars where they really stand at a date and a place, such as Las Vegas in October 2281.
- [The real-file lane](game-data-lane.md): see how far the engine gets with every file of your own games, and run every reader on them; you get counts and no content.
- [The site of the project](site.md): see how far Raul and the Engine are, what comes next, how to use it all, a live demo and what there is to download, on a site that is built from this repository.
- [Undo and the trash](undo-and-trash.md): undo the last change to an Instance with `raul instance undo`, and see or empty the trash that makes undo possible.
- [Updating Raul](self-update.md): look for a newer Raul release, download and verify it, install it with a check and a way back (`raul update`).
- [Upstream scan](upstream-scan.md): fetch a source project into a cache outside the repository, and sort its files into clear, review or excluded.
- [Verify an install](verify-install.md): confirm that an Instance is sound with `raul verify`, and look at one program file, the plugin catalogue and extender use with `raul inspect`.
- [Writing a code mod](code-mods.md): write a program in Rust that the engine runs in a sandbox: it calls functions of the game, keeps values in the save and hears what happened.
