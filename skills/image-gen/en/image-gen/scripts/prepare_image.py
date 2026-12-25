"""Save an upright, opaque copy of an input image for the tools that read a file as it is.

WHY: region_fix.py and grid_measure.py open a file with a plain RGB conversion, so a sideways phone photo stays
     sideways and transparent areas turn black. Box coordinates measured on this copy fit the copy that is redrawn.
HOW: the same cleaning the generation scripts apply to --image. The original file stays as it is.
"""
import argparse
import json
import os
import sys

from common import EXIT_QUERY_OR_ARGUMENT, EXIT_WRITE_FAILURE, fail, read_input_image


def main(argv=None):
    parser = argparse.ArgumentParser(description="save an upright, opaque PNG copy of an input image")
    parser.add_argument("in_path")
    parser.add_argument("out_path", help="PNG file path")
    args = parser.parse_args(argv)
    if not args.out_path.lower().endswith(".png"):
        fail(EXIT_QUERY_OR_ARGUMENT, "out_path must end with .png")
    if os.path.abspath(args.in_path) == os.path.abspath(args.out_path):
        fail(EXIT_QUERY_OR_ARGUMENT, "out_path must differ from the input path, the original stays as it is")
    image = read_input_image(args.in_path)
    try:
        os.makedirs(os.path.dirname(os.path.abspath(args.out_path)), exist_ok=True)
        image.save(args.out_path)
    except OSError as error:
        fail(EXIT_WRITE_FAILURE, "could not save %s (%s)" % (args.out_path, error))
    print(json.dumps({"path": args.out_path, "size": "%dx%d" % image.size}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
