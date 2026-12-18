import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
UPDATER_SCRIPT = REPO_ROOT / "scripts" / "update_readmes.py"


class TestReadmeUpdater(unittest.TestCase):
    """Verify update_readmes.py normalization, version sync, and idempotency."""

    def _run_updater_in_temp_root(
        self, files: dict[str, str], runs: int = 1
    ) -> list[dict[str, str]]:
        """Copy the updater script into a temp root and execute it `runs` times."""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            scripts_dir = root / "scripts"
            scripts_dir.mkdir(parents=True, exist_ok=True)
            copied_script = scripts_dir / "update_readmes.py"
            shutil.copy2(UPDATER_SCRIPT, copied_script)

            for name, content in files.items():
                (root / name).write_text(content, encoding="utf-8")

            snapshots: list[dict[str, str]] = []
            for _ in range(runs):
                result = subprocess.run(
                    [sys.executable, str(copied_script)],
                    cwd=root,
                    capture_output=True,
                    text=True,
                    encoding="utf-8",
                    check=True,
                )
                self.assertEqual(result.returncode, 0)
                snapshots.append(
                    {
                        name: (root / name).read_text(encoding="utf-8")
                        for name in files
                    }
                )
            return snapshots

    def test_removes_duplication_emoji_em_dashes_and_syncs_beta_version(self) -> None:
        sample = (
            '<div align="center">\n\n'
            '<p align="center">\n'
            '  <img src="./assets/brand/readme-banner.png" '
            'alt="Project Aurora — Universal Gaming Vault" width="100%">\n'
            "</p>\n\n\n"
            "# 🎮 Project Aurora — Project Aurora — SteamFreeVault v2.0.0\n\n"
            '<p align="center">\n'
            "  <strong>Project Aurora — The Universal Game Wall, Game Cinema & Secure Claim Suite</strong>\n"
            "</p>\n\n"
            "</div>\n\n"
            "---\n\n"
            "## Overview\n\n"
            "Existing body paragraph.\n"
        )

        snapshots = self._run_updater_in_temp_root({"README.md": sample}, runs=2)
        first_run, second_run = snapshots[0]["README.md"], snapshots[1]["README.md"]

        self.assertEqual(first_run, second_run, "Running updater twice must be strictly idempotent")

        lines = first_run.splitlines()
        h1_lines = [line for line in lines if line.startswith("# ")]
        self.assertEqual(len(h1_lines), 1)
        h1 = h1_lines[0]

        self.assertEqual(h1, "# Project Aurora: SteamFreeVault v2.0.0-beta.1")
        self.assertNotIn("🎮", h1)
        self.assertEqual(h1.count("Project Aurora"), 1)
        self.assertNotIn("—", h1)
        self.assertIn("2.0.0-beta.1", h1)

        banner_lines = [line for line in lines if "readme-banner.png" in line]
        self.assertEqual(len(banner_lines), 1)
        self.assertNotIn("—", banner_lines[0])
        self.assertIn("Project Aurora: Universal Gaming Vault", banner_lines[0])

        subtitle_lines = [line for line in lines if "The Universal Game Wall" in line]
        self.assertEqual(len(subtitle_lines), 1)
        self.assertNotIn("—", subtitle_lines[0])
        self.assertIn("Project Aurora: The Universal Game Wall", subtitle_lines[0])

    def test_v1_readme_banner_insertion_and_idempotency(self) -> None:
        v1_sample = (
            '<div align="center">\n\n'
            "# 🎮 SteamFreeVault v1.0.0\n\n"
            '<p align="center">\n'
            "  <strong>Project Aurora — Die universelle Spielewand</strong>\n"
            "</p>\n\n"
            "</div>\n"
        )

        snapshots = self._run_updater_in_temp_root({"README.de.md": v1_sample}, runs=2)
        first_run = snapshots[0]["README.de.md"]
        second_run = snapshots[1]["README.de.md"]

        self.assertEqual(first_run, second_run)
        self.assertEqual(first_run.count("readme-banner.png"), 1)
        self.assertIn("# Project Aurora: SteamFreeVault v2.0.0-beta.1", first_run)
        self.assertIn("<strong>Project Aurora: Die universelle Spielewand</strong>", first_run)
        self.assertNotIn("—", first_run)

    def test_preserves_translated_body_sections_and_russian_prose(self) -> None:
        ru_sample = (
            '<div align="center">\n\n'
            '<p align="center">\n'
            '  <img src="./assets/brand/readme-banner.png" '
            'alt="Project Aurora — Universal Gaming Vault" width="100%">\n'
            "</p>\n\n\n"
            "# 🎮 Project Aurora — Project Aurora — SteamFreeVault v2.0.0\n\n"
            '<p align="center">\n'
            "  <strong>Современный набор инструментов на Rust и Tauri</strong>\n"
            "</p>\n\n"
            "</div>\n\n"
            "---\n\n"
            "## 🌟 Обзор\n\n"
            "**SteamFreeVault** — это профессиональное десктопное приложение.\n"
        )

        snapshots = self._run_updater_in_temp_root({"README.ru.md": ru_sample}, runs=2)
        first_run = snapshots[0]["README.ru.md"]
        second_run = snapshots[1]["README.ru.md"]

        self.assertEqual(first_run, second_run)
        self.assertIn("# Project Aurora: SteamFreeVault v2.0.0-beta.1", first_run)
        self.assertIn(
            "**SteamFreeVault** — это профессиональное десктопное приложение.",
            first_run,
        )


if __name__ == "__main__":
    unittest.main()
