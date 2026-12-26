# SPDX-License-Identifier: GPL-3.0-only
"""Read plugins, a load order and conflicts of Fallout: New Vegas and Fallout 3."""

from collections.abc import Iterator, Sequence
from os import PathLike
from pathlib import Path
from typing import Any, Literal, TypeAlias, final

__all__ = [
    "Conflict",
    "Field",
    "FileConflict",
    "LoadOrder",
    "ModConflicts",
    "Plugin",
    "PluginError",
    "Record",
    "conflicts",
]

_Path: TypeAlias = str | PathLike[str]
_Game: TypeAlias = Literal["FalloutNV", "Fallout3"]

# The value of a field: a number, a text, bytes, None for an empty form ID, a dict of parts or a list. Which one it is
# depends on the type of the record and of the field.
_Value: TypeAlias = Any

class PluginError(Exception):
    """A plugin file is damaged, or is no plugin.

    `path` is the file and `reason` says what is wrong with it."""

    path: Path
    reason: str

@final
class Plugin:
    """A plugin file (.esm or .esp) and its records.

    `for record in plugin` walks all records in the order of the file, and `len(plugin)` counts them. A damaged file is
    a `PluginError`, a missing one a `FileNotFoundError`."""

    def __new__(cls, path: _Path, *, game: _Game = "FalloutNV") -> Plugin: ...
    @property
    def path(self) -> Path:
        """Where the file is."""
    @property
    def name(self) -> str:
        """The file name, such as "MyMod.esp"."""
    @property
    def masters(self) -> list[str]:
        """The names of its masters, in order."""
    @property
    def is_master(self) -> bool:
        """Whether it is marked as a master, whatever the ending of its name is."""
    @property
    def author(self) -> str | None:
        """The author, or None."""
    @property
    def description(self) -> str | None:
        """The description, or None."""
    @property
    def problems(self) -> list[str]:
        """What is odd about the file without being damage, one sentence each."""
    def records(self, type: str | None = None) -> Iterator[Record]:
        """Walk its records in the order of the file; with a type such as "WEAP" only those."""
    def record(self, form_id: str) -> Record | None:
        """The record with this form ID, or None.

        A form ID is the plugin that a record comes from and its number there, such as "MyMod.esp:000801"."""
    def __iter__(self) -> Iterator[Record]: ...
    def __len__(self) -> int: ...

@final
class Record:
    """One record as one plugin has it.

    `record["DATA"]` is the value of its first field of that type."""

    @property
    def type(self) -> str:
        """The record type, such as "WEAP"."""
    @property
    def form_id(self) -> str:
        """The form ID: the plugin that the record comes from and its number there, such as "MyMod.esp:000801"."""
    @property
    def plugin(self) -> str:
        """The name of the plugin that has this version of the record."""
    @property
    def editor_id(self) -> str | None:
        """The editor ID, or None."""
    @property
    def name(self) -> str | None:
        """The name that a player sees, or None."""
    @property
    def deleted(self) -> bool:
        """Whether this version marks the record as deleted."""
    @property
    def flags(self) -> int:
        """The flags of the record as a number."""
    @property
    def flag_names(self) -> list[str]:
        """The names of the flags that are set, as far as they are known."""
    @property
    def fields(self) -> list[Field]:
        """All fields in the order of the file."""
    def get(self, type: str, default: Any = None) -> _Value:
        """The value of the first field of this type, or `default`."""
    def all(self, type: str) -> list[_Value]:
        """The values of all fields of this type, in the order of the file."""
    def __getitem__(self, type: str, /) -> _Value: ...
    def __contains__(self, type: str, /) -> bool: ...

@final
class Field:
    """One field of a record: what the format calls a subrecord."""

    @property
    def type(self) -> str:
        """The type, such as "DATA"."""
    @property
    def name(self) -> str | None:
        """What the field is about, such as "Editor ID", or None when it is not known."""
    @property
    def value(self) -> _Value:
        """The value as plain Python: a number, a text, a dict of parts, a list. The bytes when the layout is not known."""
    @property
    def data(self) -> bytes:
        """The bytes in the file."""
    @property
    def problem(self) -> str | None:
        """Why the value is bytes, or what is odd about it. None when the field was understood."""

@final
class LoadOrder:
    """Plugins in the order in which they load, the first to load first. The last one that has a record wins."""

    def __new__(cls, paths: Sequence[_Path], *, game: _Game = "FalloutNV") -> LoadOrder: ...
    @staticmethod
    def from_folder(folder: _Path, order: _Path | Sequence[str] | None = None, *, game: _Game = "FalloutNV") -> LoadOrder:
        """The plugins in a folder such as Data.

        `order` is a list of their names, or the path of a loadorder.txt or plugins.txt; then only those plugins count.
        Without it all plugins in the folder count, masters first and then by the time of the file, as in the game."""
    @property
    def plugins(self) -> list[str]:
        """The names of the plugins, the first to load first."""
    @property
    def missing_masters(self) -> list[str]:
        """The masters that a plugin names and that are not in the load order. The game does not start like that."""
    @property
    def problems(self) -> list[str]:
        """What is odd about the plugins without being damage, one sentence each."""
    def records(self, type: str | None = None) -> Iterator[Record]:
        """Walk the records as they win; with a type such as "WEAP" only those.

        A record that several plugins have comes once, as the last of them has it."""
    def winner(self, form_id: str) -> Record | None:
        """The version of a record that wins, or None when no plugin has the record.

        Look at `deleted`: the version that wins can delete the record."""
    def versions(self, form_id: str) -> list[Record]:
        """Every version of a record in load order. The last one wins."""
    def conflicts(self, *plugins: str) -> list[Conflict]:
        """The records that two or more plugins change. With names of plugins only those that each of them changes.

        The plugin that a record comes from does not count: to change a record of its master is what a plugin is for."""

@final
class Conflict:
    """A record that two or more plugins change."""

    @property
    def form_id(self) -> str:
        """The form ID of the record, such as "MyMod.esp:000801"."""
    @property
    def type(self) -> str:
        """The record type, such as "WEAP"."""
    @property
    def plugins(self) -> list[str]:
        """The names of the plugins that change it, in load order."""
    @property
    def winner(self) -> str:
        """The name of the plugin that wins."""
    def records(self) -> list[Record]:
        """The record as each of `plugins` has it, in the same order."""

@final
class FileConflict:
    """A file that two Mods both have."""

    @property
    def path(self) -> str:
        """The path of the file in the Mod, with "/" between the folders."""
    @property
    def winner(self) -> str:
        """The name of the Mod whose file is used."""
    @property
    def loser(self) -> str:
        """The name of the Mod whose file is not used."""

@final
class ModConflicts:
    """What two Mods both change."""

    @property
    def files(self) -> list[FileConflict]:
        """The files that both have, by path."""
    @property
    def records(self) -> list[Conflict]:
        """The records that the plugins of both change."""
    @property
    def missing_plugins(self) -> list[str]:
        """The plugins of both that the given `load_order` does not have. Their records are not compared."""

def conflicts(
    first: _Path, second: _Path, *, load_order: LoadOrder | None = None, game: _Game = "FalloutNV"
) -> ModConflicts:
    """The conflicts of two Mods, each a folder as Mod Organizer 2 has them.

    The files of `second` win, as those of a Mod that is further down in the list. Without a `load_order` the plugins of
    `second` load after those of `first`, and masters before the others. With one it says which record wins, and the
    records are those of its own plugins; look at `missing_plugins` for those that it does not have."""
