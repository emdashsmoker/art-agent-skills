"""Fit the installed codeformer package to PyTorch releases that removed or changed what it uses.

WHY: PyTorch removed torch.jit.script, and codeformer decorates swish with it, so importing
     codeformer stops with an AttributeError. The decorator only compiles swish with TorchScript,
     swish returns the same values without it.
     torch.load reads with weights_only=True by default, and recent PyTorch refuses checkpoints
     saved in the legacy format that way. The face detection and face parsing weights that
     codeformer downloads are in that format, so face restoration stops while loading them.
HOW: edits .py files inside the installed codeformer package only, never other packages.
     Deletes lines that hold the decorator alone, and passes weights_only=False, the default
     codeformer was written for, to torch.load calls that set no weights_only. Both edits key on
     line content and never on the torch version, so the script works on any version and a second
     run finds nothing to edit. Reinstalling codeformer-pip restores the original files, so run it
     after every install, with the same Python that runs the skill. Prints every edited file.
"""
import importlib.util
import re
import sys
from pathlib import Path

# WHY: Windows prints in the legacy code page, and a path in another language then ends the script with an error
sys.stdout.reconfigure(encoding="utf-8")
PACKAGE = "codeformer"
DECORATOR = "@torch.jit.script"
# WHY: \b leaves names such as script_if_tracing alone, they still exist in PyTorch
SCRIPT_USE = re.compile(r"torch\.jit\.script\b")
LOAD_CALL = "torch.load("
LOAD_OPTION = "weights_only"
LOAD_SETTING = "weights_only=False"
# WHY: same meaning as image-gen's exit codes, so its failure table applies to this add-on too
EXIT_MISSING_DEPENDENCY = 4
# WHY: surrogateescape writes back bytes that are not UTF-8 unchanged, newline="" keeps line endings
TEXT_OPTIONS = {"encoding": "utf-8", "errors": "surrogateescape", "newline": ""}


def package_directory():
    # WHY: find_spec locates the package without importing it, the import fails or downloads weights
    spec = importlib.util.find_spec(PACKAGE)
    if spec is None or not spec.submodule_search_locations:
        sys.stderr.write("codeformer-pip is not installed in this Python environment, see the installation section of SKILL.md\n")
        sys.exit(EXIT_MISSING_DEPENDENCY)
    return Path(list(spec.submodule_search_locations)[0])


def drop_decorator(text):
    return "".join(line for line in text.splitlines(keepends=True) if line.strip() != DECORATOR)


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


def other_script_uses(path, text):
    return ["%s:%d: %s" % (path, number, line.strip())
            for number, line in enumerate(text.splitlines(), 1) if SCRIPT_USE.search(line)]


def main():
    patched, left_uses = [], []
    for path in sorted(package_directory().rglob("*.py")):
        with open(path, **TEXT_OPTIONS) as handle:
            text = handle.read()
        new_text = set_load_option(drop_decorator(text))
        if new_text != text:
            with open(path, "w", **TEXT_OPTIONS) as handle:
                handle.write(new_text)
            patched.append(str(path))
        left_uses += other_script_uses(path, new_text)
    print("patched %d file(s)" % len(patched))
    for item in patched:
        print(item)
    # WHY: a call such as torch.jit.script(module) needs another fix, it is listed for a person to review
    for item in left_uses:
        sys.stderr.write("torch.jit.script left unchanged: %s\n" % item)


if __name__ == "__main__":
    main()
