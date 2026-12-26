# SPDX-License-Identifier: GPL-3.0-only
import os
import shutil
import tempfile
import threading
import unittest
from pathlib import Path

from made_up import LIGHTER, ODD, RIFLE, STRONGER, WORLD
from rauls_toolbox import Plugin, PluginError


class ReadingAPlugin(unittest.TestCase):
    def test_the_header_is_plain_values(self):
        plugin = Plugin(STRONGER)
        self.assertEqual(plugin.path, STRONGER)
        self.assertEqual(plugin.name, "StrongerRifle.esp")
        self.assertEqual(plugin.masters, ["MadeUpWorld.esm"])
        self.assertEqual((plugin.author, plugin.description), ("tester", None))
        self.assertFalse(plugin.is_master)
        self.assertTrue(Plugin(str(WORLD)).is_master)
        self.assertEqual(plugin.problems, [])
        self.assertEqual(repr(plugin), "<Plugin \"StrongerRifle.esp\", 3 records>")

    def test_the_records_come_in_the_order_of_the_file(self):
        plugin = Plugin(WORLD)
        self.assertEqual(len(plugin), 4)
        found = [(record.type, record.form_id, record.editor_id) for record in plugin]
        self.assertEqual(
            found,
            [
                ("WEAP", RIFLE, "MadeUpRifle"),
                ("WEAP", "MadeUpWorld.esm:000802", "MadeUpPistol"),
                ("GLOB", "MadeUpWorld.esm:000803", "MadeUpNumber"),
                ("FLST", "MadeUpWorld.esm:000804", "MadeUpWeapons"),
            ],
        )

    def test_one_type_of_record_is_asked_for_by_its_letters(self):
        plugin = Plugin(WORLD)
        self.assertEqual([record.name for record in plugin.records("WEAP")], ["Made-Up Rifle", "Made-Up Pistol"])
        self.assertEqual([record.editor_id for record in plugin.records("glob")], ["MadeUpNumber"])
        self.assertEqual(list(plugin.records("ARMO")), [])
        with self.assertRaisesRegex(ValueError, "four letters"):
            plugin.records("WEAPON")

    def test_a_record_of_a_master_has_the_name_of_the_master(self):
        found = [(record.form_id, record.plugin, record.deleted) for record in Plugin(STRONGER)]
        self.assertEqual(
            found,
            [
                (RIFLE, "StrongerRifle.esp", False),
                ("StrongerRifle.esp:000801", "StrongerRifle.esp", False),
                ("MadeUpWorld.esm:000803", "StrongerRifle.esp", True),
            ],
        )

    def test_a_record_is_found_by_its_form_id(self):
        plugin = Plugin(STRONGER)
        self.assertEqual(plugin.record("madeupworld.ESM:801")["DATA"]["base_damage"], 30)
        self.assertEqual(repr(plugin.record(RIFLE)), f'<Record WEAP "{RIFLE}" of "StrongerRifle.esp">')
        self.assertIsNone(plugin.record("MadeUpWorld.esm:000802"))
        self.assertIsNone(plugin.record("Other.esp:000801"))
        for text in ["", "801", "MadeUpWorld.esm", "MadeUpWorld.esm:rifle", "MadeUpWorld.esm:01000801"]:
            with self.subTest(text), self.assertRaisesRegex(ValueError, "is no form ID"):
                plugin.record(text)

    def test_a_game_that_is_not_known_is_refused(self):
        self.assertEqual(len(Plugin(WORLD, game="Fallout3")), 4)
        with self.assertRaisesRegex(ValueError, "FalloutNV"):
            Plugin(WORLD, game="Fallout5")


class Values(unittest.TestCase):
    def setUp(self):
        self.record = Plugin(ODD / "Fields.esp").record("Fields.esp:000801")

    def test_parts_of_a_field_are_a_dict(self):
        rifle = Plugin(WORLD).record(RIFLE)
        self.assertEqual(
            rifle["DATA"], {"value": 250, "health": 400, "weight": 7.5, "base_damage": 24, "clip_size": 5}
        )

    def test_a_number_is_the_short_one_and_a_kind_is_its_name(self):
        number = next(Plugin(WORLD).records("GLOB"))
        self.assertEqual((number["FLTV"], number["FNAM"]), (0.1, "Float"))

    def test_flags_are_the_names_of_those_that_are_set(self):
        self.assertEqual(
            self.record["CRDT"],
            {
                "critical_damage": 12,
                "unused": [0, 0],
                "crit_percent_mult": 1.5,
                "flags": ["On Death"],
                "unused2": [0, 0, 0],
                "effect": None,
            },
        )
        [message] = Plugin(ODD / "Fields.esp").records("MESG")
        # A flag without a name is its number.
        self.assertEqual(message["DNAM"], ["Message Box", "Auto Display", 0x10000])

    def test_flags_of_the_record_itself(self):
        pistol = Plugin(WORLD).record("MadeUpWorld.esm:000802")
        self.assertEqual((pistol.flags, pistol.flag_names), (1 << 10, ["Quest Item"]))

    def test_a_form_id_names_its_plugin_also_when_that_is_not_here(self):
        self.assertEqual(self.record["NAM0"], "Away.esm:000ABC")
        # The plugin has one master, and this id counts to a fifth.
        self.assertEqual(self.record["INAM"], "05000001")

    def test_a_field_can_come_more_than_once(self):
        [weapons] = Plugin(WORLD).records("FLST")
        self.assertEqual(weapons["LNAM"], RIFLE)
        self.assertEqual(weapons.all("LNAM"), [RIFLE, "MadeUpWorld.esm:000802"])
        self.assertEqual(weapons.all("DATA"), [])

    def test_a_field_that_is_not_there(self):
        self.assertIn("NAM0", self.record)
        self.assertNotIn("DATA", self.record)
        self.assertIsNone(self.record.get("DATA"))
        self.assertEqual(self.record.get("DATA", 7), 7)
        with self.assertRaisesRegex(KeyError, "DATA"):
            self.record["DATA"]

    def test_a_field_that_is_not_understood_is_its_bytes_and_says_so(self):
        fields = {field.type: field for field in self.record.fields}
        self.assertEqual(list(fields), ["EDID", "CRDT", "NAM0", "INAM", "EAMT", "VNAM", "QQQQ"])
        self.assertEqual((fields["EDID"].name, fields["EDID"].problem), ("Editor ID", None))
        self.assertEqual(fields["EDID"].data, b"MadeUpFields\0")
        self.assertEqual(repr(fields["EDID"]), "<Field EDID 'MadeUpFields'>")
        self.assertEqual((fields["EAMT"].value, fields["EAMT"].data), (1, b"\1\0\x09"))
        self.assertIn("1 of 3 bytes", fields["EAMT"].problem)
        self.assertEqual(fields["VNAM"].value, b"\1")
        self.assertTrue(fields["VNAM"].problem)
        self.assertEqual((fields["QQQQ"].name, fields["QQQQ"].value), (None, b"??"))
        self.assertIn("not known", fields["QQQQ"].problem)

    def test_a_packed_record_reads_like_any_other(self):
        [packed] = Plugin(ODD / "Packed.esp")
        self.assertEqual([field.data for field in packed.fields], [field.data for field in self.record.fields])


class Damage(unittest.TestCase):
    def test_a_damaged_file_is_an_exception_with_its_path_and_what_is_wrong(self):
        for name, reason in [
            ("CutOff.esp", "0x"),
            ("CutHeader.esp", "ends inside its header"),
            ("Empty.esp", "header"),
            ("NoPlugin.esp", "does not start with a plugin header"),
            ("NoRecord.esp", "no record starts at 0x"),
        ]:
            path = ODD / name
            with self.subTest(name), self.assertRaises(PluginError) as caught:
                Plugin(path)
            self.assertEqual(caught.exception.path, path)
            self.assertIn(reason, caught.exception.reason)
            self.assertEqual(str(caught.exception), f"{path}: {caught.exception.reason}")

    def test_every_place_to_cut_a_file_is_an_exception_or_a_shorter_plugin(self):
        whole = LIGHTER.read_bytes()
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "Cut.esp"
            read = []
            for end in range(len(whole)):
                path.write_bytes(whole[:end])
                try:
                    Plugin(path)
                except PluginError as error:
                    self.assertEqual(error.path, path)
                else:
                    read.append(end)
        # Only the end of the header is an end that a whole file can have.
        header = 24 + int.from_bytes(whole[4:8], "little")
        self.assertEqual(read, [header])

    def test_a_record_that_does_not_unpack_is_found_when_it_is_read(self):
        [record] = Plugin(ODD / "Unpackable.esp")
        self.assertEqual(record.type, "WEAP")
        for _ in range(2):
            with self.assertRaises(PluginError) as caught:
                record.editor_id
            self.assertEqual(caught.exception.path, ODD / "Unpackable.esp")
            self.assertIn("WEAP Unpackable.esp:000803", caught.exception.reason)

    def test_a_missing_file_and_a_folder_are_the_errors_of_python(self):
        with self.assertRaises(FileNotFoundError) as caught:
            Plugin(ODD / "Gone.esp")
        self.assertEqual(Path(caught.exception.filename), ODD / "Gone.esp")
        with tempfile.TemporaryDirectory() as folder:
            no_file = Path(folder) / "Folder.esp"
            no_file.mkdir()
            with self.assertRaises(OSError) as caught:
                Plugin(no_file)
        self.assertEqual(Path(caught.exception.filename), no_file)

    def test_what_is_odd_and_no_damage_is_told(self):
        [problem] = Plugin(ODD / "Twice.esp").problems
        self.assertIn("in the plugin twice", problem)
        self.assertEqual([record.form_id for record in Plugin(ODD / "NoNumber.esp")], ["NoNumber.esp:000000"])

    def test_a_file_that_changes_after_it_was_opened_is_an_exception(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(shutil.copy(STRONGER, folder))
            plugin = Plugin(path)
            walk = iter(plugin)
            kept = next(walk)
            path.write_bytes(WORLD.read_bytes())
            # The walk that is on its way does not go on in the new file, and no other begins in it.
            for left in [walk, plugin]:
                with self.assertRaisesRegex(PluginError, "was changed after it was opened"):
                    list(left)
            self.assertEqual(kept["DATA"]["base_damage"], 30)

    def test_a_change_of_one_byte_is_seen_by_the_time_of_the_file(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(shutil.copy(STRONGER, folder))
            plugin = Plugin(path)
            path.write_bytes(path.read_bytes().replace(b"MadeUpRifle", b"MadeUpPlank"))
            os.utime(path, (1_000, 1_000))
            with self.assertRaisesRegex(PluginError, "was changed after it was opened"):
                plugin.record(RIFLE)
            self.assertEqual(Plugin(path).record(RIFLE).editor_id, "MadeUpPlank")

    def test_threads_share_a_plugin(self):
        plugin, found = Plugin(WORLD), []
        threads = [threading.Thread(target=lambda: found.append([one.editor_id for one in plugin])) for _ in range(8)]
        for thread in threads:
            thread.start()
        for thread in threads:
            thread.join()
        self.assertEqual(found, [found[0]] * 8)
        self.assertEqual(len(found[0]), 4)
