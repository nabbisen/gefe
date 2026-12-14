#!/usr/bin/env python3
"""Check the relative links and heading anchors of every Markdown file.

Usage: python3 docs/tools/links.py <repo-root>

The files are those that git tracks, and new files that git does not ignore.
A link is checked when it points to a file in the repository. Links to the web
are not followed. Text inside fenced code blocks and code spans is skipped.

Exit status 1 when a link or an anchor does not resolve.
"""
import os
import re
import subprocess
import sys

ROOT = sys.argv[1]
# Page templates hold links that are relative to the generated page, not to the template.
SKIP_PATHS = ("docs/tools/templates/",)

# The files that git tracks, and the new files that it does not ignore.
listing = subprocess.run(["git", "-C", ROOT, "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", "*.md"],
                         capture_output=True, check=True)
files = [os.path.join(ROOT, name) for name in listing.stdout.decode("utf-8").split("\0")
         if name and not name.startswith(SKIP_PATHS) and os.path.exists(os.path.join(ROOT, name))]


def anchors(path):
    """The anchors that mdBook and GitHub derive from the headings of a file."""
    ids = set()
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            m = re.match(r"^#{1,6}\s+(.*?)\s*$", line)
            if m:
                text = re.sub(r"[`*]", "", m.group(1)).lower()
                ids.add(re.sub(r"[^a-z0-9 _-]", "", text).strip().replace(" ", "-"))
    return ids


problems = 0
checked = 0
for path in sorted(files):
    in_code = False
    with open(path, encoding="utf-8") as handle:
        for number, line in enumerate(handle, 1):
            if line.lstrip().startswith("```"):
                in_code = not in_code
            if in_code:
                continue
            line = re.sub(r"`[^`\n]*`", "", line)
            for m in re.finditer(r"\]\(([^)\s]*)\)", line):
                target = m.group(1)
                if target == "" or target.startswith(("http://", "https://", "mailto:")):
                    continue
                checked += 1
                file_part, _, fragment = target.partition("#")
                dest = path if file_part == "" else os.path.normpath(os.path.join(os.path.dirname(path), file_part))
                where = "%s:%d" % (os.path.relpath(path, ROOT), number)
                if not os.path.exists(dest):
                    print("BROKEN  %s  -> %s" % (where, target))
                    problems += 1
                elif fragment and dest.endswith(".md") and fragment not in anchors(dest):
                    print("ANCHOR  %s  -> %s" % (where, target))
                    problems += 1

print("%d markdown files, %d relative links checked, %d problems" % (len(files), checked, problems))
sys.exit(1 if problems else 0)
