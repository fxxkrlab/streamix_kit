#!/usr/bin/env python3
"""Check that VERSION, BUILD, spec/SOURCE.json kit_build, the Cargo version and the CHANGELOG agree."""

from datetime import date
import json
from pathlib import Path
import re
import tomllib

from contract import ROOT, require

SEMVER = re.compile(r"\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?")
# Build = the day of the build in Japan time (YYYYMMDD) and that day's sequence, from 001.
BUILD = re.compile(r"(\d{4})(\d{2})(\d{2})\.(\d{3})")
CRATES = {"streamix-kit", "streamix-kit-example"}


def one_line(path):
    """Read a file that holds exactly one LF-terminated value."""
    text = path.read_bytes().decode("utf-8")
    require(text.endswith("\n") and text.count("\n") == 1 and "\r" not in text, path.name + " must be one LF-terminated line")
    return text[:-1]


def changelog_section(text, version):
    """Return the body of the `## <version>` section, or None."""
    heading = re.compile(r"^## " + re.escape(version) + r"(?=\s|$).*$", re.M)
    match = heading.search(text)
    if match is None:
        return None
    following = re.compile(r"^## ", re.M).search(text, match.end())
    return text[match.end():following.start() if following else len(text)]


def check(root=ROOT):
    """Raise ValueError unless every version and Build record names the same release."""
    version, build = one_line(root / "VERSION"), one_line(root / "BUILD")
    require(SEMVER.fullmatch(version) is not None, "VERSION is not a SemVer version")
    parts = BUILD.fullmatch(build)
    require(parts is not None, "BUILD is not YYYYMMDD.NNN")
    year, month, day, sequence = (int(value) for value in parts.groups())
    try:
        date(year, month, day)
    except ValueError:
        require(False, "BUILD date is not a calendar day")
    require(sequence >= 1, "BUILD sequence starts at 001")
    source = json.loads((root / "spec" / "SOURCE.json").read_text(encoding="utf-8"))
    require(source.get("kit_build") == build, "spec/SOURCE.json kit_build differs from BUILD")
    cargo = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
    require(cargo.get("workspace", {}).get("package", {}).get("version") == version, "Cargo.toml workspace version differs from VERSION")
    lock = tomllib.loads((root / "Cargo.lock").read_text(encoding="utf-8"))
    locked = {package["name"]: package["version"] for package in lock.get("package", []) if package.get("name") in CRATES}
    require(set(locked) == CRATES and set(locked.values()) == {version}, "Cargo.lock crate versions differ from VERSION")
    section = changelog_section((root / "CHANGELOG.md").read_text(encoding="utf-8"), version)
    require(section is not None, "CHANGELOG.md has no section for VERSION")
    require(re.search(r"\bBuild " + re.escape(build) + r"\b", section) is not None, "CHANGELOG.md section of VERSION does not name BUILD")
    return version, build


if __name__ == "__main__":
    try:
        found = check()
    except Exception as error:
        raise SystemExit("VERSION_CHECK_FAILED: " + str(error))
    print("VERSION_CHECK_OK " + found[0] + " Build " + found[1])
