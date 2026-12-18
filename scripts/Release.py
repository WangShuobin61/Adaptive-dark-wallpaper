"""Verify both hosts by default. --publish adds only missing releases and assets."""
import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import time
import uuid
from pathlib import Path
from urllib import error, request
from zipfile import ZipFile

GH = "WangShuobin61/Adaptive-dark-wallpaper"
GE = "nllg2002/Adaptive-dark-wallpaper"
GITHUB = "https://github.com/" + GH
GITEE = "https://gitee.com/" + GE
GITEE_API = "https://gitee.com/api/v5/repos/" + GE + "/releases"
SUMS = "SHA256SUMS.txt"


def command(*args, stdin=None):
    env = os.environ.copy()
    env.pop("GITEE_TOKEN", None)
    return subprocess.run(args, check=True, input=stdin, stdout=subprocess.PIPE,
                          env=env, timeout=180).stdout.decode("utf-8")


def gh(*args, stdin=None):
    exe = shutil.which("gh") or r"C:\Program Files\GitHub CLI\gh.exe"
    return command(exe, *args, "--repo", GH, stdin=stdin)


def read(url):
    for attempt in range(3):
        try:
            with request.urlopen(url, timeout=40) as response:
                return response.read()
        except (error.URLError, TimeoutError) as exc:
            if attempt == 2 or getattr(exc, "code", 0) in (401, 403, 404):
                raise
            time.sleep(2 ** attempt)


def packages(version, folder, full_only=False):
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        raise ValueError("Expected a stable version such as 1.0.0")
    rows = {}
    for line in (folder / SUMS).read_text("ascii").splitlines():
        digest, name = line.split()
        if name in rows:
            raise ValueError("Duplicate checksum")
        rows[name] = digest
    result = {}
    for lite in ((False,) if full_only else (True, False)):
        tag = ("lite-v" if lite else "v") + version
        label = f"Lite {version} · 极简版" if lite else f"Full {version} · 完整版"
        name = f"AutomaticDarkColor{'-Lite' if lite else ''}-v{version}-windows-x64.zip"
        path = folder / name
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        if rows.pop(name, None) != digest:
            raise ValueError(f"Invalid checksum for {name}")
        with ZipFile(path) as archive:
            if archive.testzip() or ("Sync-ThemeWallpaper.exe" if lite else
                                     "AutomaticDarkColor.exe") not in archive.namelist():
                raise ValueError(f"Unexpected package {name}")
        body = ("通过注册表事件跟随 Windows 系统主题，解压后运行 Sync-ThemeWallpaper.exe。"
                if lite else "支持日出日落和固定时间调度。保留两个 EXE 在同一目录，运行 AutomaticDarkColor.exe。")
        notes = Path("changelog") / f"{version}.md"
        if not lite and notes.is_file():
            body += "\n\n" + notes.read_text(encoding="utf8").strip()
            body += f"\n\n[历史更新日志]({GITHUB}/tree/main/changelog)"
        body += f"\n\nWindows x64 · {name}\n\nSHA-256\n\n    {digest}\n"
        result[tag] = ("AutomaticDarkColor " + label, body, [path, folder / SUMS])
    if rows:
        raise ValueError("Unexpected files in checksum manifest")
    return result


def common_commit(tags):
    commits = set()
    for site in (GITEE, GITHUB):
        lines = command("git", "ls-remote", site + ".git", "refs/tags/*").splitlines()
        refs = {ref: sha for sha, ref in (line.split() for line in lines)}
        for tag in tags:
            ref = "refs/tags/" + tag
            if ref not in refs:
                raise ValueError(f"Missing {site} tag {tag}")
            commits.add(refs.get(ref + "^{}", refs[ref]))
    if len(commits) != 1:
        raise ValueError("The remote release tags must identify a single source commit")
    return commits.pop()


def verify_file(site, tag, path):
    url = f"{site}/releases/download/{tag}/{path.name}"
    data = read(url)
    if data != path.read_bytes():
        raise ValueError(f"Contents differ, refusing to replace {url}")
    print(f"OK {url} {hashlib.sha256(data).hexdigest()}", flush=True)


class NoRedirect(request.HTTPRedirectHandler):
    def redirect_request(self, *args):
        return None


def gitee_post(fields, release_id=None, path=None):
    # Never send the token in URLs, subprocess arguments, or redirected requests.
    fields = dict(fields, access_token=os.environ["GITEE_TOKEN"])
    url = GITEE_API
    if path is None:
        data = json.dumps(fields).encode()
        mime = "application/json"
    else:
        url += f"/{int(release_id)}/attach_files"
        owner, repo = GE.split("/")
        fields.update(owner=owner, repo=repo, release_id=str(release_id))
        boundary = uuid.uuid4().hex
        mime = "multipart/form-data; boundary=" + boundary
        def part(key):
            return f'--{boundary}\r\nContent-Disposition: form-data; name="{key}"'
        header = "".join(f"{part(k)}\r\n\r\n{v}\r\n" for k, v in fields.items())
        header += f'{part("file")}; filename="{path.name}"\r\nContent-Type: application/octet-stream\r\n\r\n'
        data = header.encode() + path.read_bytes() + f"\r\n--{boundary}--\r\n".encode()
    req = request.Request(url, data=data, headers={"Content-Type": mime})
    with request.build_opener(NoRedirect).open(req, timeout=120) as response:
        return json.load(response) if path is None else None


def publish(items, commit):
    # Plan all changes before writing anything. A conflict on either host stops both.
    releases = json.loads(gh("release", "list", "--limit", "1000", "--json", "tagName"))
    gh_tags = {release["tagName"] for release in releases}
    changes = []
    for tag, (title, notes, paths) in items.items():
        for site in (GITEE, GITHUB):
            if site == GITEE:
                try:
                    current = json.loads(read(f"{GITEE_API}/tags/{tag}"))
                except error.HTTPError as exc:
                    if exc.code != 404:
                        raise
                    current = None
            elif tag in gh_tags:
                current = json.loads(gh("release", "view", tag, "--json",
                                        "tagName,assets,isDraft,isPrerelease"))
            else:
                current = None
            if current and (current.get("prerelease") or current.get("isDraft") or
                            current.get("isPrerelease") or current.get("tag_name",
                            current.get("tagName")) != tag):
                raise ValueError(f"Unexpected release state for {site} {tag}")
            names = {a["name"] for a in current["assets"]} if current else set()
            missing = []
            for path in paths:
                if path.name in names:
                    verify_file(site, tag, path)
                else:
                    missing.append(path)
            if missing:
                changes.append((site, tag, title, notes, current, missing))
    if any(site == GITEE for site, *_ in changes) and not os.getenv("GITEE_TOKEN"):
        raise SystemExit("Gitee publishing requires GITEE_TOKEN. See docs/releases.md for web upload.")
    for site, tag, title, notes, current, missing in changes:
        print("Publishing", site, tag, flush=True)
        if site == GITEE:
            release = current or gitee_post(dict(tag_name=tag, name=title, body=notes,
                                                  target_commitish=commit, prerelease=False))
            for path in missing:
                gitee_post({}, release["id"], path)
        elif current:
            gh("release", "upload", tag, *map(str, missing))
        else:
            gh("release", "create", tag, *map(str, missing), "--verify-tag",
               "--title", title, "--notes-file", "-", "--latest=" +
               ("false" if tag.startswith("lite-") else "true"), stdin=notes.encode())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("version")
    parser.add_argument("--dir", type=Path, default=Path("dist"))
    parser.add_argument("--publish", action="store_true")
    parser.add_argument("--full-only", action="store_true")
    args = parser.parse_args()
    items = packages(args.version, args.dir.resolve(), args.full_only)
    commit = common_commit(items)
    print("Verified source", commit, flush=True)
    if args.publish:
        publish(items, commit)
    for site in (GITEE, GITHUB):
        for tag, (_, _, paths) in items.items():
            for path in paths:
                verify_file(site, tag, path)


if __name__ == "__main__":
    main()
