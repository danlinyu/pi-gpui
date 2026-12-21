#!/usr/bin/env python3
"""Builds the changelog page from release tags and commit subjects.

Commits follow Conventional Commits (see AGENTS.md): `feat` becomes Added,
`fix` Fixed and `perf` Changed; the rest, and changes to the website, are
left out. The site workflow runs this before every deploy.

    script/changelog.py script/changelog-template.html site/changelog/index.html
"""
import html
import re
import subprocess
import sys

REPO = "https://github.com/bytesbay/pi-gpui"
SECTIONS = {"feat": "Added", "fix": "Fixed", "perf": "Changed"}
SKIPPED_SCOPES = {"site", "dev", "ci"}
SUBJECT = re.compile(r"^(feat|fix|perf)(?:\(([^)]+)\))?!?: (.+)$")


def git(*args):
    return subprocess.run(["git", *args], check=True, capture_output=True, text=True).stdout


def version_key(tag):
    return tuple(int(part) for part in tag.lstrip("v").split("."))


def releases():
    tags = [tag for tag in git("tag", "--list", "v*").split() if re.fullmatch(r"v\d+\.\d+\.\d+", tag)]
    tags.sort(key=version_key)
    previous = None
    for tag in tags:
        date = git("log", "-1", "--format=%cs", tag).strip()
        span = f"{previous}..{tag}" if previous else tag
        entries = {name: [] for name in SECTIONS.values()}
        for subject in git("log", "--format=%s", "--no-merges", span).splitlines():
            match = SUBJECT.match(subject.strip())
            if not match:
                continue
            kind, scope, text = match.groups()
            if scope in SKIPPED_SCOPES:
                continue
            entries[SECTIONS[kind]].append(text)
        previous = tag
        if any(entries.values()):
            yield tag.lstrip("v"), date, entries


# Subjects are lowercase (AGENTS.md); names get their case back here.
NAMES = {"zed": "Zed", "zed's": "Zed's", "macos": "macOS", "linux": "Linux", "gpui": "GPUI",
         "doom": "DOOM", "rust": "Rust", "x11": "X11", "wayland": "Wayland", "finder": "Finder",
         "github": "GitHub", "github's": "GitHub's", "safari": "Safari", "json": "JSON", "jetbrains": "JetBrains",
         "english": "English", "polish": "Polish", "russian": "Russian",
         "ukrainian": "Ukrainian", "chinese": "Chinese",
         "belarusian": "Belarusian", "german": "German",
         "spanish": "Spanish", "french": "French", "portuguese": "Portuguese",
         "brazilian": "Brazilian", "japanese": "Japanese", "korean": "Korean"}


def line(text):
    text = re.sub(r"[A-Za-z0-9']+", lambda word: NAMES.get(word.group(0), word.group(0)), text)
    text = html.escape(text[:1].upper() + text[1:])
    # "(#7)" links to the pull request or issue.
    text = re.sub(r"\(#(\d+)\)", rf'(<a href="{REPO}/pull/\1" rel="noopener">#\1</a>)', text)
    # `code` in subjects.
    return re.sub(r"`([^`]+)`", r"<code>\1</code>", text)


def render():
    parts = []
    for version, date, entries in reversed(list(releases())):
        parts.append(
            f'  <section class="section release" id="v{version}">\n'
            f'    <h2><a href="{REPO}/releases/tag/v{version}" rel="noopener">{version}</a>'
            f' <time datetime="{date}">{date}</time></h2>'
        )
        for name, items in entries.items():
            if not items:
                continue
            parts.append(f"    <h3>{name}</h3>\n    <ul>")
            parts.extend(f"      <li>{line(item)}</li>" for item in items)
            parts.append("    </ul>")
        parts.append("  </section>")
    return "\n".join(parts)


def main():
    template, output = sys.argv[1], sys.argv[2]
    page = open(template, encoding="utf-8").read()
    latest = next(reversed(list(releases())), None)
    page = page.replace("{{RELEASES}}", render())
    page = page.replace("{{UPDATED}}", latest[1] if latest else "")
    open(output, "w", encoding="utf-8").write(page)


if __name__ == "__main__":
    main()
