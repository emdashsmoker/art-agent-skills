# art-agent-skills

Agent Skills that make creative pictures such as illustrations, paintings and photorealistic portraits. Every skill ships as a Korean original and an English translation.

일러스트, 회화, 실사풍 인물처럼 창작용 그림을 만드는 에이전트 스킬 모음입니다. 모든 스킬은 한국어 원본과 영어 번역본을 함께 제공합니다.

<p align="center">
<b>Diffusion-based · 확산 기반</b><br>
<a href="skills/image-gen/demo/"><img src="skills/image-gen/demo/thumbs/studio_monochrome.jpg" width="23.5%" alt="image-gen sample"></a>
<a href="skills/image-gen/demo/"><img src="skills/image-gen/demo/thumbs/rooftop_hoodie.jpg" width="23.5%" alt="image-gen sample"></a>
<a href="skills/image-gen/demo/"><img src="skills/image-gen/demo/thumbs/winter_street.jpg" width="23.5%" alt="image-gen sample"></a>
<a href="skills/image-gen/demo/"><img src="skills/image-gen/demo/thumbs/underpass_light.jpg" width="23.5%" alt="image-gen sample"></a>
<br>
<a href="skills/image-gen/demo/"><img src="skills/image-gen/demo/thumbs/fog_roadside.jpg" width="23.5%" alt="image-gen sample"></a>
<a href="skills/image-gen/demo/"><img src="skills/image-gen/demo/thumbs/tunnel_smoke.jpg" width="23.5%" alt="image-gen sample"></a>
<a href="skills/image-gen/demo/"><img src="skills/image-gen/demo/thumbs/snowy_windowsill.jpg" width="23.5%" alt="image-gen sample"></a>
<a href="skills/image-gen/demo/"><img src="skills/image-gen/demo/thumbs/birch_courtyard.jpg" width="23.5%" alt="image-gen sample"></a>
</p>

<p align="center">
<b>Non-diffusion-based · 비확산 기반</b><br>
<a href="skills/paper-stage/demo/"><img src="skills/paper-stage/demo/thumbs/muted_city_illust.jpg" width="23.5%" alt="paper-stage sample"></a>
<a href="skills/tableau-vivant/demo/"><img src="skills/tableau-vivant/demo/thumbs/muted_still.jpg" width="23.5%" alt="tableau-vivant sample"></a>
<a href="skills/cel-glow-atelier/demo/"><img src="skills/cel-glow-atelier/demo/thumbs/muted_establishing.jpg" width="23.5%" alt="cel-glow-atelier sample"></a>
<a href="skills/cel-glow-atelier/demo/"><img src="skills/cel-glow-atelier/demo/thumbs/muted_still_life.jpg" width="23.5%" alt="cel-glow-atelier sample"></a>
<br>
<a href="skills/clay-cel-canvas/demo/"><img src="skills/clay-cel-canvas/demo/thumbs/muted_still_life.jpg" width="23.5%" alt="clay-cel-canvas sample"></a>
<a href="skills/vinyl-cel/demo/"><img src="skills/vinyl-cel/demo/thumbs/muted_city_illust.jpg" width="23.5%" alt="vinyl-cel sample"></a>
<a href="skills/pastel-picturebook/demo/"><img src="skills/pastel-picturebook/demo/thumbs/kitchen_still_life_muted.jpg" width="23.5%" alt="pastel-picturebook sample"></a>
<a href="skills/flat-painterly/demo/"><img src="skills/flat-painterly/demo/thumbs/cel_muted_courtyard.jpg" width="23.5%" alt="flat-painterly sample"></a>
</p>

<details>
<summary>English</summary>

## Skills

### Diffusion-based

- [`image-gen`](skills/image-gen/): Generates images with local diffusion models on the CPU, then fixes defects with edge trimming, face restoration, region redrawing and upscaling. [Samples](skills/image-gen/demo/)
- [`image-gen-addon-codeformer`](skills/image-gen-addon-codeformer/): Add-on that brings CodeFormer into the face restoration step of `image-gen`. It is not compatible with `image-gen-lite`.
- [`image-gen-lite`](skills/image-gen-lite/): Lite edition of `image-gen`. Generates with the same local CPU presets and delivers the diffusion model's output as it is, without edge trimming, face restoration, region redrawing or upscaling.

### Non-diffusion

These skills finish a picture without diffusion models, following the principles of perspective, proportion, shading and color and the painting process written into each skill. Each skill takes its name from its painting style.

- [`cel-glow-atelier`](skills/cel-glow-atelier/): Computes all shading from one light vector for cel-shaded pictures with spreading rim light and bloom. [Samples](skills/cel-glow-atelier/demo/)
- [`clay-cel-canvas`](skills/clay-cel-canvas/): Sets volume and shadow on a 3-D clay mannequin, then lays 2-D cel color over it. [Samples](skills/clay-cel-canvas/demo/)
- [`dollhouse-maker`](skills/dollhouse-maker/): Sets smooth dolls with inflated silhouettes in a one-point-perspective model room, like a dollhouse with one wall open. [Samples](skills/dollhouse-maker/demo/)
- [`flat-painterly`](skills/flat-painterly/): Stages jointed mannequins and perspective boxes, then paints them with brushwork for a still-frame look. [Samples](skills/flat-painterly/demo/)
- [`geometric-illustration`](skills/geometric-illustration/): Builds forms from spheres and cones and draws them in hand-drawing order, with crisp ink silhouettes on calm navy tones. [Samples](skills/geometric-illustration/demo/)
- [`maquette-painter`](skills/maquette-painter/): Paints as if from a lit 3-D maquette, with clear form and cast shadows. [Samples](skills/maquette-painter/demo/)
- [`paper-stage`](skills/paper-stage/): Stacks and inflates curve-cut paper pieces into a paper stage with stage light and film grain. [Samples](skills/paper-stage/demo/)
- [`pastel-picturebook`](skills/pastel-picturebook/): Works through sketch, flat color, shading and inking for pastel picture-book art with clear colors, thin lines and tidy cel shading. [Samples](skills/pastel-picturebook/demo/)
- [`polygon-cel`](skills/polygon-cel/): Lays bold colored line art, two-tone cel shading and a calm muted palette over polygon forms built from formulas. [Samples](skills/polygon-cel/demo/)
- [`soft-diorama`](skills/soft-diorama/): Uses swelling ribbon lines, crescent cel shadows and soft volume for pictures like small stage sets. [Samples](skills/soft-diorama/demo/)
- [`tableau-vivant`](skills/tableau-vivant/): Poses a parametric human body on a 3-D stage and paints it as a still scene with held-breath poses and stage light. [Samples](skills/tableau-vivant/demo/)
- [`vinyl-cel`](skills/vinyl-cel/): Lights forms made of spheres, ellipsoids and distance functions from a depth map for round, smooth, vinyl-figure cel art. [Samples](skills/vinyl-cel/demo/)

### Experimental

The skills below are experimental. Results may be unstable or not reproducible, and a skill may not work in every environment.

- [`image-gen-addon-boost`](skills/image-gen-addon-boost/): Add-on that runs the generation, face restoration, region redrawing and upscaling of `image-gen` and the generation of `image-gen-lite` as a Rust executable to cut CPU time. It builds the bundled source on first use, which requires the Rust build tool (cargo) and a C compiler.
- [`image-gen-addon-polish`](skills/image-gen-addon-polish/): Add-on that makes the people in `image-gen` and `image-gen-lite` pictures more expressive.

## Installation

A category plugin is a zip file that installs the skills of one category together. It works in harnesses (programs that run a model as an agent) that follow the [Agent Plugins](https://agent-plugins.org/specification) standard and in Claude. Install individual skills when you need only some of them or when your harness does not support plugins.

### Category plugins

| Category | Full | Lite | Full and lite |
|---|---|---|---|
| Diffusion-based | [Download](plugins/diffusion-based/art-agent-skills-diffusion-based-en-plugin.zip?raw=true) | [Download](plugins/diffusion-based/art-agent-skills-diffusion-based-lite-en-plugin.zip?raw=true) | [Download](plugins/diffusion-based/art-agent-skills-diffusion-based-all-en-plugin.zip?raw=true) |
| Non-diffusion | [Download](plugins/non-diffusion/art-agent-skills-non-diffusion-en-plugin.zip?raw=true) | None | None |
| Experimental | [Download](plugins/experimental/art-agent-skills-experimental-en-plugin.zip?raw=true) | None | None |

- The full plugin holds the skills without `-lite` in their names. In the Diffusion-based category, choose it to fix defects after generation.
- The lite plugin holds the `-lite` skills. Choose it to receive the diffusion model's output as it is. The plugin leaves out `image-gen-addon-codeformer`, which works only with `image-gen`.
- The "Full and lite" plugin holds every skill in the category. An agent can run either edition for the same request, so state in your request which skill you want.
- "None" marks a category without `-lite` skills. The full plugin of that category holds every skill in the category.
- The Experimental plugin holds add-ons for `image-gen` and `image-gen-lite`. Install it together with a Diffusion-based plugin.
- Choose one plugin for each category you need. The plugin installs all of its skills, so skip individual installation.
- The links in the table download the English editions. The same table in the Korean section of this page links to the Korean editions.
- The SHA-256 checksums are in `SHA256SUMS.txt` in each category folder of [`plugins/`](plugins/).

### Individual skills

Each skill folder holds the install packages, a checksum file, the plugin folders and, for some skills, sample pictures.

```
skills/<skill-name>/
├── <skill-name>-ko.skill         Korean skill package
├── <skill-name>-en.skill         English skill package
├── <skill-name>-ko-plugin.zip    Korean plugin package
├── <skill-name>-en-plugin.zip    English plugin package
├── SHA256SUMS.txt                SHA-256 checksums of the packages
├── ko/                           Korean plugin folder (skill in ko/skills/<skill-name>/)
├── en/                           English plugin folder (skill in en/skills/<skill-name>/)
└── demo/                         sample pictures (some skills)
```

- A `.skill` file is a zip archive of the skill folder. Where only `.zip` uploads are accepted, rename the extension to `.zip`.
- A `-plugin.zip` file installs the skill in harnesses that support plugins.
- The `.skill` file and the `-plugin.zip` file hold the same skill, so install only one of them.
- To install from a folder, download this repository and copy `en/skills/<skill-name>/` into your harness's skills folder. For the Korean edition, copy `ko/skills/<skill-name>/`.

### Before you install

- The Korean and English editions of a skill share one skill name, so install only one of them.
- On claude.ai with access to outside addresses such as GitHub and Hugging Face blocked, or on a closed network, the skills cannot install their dependencies at run time. In that case, use [`offline-deps-builder`](https://github.com/emdashsmoker/biz-agent-skills/tree/main/skills/offline-deps-builder) in an environment with network access to build a dependency skill that holds the required files. Then load the dependency skill together with the original skill. Dependencies of a gigabyte or more, such as the `image-gen` model files, far exceed the skill upload limit and are hard to fit in a dependency skill.

## Updates

Changes are recorded in [CHANGELOG.md](CHANGELOG.md).

## Limitations

- Testing used the latest versions of Claude Opus and Claude Fable. Results may differ with other models and environments.
- Testing did not cover every edge case, and some skills have had limited testing.
- Some skills may duplicate functions of other skills.
- The model uses the examples bundled in each skill as a reference for edge cases, so results may come out close to those examples or the demos.
- For results that do not resemble them, add an instruction such as `Do not make it similar to the examples or demos in the skill.` to your request.
- Every skill needs a code execution environment and network access.
- The skills use many tokens because the model reads long reference files and the images it renders over several rounds of checking.
- `image-gen` and `image-gen-lite` download several gigabytes of model files on first use and generate on the CPU, so each image takes time. A supported GPU (NVIDIA, AMD, Intel, Apple Silicon) makes generation faster.

## Disclaimer

The skills come as they are, without any warranty. Correct operation in every environment is not guaranteed. The end user bears responsibility for using the skills and their output. The people in the `image-gen` demo images are fictional and generated by a model.

## License

[GPL-3.0-or-later](LICENSE). Copyright (C) 2026 Em Dash Smoker.

Each skill carries its own `LICENSE` and notice files. Under the output exception, the pictures you make with a skill are free of GPL terms. The sample pictures in the `demo/` folders are licensed under [CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/).

The models that `image-gen` and `image-gen-lite` download keep their own licenses, listed in `references/components.md` of `image-gen` and in `NOTICE.md` of `image-gen-lite`. CreativeML OpenRAIL-M and OpenRAIL++-M restrict how the models and their output may be used. CodeFormer, which `image-gen-addon-codeformer` loads, is under the S-Lab License 1.0 and allows non-commercial use only. `image-gen-addon-boost` uses the same model files as `image-gen` and `image-gen-lite`. The CLIP tokenizer merge table bundled with it is under the MIT License, listed in its `NOTICE.md`. `image-gen-addon-polish` contains instructions only and uses the models of `image-gen` and `image-gen-lite`.

</details>

<details>
<summary>한국어</summary>

## 스킬 목록

### 확산 모델 기반

- [`image-gen`](skills/image-gen/): 로컬 확산 모델을 CPU로 실행해 이미지를 생성하고 가장자리 정리, 얼굴 복원, 부분 다시 그리기, 업스케일로 결함을 보정합니다. [예시](skills/image-gen/demo/)
- [`image-gen-addon-codeformer`](skills/image-gen-addon-codeformer/): `image-gen`의 얼굴 복원 단계에 CodeFormer를 추가하는 애드온입니다. `image-gen-lite`와는 호환되지 않습니다.
- [`image-gen-lite`](skills/image-gen-lite/): `image-gen`의 경량판입니다. 같은 로컬 CPU 프리셋으로 이미지를 생성하고 가장자리 정리, 얼굴 복원, 부분 다시 그리기, 업스케일 없이 확산 모델의 결과를 그대로 전달합니다.

### 비확산 모델 기반

원근, 비례, 명암, 색채 같은 조형 원리와 그리는 과정을 담은 스킬 지침에 따라 확산 모델 없이 그림을 완성합니다. 스킬 이름은 각 스킬의 화풍에서 따왔습니다.

- [`cel-glow-atelier`](skills/cel-glow-atelier/): 빛 벡터 하나로 모든 명암을 계산해 림라이트와 블룸이 번지는 셀 셰이딩 그림을 그립니다. [예시](skills/cel-glow-atelier/demo/)
- [`clay-cel-canvas`](skills/clay-cel-canvas/): 3D 점토 마네킹으로 양감과 그림자를 설정한 뒤 2D 셀 채색을 입힙니다. [예시](skills/clay-cel-canvas/demo/)
- [`dollhouse-maker`](skills/dollhouse-maker/): 실루엣을 부풀린 매끈한 인형과 1점 투시 모형 방으로 벽 한 면을 연 인형의 집 같은 그림을 만듭니다. [예시](skills/dollhouse-maker/demo/)
- [`flat-painterly`](skills/flat-painterly/): 관절 마네킹과 원근 상자로 무대를 구성한 뒤 붓질로 채색해 정지 화면 같은 회화풍 그림을 만듭니다. [예시](skills/flat-painterly/demo/)
- [`geometric-illustration`](skills/geometric-illustration/): 구와 원뿔로 형태를 구성한 뒤 손그림 순서대로 그려 선명한 잉크 실루엣과 차분한 남색 톤의 그림을 만듭니다. [예시](skills/geometric-illustration/demo/)
- [`maquette-painter`](skills/maquette-painter/): 조명을 비춘 3D 마케트를 참고해 채색하듯 형태와 그림자가 분명한 그림을 그립니다. [예시](skills/maquette-painter/demo/)
- [`paper-stage`](skills/paper-stage/): 곡선으로 오린 종이 조각을 앞뒤로 겹치고 부풀려 무대 조명과 필름 그레인이 있는 종이 무대 그림을 만듭니다. [예시](skills/paper-stage/demo/)
- [`pastel-picturebook`](skills/pastel-picturebook/): 밑그림, 밑색, 명암, 선화 공정을 거쳐 맑은 색, 가는 선, 단정한 셀 명암의 파스텔 그림책 그림을 그립니다. [예시](skills/pastel-picturebook/demo/)
- [`polygon-cel`](skills/polygon-cel/): 수식으로 만든 다각형 형태에 굵은 색 선화, 투톤 셀 명암, 차분한 저채도 색을 입힙니다. [예시](skills/polygon-cel/demo/)
- [`soft-diorama`](skills/soft-diorama/): 굵기가 변하는 리본 선, 초승달 모양 셀 그림자, 부드러운 양감으로 작은 무대 세트 같은 그림을 만듭니다. [예시](skills/soft-diorama/demo/)
- [`tableau-vivant`](skills/tableau-vivant/): 매개변수 인체를 3D 무대에 배치한 뒤 채색해 숨을 멈춘 듯한 포즈와 무대 조명의 정지 장면을 만듭니다. [예시](skills/tableau-vivant/demo/)
- [`vinyl-cel`](skills/vinyl-cel/): 구, 타원체, 거리 함수로 만든 형태를 깊이 맵으로 조명해 둥글고 매끈한 비닐 피규어 같은 셀 그림을 그립니다. [예시](skills/vinyl-cel/demo/)

### 실험적 스킬

아래 스킬은 실험적입니다. 결과물이 재현되지 않거나 불안정할 수 있고, 실행 환경에 따라 작동하지 않을 수 있습니다.

- [`image-gen-addon-boost`](skills/image-gen-addon-boost/): `image-gen`의 생성, 얼굴 복원, 부분 다시 그리기, 업스케일과 `image-gen-lite`의 생성을 Rust 실행 파일로 실행해 CPU 소요 시간을 줄이는 애드온입니다. 첫 사용 때 동봉된 소스를 빌드하므로 Rust 빌드 도구(cargo)와 C 컴파일러가 필요합니다.
- [`image-gen-addon-polish`](skills/image-gen-addon-polish/): `image-gen`과 `image-gen-lite`로 그리는 인물의 표현력을 높이는 애드온입니다.

## 설치

카테고리 플러그인은 한 카테고리의 스킬을 함께 설치하는 zip 파일입니다. [Agent Plugins](https://agent-plugins.org/specification) 표준을 따르는 하네스(모델을 에이전트로 실행하는 프로그램)와 Claude에서 사용할 수 있습니다. 일부 스킬만 필요하거나 하네스가 플러그인을 지원하지 않으면 개별 스킬을 설치합니다.

### 카테고리 플러그인

| 카테고리 | 본판 | 경량판 | 본판과 경량판 |
|---|---|---|---|
| 확산 모델 기반 | [내려받기](plugins/diffusion-based/art-agent-skills-diffusion-based-ko-plugin.zip?raw=true) | [내려받기](plugins/diffusion-based/art-agent-skills-diffusion-based-lite-ko-plugin.zip?raw=true) | [내려받기](plugins/diffusion-based/art-agent-skills-diffusion-based-all-ko-plugin.zip?raw=true) |
| 비확산 모델 기반 | [내려받기](plugins/non-diffusion/art-agent-skills-non-diffusion-ko-plugin.zip?raw=true) | 없음 | 없음 |
| 실험적 스킬 | [내려받기](plugins/experimental/art-agent-skills-experimental-ko-plugin.zip?raw=true) | 없음 | 없음 |

- 본판 플러그인에는 이름에 `-lite`가 없는 스킬이 들어 있습니다. 확산 모델 기반 카테고리에서 생성 후 결함까지 보정하려면 이 플러그인을 선택합니다.
- 경량판 플러그인에는 `-lite` 스킬이 들어 있습니다. 확산 모델의 결과를 그대로 받으려면 이 플러그인을 선택합니다. `image-gen`에만 적용되는 `image-gen-addon-codeformer`는 제외되어 있습니다.
- "본판과 경량판" 플러그인에는 카테고리의 모든 스킬이 들어 있습니다. 에이전트가 같은 요청에 본판과 경량판 중 어느 쪽이든 실행할 수 있으므로 요청할 때 원하는 스킬의 이름을 기재합니다.
- "없음"은 `-lite` 스킬이 없는 카테고리를 나타냅니다. 해당 카테고리의 모든 스킬은 본판 플러그인에 들어 있습니다.
- 실험적 스킬 플러그인에는 `image-gen`과 `image-gen-lite`의 애드온이 들어 있습니다. 확산 모델 기반 플러그인과 함께 설치해야 합니다.
- 필요한 카테고리마다 플러그인을 하나씩 선택합니다. 플러그인 하나로 그 안의 스킬이 모두 설치되므로 개별 설치는 생략합니다.
- 표의 링크는 한국어판 파일로 연결됩니다. 영어판 링크는 이 페이지 영어 부분의 같은 표에 있습니다.
- SHA-256 체크섬은 [`plugins/`](plugins/)의 카테고리 폴더별 `SHA256SUMS.txt`에 있습니다.

### 개별 스킬

스킬 폴더마다 설치용 패키지, 체크섬 파일, 플러그인 폴더가 들어 있습니다. 일부 스킬 폴더에는 예시 그림도 있습니다.

```
skills/스킬명/
├── 스킬명-ko.skill         한국어판 스킬 패키지
├── 스킬명-en.skill         영어판 스킬 패키지
├── 스킬명-ko-plugin.zip    한국어판 플러그인 패키지
├── 스킬명-en-plugin.zip    영어판 플러그인 패키지
├── SHA256SUMS.txt          설치용 패키지 SHA-256 체크섬
├── ko/                     한국어판 플러그인 폴더 (스킬은 ko/skills/스킬명/에 위치)
├── en/                     영어판 플러그인 폴더 (스킬은 en/skills/스킬명/에 위치)
└── demo/                   예시 그림 (일부 스킬)
```

- `.skill` 파일은 스킬 폴더를 묶은 zip 파일입니다. `.zip` 파일만 올릴 수 있는 환경에서는 확장자를 `.zip`으로 변경해 업로드합니다.
- `-plugin.zip` 파일은 플러그인을 지원하는 하네스에 스킬을 설치할 때 사용합니다.
- `.skill` 파일과 `-plugin.zip` 파일에는 같은 스킬이 들어 있으므로 하나만 설치해야 합니다.
- 폴더로 설치하려면 이 저장소를 내려받아 `ko/skills/스킬명/` 폴더를 하네스의 스킬 폴더에 복사합니다. 영어판은 `en/skills/스킬명/` 폴더를 복사합니다.

### 설치 전 확인 사항

- 한국어판과 영어판은 스킬 이름이 같으므로 둘 중 하나만 설치합니다.
- GitHub, Hugging Face 등 외부 주소에 대한 접근이 차단된 claude.ai 환경이나 폐쇄망에서는 스킬이 실행 중에 의존성을 설치할 수 없습니다. 이 경우 네트워크를 사용할 수 있는 환경에서 [`offline-deps-builder`](https://github.com/emdashsmoker/biz-agent-skills/tree/main/skills/offline-deps-builder)로 필요한 파일을 포함한 의존성 스킬을 사전에 생성합니다. 생성한 의존성 스킬은 원래 스킬과 함께 로드합니다. 다만 `image-gen`의 모델 파일처럼 GB 단위의 의존성은 스킬 업로드 한도를 크게 넘어서 의존성 스킬에 포함하기 어렵습니다.

## 업데이트

변경 내역은 [CHANGELOG.md](CHANGELOG.md)에 기록합니다.

## 한계

- 테스트는 Claude Opus와 Claude Fable의 최신 버전에서 진행했습니다. 다른 모델과 실행 환경에서는 결과가 달라질 수 있습니다.
- 모든 예외 상황을 테스트하지는 못했습니다. 일부 스킬은 테스트가 충분하지 않습니다.
- 일부 스킬은 기능이 중복될 수 있습니다.
- 모델은 예외 상황을 처리할 때 스킬에 들어 있는 예제를 기준 자료로 참고합니다. 따라서 결과물이 예제나 데모와 비슷해질 수 있습니다.
- 예제를 닮지 않은 결과물이 필요하면 요청할 때 `스킬에 들어 있는 예제나 데모와 비슷하게 만들지 마세요` 같은 제외 지시를 함께 기재하기를 권장합니다.
- 모든 스킬은 코드 실행 환경과 네트워크 연결이 있어야 작동합니다.
- 스킬을 실행하면 토큰이 많이 소모됩니다. 모델이 긴 참고 문서와 여러 차례 렌더링한 확인용 그림을 읽기 때문입니다.
- `image-gen`과 `image-gen-lite`는 처음 실행할 때 수 GB의 모델 파일을 내려받습니다. CPU로 생성하므로 이미지 한 장을 만드는 데 시간이 걸립니다. 지원하는 GPU(NVIDIA, AMD, Intel, Apple Silicon)를 사용하면 더 빠르게 생성할 수 있습니다.

## 면책 고지

이 저장소의 스킬은 어떠한 보증 없이 있는 그대로 제공합니다. 모든 환경에서 정상 작동을 보장하지 않습니다. 스킬 사용과 결과물에 대한 책임은 최종 사용자에게 있습니다. `image-gen` 예시 그림의 인물은 모델이 생성한 가상 인물입니다.

## 라이선스

[GPL-3.0-or-later](LICENSE)를 따릅니다. Copyright (C) 2026 Em Dash Smoker.

스킬마다 `LICENSE`와 고지 파일이 들어 있습니다. 출력물 예외 조항에 따라 스킬로 그린 그림은 GPL 조건 없이 사용할 수 있습니다. `demo/` 폴더의 예시 그림은 [CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/deed.ko)을 따릅니다.

`image-gen`과 `image-gen-lite`가 내려받는 모델은 각자의 라이선스를 따릅니다. 모델별 라이선스는 `image-gen`의 `references/components.md`와 `image-gen-lite`의 `NOTICE.md`에 정리되어 있습니다. CreativeML OpenRAIL-M과 OpenRAIL++-M은 모델과 생성물의 사용 범위를 제한합니다. `image-gen-addon-codeformer`가 불러오는 CodeFormer는 비상업적 용도만 허용하는 S-Lab License 1.0을 따릅니다. `image-gen-addon-boost`는 `image-gen`, `image-gen-lite`와 같은 모델 파일을 사용합니다. 이 애드온에 동봉된 CLIP 토크나이저 병합표는 MIT 라이선스를 따르며 라이선스 전문은 애드온의 `NOTICE.md`에 있습니다. `image-gen-addon-polish`는 지침으로만 구성되며 `image-gen`, `image-gen-lite`의 모델을 사용합니다.

</details>

## References

Thanks to the developers and contributors of these projects.

이 프로젝트들의 개발자와 기여자분들께 감사드립니다.

- [DreamShaper 8 LCM](https://huggingface.co/Lykon/dreamshaper-8-lcm)
- [SDXS-512-DreamShaper](https://huggingface.co/IDKiro/sdxs-512-dreamshaper)
- [tiny-sd](https://huggingface.co/segmind/tiny-sd)
- [FLUX.2 [klein] 4B](https://huggingface.co/black-forest-labs/FLUX.2-klein-4B)
- [FLUX.2 [klein] 4B GGUF](https://huggingface.co/unsloth/FLUX.2-klein-4B-GGUF)
- [Z-Image Turbo](https://huggingface.co/Tongyi-MAI/Z-Image-Turbo)
- [Z-Image Turbo GGUF](https://huggingface.co/leejet/Z-Image-Turbo-GGUF)
- [Qwen3-4B](https://huggingface.co/Qwen/Qwen3-4B)
- [Qwen3-4B GGUF](https://huggingface.co/unsloth/Qwen3-4B-GGUF)
- [Stable Diffusion 1.5 Inpainting](https://huggingface.co/stable-diffusion-v1-5/stable-diffusion-inpainting)
- [LCM-LoRA SD 1.5](https://huggingface.co/latent-consistency/lcm-lora-sdv1-5)
- [stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp)
- [Real-ESRGAN](https://github.com/xinntao/Real-ESRGAN)
- [GFPGAN](https://github.com/TencentARC/GFPGAN)
- [facexlib](https://github.com/xinntao/facexlib)
- [CodeFormer](https://github.com/sczhou/CodeFormer)
- [CLIP](https://github.com/openai/CLIP)
- [Anny](https://github.com/naver/anny)
- [skia-python](https://github.com/kyamagu/skia-python)
