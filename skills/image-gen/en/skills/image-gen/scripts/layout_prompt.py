"""Turn a layout draft into the prompt of a MOSS-Image run at a given size.

WHY: the model reads pixel coordinates from the centre of the canvas, so the boxes must match the size that is generated.
     The size follows the resolution answer and the ratio of the draft, so the boxes are scaled here and a draft stays
     valid when the resolution changes.
HOW: the draft uses top-left pixel boxes on its own canvas. compile_prompt.py, the published converter, checks the draft
     and writes the form the model was trained on. generate_sdcpp.py --layout calls this module. Run it directly to get
     the prompt as a file for another program:
         python layout_prompt.py draft.json prompt.txt --size 768x432
"""
import argparse
import json
import sys
from pathlib import Path

from common import EXIT_QUERY_OR_ARGUMENT, fail, parse_resolution_custom
from compile_prompt import compile_prompt


def read_draft(path):
    try:
        draft = json.loads(Path(path).read_text(encoding="utf-8"))
        # WHY: checks every field and box on the canvas of the draft, so a message names the numbers the user wrote
        compile_prompt(draft)
    except (OSError, ValueError) as error:
        fail(EXIT_QUERY_OR_ARGUMENT, "layout draft %s: %s" % (path, error))
    if "items" not in draft:
        fail(EXIT_QUERY_OR_ARGUMENT, "layout draft %s has no items, give a plain caption as the prompt" % path)
    return draft


def prompt_at(draft, size):
    """The model prompt of the draft with every box scaled from its canvas to the generation size."""
    canvas = (draft["width"], draft["height"])
    # WHY: multiplying before dividing keeps a box that ends at the edge of the canvas exactly at the edge, a rounded scale
    #      factor can push it past the edge, which the converter refuses
    items = [dict(item, bbox=[edge * size[index % 2] / canvas[index % 2] for index, edge in enumerate(item["bbox"])])
             for item in draft["items"]]
    return compile_prompt(dict(draft, width=size[0], height=size[1], items=items))


def main():
    parser = argparse.ArgumentParser(description="layout draft to MOSS-Image prompt")
    parser.add_argument("draft", help="layout draft JSON")
    parser.add_argument("out_path", help="text file for the prompt")
    parser.add_argument("--size", required=True, type=parse_resolution_custom, help="generation size, WxH")
    args = parser.parse_args()
    Path(args.out_path).write_text(prompt_at(read_draft(args.draft), args.size), encoding="utf-8")
    print(args.out_path)
    return 0


if __name__ == "__main__":
    sys.exit(main())
