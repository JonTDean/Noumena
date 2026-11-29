import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).with_name('measure_diff.py')


class DiffMeasurementTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.repo = Path(self.temp.name)
        self.git('init', '-q', '-b', 'main')
        self.git('config', 'user.email', 'test@example.invalid')
        self.git('config', 'user.name', 'Skill Test')
        self.write('base.txt', 'base\n')
        self.git('add', 'base.txt')
        self.git('commit', '-qm', 'initial')

    def git(self, *args):
        return subprocess.check_output(['git', '-C', str(self.repo), *args], text=True).strip()

    def write(self, path, content):
        (self.repo / path).write_text(content)

    def measure(self, *args, exit_code=0):
        run = subprocess.run([sys.executable, str(SCRIPT), '--repo', str(self.repo), *args],
                             capture_output=True, text=True)
        self.assertEqual(run.returncode, exit_code, run.stderr or run.stdout)
        return json.loads(run.stdout)

    def test_staged_diff_excludes_unstaged_and_untracked_changes(self):
        self.write('base.txt', 'changed\n')
        self.git('add', 'base.txt')
        self.write('base.txt', 'different\nextra\n')
        self.write('untracked.txt', 'untracked\n')
        result = self.measure('--staged')
        self.assertEqual(result['raw']['changed_lines'], 2)
        self.assertEqual(result['raw']['files'], 1)

    def test_pr_uses_merge_base_and_excludes_main_only_changes(self):
        self.git('switch', '-qc', 'feature')
        self.write('feature.txt', 'feature\n')
        self.git('add', 'feature.txt')
        self.git('commit', '-qm', 'feature')
        feature = self.git('rev-parse', 'HEAD')
        self.git('switch', '-q', 'main')
        self.write('main-only.txt', 'main\n' * 1000)
        self.git('add', 'main-only.txt')
        self.git('commit', '-qm', 'main advance')
        result = self.measure('--base', 'main', '--head', feature)
        self.assertEqual(result['raw']['changed_lines'], 1)
        self.assertEqual([f['path'] for f in result['files']], ['feature.txt'])

    def test_unusual_filenames_and_explicit_mechanical_accounting(self):
        self.write('new\tline\nname.txt', 'human\n')
        self.write('Cargo.lock', 'generated\n' * 1000)
        self.git('add', '.')
        result = self.measure('--staged', '--mechanical', 'Cargo.lock')
        self.assertEqual(result['raw']['changed_lines'], 1001)
        self.assertEqual(result['review']['changed_lines'], 1)
        self.assertEqual(result['mechanical_paths'], ['Cargo.lock'])
        self.assertIn('new\tline\nname.txt', [f['path'] for f in result['files']])

    def test_binary_requires_manual_review_even_if_mechanical(self):
        (self.repo / 'asset.bin').write_bytes(b'\x00\x01\x02')
        self.git('add', 'asset.bin')
        result = self.measure('--staged', '--mechanical', 'asset.bin', exit_code=3)
        self.assertEqual(result['raw']['binary_files'], 1)
        self.assertEqual(result['status'], 'manual-review')

    def test_commit_ceiling_counts_additions_plus_deletions(self):
        self.write('large.txt', 'x\n' * 401)
        self.git('add', 'large.txt')
        result = self.measure('--staged', exit_code=2)
        self.assertEqual(result['status'], 'split-required')

    def test_file_ceiling_catches_many_small_changes(self):
        for i in range(16):
            self.write(f'{i}.txt', 'x\n')
        self.git('add', '.')
        self.assertEqual(self.measure('--staged', exit_code=2)['review']['files'], 16)

    def test_invalid_base_is_an_error_not_a_zero_diff(self):
        result = self.measure('--base', 'does-not-exist', exit_code=1)
        self.assertIn('error', result)

    def test_unknown_mechanical_path_is_rejected(self):
        result = self.measure('--staged', '--mechanical', 'missing.lock', exit_code=1)
        self.assertIn('error', result)

    def test_threshold_boundary_and_repository_override(self):
        self.write('large.txt', 'x\n' * 400)
        self.git('add', 'large.txt')
        self.assertEqual(self.measure('--staged')['status'], 'above-target')
        self.assertEqual(self.measure('--staged', '--max-lines', '300', exit_code=2)['status'],
                         'split-required')

    def test_unborn_branch_can_measure_first_commit(self):
        self.git('switch', '--orphan', 'new-history')
        self.write('first.txt', 'first\n')
        self.git('add', 'first.txt')
        self.assertEqual(self.measure('--staged')['review']['changed_lines'], 1)

    def test_pr_uses_its_own_ceiling(self):
        self.git('switch', '-qc', 'feature')
        self.write('large.txt', 'x\n' * 801)
        self.git('add', 'large.txt')
        self.git('commit', '-qm', 'large feature')
        result = self.measure('--base', 'main', exit_code=2)
        self.assertEqual(result['limits']['max_lines'], 800)

    def test_subdirectory_and_relative_config_do_not_hide_files(self):
        (self.repo / 'sub').mkdir()
        self.write('outside.txt', 'outside\n')
        self.git('add', 'outside.txt')
        self.git('config', 'diff.relative', 'true')
        self.repo = self.repo / 'sub'
        result = self.measure('--staged')
        self.assertEqual(result['raw']['changed_lines'], 1)
        self.assertEqual(result['files'][0]['path'], 'outside.txt')

    def test_unresolved_index_is_a_measurement_error(self):
        self.git('switch', '-qc', 'feature')
        self.write('base.txt', 'feature\n')
        self.git('add', 'base.txt')
        self.git('commit', '-qm', 'feature')
        self.git('switch', '-q', 'main')
        self.write('base.txt', 'main\n')
        self.git('add', 'base.txt')
        self.git('commit', '-qm', 'main change')
        merge = subprocess.run(['git', '-C', str(self.repo), 'merge', 'feature'],
                               capture_output=True, text=True)
        self.assertEqual(merge.returncode, 1)
        self.assertIn('conflict', self.measure('--staged', exit_code=1)['error'].lower())


if __name__ == '__main__':
    unittest.main()
