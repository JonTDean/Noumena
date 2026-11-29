from pathlib import Path
import re
from unittest import TestCase

from cluster import Cluster


class ReleaseWorkflowTests(TestCase):
    def test_release_matrix_job_ids_are_unique_dns_labels(self):
        workflow = Path(__file__).resolve().parents[2] / ".github/workflows/release.yml"
        build = re.split(r"^  \w+:\s*$", workflow.read_text().split("\n  build:\n", 1)[1],
                         maxsplit=1, flags=re.MULTILINE)[0]
        names = re.findall(r"^\s+- name: (\S+)\n\s+os:", build, flags=re.MULTILINE)
        self.assertTrue(names, "release build matrix is empty")
        template = re.search(r"^\s+NOUMENA_CI_RUN_ID: (.+)$", build, flags=re.MULTILINE)
        self.assertIsNotNone(template, "release build matrix has no run ID")
        ids = set()
        for index, name in enumerate(names):
            with self.subTest(job=name):
                context = {
                    "github.run_id": "12345",
                    "github.run_attempt": "1",
                    "matrix.name": name,
                    "strategy.job-index": str(index),
                }
                run_id = re.sub(r"\$\{\{\s*([^\s}]+)\s*\}\}",
                                lambda match: context[match[1]], template[1])
                cluster = Cluster(run_id)
                self.assertEqual(cluster.labels["ci.noumena.org/run"], run_id)
                self.assertNotIn(run_id, ids)
                ids.add(run_id)
