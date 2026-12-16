"""Checks of the mutation kit that need no cargo: `python3 -B -m unittest discover -s tools/mutations`."""

import contextlib
import io
import os
import sys
import time
import unittest
from unittest import mock

import run

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
NAME = "the_counter_counts"
TEST_FILE = f"{run.TESTS}/examples.rs"


def output(result, path=None, line=None):
    """What cargo prints for the one test `NAME`, which panics at `path:line` when they are given."""
    panic = f"thread '{NAME}' (7) panicked at {path}:{line}:9:\nmessage\n" if path else ""
    return f"   Compiling macon-sdk\nrunning 1 test\n{panic}test {NAME} ... {result}\n\ntest result: ...\n"


class KitTest(unittest.TestCase):
    def setUp(self):
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(ROOT)

    def line_with(self, path, text):
        lines = run.read(path).splitlines()
        return next(i for i, line in enumerate(lines, 1) if text in line)

    def verdict(self, out, code, timed_out=False, mutated=True):
        return run.classify(out, code, timed_out, NAME, mutated)[0]

    def test_a_failed_assertion_of_a_test_is_killed(self):
        line = self.line_with(TEST_FILE, "assert_eq!(")
        self.assertEqual(self.verdict(output("FAILED", TEST_FILE, line), 101), "KILLED")

    def test_other_panics_are_not_kills(self):
        not_an_assertion = self.line_with(TEST_FILE, "ui.click(")
        for path, line in [
            (TEST_FILE, not_an_assertion),
            (TEST_FILE, 99999),
            (run.FLUENT, 1),
            ("/rustc/abc/library/core/src/option.rs", 1),
        ]:
            self.assertEqual(self.verdict(output("FAILED", path, line), 101), "INFRA_ERROR", path)
        self.assertEqual(self.verdict(output("FAILED"), 101), "INFRA_ERROR")

    def test_a_crash_is_not_a_kill(self):
        line = self.line_with(TEST_FILE, "assert_eq!(")
        self.assertEqual(self.verdict(output("FAILED", TEST_FILE, line), -11), "INFRA_ERROR")

    def test_passing_runs(self):
        self.assertEqual(self.verdict(output("ok"), 0), "SURVIVED")
        self.assertEqual(self.verdict(output("ok"), 0, mutated=False), "PASS")

    def test_a_test_that_did_not_run_is_an_infra_error(self):
        self.assertEqual(self.verdict("running 0 tests\n\ntest result: ok.\n", 0), "INFRA_ERROR")
        self.assertEqual(self.verdict("", 127), "INFRA_ERROR")

    def test_build_errors_and_timeouts(self):
        self.assertEqual(self.verdict("error[E0425]: cannot find value\n", 101), "BUILD_ERROR")
        self.assertEqual(self.verdict("", -9, timed_out=True), "TIMEOUT")

    def test_every_patch_matches_once_and_changes_the_file(self):
        ids = [mutant for mutant, _, _, _ in run.MUTANTS]
        self.assertEqual(len(ids), len(set(ids)))
        for mutant, _, patches, oracles in run.MUTANTS:
            self.assertTrue(oracles, mutant)
            for path, (original, mutated) in run.patched(patches).items():
                self.assertNotEqual(original, mutated, f"{mutant} {path}")

    def test_every_oracle_is_a_test(self):
        for binary, name in run.oracles():
            module, _, function = name.rpartition("::")
            if binary == run.LIB:
                path = f"{run.SRC}/{module.replace('::', '/')}.rs"
            else:
                path = f"{run.TESTS}/{binary}/{module}.rs" if module else f"{run.TESTS}/{binary}.rs"
            self.assertIn(path, run.TEST_FILES)
            source = run.read(path).replace("\r\n", "\n")
            self.assertIn(f"#[test]\nfn {function}() {{", source)

    def test_a_patch_that_does_not_match_fails_every_predicted_run(self):
        oracles = [("examples", "one"), ("examples", "two"), (run.LIB, "three")]
        mutants = [
            ("M1", "a mutant without patches", [], oracles[:1]),
            ("M2", "a patch that is out of date", [(run.FLUENT, "not in the file", "")], oracles),
        ]
        out = io.StringIO()
        with (
            mock.patch.object(run, "MUTANTS", mutants),
            mock.patch.object(run, "run", return_value="KILLED") as ran,
            contextlib.redirect_stdout(out),
        ):
            code = run.run_mutants()
        self.assertEqual(code, 1)
        ran.assert_called_once_with("M1", oracles[0], mutated=True)
        lines = out.getvalue().splitlines()
        self.assertIn("RESULT 2 mutants, 1 of 4 predicted runs KILLED", lines[-1])
        self.assertIn("'INFRA_ERROR': 3", lines[-1])
        for line, (binary, name) in zip(lines, oracles, strict=False):
            self.assertTrue(line.startswith(f"RUN M2 | {binary}::{name} | INFRA_ERROR | 0 matches in "), line)

    def test_the_report_lists_every_mutant(self):
        text = run.read("docs/MUTATIONS.md")
        for mutant, what, _, _ in run.MUTANTS:
            self.assertIn(f"| {mutant} | {what} |", text)

    @unittest.skipUnless(os.name == "posix", "process groups are POSIX only")
    def test_a_timeout_kills_the_children_too(self):
        script = "import subprocess, time; subprocess.Popen(['sleep', '60']); time.sleep(60)"
        started = time.monotonic()
        _, _, timed_out = run.run_command([sys.executable, "-c", script], 1)
        self.assertTrue(timed_out)
        # The sleeping child holds the pipe, so draining it would take DRAIN_TIMEOUT if the child were alive.
        self.assertLess(time.monotonic() - started, 1 + run.DRAIN_TIMEOUT)


if __name__ == "__main__":
    unittest.main()
