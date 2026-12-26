# SPDX-License-Identifier: GPL-3.0-only
"""The examples of docs/features/python-library.md print what the page says."""

import contextlib
import io
import os
import re
import shutil
import tempfile
import unittest
from pathlib import Path

from made_up import ROOT

PAGE = Path(__file__).resolve().parents[2] / "docs" / "features" / "python-library.md"
# A block of Python and the block of text after it.
EXAMPLE = re.compile(r"```python\n(.*?)```\n\n```text\n(.*?)```", re.DOTALL)


class TheExamplesOfThePage(unittest.TestCase):
    def test_every_example_prints_what_the_page_says(self):
        page = PAGE.read_text(encoding="utf-8")
        examples = EXAMPLE.findall(page)
        self.assertEqual(len(examples), 5)
        self.assertEqual(len(examples), page.count("```python"), "every example is followed by what it prints")
        before = Path.cwd()
        with tempfile.TemporaryDirectory() as folder:
            shutil.copytree(ROOT, Path(folder) / "made-up")
            os.chdir(folder)
            try:
                for number, (code, wanted) in enumerate(examples, 1):
                    with self.subTest(example=number), contextlib.redirect_stdout(io.StringIO()) as printed:
                        exec(compile(code, f"example {number}", "exec"), {})
                    self.assertEqual(printed.getvalue(), wanted, f"example {number}")
            finally:
                os.chdir(before)
