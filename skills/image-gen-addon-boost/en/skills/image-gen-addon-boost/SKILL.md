---
name: image-gen-addon-boost
description: "Experimental add-on that runs the image generation, face restoration, region redrawing, and final upscaling of image-gen and image-gen-lite as a Rust executable to cut CPU time. Results may be unstable or not reproducible, and it may not work in every environment. If installed, it builds the bundled source on first use, compares its estimated times with those of the original Python scripts, and adds an acceleration method item (delegated optimization, full replacement, free answer) to the pre-generation questions. Whenever image-gen or image-gen-lite generates, edits, or corrects an image and this add-on is installed, always load it together with that skill. Also use it when the user mentions 'boost', 'Rust acceleration', 'faster image generation', or 'generation is slow'. It does not function without the original skill. references/commands.md covers the Rust command options, when to run the original scripts, result records, and model files. Read it before choosing how to run each feature."
license: GPL-3.0-or-later with an output exception. Terms in LICENSE and NOTICE.md
compatibility: "Requires the Rust build tool (cargo) and a C compiler (Xcode Command Line Tools on macOS). Uses the network to build and to download models."
---

# image-gen add-on: Rust acceleration

> This English edition is a translation of the Korean original. Its behavior may differ from what the original intends.

> This add-on is experimental. Even with the same settings, results may be unstable or not reproducible, and the add-on may not work in every runtime environment.

This add-on runs the image generation, face restoration, region redrawing, and final upscaling of image-gen and image-gen-lite as a Rust executable. The Rust executable does all of its computation on the CPU. For each feature, the add-on compares the estimated times of the original script and the Rust executable and shortens the run by choosing the runner with the shorter estimate. The Rust executable is built from the bundled source on first use.

Follow the procedures, questions, check criteria, and defect handling of the original skill as they are. Apply the procedures below to the choice of the runner for each feature and to running the Rust commands.

## Terms

| Term | Meaning |
|---|---|
| Original skill | The image-gen or image-gen-lite skill loaded together with this add-on |
| Original script | A Python script in the scripts folder of the original skill |
| Rust executable | The program `image-gen-boost`, built from the rust folder of this add-on |
| Runner | The program that runs one feature: either the original script or the Rust executable |
| Result record | The JSON line a Rust command writes to standard output for each result file |
| Disposable environment | A runtime environment that is discarded when the session ends |
| Persistent environment | A runtime environment that persists after the session (a personal desktop, a container environment that stays in use while a service is maintained, and the like) |

## Accelerated features

| Feature | Original script | Rust command |
|---|---|---|
| Image generation (with an input image as well) | generate.py, generate_sdcpp.py | `gen` |
| Face restoration with GFPGAN | face_fix.py | `face` |
| Region redrawing (basic method, Precise, Graphic) | region_fix.py | `inpaint` |
| Final upscaling | finalize.py | `upscale` |

- With image-gen-lite, image generation is the feature to accelerate.
- Run the steps that are not in the table (setup, recording answers, measuring coordinates, edge trimming, contact sheets, converting a layout draft, the text overlay, and the like) with the original scripts.
- Run face restoration that uses region_fix.py with the same Rust command as region redrawing (`inpaint`).
- Run face restoration tools that are not in the table with the procedures and scripts of the skill that provides them.
- GPU acceleration belongs to the original scripts. The original skill calculates the estimated time of each preset for the device the estimate assumes (`device`), so the comparison reflects it. In an environment where the original script runs on the GPU a preset whose `device` is the CPU, decide that preset by the same rule as a feature without an original estimate.

## Workflow

1. Build: if there is no Rust executable or if its version differs from that of the bundled source, build the source by the criteria in the build section.
2. Speed measurement: after the environment check of the original skill, measure the estimated times of the Rust executable and compare them with those of the original skill for each feature.
3. Acceleration method question: add the acceleration method item to the pre-generation questions of the original skill.
4. Choosing the runner: decide the runner of each feature by the answer on the acceleration method and report it before generating.
5. Running the Rust commands: follow the procedures of the original skill and run the features assigned to the Rust executable with the Rust commands.
6. Delivery: add the runner of each feature to the reproduction details of the original skill.

## Command notation

- `RS` is the Rust executable: `~/.cache/image-gen-boost/bin/image-gen-boost` on Linux and macOS, `%USERPROFILE%\.cache\image-gen-boost\bin\image-gen-boost.exe` on Windows.
- Replace `rust/` with the path of the rust folder inside this add-on's folder. `PY` and `scripts/` follow the notation of the original skill.
- The cache folder of the add-on is `~/.cache/image-gen-boost`. It stores the Rust executable, the intermediate build files, and the converted model files. Models are stored in the cache folder of the original skill.

## Build

Skip the build when the version that `RS --version` prints equals `version` in `rust/Cargo.toml`. If the version differs or the command fails, decide by the type of the runtime environment whether to build and how to install the build tools.

| Type | When to build | How to install the build tools (cargo, a C compiler) |
|---|---|---|
| Persistent environment | Build, and reuse the result from the next conversation on | Install them for the user account after the user gives permission |
| Disposable environment | Build if the original estimates of this request add up to more than the build time (including the install of the tools) | Announce the tools in one line and install them |

- As in the setup section of the original skill, the type depends on whether the environment is discarded when the session ends. If it is hard to tell, apply the criteria of a persistent environment.
- In a disposable environment, complete the environment check of the original skill first and compare the original estimates with the build time, because the Rust executable is discarded with the session and every session adds the build time. Compare again if the request grows in the same conversation. If the user asked for Rust acceleration directly, build without the comparison.
- If the build is skipped or is not feasible, give the reason in one line and proceed with the procedures of the original skill. In that case, leave the acceleration method item out of the questions.

The build takes several minutes, including the download of the dependencies and the compilation, so announce it in one line before starting.

```
cargo install --locked --path rust/ --root ~/.cache/image-gen-boost --target-dir ~/.cache/image-gen-boost/build
```

- On Windows, give both folders as paths under `%USERPROFILE%\.cache\image-gen-boost`.
- The build uses every CPU core, so run it at a different time from the speed measurement and from generation. If commands have a time limit, build in the background and wait for the end of the build by the background execution rules of the original skill.
- The Rust executable goes to the bin folder of `--root`, the intermediate files to `--target-dir`, and the source of the dependencies to the cargo folder (`~/.cargo` by default).
- After the build, confirm with `RS --version` that the executable runs, and compare `arch` in `RS probe` with the architecture of the CPU (`aarch64` and `arm64` are the same architecture). If they differ, build again with Rust tools that match the CPU. For example, an x86_64 executable goes through the translation of Rosetta 2 on Apple Silicon, which slows it down.
- The folder of intermediate files (`build`) shortens the next build. Delete it by the cache deletion criteria of the original skill.
- If cargo is not in the PATH, first check the usual install locations (`~/.cargo/bin`, the folder where a package manager puts executables, and the like) and add the folder that contains cargo to the PATH of the build command. The shell of the agent and the user's terminal may have different PATHs.
- If cargo is not installed, install it as the official Rust install guide (https://www.rust-lang.org/tools/install) describes. In a persistent environment, keep the existing development tools, and change shell configuration files after the user gives permission.
- If a build error comes from a missing tool (a C compiler and the like) or an old Rust version, install or update the tool by the criteria in the table above. On macOS, the C compiler is part of the Xcode Command Line Tools. If the install needs administrator rights or approval on the screen, explain the steps to the user and build again after the install.
- If permission to install is hard to obtain in a persistent environment (in an automated run and the like), proceed with the procedures of the original skill.

## Speed measurement

Run the command below after the environment check of the original skill (`probe.py --estimate` for image-gen, `generate.py --check` for image-gen-lite) has finished. The two measurements affect each other's speed, so run them one at a time. Measure once per conversation and use the result for later requests.

```
RS probe
```

`RS probe` measures the computing speed of the runtime environment for a few seconds without model files and prints one JSON object. Like the original skill, it calculates the estimated time by dividing the workload of each feature by the measured speed.

| Value | Meaning |
|---|---|
| `estimate.seconds_per_image` | Estimated seconds per image by preset and generation setting (at the optimized resolution) |
| `estimate.seconds_per_task` | Estimated seconds of face restoration (`face`), region redrawing with the basic method (`inpaint_basic`), with Precise (`inpaint_precise`), and with Graphic (`inpaint_graphic`), and final upscaling (`upscale`) |
| `fits_memory` | Whether the precise, high-quality, and graphic presets fit memory |
| `native_bf16` | Whether the standard, light, and flat presets and the basic method of region redrawing are computed in bfloat16. This applies on Linux with a CPU that supports Intel AMX |
| `arch` | Architecture of the Rust executable |

- Run generation with the original script for a preset and generation setting whose `fits_memory` is false.
- The Rust estimate of the graphic preset exists for the optimized setting only, because the Rust executable generates with the graphic preset only in the setting with the step LoRA. Run the default setting of the graphic preset with the original script.
- For each feature, the comparison consists of the original estimate, the Rust estimate, and the runner with the shorter estimate. The original estimate is the value in `seconds_per_image` of the original skill's environment check whose preset and generation setting match those of the Rust estimate.
- The two estimates cover the same range. For Standard, Light, and Flat it is the time per image without model loading, and for Precise, High quality, and Graphic it is the time per image with model loading and reading the prompt.
- The two estimates are approximations calculated from different measurements, so compare again after a run by the actual time rule in the section on choosing the runner.
- The original skill gives no estimate for face restoration, region redrawing with the basic method, or final upscaling. In the comparison of these features, state the Rust estimate together with the device that runs the original script (`torch_device`).
- face_fix.py is accelerated on NVIDIA and AMD GPUs. If `torch_device` is `mps` (Apple GPU) or `xpu` (Intel GPU), state the CPU as the device of face restoration with GFPGAN.
- The original estimate of region redrawing with Precise or Graphic is the one the original skill calculates for the region redrawing method item.
- Use the comparison at the optimized resolution for other generation resolutions as well, and compare again with the actual times after a run. To report a Rust estimate at another resolution, calculate in code the approximation that multiplies the Rust estimate by `time_scale` from the original skill's environment check.
- For generation with a custom step count, run for example `RS probe --preset dreamshaper-8-lcm --steps 8` and read the Rust estimate from `estimate.custom_estimate`.
- Report estimates as the original skill reports time estimates. After a run, replace the estimate with the actual time obtained as the result record section of references/commands.md describes.

## Acceleration method question

Add the acceleration method item to the pre-generation questions of the original skill and receive the answer in the same message. Number it after the last original item and follow the question format of the original skill.

- In the item description, state the comparison of each accelerated feature that this request can run, one line per feature. If the model choice item is in the same question, state the comparison of every offered model in the generation setting the original skill recommends for that model.
- The recommended choice is delegated optimization, because it uses the runner with the shorter estimate for each feature. Include delegated optimization in the recommended combination of the original skill for delegated answers ("you decide" and the like) as well.
- If the user already named the acceleration method in the request, leave the item out of the questions and report the named method in one line before generating.
- Later requests in the same conversation reuse the first answer. If the user changes the answer, follow the changed one.
- With image-gen, record the answer as part of the verbatim text in `--user-reply` of `preflight.py`.

Question example (when the original items run up to 13):

> 14. [Acceleration method] Decides which features the Rust executable runs. The Rust executable computes on the CPU. The times below are estimates calculated from a measurement of this runtime environment's computing speed over a few seconds.
>    Standard (DreamShaper 8 LCM), default setting: original script about 35 seconds, Rust executable about 20 seconds
>    Precise (FLUX.2 klein 4B), optimized setting: original script about 5 minutes 40 seconds, Rust executable about 3 minutes
>    Graphic (MOSS-Image), optimized setting: original script about 8 minutes, Rust executable about 1 minute 20 seconds
>    Final upscaling: no estimate for the original script (runs on the CPU), Rust executable about 15 seconds
>    a) Delegated optimization (recommended): for each feature, I choose the runner with the shorter estimate and tell you before generating. After a run, I compare again with the actual times
>    b) Full replacement: every feature the Rust executable supports runs on the Rust executable
>    c) Free answer: name the runner of each feature (example: 14-c generation with Rust, final upscaling with the original)

The times in the example illustrate the format only. Use the measured estimates in actual questions.

## Choosing the runner

Read references/commands.md before choosing the runner. It contains the Rust command options that match the arguments of the original scripts, the conditions for running the original script, the result record, and the sizes of the model files.

When the answer arrives, decide the runner of each feature, and before generation starts report the runner of each feature and the basis in one line. Proceed right after the report.

| Answer | Runner |
|---|---|
| Delegated optimization | Decide each feature by the rules below |
| Full replacement | Run every accelerated feature with the Rust executable |
| Free answer | Use the runner the user named for each named feature, and decide the features the user did not mention by the rules of delegated optimization |

With delegated optimization, decide the runner of each feature by the rules below. When the rules point to different runners, apply them in the order of user condition, actual time, and estimated time.

- (Estimated time) For a feature with both estimates, use the runner with the shorter one.
- (Feature without an original estimate) Use the original script if the original script runs on a GPU, and the Rust executable if it runs on the CPU. There is no original estimate to compare, so the device serves as the basis. Identify the device as the section on speed measurement describes.
- (Small difference) If the estimates differ by no more than their margin of error, use the runner that needs fewer model downloads and dependency installs.
- (Actual time) After a run, use the actual time from the result record of the Rust command or from the output JSON of the original script in place of the estimate. The values to use as the actual time are in the result record section of references/commands.md. If both runners have an actual time, compare the actual times. If only one has it, compare it with the estimate of the other runner. If the outcome changes, switch the runner from the next request on and report the change in one line.
- (User condition) If the user set a condition such as working time, disk use, or reproducing a specific result, use the runner that meets it.

Apply the rules below together with every answer.

- Run a task that meets a condition in the section on when to run the original script of references/commands.md with the original script, and give the reason in one line.
- Generate the candidates and regenerations of one request with the same runner. With the same prompt and seed, the two runners give a similar composition with different fine details, which changes the conditions for comparing candidates and for reproducing a seed.
- By the model lock rules of the original skill, keep the model, the generation setting, and the generation resolution the user selected, whichever runner is used.

## Running the Rust commands

- With image-gen, complete the pre-generation questions and the answer record of the original skill first, whichever runner is used. The Rust executable does not read the answer record, so give the generation setting, the generation resolution, and the final upscaling choice of the record as command options. With image-gen-lite, give the generation setting and the generation resolution decided in the pre-generation questions as command options.
- For a post-processing feature assigned to the Rust executable, skip the install of the matching post-processing dependencies of the original skill, because the Rust executable works without them.
- For the features that download files from GitHub (face restoration, final upscaling), apply the GitHub repository attachment procedure of the original skill to the same repositories before the first run.
- The fields of the result record have the same names as in the output JSON of the original scripts, and `runtime` is recorded as `rust`. Read the save location, the seed, and the time from the result record.
- After a run, compare `gen_setting`, `steps`, `generation_size`, and `working_size` in the result record with the generation setting, the generation resolution, and the final upscaling choice you gave as command options. If a value differs, correct the options and run again. The Rust executable does not read the answer record, so a missing option goes straight into the result.
- Progress is written to standard error in the form `step 2/4`. If the estimate is long, use background execution and a log as the original skill describes.
- The rules of the original skill for running processes apply to the Rust commands as well.
- Checks, defect handling, candidate adoption, and delivery follow the procedures of the original skill as they are. Add the runner of each feature and `dtype` or `quant` of the result record to the reproduction details.

## Model files

The Rust executable reads the same model files as the original skill from the cache folder of the original skill and downloads them to the same place. Both runners use the same files, so each model is downloaded only once.

- (Download notice) Before each run that downloads a model neither runner has yet, compare the size in references/commands.md with the free disk space and report the download size. Check the free disk space by running `RS probe` again right before the download and reading `free_disk_gb`, and keep the first measurement for the estimates.
- (Management) List and delete models by the cache management procedure and the deletion criteria of the original skill.
- (Removal) If the user asks to remove the add-on, delete the whole cache folder of the add-on after the user confirms. If the environment variable `IMAGE_GEN_BOOST_HOME` is set, also delete the `converted` folder in the folder it names. Models stay in the cache folder of the original skill. Keep the build tools, because other programs may use them, and explain how to remove them.

## Failures

| Symptom | Action |
|---|---|
| cargo is not found | First check the install locations as the build section describes, and then apply the install criteria for each type |
| The build fails | Find the cause of the error and solve it by the install criteria for each type in the build section. If it is hard to solve, proceed with the procedures of the original skill |
| Exit code 2 (option error) | Correct the options by the error message and `RS {command} --help` |
| Exit code 1 with a message about a failed or interrupted download or low disk space | Check the network or the free disk space and run the same command again. The download resumes from the point where it was interrupted |
| Exit code 1 with a message to split the area | Split the box by the box splitting procedure of the original skill and run the Rust command again |
| Exit code 1 with any other message | Run the same task with the original script, and tell the user that the runner of that feature changed to the original script, with the error message. Generate later candidates and regenerations with the original script and state the runner of each image in the reproduction details |
| A low memory warning, or the process is terminated | Clean up leftover processes and run the same task with the original script. If the original script also runs out of memory, follow the original skill's response to a memory shortage |
| The actual time is much longer than the estimate | Check whether another process is running at the same time. If it is long even when run alone, apply the actual time rule in the section on choosing the runner |
