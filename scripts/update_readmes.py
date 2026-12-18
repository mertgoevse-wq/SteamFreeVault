from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
readme_files = list(ROOT.glob("README*.md"))

banner_snippet = """<p align="center">
  <img src="./assets/brand/readme-banner.png" alt="Project Aurora — Universal Gaming Vault" width="100%">
</p>

"""

for path in readme_files:
    content = path.read_text(encoding="utf-8")

    # Update v1.0.0 to v2.0.0 if present
    content = content.replace("SteamFreeVault v1.0.0", "Project Aurora — SteamFreeVault v2.0.0")
    content = content.replace("SteamFreeVault v2.0.0", "Project Aurora — SteamFreeVault v2.0.0")

    # Ensure banner is at the top (right after opening <div align="center"> or at the very beginning)
    if "./assets/brand/readme-banner.png" not in content:
        if content.startswith("<div align=\"center\">"):
            # Insert after opening div line
            lines = content.splitlines(keepends=True)
            lines.insert(1, "\n" + banner_snippet)
            content = "".join(lines)
        else:
            content = banner_snippet + content

    path.write_text(content, encoding="utf-8")
    print(f"Updated {path.name}")
