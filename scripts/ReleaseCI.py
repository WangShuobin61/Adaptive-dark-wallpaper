"""Use trusted main-branch code for releases. Never run code from a CI artifact."""
import argparse
import hashlib
import io
import json
import os
import re
import subprocess
import time
import tomllib
from pathlib import Path
from urllib import error, request
from zipfile import ZipFile

import Release as rel

STABLE = r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)"
DIST = Path("dist")


def full_only(version, ref=None):
    """A pinned, different Lite version keeps the existing Lite release intact."""
    path = "crates/lite/Cargo.toml"
    data = rel.command("git", "show", f"{ref}:{path}") if ref else Path(path).read_text(encoding="utf8")
    lite = tomllib.loads(data)["package"]["version"]
    if lite == {"workspace": True} or lite == version:
        return False
    if not isinstance(lite, str) or not re.fullmatch(STABLE, lite):
        raise ValueError("Unexpected Lite version")
    return True


def tag_release():
    """One explicit local release command. Only create new tags on the existing main."""
    if rel.command("git", "branch", "--show-current").strip() != "main" or rel.command(
            "git", "status", "--porcelain").strip():
        raise ValueError("Release from a clean main checkout")
    head = rel.command("git", "rev-parse", "HEAD").strip()
    version = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf8"))["workspace"]["package"]["version"]
    if not re.fullmatch(STABLE, version):
        raise ValueError("Expected a stable Cargo version")
    tags = [f"v{version}"] if full_only(version) else [f"lite-v{version}", f"v{version}"]
    for site in (rel.GITEE, rel.GITHUB):
        refs = rel.command("git", "ls-remote", site + ".git", "refs/heads/main",
                           *[f"refs/tags/{tag}" for tag in tags])
        if refs.strip() != f"{head}\trefs/heads/main":
            raise ValueError(f"Check main and existing tags at {site}. Never replace a published tag.")
    for name in ("README.md", "README_EN.md"):
        body = Path(name).read_text(encoding="utf8")
        for site in (rel.GITEE, rel.GITHUB):
            for tag in tags:
                suffix = "-Lite" if tag.startswith("lite-") else ""
                archive = f"AutomaticDarkColor{suffix}-v{version}-windows-x64.zip"
                if f"{site}/releases/download/{tag}/{archive}" not in body:
                    raise ValueError(f"Update release links in {name}")
    rel.command("git", "push", "--atomic", rel.GITEE + ".git",
                *[f"{head}:refs/tags/{tag}" for tag in tags])
    print("Submitted release tags:", *tags, head)


def check_auth():
    token = os.environ.get("GITEE_TOKEN", "").strip()
    if not token or "\n" in token or "\r" in token:
        raise SystemExit("Set GITEE_TOKEN in the dual-release environment.")
    # Require the private, authenticated projects endpoint, not an anonymous public repo GET.
    opener = request.build_opener(rel.NoRedirect)
    for page in range(1, 11):
        req = request.Request(
            f"https://gitee.com/api/v5/user/repos?type=owner&per_page=100&page={page}",
            headers={"Authorization": "Bearer " + token})
        try:
            with opener.open(req, timeout=30) as response:
                projects = json.load(response)
        except error.HTTPError as exc:
            raise SystemExit(f"Gitee authentication failed (HTTP {exc.code}). Check projects scope.") from None
        if not isinstance(projects, list):
            raise SystemExit("Unexpected Gitee projects response")
        for project in projects:
            if project["full_name"].lower() == rel.GE.lower():
                if (project.get("permissions") or {}).get("push") is False:
                    raise SystemExit("Gitee reports no push access to the release repository")
                print("Gitee authenticated project access verified:", rel.GE)
                return
        if len(projects) < 100:
            break
    raise SystemExit("Target repository missing from the Gitee account's projects.")


def github_api(route):
    return rel.command("gh", "api", f"repos/{rel.GH}/{route}")


def validate_run(run):
    if (run["event"] != "push" or run["conclusion"] != "success" or
            run["head_repository"]["full_name"] != rel.GH or
            run["path"] != ".github/workflows/windows.yml" or
            not re.fullmatch("v" + STABLE, run["head_branch"] or "") or
            not re.fullmatch("[a-f0-9]{40}", run["head_sha"])):
        raise ValueError("Expected this repository's successful Windows stable tag push")
    return run["head_branch"][1:], run["head_sha"]


def stage(data, digest, version, only=False):
    if "sha256:" + hashlib.sha256(data).hexdigest() != digest:
        raise ValueError("Windows artifact digest mismatch")
    names = {f"AutomaticDarkColor{suffix}-v{version}-windows-x64.zip"
             for suffix in (("",) if only else ("", "-Lite"))} | {rel.SUMS}
    with ZipFile(io.BytesIO(data)) as archive:
        if (len(archive.namelist()) != len(names) or set(archive.namelist()) != names or
                any(f.file_size > 100_000_000 for f in archive.infolist())):
            raise ValueError("Unexpected Windows artifact contents")
        DIST.mkdir(exist_ok=True)
        for name in names:
            (DIST / name).write_bytes(archive.read(name))
    rel.packages(version, DIST, only)


def prepare(run_id):
    if not run_id.isdecimal():
        raise ValueError("Expected a numeric workflow run ID")
    path = f"actions/runs/{run_id}"
    version, commit = validate_run(json.loads(github_api(path)))
    rel.command("git", "merge-base", "--is-ancestor", commit, "HEAD")
    manifest = tomllib.loads(rel.command("git", "show", f"{commit}:Cargo.toml"))
    if manifest["workspace"]["package"]["version"] != version:
        raise ValueError("Cargo version differs from release tag")
    refs = rel.command("git", "ls-remote", rel.GITHUB + ".git", "refs/heads/v" + version)
    if refs.strip():
        raise ValueError("Branch shadows release tag")
    artifacts = json.loads(github_api(path + "/artifacts"))["artifacts"]
    artifact, = [a for a in artifacts if a["name"] == "windows-x64" and not a["expired"]]
    archive_id = int(artifact["id"])
    archive = subprocess.check_output(
        ["gh", "api", f"repos/{rel.GH}/actions/artifacts/{archive_id}/zip"], timeout=150)
    only = full_only(version, commit)
    stage(archive, artifact["digest"], version, only)
    (DIST / "source.json").write_text(json.dumps([version, commit, only]), encoding="ascii")
    print("Verified build", archive_id, version, commit)


def publish():
    version, commit, only = json.loads((DIST / "source.json").read_text(encoding="ascii"))
    items = rel.packages(version, DIST, only)
    for attempt in range(6):
        try:
            remote = rel.common_commit(items)
            break
        except ValueError as exc:
            if not str(exc).startswith("Missing ") or attempt == 5:
                raise
            time.sleep(10)
    if remote != commit:
        raise ValueError("Remote tags do not identify this exact Windows build")
    rel.publish(items, commit)
    verify(version, items)


def verify(version, items=None):
    if not re.fullmatch(STABLE, version):
        raise ValueError("Expected X.Y.Z")
    if items is None:
        DIST.mkdir(exist_ok=True)
        only = full_only(version, "refs/tags/v" + version)
        for lite in ((False,) if only else (True, False)):
            tag = ("lite-v" if lite else "v") + version
            name = f"AutomaticDarkColor{'-Lite' if lite else ''}-v{version}-windows-x64.zip"
            for filename in (name, rel.SUMS):
                data = rel.read(f"{rel.GITHUB}/releases/download/{tag}/{filename}")
                file = DIST / filename
                if file.exists() and file.read_bytes() != data:
                    raise ValueError("Conflicting checksum manifests or local files")
                file.write_bytes(data)
        items = rel.packages(version, DIST, only)
    print("Verified source", rel.common_commit(items))
    for site in (rel.GITHUB, rel.GITEE):
        for tag, (_, _, paths) in items.items():
            for file in paths:
                rel.verify_file(site, tag, file)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(required=True)
    sub.add_parser("tag").set_defaults(action=lambda args: tag_release())
    sub.add_parser("auth").set_defaults(action=lambda args: check_auth())
    sub.add_parser("publish").set_defaults(action=lambda args: publish())
    build = sub.add_parser("prepare")
    build.add_argument("run_id")
    build.set_defaults(action=lambda args: prepare(args.run_id))
    check = sub.add_parser("verify")
    check.add_argument("version")
    check.set_defaults(action=lambda args: verify(args.version))
    args = parser.parse_args()
    args.action(args)
