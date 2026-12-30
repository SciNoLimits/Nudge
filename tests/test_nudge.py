import os, sys, tempfile, unittest
sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))
import nudge

class Suggest(unittest.TestCase):
    def setUp(self):
        self.old = os.getcwd()
        self.tmp = tempfile.TemporaryDirectory()
        os.chdir(self.tmp.name)
        os.mkdir("my dir")
        self.spec = nudge.load_specs()
    def tearDown(self):
        os.chdir(self.old)
        self.tmp.cleanup()
    def names(self, line):
        return [v for v, _ in nudge.suggest(line, *self.spec)[1]]
    def test_subcommands(self):
        for line in ("git che", "ls | git che", "sudo -E git che", "A=1 git che"):
            self.assertIn("checkout", self.names(line), line)
    def test_nested(self):
        self.assertIn("echo", self.names("ros2 topic "))
        self.assertIn("up", self.names("docker compose "))
    def test_paths_are_quoted(self):
        self.assertEqual(self.names("cd "), ["my\\ dir/"])
        self.assertIn("my\\ dir/", self.names("cat < my"))
    def test_hostile_argument_is_not_run(self):
        nudge.values("x", {"x": "echo {}"}, "", "$(touch pwned)")
        self.assertFalse(os.path.exists("pwned"))

if __name__ == "__main__":
    unittest.main()
