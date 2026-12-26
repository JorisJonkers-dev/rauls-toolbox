# SPDX-License-Identifier: GPL-3.0-only
"""`rauls_toolbox.pyi` is written by hand. Here it is compared with the module: the names, the parameters, the help, and
what comes back."""

import ast
import inspect
import types
import typing
import unittest
from collections.abc import Iterator
from pathlib import Path

import rauls_toolbox
from made_up import DATA, MODS, RIFLE, STRONGER

STUB = Path(__file__).resolve().parent.parent / "rauls_toolbox.pyi"
# What every class has, or what the class itself says: `Plugin(...)` is compared as a call.
OF_NO_INTEREST = {"__doc__", "__module__", "__new__", "__repr__"}


def of(nodes, kind):
    return {node.name: node for node in nodes if isinstance(node, kind)}


TREE = ast.parse(STUB.read_text(encoding="utf-8"))
CLASSES = of(TREE.body, ast.ClassDef)
FUNCTIONS = of(TREE.body, ast.FunctionDef)
METHODS = {name: of(node.body, ast.FunctionDef) for name, node in CLASSES.items() if name != "PluginError"}


def marks(function):
    return {mark.id for mark in function.decorator_list}


def parameters_in_stub(function, bound):
    """Name, kind and default of each parameter, as `inspect` has them."""
    given = function.args
    plain = given.posonlyargs + given.args
    defaults = [None] * (len(plain) - len(given.defaults)) + given.defaults
    found = [(one, "plain", default) for one, default in zip(plain, defaults)][1 if bound else 0 :]
    found += [(given.vararg, "many", None)] if given.vararg else []
    found += [(one, "named", default) for one, default in zip(given.kwonlyargs, given.kw_defaults)]
    return [(one.arg, kind, "" if default is None else repr(ast.literal_eval(default))) for one, kind, default in found]


def parameters_in_module(function, bound):
    kinds = {
        inspect.Parameter.POSITIONAL_OR_KEYWORD: "plain",
        inspect.Parameter.VAR_POSITIONAL: "many",
        inspect.Parameter.KEYWORD_ONLY: "named",
    }
    found = list(inspect.signature(function).parameters.values())[1 if bound else 0 :]
    empty = inspect.Parameter.empty
    return [(one.name, kinds[one.kind], "" if one.default is empty else repr(one.default)) for one in found]


def fits(value, wanted):
    """Whether a value is of an annotated type, looking into lists."""
    parts = typing.get_args(wanted)
    if wanted is typing.Any:
        return True
    if isinstance(wanted, types.UnionType):
        return any(fits(value, part) for part in parts)
    if typing.get_origin(wanted) is list:
        return isinstance(value, list) and all(fits(one, parts[0]) for one in value)
    return isinstance(value, typing.get_origin(wanted) or wanted)


class TheTypesForAnEditor(unittest.TestCase):
    def test_the_module_has_the_names_of_the_stub(self):
        [listed] = [ast.literal_eval(one.value) for one in TREE.body if isinstance(one, ast.Assign)]
        self.assertEqual(sorted(rauls_toolbox.__all__), listed)
        self.assertEqual(listed, sorted([*CLASSES, *FUNCTIONS]))
        for name, methods in METHODS.items():
            here = set(vars(getattr(rauls_toolbox, name))) - OF_NO_INTEREST
            self.assertEqual(here, set(methods) - OF_NO_INTEREST, name)

    def test_the_parameters_are_the_same(self):
        for name, function in FUNCTIONS.items():
            here = parameters_in_module(getattr(rauls_toolbox, name), bound=False)
            self.assertEqual(here, parameters_in_stub(function, bound=False), name)
        for name, methods in METHODS.items():
            there = getattr(rauls_toolbox, name)
            if "__new__" in methods:
                self.assertEqual(parameters_in_module(there, False), parameters_in_stub(methods["__new__"], True), name)
            for method, function in methods.items():
                is_property = isinstance(vars(there).get(method), types.GetSetDescriptorType)
                with self.subTest(f"{name}.{method}"):
                    self.assertEqual(is_property, "property" in marks(function))
                    if not is_property and not method.startswith("__"):
                        bound = "staticmethod" not in marks(function)
                        here = parameters_in_module(getattr(there, method), bound)
                        self.assertEqual(here, parameters_in_stub(function, bound))

    def test_the_help_is_the_same(self):
        self.assertEqual(rauls_toolbox.__doc__, ast.get_docstring(TREE))
        pairs = [(getattr(rauls_toolbox, name), node) for name, node in {**CLASSES, **FUNCTIONS}.items()]
        for name, methods in METHODS.items():
            there = getattr(rauls_toolbox, name)
            pairs += [(getattr(there, method), node) for method, node in methods.items() if not method.startswith("__")]
        for there, node in pairs:
            with self.subTest(node.name):
                self.assertTrue(there.__doc__)
                self.assertEqual(inspect.cleandoc(there.__doc__), ast.get_docstring(node))

    def test_what_comes_back_is_what_the_stub_says(self):
        order = rauls_toolbox.LoadOrder.from_folder(DATA)
        both = rauls_toolbox.conflicts(MODS / "Lighter Rifle", MODS / "Stronger Rifle")
        record = order.winner(RIFLE)
        samples = {
            "Plugin": rauls_toolbox.Plugin(STRONGER),
            "Record": record,
            "Field": record.fields[0],
            "LoadOrder": order,
            "Conflict": both.records[0],
            "FileConflict": both.files[0],
            "ModConflicts": both,
        }
        self.assertEqual(set(samples), set(METHODS))
        names = {**vars(rauls_toolbox), "Iterator": Iterator, "Path": Path, "Any": typing.Any, "_Value": typing.Any}
        words = {"form_id": RIFLE, "type": "DATA", "self": None}
        for name, sample in samples.items():
            for method, function in METHODS[name].items():
                if method.startswith("__") or "staticmethod" in marks(function):
                    continue
                value = getattr(sample, method)
                if "property" not in marks(function):
                    needed = len(function.args.args) - len(function.args.defaults)
                    value = value(*[words[one.arg] for one in function.args.args[1:needed]])
                wanted = eval(ast.unparse(function.returns), names)
                with self.subTest(f"{name}.{method}"):
                    self.assertTrue(fits(value, wanted), f"{value!r} is no {ast.unparse(function.returns)}")
