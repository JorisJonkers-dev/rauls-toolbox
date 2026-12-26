# SPDX-License-Identifier: GPL-3.0-only
import os
import shutil
import tempfile
import unittest
from pathlib import Path

from made_up import DATA, LIGHTER, MODS, ODD, RIFLE, ROOT, STRONGER, WORLD
from rauls_toolbox import LoadOrder, PluginError, conflicts

ORDER = ["MadeUpWorld.esm", "LighterRifle.esp", "StrongerRifle.esp"]


class ALoadOrder(unittest.TestCase):
    def test_from_a_list_of_files(self):
        order = LoadOrder([WORLD, str(STRONGER), LIGHTER])
        self.assertEqual(order.plugins, ["MadeUpWorld.esm", "StrongerRifle.esp", "LighterRifle.esp"])
        self.assertEqual(order.winner(RIFLE).plugin, "LighterRifle.esp")
        self.assertEqual((order.missing_masters, order.problems), ([], []))
        self.assertEqual(LoadOrder([]).plugins, [])

    def test_from_a_folder_with_the_order_of_the_game(self):
        # The master is the youngest file, and the names would give the other order for the two plugins of one age.
        self.assertEqual(LoadOrder.from_folder(DATA).plugins, ORDER)
        with tempfile.TemporaryDirectory() as folder:
            for path in [WORLD, LIGHTER, STRONGER]:
                shutil.copy(path, folder)
            os.utime(Path(folder) / "StrongerRifle.esp", (1_000, 1_000))
            order = LoadOrder.from_folder(folder)
        self.assertEqual(order.plugins, ["MadeUpWorld.esm", "StrongerRifle.esp", "LighterRifle.esp"])

    def test_from_a_folder_with_a_list(self):
        self.assertEqual(LoadOrder.from_folder(DATA, ROOT / "loadorder.txt").plugins, ORDER)
        self.assertEqual(LoadOrder.from_folder(DATA, str(ROOT / "loadorder.txt")).plugins, ORDER)
        names = ["madeupworld.esm", "StrongerRifle.esp"]
        self.assertEqual(LoadOrder.from_folder(DATA, names).plugins, ["MadeUpWorld.esm", "StrongerRifle.esp"])
        with self.assertRaises(FileNotFoundError) as caught:
            LoadOrder.from_folder(DATA, ["Gone.esp"])
        self.assertEqual(Path(caught.exception.filename), DATA / "Gone.esp")
        # The folder has a plugin with this name, but not there.
        with self.assertRaises(FileNotFoundError):
            LoadOrder.from_folder(DATA, ["old/LighterRifle.esp"])
        with self.assertRaises(FileNotFoundError):
            LoadOrder.from_folder(DATA / "nowhere")

    def test_the_last_plugin_that_has_a_record_wins(self):
        order = LoadOrder.from_folder(DATA)
        winner = order.winner(RIFLE)
        self.assertEqual((winner.plugin, winner["DATA"]["weight"]), ("StrongerRifle.esp", 7.5))
        self.assertEqual([record.plugin for record in order.versions(RIFLE)], ORDER)
        self.assertIsNone(order.winner("MadeUpWorld.esm:000999"))
        self.assertEqual(order.versions("Other.esp:000801"), [])

    def test_every_record_comes_once_as_it_wins(self):
        records = [(one.form_id, one.plugin, one.deleted) for one in LoadOrder.from_folder(DATA).records()]
        self.assertEqual(
            records,
            [
                ("MadeUpWorld.esm:000802", "MadeUpWorld.esm", False),
                ("MadeUpWorld.esm:000804", "MadeUpWorld.esm", False),
                (RIFLE, "StrongerRifle.esp", False),
                ("StrongerRifle.esp:000801", "StrongerRifle.esp", False),
                ("MadeUpWorld.esm:000803", "StrongerRifle.esp", True),
            ],
        )
        self.assertEqual(len(list(LoadOrder.from_folder(DATA).records("WEAP"))), 3)

    def test_a_missing_master_still_has_its_name(self):
        order = LoadOrder([LIGHTER, STRONGER])
        self.assertEqual(order.missing_masters, ["MadeUpWorld.esm"])
        self.assertEqual(order.plugins, ORDER[1:])
        self.assertEqual(order.winner(RIFLE).plugin, "StrongerRifle.esp")
        self.assertEqual([one.form_id for one in order.conflicts()], [RIFLE])

    def test_a_master_that_loads_too_late_is_told(self):
        [problem] = LoadOrder([LIGHTER, WORLD]).problems
        self.assertIn("MadeUpWorld.esm does not load before", problem)

    def test_a_damaged_plugin_is_named(self):
        with self.assertRaises(PluginError) as caught:
            LoadOrder([WORLD, ODD / "CutOff.esp", LIGHTER])
        self.assertEqual(caught.exception.path, ODD / "CutOff.esp")

    def test_a_plugin_that_is_named_twice_is_refused(self):
        with self.assertRaisesRegex(ValueError, "MadeUpWorld.esm is in the load order twice"):
            LoadOrder([WORLD, WORLD])


class Conflicts(unittest.TestCase):
    def test_a_record_that_two_plugins_change(self):
        order = LoadOrder.from_folder(DATA)
        [conflict] = order.conflicts()
        self.assertEqual((conflict.form_id, conflict.type), (RIFLE, "WEAP"))
        self.assertEqual(conflict.plugins, ["LighterRifle.esp", "StrongerRifle.esp"])
        self.assertEqual(conflict.winner, "StrongerRifle.esp")
        self.assertEqual([record["DATA"]["base_damage"] for record in conflict.records()], [24, 30])
        self.assertEqual(repr(conflict), f'<Conflict WEAP "{RIFLE}", "StrongerRifle.esp" wins>')

    def test_the_conflicts_of_the_plugins_that_are_named(self):
        order = LoadOrder([WORLD, LIGHTER, STRONGER, ODD / "ChangesAway1.esp", ODD / "ChangesAway2.esp"])
        self.assertEqual(len(order.conflicts()), 2)
        self.assertEqual([one.form_id for one in order.conflicts("strongerrifle.esp")], [RIFLE])
        self.assertEqual([one.form_id for one in order.conflicts("LighterRifle.esp", "StrongerRifle.esp")], [RIFLE])
        self.assertEqual(order.conflicts("LighterRifle.esp", "ChangesAway1.esp"), [])
        # To change a record of its master is what a plugin is for.
        self.assertEqual(order.conflicts("MadeUpWorld.esm", "LighterRifle.esp"), [])
        with self.assertRaisesRegex(ValueError, "Gone.esp is not in the load order"):
            order.conflicts("Gone.esp")
        with self.assertRaisesRegex(ValueError, "Away.esm is not in the load order"):
            order.conflicts("Away.esm")

    def test_two_mods(self):
        found = conflicts(MODS / "Lighter Rifle", MODS / "Stronger Rifle")
        [file] = found.files
        self.assertEqual(
            (file.path, file.winner, file.loser),
            ("Textures/Made-Up/Rifle.dds", "Stronger Rifle", "Lighter Rifle"),
        )
        [record] = found.records
        self.assertEqual((record.form_id, record.winner), (RIFLE, "StrongerRifle.esp"))
        self.assertEqual(repr(found), "<ModConflicts: 1 files, 1 records>")

    def test_the_load_order_says_which_record_of_two_mods_wins(self):
        order = LoadOrder([WORLD, STRONGER, LIGHTER])
        found = conflicts(MODS / "Lighter Rifle", MODS / "Stronger Rifle", load_order=order)
        self.assertEqual([one.winner for one in found.records], ["LighterRifle.esp"])
        self.assertEqual([one.winner for one in found.files], ["Stronger Rifle"])
        self.assertEqual(found.missing_plugins, [])
        # A plugin that the load order lacks is compared with nothing, and that is told.
        found = conflicts(MODS / "Lighter Rifle", MODS / "Stronger Rifle", load_order=LoadOrder([WORLD, LIGHTER]))
        self.assertEqual((len(found.files), found.records), (1, []))
        self.assertEqual(found.missing_plugins, ["StrongerRifle.esp"])

    def test_of_two_plugins_with_one_name_only_the_second_counts(self):
        with tempfile.TemporaryDirectory() as folder:
            first, second = Path(folder) / "one" / "Mod", Path(folder) / "two" / "Mod"
            for mod, name in [(first, "Same.esp"), (second, "same.ESP")]:
                mod.mkdir(parents=True)
                shutil.copy(LIGHTER, mod / name)
            found = conflicts(first, second)
        self.assertEqual(([file.path for file in found.files], found.records), (["same.ESP"], []))

    def test_a_mod_that_is_not_there(self):
        with self.assertRaises(FileNotFoundError):
            conflicts(MODS / "Gone", MODS / "Stronger Rifle")
