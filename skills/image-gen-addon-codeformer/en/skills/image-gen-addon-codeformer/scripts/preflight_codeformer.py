"""Record CodeFormer as the face restoration tool in an existing image-gen preflight.json, with its strength.

WHY: image-gen records its own answers and knows nothing about this add-on. The add-on keeps
     its answer in the same file so later steps read one record.
HOW: run right after image-gen's preflight.py, and again whenever that record is rewritten. image-gen records the
     other tools of a combination (gfpgan when CodeFormer is the only one), this script records the whole answer.
     The answer is recorded only when face restoration can actually run.
"""
import argparse
import json
import re
import sys
from pathlib import Path

PREFLIGHT_FILENAME = "preflight.json"
CODEFORMER = "codeformer"
# WHY: these tools of image-gen redraw a face at a resolution the user chose, so their answer needs that record
RESOLUTION_TOOLS = ("precise", "graphic")
FACE_TOOLS = ("gfpgan", "sd15") + RESOLUTION_TOOLS + (CODEFORMER,)
# WHY: same notation as image-gen, a comma starts a tool to try when a defect remains, a plus applies a tool to the result before it
FACE_TOOL_JOINTS = "[,+]"
STRENGTHS = ["aggressive", "stepwise"]
EXIT_OK = 0
EXIT_QUERY_REQUIRED = 2


def strength_required(record):
    """Face restoration runs unless it is off, or unless it only runs on defects while stage 3 is skipped."""
    if record.get("subject") != "person":
        return False
    scope, postfix = record.get("face_scope"), record.get("postfix")
    return not (scope == "off" or (scope == "defect" and postfix == "bypass"))


def face_tool_answer(text):
    """CodeFormer alone, or a combination of tools that holds it."""
    answer = "".join(text.split())
    tools = re.split(FACE_TOOL_JOINTS, answer)
    if CODEFORMER not in tools or any(tool not in FACE_TOOLS for tool in tools):
        raise argparse.ArgumentTypeError("use codeformer, or join it with %s in order, such as gfpgan,codeformer"
                                         % ", ".join(tool for tool in FACE_TOOLS if tool != CODEFORMER))
    return answer


def main(argv=None):
    parser = argparse.ArgumentParser(description="record the CodeFormer strength answer")
    parser.add_argument("--out", required=True, help="output directory holding image-gen's preflight.json")
    parser.add_argument("--face-tool", dest="face_tool", type=face_tool_answer, default=CODEFORMER,
                        help="codeformer, or the whole combination in order, such as gfpgan,codeformer")
    parser.add_argument("--face-strength", dest="face_strength", choices=STRENGTHS)
    parser.add_argument("--user-reply", dest="user_reply", help="the user's reply, verbatim")
    args = parser.parse_args(argv)
    path = Path(args.out).expanduser() / PREFLIGHT_FILENAME
    if not path.is_file():
        sys.stderr.write("%s not found, run image-gen preflight.py first\n" % path)
        return EXIT_QUERY_REQUIRED
    record = json.loads(path.read_text(encoding="utf-8"))
    needed = strength_required(record)
    if needed and args.face_strength is None:
        sys.stderr.write("--face-strength is required: aggressive (start at w=0.0) or stepwise (0.5, 0.25, 0.0)\n")
        return EXIT_QUERY_REQUIRED
    if needed and not (args.user_reply or "").strip():
        sys.stderr.write("--user-reply is required, record the user's reply verbatim\n")
        return EXIT_QUERY_REQUIRED
    redrawing = [tool for tool in re.split(FACE_TOOL_JOINTS, args.face_tool) if tool in RESOLUTION_TOOLS]
    if needed and redrawing and not record.get("face_resolution"):
        sys.stderr.write("the combination uses %s, run image-gen preflight.py first with it in --face-tool "
                         "and its --face-resolution\n" % " and ".join(redrawing))
        return EXIT_QUERY_REQUIRED
    if needed:
        record["face_tool"] = args.face_tool
    record["codeformer_strength"] = args.face_strength if needed else None
    record["codeformer_user_reply"] = args.user_reply if needed else None
    path.write_text(json.dumps(record, ensure_ascii=False, indent=2), encoding="utf-8")
    print(json.dumps({"face_tool": record.get("face_tool"), "codeformer_strength": record["codeformer_strength"]}))
    return EXIT_OK


if __name__ == "__main__":
    sys.exit(main())
