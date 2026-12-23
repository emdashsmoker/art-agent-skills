"""Let gfpgan and facexlib load their weights on PyTorch releases that refuse legacy checkpoints by default.

WHY: torch.load reads with weights_only=True by default, and recent PyTorch refuses checkpoints
     saved in the legacy format that way. The GFPGAN weights and the face detection and face
     parsing weights of facexlib are in that format, so face restoration stops while loading them.
HOW: edits .py files inside the installed gfpgan and facexlib packages only, never other packages.
     Passes weights_only=False, the default these packages were written for, to torch.load calls
     that set no weights_only. The edit keys on line content and never on the torch version, so
     the script works on any version and a second run finds nothing to edit. Reinstalling gfpgan
     or facexlib restores the original files, so run it after every install, with the same Python
     that runs the skill. Prints every edited file.
"""
import common  # noqa: F401  (prints paths in any language on Windows)

import importlib.util
import sys
from pathlib import Path

PACKAGES = ("gfpgan", "facexlib")
LOAD_CALL = "torch.load("
LOAD_OPTION = "weights_only"
LOAD_SETTING = "weights_only=False"
# WHY: same meaning as EXIT_MISSING_DEPENDENCY in common.py, the failure table sends it back to installation
EXIT_MISSING_DEPENDENCY = 4
# WHY: surrogateescape writes back bytes that are not UTF-8 unchanged, newline="" keeps line endings
TEXT_OPTIONS = {"encoding": "utf-8", "errors": "surrogateescape", "newline": ""}


def package_directory(name):
    # WHY: find_spec locates the package without importing it, the import pulls in torch and more
    spec = importlib.util.find_spec(name)
    if spec is None or not spec.submodule_search_locations:
        sys.stderr.write("%s is not installed in this Python environment, see references/postprocess.md\n" % name)
        sys.exit(EXIT_MISSING_DEPENDENCY)
    return Path(list(spec.submodule_search_locations)[0])


def closing_parenthesis(text, opening):
    depth = 0
    for index in range(opening, len(text)):
        if text[index] == "(":
            depth += 1
        elif text[index] == ")":
            depth -= 1
            if depth == 0:
                return index
    return -1


def in_comment(text, position):
    line_start = text.rfind("\n", 0, position) + 1
    return "#" in text[line_start:position]


def set_load_option(text):
    """Add weights_only=False to every torch.load call that does not set weights_only."""
    pieces, position = [], 0
    found = text.find(LOAD_CALL)
    while found != -1:
        opening = found + len(LOAD_CALL) - 1
        closing = closing_parenthesis(text, opening)
        if closing == -1:
            break
        arguments = text[opening + 1:closing].rstrip()
        if arguments and LOAD_OPTION not in arguments and not in_comment(text, found):
            # WHY: the option goes right after the last argument, a trailing comma needs no other comma
            end = opening + 1 + len(arguments)
            separator = " " if arguments.endswith(",") else ", "
            pieces.append(text[position:end] + separator + LOAD_SETTING)
            position = end
        found = text.find(LOAD_CALL, closing)
    pieces.append(text[position:])
    return "".join(pieces)


def main():
    directories = [package_directory(name) for name in PACKAGES]
    patched = []
    for directory in directories:
        for path in sorted(directory.rglob("*.py")):
            with open(path, **TEXT_OPTIONS) as handle:
                text = handle.read()
            new_text = set_load_option(text)
            if new_text != text:
                with open(path, "w", **TEXT_OPTIONS) as handle:
                    handle.write(new_text)
                patched.append(str(path))
    print("patched %d file(s)" % len(patched))
    for item in patched:
        print(item)


if __name__ == "__main__":
    main()
