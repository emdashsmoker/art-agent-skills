"""Record the user's pre-generation answers, refuse when a required answer is missing.

WHY: an instruction alone can be skipped silently because generation still succeeds.
     Generation scripts require this record, so a skipped question shows up as exit code 2.
HOW: writes preflight.json into the output directory. Rerun it whenever an answer changes.
     An answer of auto is recorded with the value the agent decided and a one-line reason.
     Later steps read the *_resolved fields, which hold the value in force for both kinds of answer.
"""
import argparse
import enum
import json
import os
import re
import sys

from common import (CUSTOM, EXIT_OK, EXIT_QUERY_OR_ARGUMENT, GEN_SETTINGS, IMAGE_INPUT_MODES, IMAGE_TASK_PRESETS,
                    IMAGE_TASKS, INITIAL, PREFLIGHT_FILENAME, PRESET_METHODS, REGION, RESOLUTIONS, SOURCE_KEEPS, STYLE,
                    parse_gen_custom, parse_resolution_custom)

AUTO = "auto"
UNLIMITED = "unlimited"
WHOLE_NUMBER_HINT = "use a whole number of 1 or more"
AUTO_OR_WHOLE_NUMBER_HINT = "use auto or a whole number of 1 or more"
REGEN_SCALE_HINT = "use auto, unlimited, or a whole number of 1 or more"
SPARE_FINISH_DECISIONS = ["adopted", "all"]
FACE_TOOLS = ("gfpgan", "sd15", *PRESET_METHODS)
# Presets that place letters in an image, the text question goes only with them
TEXT_PRESETS = ("moss-image", "z-image-turbo", "flux2-klein-4b")
# A combination of face tools: a comma starts a tool to try when a defect remains, a plus applies a tool to the result before it
FACE_TOOL_JOINTS = "[,+]"
RESOLUTION_ITEMS = ("resolution", "face_resolution", "region_resolution")


class Subject(str, enum.Enum):
    PERSON = "person"                  # at least one person in the frame, any size
    PRECISE_OBJECT = "precise-object"  # no person, but an object whose part connections identify it
    OTHER = "other"


class Display(str, enum.Enum):
    AVAILABLE = "available"  # a file presentation tool, or a file system the user shares with the agent
    NONE = "none"            # the user cannot open images from this environment


CHOICES = {
    "enhance": ["none", "general", "flat"],
    "trim": ["off", "same", "free", "free-auto"],
    "postfix": ["auto", "bypass", "ask"],
    "face_scope": ["defect", "always", "off"],
    "face_resolution": list(RESOLUTIONS),
    "finger_inpaint": ["off", "on"],
    "toe_inpaint": ["off", "on"],
    "region_method": ["basic", *PRESET_METHODS],
    "region_resolution": list(RESOLUTIONS),
    "candidate_pick": ["auto", "user"],
    "spare_finish": SPARE_FINISH_DECISIONS + [AUTO],
    "upfront_workaround": ["off", "optimize", "max"],
    "gen_setting": list(GEN_SETTINGS),
    "resolution": list(RESOLUTIONS),
    "text_render": ["off", "on"],
}

QUERY_LABELS = {
    "enhance": "final upscaling (none, general, flat)",
    "trim": "edge trim (off, same = same ratio only, free = free ratio with preview, free-auto = free ratio chosen automatically)",
    "postfix": "defect post-processing (auto, bypass = seed and prompt changes only, ask = ask each time)",
    "face_scope": "face restoration scope (defect = only on face defects, always, off)",
    "face_tool": "face restoration tool (gfpgan = GFPGAN, sd15 = SD 1.5 inpainting, precise = the Precise preset, "
                 "graphic = the Graphic preset, or a "
                 "combination in the order the user gives: gfpgan,sd15 tries sd15 when a defect remains after gfpgan, "
                 "sd15+gfpgan applies gfpgan to the result of sd15)",
    "face_resolution": "resolution of face restoration with Precise or Graphic (optimized = tuned size, default = the training "
                       "resolution of the model, custom = the size the user names, given with "
                       "--face-resolution-custom)",
    "finger_inpaint": "finger and limb redrawing (off, on)",
    "toe_inpaint": "toe redrawing, the second letter of the same item (off, on, off when the user gives one letter)",
    "region_method": "region redrawing method for defects (basic = SD 1.5 inpainting, precise = the Precise preset, "
                     "graphic = the Graphic preset)",
    "region_resolution": "resolution of region redrawing with Precise or Graphic (optimized = tuned size, default = the training "
                         "resolution of the model, custom = the size the user names, given with "
                         "--region-resolution-custom)",
    "candidates": "candidate multiplier (a whole number of 1 or more, or auto)",
    "candidate_pick": "candidate pick (auto = the agent picks, user = the user picks from the contact sheet)",
    "spare_finish": "spare candidate finishing (adopted = adopted images only, all = every candidate, auto)",
    "upfront_workaround": "upfront workaround in the first prompt (off, optimize = staging that removes, hides, or "
                          "frames out defect-prone parts while the subject and scene stay, max = composition changes, element removal, "
                          "and subject replacement too)",
    "regen_scale": "regeneration limit multiplier, separate from the candidate multiplier "
                   "(a whole number of 1 or more, auto, or unlimited)",
    "gen_setting": "generation setting (optimized = tuned steps and 4-bit files, default = the model publisher's "
                   "default steps and 8-bit files, custom = values the user names, given with --gen-custom)",
    "resolution": "generation resolution (optimized = tuned size, default = the training resolution of the model, "
                  "custom = the size the user names, given with --resolution-custom)",
    "source_keep": "how much of the original to keep in a style change (source = the original first, balanced, "
                   "style = the new style first)",
    "text_render": "letters inside the image (off = the model leaves the places empty and code draws every text, on = the "
                   "model draws the letters, checked against the request)",
}

# WHY: these answers show images to the user and wait for a choice, which needs a way to display images
NEEDS_DISPLAY = {"trim": "free", "finger_inpaint": "on", "toe_inpaint": "on", "candidate_pick": "user"}


def whole_multiplier(text, hint=WHOLE_NUMBER_HINT):
    """A multiplier, chosen by the user or decided for auto: a whole number of 1 or more."""
    try:
        value = int(text)
    except ValueError:
        raise argparse.ArgumentTypeError(hint)
    if value < 1:
        raise argparse.ArgumentTypeError("the multiplier must be 1 or more")
    return value


def multiplier_answer(text):
    """The candidate multiplier answer: auto or a whole number of 1 or more."""
    if text == AUTO:
        return AUTO
    # WHY: name auto in the hint, so a mistyped auto answer gets fixed as auto and not recorded as a number
    return whole_multiplier(text, AUTO_OR_WHOLE_NUMBER_HINT)


def regen_scale_answer(text):
    """The regeneration limit multiplier answer: auto, unlimited, or a whole number of 1 or more."""
    if text in (AUTO, UNLIMITED):
        return text
    # WHY: name auto and unlimited in the hint, so a mistyped word answer gets fixed as that word
    return whole_multiplier(text, REGEN_SCALE_HINT)


def face_tools(answer):
    """The tools an answer uses, in order."""
    return re.split(FACE_TOOL_JOINTS, answer) if answer else []


def face_tool_answer(text):
    """The face restoration tool answer: one tool, or a combination joined with commas and pluses."""
    answer = "".join(text.split())
    unknown = [tool for tool in face_tools(answer) if tool not in FACE_TOOLS]
    if unknown or not answer:
        raise argparse.ArgumentTypeError("use %s, or join them in order such as gfpgan,sd15 or sd15+gfpgan"
                                         % ", ".join(FACE_TOOLS))
    return answer


def flag(name):
    return "--" + name.replace("_", "-")


def display_conflicts(args):
    """Answers that need the user to see images, given while no image can be shown."""
    if args.display != Display.NONE.value:
        return []
    return ["%s %s needs a way to show images, --display is none" % (flag(name), value)
            for name, value in NEEDS_DISPLAY.items() if getattr(args, name) == value]


def auto_problems(args, name):
    """An auto answer must carry the decided value and its reason, a fixed answer carries neither."""
    resolved, reason = getattr(args, name + "_resolved"), getattr(args, name + "_reason")
    if getattr(args, name) != AUTO:
        if resolved is not None or reason is not None:
            return ["%s-resolved and %s-reason go only with %s auto" % (flag(name), flag(name), flag(name))]
        return []
    problems = []
    if resolved is None:
        problems.append("%s auto needs %s-resolved, the value the agent decided" % (flag(name), flag(name)))
    if not (reason or "").strip():
        problems.append("%s auto needs %s-reason, a one-line reason for that value" % (flag(name), flag(name)))
    return problems


def resolved_value(args, name):
    """The value later steps act on: the decided value for auto, the answer itself otherwise."""
    answer = getattr(args, name)
    return getattr(args, name + "_resolved") if answer == AUTO else answer


def face_restoration_runs(args):
    """Restoration runs unless its scope is off, or it waits for a defect while stage 3 is skipped."""
    return args.face_scope != "off" and not (args.face_scope == "defect" and args.postfix == "bypass")


def required_items(args, multiplier):
    """Items the user must answer for this request."""
    # WHY: trimming cuts pixels away and most generation sizes stay below the target size, so enlargement
    #      loss happens in most requests, ask upscaling every time
    # WHY: cropping and ratio changes are a matter of taste, ask trimming every time
    # WHY: whether to spend time on extra candidates is a matter of taste, ask the multiplier every time
    # WHY: how much of the literal request to trade for fewer defects in the first prompt is a matter of taste,
    #      and buildings and machines break too, so ask the upfront workaround every time
    # WHY: how much time to spend regenerating while a defect remains is a matter of taste,
    #      so ask the regeneration limit multiplier every time, with no default
    # WHY: steps and weight precision trade waiting time for fidelity to the published model, and the
    #      affordable trade depends on this machine, so ask the generation setting every time
    # WHY: the generation resolution changes the composition and the waiting time, so every record holds it,
    #      the agent records optimized when the models in use have one resolution and the item is not asked
    items = ["enhance", "trim", "candidates", "upfront_workaround", "regen_scale", "gen_setting", "resolution"]
    face_scope = None
    if args.subject in (Subject.PERSON.value, Subject.PRECISE_OBJECT.value):
        items.append("postfix")
        # WHY: Precise redraws a distorted part better and takes minutes and gigabytes more, so the user weighs it
        if args.postfix != "bypass" and args.task != REGION:
            items.append("region_method")
            if args.region_method in PRESET_METHODS:
                items.append("region_resolution")
    if args.subject == Subject.PERSON.value:
        items.append("face_scope")
        face_scope = args.face_scope
        # WHY: GFPGAN keeps the features where they are, SD 1.5 inpainting and Precise redraw the face, and Precise takes
        #      minutes, so the user weighs the look against the time
        if face_restoration_runs(args):
            items.append("face_tool")
            if set(PRESET_METHODS) & set(face_tools(args.face_tool)):
                items.append("face_resolution")
        if args.postfix != "bypass":
            items += ["finger_inpaint", "toe_inpaint"]
    # WHY: how far a style change may leave the original is a matter of taste. The answer sets the strength of an
    #      initial image, a reference image has none, so the answer is asked only where it changes the result
    if args.task == STYLE and IMAGE_INPUT_MODES.get(args.preset) == INITIAL:
        items.append("source_keep")
    # WHY: letters drawn by a model stay unreliable and fixing them takes time, so the user decides who draws them
    if args.visible_text:
        items.append("text_render")
    # WHY: with one image per target there is nothing to pick from and no spare to finish
    if multiplier is not None and multiplier >= 2:
        if args.display == Display.AVAILABLE.value:
            items.append("candidate_pick")
        if args.enhance != "none" or face_scope == "always":
            items.append("spare_finish")
    return items


def custom_answer(text):
    """The custom values of the generation setting, checked here so a typo never reaches a long run."""
    try:
        return parse_gen_custom(text)
    except ValueError as error:
        raise argparse.ArgumentTypeError(str(error))


def custom_problems(args):
    """A named value goes with the answer custom of its item and only with it."""
    problems = []
    if args.gen_setting == CUSTOM and not args.gen_custom:
        problems.append("--gen-setting custom needs --gen-custom, the values the user named (for example steps=6)")
    if args.gen_setting != CUSTOM and args.gen_custom:
        problems.append("--gen-custom goes only with --gen-setting custom")
    for name in RESOLUTION_ITEMS:
        chosen, size = getattr(args, name), getattr(args, name + "_custom")
        if chosen == CUSTOM and not size:
            problems.append("%s custom needs %s-custom, the size the user named (for example 768)" % (flag(name), flag(name)))
        if chosen != CUSTOM and size:
            problems.append("%s-custom goes only with %s custom" % (flag(name), flag(name)))
    return problems


def task_problems(args):
    """An input image needs a preset that carries out its task, a region task also runs without one."""
    if args.task is None:
        return ["--source-keep goes only with --task %s" % STYLE] if args.source_keep else []
    suited = IMAGE_TASK_PRESETS[args.task]
    if args.preset is None and args.task != REGION:
        return ["--task %s needs --preset, one of %s" % (args.task, ", ".join(suited))]
    if args.preset is not None and args.preset not in suited:
        return ["%s does not carry out --task %s, it takes %s" % (args.preset, args.task, ", ".join(suited))]
    return []


def text_problems(args):
    """Letters in the image need a preset that can place them."""
    if args.visible_text and args.preset not in TEXT_PRESETS:
        return ["--visible-text needs --preset, one of %s" % ", ".join(TEXT_PRESETS)]
    return []


def resolution_custom_answer(text):
    """The custom generation resolution, checked here so a typo never reaches a long run."""
    try:
        return parse_resolution_custom(text)
    except ValueError as error:
        raise argparse.ArgumentTypeError(str(error))


def size_record(size):
    """The size as the record holds it, null when the user named none."""
    return dict(zip(("width", "height"), size)) if size else None


def parse_arguments(argv):
    parser = argparse.ArgumentParser(description="record pre-generation answers")
    parser.add_argument("--out", required=True, help="output directory that will hold preflight.json")
    parser.add_argument("--subject", required=True, choices=[s.value for s in Subject])
    parser.add_argument("--display", required=True, choices=[d.value for d in Display],
                        help="whether the user can see images from this environment, judged by the agent")
    parser.add_argument("--user-reply", dest="user_reply", help="the user's reply, verbatim")
    # WHY: the model question is conditional, but region_fix.py reads this preset to decide which generation setting a
    #      redraw follows, so a preset set without the question is recorded too
    parser.add_argument("--preset", help="preset that generates the image, also when the model question was not asked, "
                                         "may be omitted when Standard generates a request without an input image")
    parser.add_argument("--task", choices=IMAGE_TASKS, help="what to do with the input image, omit for a text request")
    parser.add_argument("--source-keep", dest="source_keep", choices=SOURCE_KEEPS,
                        help="with --task %s on Standard and High quality: how much of the original to keep" % STYLE)
    parser.add_argument("--visible-text", dest="visible_text", action="store_true",
                        help="the request needs letters inside the image, asks the text question")
    for name, values in CHOICES.items():
        parser.add_argument(flag(name), dest=name, choices=values)
    parser.add_argument("--face-tool", dest="face_tool", type=face_tool_answer,
                        help="face restoration tool: %s, or a combination such as gfpgan,sd15 or sd15+gfpgan" % ", ".join(FACE_TOOLS))
    parser.add_argument("--candidates", type=multiplier_answer, help="candidate multiplier: 1 or more, or auto")
    parser.add_argument("--candidates-resolved", dest="candidates_resolved", type=whole_multiplier,
                        help="with --candidates auto: the multiplier the agent decided")
    parser.add_argument("--candidates-reason", dest="candidates_reason",
                        help="with --candidates auto: one-line reason for the decided multiplier")
    parser.add_argument("--regen-scale", dest="regen_scale", type=regen_scale_answer,
                        help="regeneration limit multiplier: 1 or more, auto, or unlimited")
    # WHY: a whole number only, so auto never turns into unlimited, which drops the stop at the limit
    #      and has no time bound, so only the user can choose it
    parser.add_argument("--regen-scale-resolved", dest="regen_scale_resolved", type=whole_multiplier,
                        help="with --regen-scale auto: the multiplier the agent decided")
    parser.add_argument("--regen-scale-reason", dest="regen_scale_reason",
                        help="with --regen-scale auto: one-line reason for the decided multiplier")
    parser.add_argument("--gen-custom", dest="gen_custom", type=custom_answer,
                        help="with --gen-setting custom: key=value pairs of steps, guidance, dtype, quant, mmap, "
                             "text_encoder, step_lora")
    parser.add_argument("--resolution-custom", dest="resolution_custom", type=resolution_custom_answer,
                        help="with --resolution custom: the size the user named, one number or WxH")
    parser.add_argument("--face-resolution-custom", dest="face_resolution_custom", type=resolution_custom_answer,
                        help="with --face-resolution custom: the size the user named, one number or WxH")
    parser.add_argument("--region-resolution-custom", dest="region_resolution_custom", type=resolution_custom_answer,
                        help="with --region-resolution custom: the size the user named, one number or WxH")
    parser.add_argument("--spare-finish-resolved", dest="spare_finish_resolved", choices=SPARE_FINISH_DECISIONS,
                        help="with --spare-finish auto: the choice the agent decided")
    parser.add_argument("--spare-finish-reason", dest="spare_finish_reason",
                        help="with --spare-finish auto: one-line reason for the decided choice")
    return parser.parse_args(argv)


def refuse(header, lines):
    sys.stderr.write(header + "\n")
    for line in lines:
        sys.stderr.write("  %s\n" % line)
    return EXIT_QUERY_OR_ARGUMENT


def main(argv=None):
    args = parse_arguments(argv)
    conflicts = display_conflicts(args)
    if conflicts:
        return refuse("Answers that need images on screen, ask again without them:", conflicts)
    problems = task_problems(args)
    if problems:
        return refuse("The task of the input image does not fit, ask again and rerun:", problems)
    problems = text_problems(args)
    if problems:
        return refuse("The preset does not fit the letters in the image, ask again and rerun:", problems)
    problems = auto_problems(args, "candidates")
    if problems:
        return refuse("Incomplete candidate multiplier record:", problems)
    multiplier = resolved_value(args, "candidates")
    needed = required_items(args, multiplier)
    missing = [name for name in needed if getattr(args, name) is None]
    if missing:
        return refuse("Missing answers, ask the user and rerun:",
                      ["%s: %s" % (flag(name), QUERY_LABELS[name]) for name in missing])
    problems = auto_problems(args, "regen_scale")
    if problems:
        return refuse("Incomplete regeneration limit multiplier record:", problems)
    problems = custom_problems(args)
    if problems:
        return refuse("Incomplete generation setting or resolution record:", problems)
    spare_needed = "spare_finish" in needed
    problems = auto_problems(args, "spare_finish") if spare_needed else []
    if problems:
        return refuse("Incomplete spare candidate finishing record:", problems)
    if not (args.user_reply or "").strip():
        sys.stderr.write("--user-reply is required, record the user's reply verbatim\n")
        return EXIT_QUERY_OR_ARGUMENT
    record = {"subject": args.subject, "display": args.display, "preset": args.preset, "user_reply": args.user_reply}
    # WHY: items outside this request stay null so later steps never act on values nobody chose
    record.update({name: getattr(args, name) if name in needed else None for name in CHOICES})
    record.update({
        "face_tool": args.face_tool if "face_tool" in needed else None,
        "candidates": args.candidates,
        "candidates_resolved": multiplier,
        "candidates_reason": args.candidates_reason,
        "spare_finish_resolved": resolved_value(args, "spare_finish") if spare_needed else None,
        "spare_finish_reason": args.spare_finish_reason if spare_needed else None,
        "regen_scale": args.regen_scale,
        "regen_scale_resolved": resolved_value(args, "regen_scale"),
        "regen_scale_reason": args.regen_scale_reason,
        "gen_custom": args.gen_custom,
        "resolution_custom": size_record(args.resolution_custom),
        "face_resolution_custom": size_record(args.face_resolution_custom) if "face_resolution" in needed else None,
        "region_resolution_custom": size_record(args.region_resolution_custom) if "region_resolution" in needed else None,
    })
    # WHY: a text request keeps the record it always had
    if args.task:
        record.update({"task": args.task, "source_keep": args.source_keep if "source_keep" in needed else None})
    os.makedirs(args.out, exist_ok=True)
    with open(os.path.join(args.out, PREFLIGHT_FILENAME), "w", encoding="utf-8") as handle:
        json.dump(record, handle, ensure_ascii=False, indent=2)
    print(json.dumps(record, ensure_ascii=False))
    return EXIT_OK


if __name__ == "__main__":
    sys.exit(main())
