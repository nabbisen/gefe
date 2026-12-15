"""The configuration of the property tests: one file, the same text in every
package that has it (RFC 001).

A helper package that the crates share would be a dependency between them, so
each package holds a copy. This check holds that the copies are one text.

Standard library only.
"""
import pathlib

from workspace import load

NAME = pathlib.Path("src") / "property_config.rs"


def problems(root):
    packages, _ = load(root)
    copies = {}
    for name in sorted(packages):
        path = packages[name].directory / NAME
        if path.is_file():
            copies[name] = path.read_bytes()
    if len(set(copies.values())) <= 1:
        return []
    first = sorted(copies)[0]
    return ["%s/%s differs from the copy of %s" % (name, NAME.as_posix(), first)
            for name in sorted(copies) if copies[name] != copies[first]]
