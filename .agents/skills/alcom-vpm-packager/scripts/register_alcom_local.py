#!/usr/bin/env python3
"""
Validates a VPM package (com.stock.* or com.custom.*), enforces Git ignore protection
for commercial com.stock.* packages, updates an optional local VPM index.json,
and registers the package folder in ALCOM / vrc-get settings.json (userPackages).
"""

import argparse
import json
import os
import platform
import re
import subprocess
import sys
from pathlib import Path

SEMVER_RE = re.compile(r"^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?(\+[0-9A-Za-z.-]+)?$")
REQUIRED_FIELDS = ("name", "displayName", "version", "unity")


def get_alcom_settings_path() -> Path:
    env_override = os.environ.get("VRC_GET_SETTINGS_PATH")
    if env_override:
        return Path(env_override).expanduser().resolve()

    system = platform.system()
    if system == "Windows":
        local_app_data = os.environ.get("LOCALAPPDATA", str(Path.home() / "AppData" / "Local"))
        return Path(local_app_data) / "VRChatCreatorCompanion" / "settings.json"
    elif system == "Darwin":
        return Path.home() / "Library" / "Application Support" / "VRChatCreatorCompanion" / "settings.json"
    else:
        xdg_data = os.environ.get("XDG_DATA_HOME", str(Path.home() / ".local" / "share"))
        return Path(xdg_data) / "VRChatCreatorCompanion" / "settings.json"


def find_git_root(start_dir: Path):
    curr = start_dir.resolve()
    for candidate in [curr] + list(curr.parents):
        if (candidate / ".git").exists():
            return candidate
    return None


def enforce_stock_git_protection(pkg_dir: Path, pkg_name: str):
    git_root = find_git_root(pkg_dir)
    if not git_root:
        return

    gitignore_path = git_root / ".gitignore"
    required_rules = ["**/com.stock.*/", "Packages/com.stock.*"]
    existing_text = gitignore_path.read_text(encoding="utf-8") if gitignore_path.exists() else ""

    missing = [rule for rule in required_rules if rule not in existing_text]
    if missing:
        block = "\n# Auto-added protection for commercial/stock VPM packages (NEVER COMMIT)\n" + "\n".join(missing) + "\n"
        gitignore_path.write_text(existing_text + block, encoding="utf-8")
        print(f"[GitGuard] Updated {gitignore_path} to block '{pkg_name}' from Git tracking.")

    # Double-check git check-ignore
    try:
        res = subprocess.run(
            ["git", "-C", str(git_root), "check-ignore", "-q", str(pkg_dir)],
            check=False,
        )
        if res.returncode != 0:
            print(
                f"[GitGuard] WARNING: '{pkg_dir}' is inside Git repo '{git_root}' and may already be tracked! "
                "Run 'git rm -r --cached <path>' immediately—com.stock.* packages must NEVER be committed.",
                file=sys.stderr,
            )
            sys.exit(2)
    except FileNotFoundError:
        pass


def validate_package_json(pkg_dir: Path) -> dict:
    manifest_file = pkg_dir / "package.json"
    if not manifest_file.is_file():
        raise FileNotFoundError(f"Missing package.json in {pkg_dir}")

    data = json.loads(manifest_file.read_text(encoding="utf-8"))
    for field in REQUIRED_FIELDS:
        if field not in data or not str(data[field]).strip():
            raise ValueError(f"package.json missing required field '{field}'")

    name = data["name"]
    if not (name.startswith("com.stock.") or name.startswith("com.custom.")):
        raise ValueError(
            f"Package name '{name}' violates prefix convention. Must start with 'com.stock.' or 'com.custom.'."
        )

    if not SEMVER_RE.match(data["version"]):
        raise ValueError(f"Invalid SemVer version '{data['version']}' in package.json")

    if name.startswith("com.stock."):
        enforce_stock_git_protection(pkg_dir, name)

    return data


def register_in_alcom_settings(pkg_dir: Path):
    settings_path = get_alcom_settings_path()
    settings_path.parent.mkdir(parents=True, exist_ok=True)

    if settings_path.exists():
        settings = json.loads(settings_path.read_text(encoding="utf-8"))
    else:
        settings = {"userPackages": [], "userRepos": []}

    user_packages = settings.setdefault("userPackages", [])
    resolved_str = str(pkg_dir.resolve())
    if resolved_str not in user_packages:
        user_packages.append(resolved_str)
        settings_path.write_text(json.dumps(settings, indent=2), encoding="utf-8")
        print(f"[ALCOM] Registered local user package '{resolved_str}' in {settings_path}")
    else:
        print(f"[ALCOM] Package '{resolved_str}' is already registered in {settings_path}")


def update_local_repo_index(index_path: Path, pkg_dir: Path, pkg_data: dict):
    index_path.parent.mkdir(parents=True, exist_ok=True)
    if index_path.exists():
        repo = json.loads(index_path.read_text(encoding="utf-8"))
    else:
        repo = {
            "name": "Local Development VPM Repository",
            "id": "com.local.dev-repo",
            "url": index_path.resolve().as_uri(),
            "author": "Local Workspace",
            "packages": {},
        }

    pkg_name = pkg_data["name"]
    pkg_ver = pkg_data["version"]
    packages = repo.setdefault("packages", {})
    versions = packages.setdefault(pkg_name, {}).setdefault("versions", {})

    entry = dict(pkg_data)
    entry["localPath"] = str(pkg_dir.resolve())
    versions[pkg_ver] = entry

    index_path.write_text(json.dumps(repo, indent=2), encoding="utf-8")
    print(f"[VPMIndex] Updated {pkg_name}@{pkg_ver} in {index_path}")


def main():
    parser = argparse.ArgumentParser(description="Validate and register a local VPM package for ALCOM / vrc-get.")
    parser.add_argument("--package-dir", required=True, help="Path to the VPM package folder containing package.json")
    parser.add_argument("--register-alcom", action="store_true", help="Add folder to ALCOM/vrc-get userPackages")
    parser.add_argument("--repo-index", default="", help="Optional path to a local VPM index.json to update")
    args = parser.parse_args()

    pkg_dir = Path(args.package_dir).resolve()
    pkg_data = validate_package_json(pkg_dir)
    print(f"[OK] Validated {pkg_data['name']}@{pkg_data['version']} ({pkg_data['displayName']})")

    if args.register_alcom:
        register_in_alcom_settings(pkg_dir)

    if args.repo_index:
        update_local_repo_index(Path(args.repo_index), pkg_dir, pkg_data)


if __name__ == "__main__":
    main()
