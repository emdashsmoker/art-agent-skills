# Rust 명령 사용법

표에 없는 옵션은 `RS {명령} --help`로 확인한다.

## 이미지 생성

```
RS gen --prompt "a brass compass on a desk, watercolor illustration, plain background" --out ./outputs --name compass
RS gen --prompt "a lighthouse on a rocky coast at sunrise, watercolor illustration" --out ./outputs --name banner --width 1024 --height 576 --anchor-y 0.4 --gen-setting default --working-size
RS gen "an adult woman in a black coat standing on a city street at night, photorealistic" --out ./outputs/street.png --preset flux2-klein-4b --ratio 3:4 --seed 42 > ./outputs/street.log 2>&1
RS gen "A photorealistic photo of a bakery storefront. A wooden sign above the door reads \"BREAD & COFFEE\" in white serif letters." --out ./outputs/bakery.png --preset moss-image --ratio 3:4 --seed 42

# 레이아웃 초안: 원본 스킬의 layout_prompt.py로 프롬프트 파일을 만든 뒤 같은 생성 크기로 실행
PY scripts/layout_prompt.py ./outputs/diagram_layout.json ./outputs/diagram_prompt.txt --size 688x384
RS gen --prompt-file ./outputs/diagram_prompt.txt --out ./outputs/diagram.png --preset moss-image --resolution custom --gen-size 688x384 --ratio 16:9 --seed 42
```

| 원본 스크립트의 인자와 답변 기록 | Rust 명령의 옵션 |
|---|---|
| `--prompt` 또는 첫 위치 인자의 프롬프트 | `--prompt` 또는 첫 위치 인자 |
| `--out`, `--name`, `--format`, `--overwrite`, `--preset`, `--seed`, `--count`, `--width`와 `--height`, `--anchor-x`, `--anchor-y`, `--image`, `--strength`, `--threads` | 같은 이름의 옵션 |
| generate_sdcpp.py의 출력 파일 경로(둘째 위치 인자) | `--out {파일 경로}` |
| generate_sdcpp.py의 `--ratio` | `--ratio` |
| `--layout`(그래픽 프리셋의 레이아웃 초안) | layout_prompt.py로 변환한 프롬프트 파일을 `--prompt-file`로 지정 |
| 생성 설정(image-gen은 답변 기록의 `gen_setting`, image-gen-lite는 `--gen-setting`) | `--gen-setting optimized`, `default`, `custom` 중 하나 |
| 직접 입력의 `steps`, `guidance`, `quant`, `text_encoder` | `--steps`, `--guidance`, `--quant`, `--text-encoder` |
| 직접 입력의 `dtype=fp32` | `--precision f32` |
| 그래픽 프리셋 직접 입력의 스텝 LoRA 사용(`step_lora=on`, image-gen-lite는 `--step-lora on`) | 지정하지 않음. 스텝 수는 `--steps`로 지정 |
| 생성 해상도(답변 기록의 `resolution`, image-gen-lite는 `--resolution`) | `--resolution optimized`, `default`, `custom` 중 하나 |
| 직접 입력한 생성 크기(답변 기록의 `resolution_custom`, image-gen-lite는 `--resolution-size`) | `--resolution-custom 768` 또는 `--resolution-custom 1024x576` |
| 화질 보정 선택(image-gen 답변 기록의 `enhance`가 `none` 이외의 값) | `--working-size` 추가 |
| 원본 유지 정도(답변 기록의 `source_keep`, image-gen-lite는 `--source-keep`) | `--source-keep` |
| `--task`, `--device cpu`, `--dtype auto`, `--dtype bf16`, image-gen-lite의 `--text-render` | 지정하지 않음 |

- 생성 설정과 생성 해상도를 지정하지 않으면 Rust 명령은 최적화 설정과 최적화 해상도로 생성한다. image-gen에서는 위 예시의 명령에도 답변 기록의 생성 설정과 생성 해상도를 실행할 때마다 지정한다.
- `--working-size`는 결과를 확대 없이 목표 비율만 맞춘 작업 크기로 저장한다. image-gen의 generate.py도 화질 보정 선택 요청의 결과를 같은 크기로 저장한다.
- 파일 이름은 원본 스크립트와 같은 규칙으로 정해진다. 한 장이면 `--name`의 이름으로, 여러 장이면 뒤에 `-01`부터 번호를 붙여 저장한다. `--name`을 지정하지 않으면 `image`를 사용한다. `--out`에 이미지 파일 경로를 지정하면 그 폴더와 이름을 사용한다.
- 입력 이미지의 작업 유형은 원본 스킬의 절차에서 정한다. Rust 명령은 `--image`가 있으면 작업 유형 옵션 없이 프리셋별 입력 이미지 처리 방식으로 생성한다. `--image`는 표준, 정밀, 고품질, 그래픽 프리셋에서 사용한다.
- bfloat16 계산은 Intel AMX 지원 CPU와 리눅스의 조합에서 자동으로 적용된다. Apple Silicon 등 그 밖의 실행 환경에서는 32비트로 계산한다.
- 표준, 경량, 플랫 프리셋에서 Rust 명령은 77토큰을 초과하는 프롬프트를 나누어 끝까지 읽는다. 두 실행 도구가 프롬프트의 같은 범위를 반영하도록 프롬프트는 원본 스킬의 길이 기준으로 작성한다.
- 그래픽 프리셋은 `--preset moss-image`로 지정한다. Rust 실행 파일은 그래픽 프리셋을 스텝 LoRA를 적용한 설정(1-8스텝, guidance 1)으로 생성하고, 생성 크기에 따른 스텝 수는 원본 스크립트와 같다.
- 레이아웃 초안은 원본 스킬의 layout_prompt.py로 프롬프트 파일로 변환하고 `--prompt-file`로 지정한다. layout_prompt.py의 `--size`에는 원본 스킬의 환경 점검이 초안의 비율로 계산한 그래픽 프리셋의 생성 크기를 지정하고, Rust 명령에도 같은 크기를 `--resolution custom --gen-size`와 초안의 비율(`--ratio`)로 지정한다. 상자 좌표가 생성 크기에 맞춰 변환되기 때문이다. 실행 뒤에는 결과 기록의 `generation_size`를 그 크기와 대조한다.
- 글자 덮어쓰기는 원본 스킬의 text_overlay.py로 실행한다.

## 얼굴 복원

```
RS face in.png out_face.png
RS face in.png out_face.png --keep 212,40,286,130
```

- 인자는 face_fix.py와 같다. 결과 기록의 `faces`와 `detections`는 face_fix.py의 출력 JSON과 형식이 같다.
- 4배 결과물 복원도 같은 명령에 4배 결과물을 입력해 실행한다.

## 부위 다시 그리기

```
RS inpaint in.png out_region.png "thin gold metal sunglasses frame, photorealistic" --box 387,173,460,267 --seed 42
RS inpaint in.png out_region.png "white cotton t-shirt sleeve fabric covering the upper arm, photorealistic" --box 313,260,377,347 --seed 42 --strength 1.0
RS inpaint in.png out_region.png "Repair the raised hand. Draw one natural human hand with five digits." --box 450,150,503,243 --seed 42 --method precise
RS inpaint in.png out_region.png "Write \"FRESH BREAD\" on the wooden sign in white serif letters. Keep everything else unchanged." --box 96,60,352,200 --seed 42 --method graphic
```

| region_fix.py의 인자와 답변 기록 | Rust 명령의 옵션 |
|---|---|
| 입력 경로, 출력 경로 | 첫째와 둘째 위치 인자 |
| 상자(셋째 위치 인자) | `--box X0,Y0,X1,Y1` |
| 프롬프트(넷째 위치 인자) | 셋째 위치 인자 |
| seed(다섯째 위치 인자) | `--seed` |
| 강도(여섯째 위치 인자) | `--strength` |
| `--count`, `--sharpen` | 같은 이름의 옵션 |
| `--preset flux2-klein-4b` | `--method precise` |
| `--preset moss-image` | `--method graphic` |
| 정밀과 그래픽의 해상도(답변 기록의 `region_resolution`, 얼굴 상자는 `face_resolution`) | `--resolution optimized` 또는 `default`, 직접 입력한 크기는 `--gen-size 768` |
| 정밀의 생성 설정(생성에도 정밀을 사용한 요청의 답변 기록) | 최적화 설정이면 지정하지 않음, 기본값 설정이면 `--quant q8`, 직접 입력이면 해당 `--quant`와 `--steps` |
| 그래픽의 생성 설정 | 지정하지 않음 |

- region_fix.py의 `--face`는 얼굴 상자에 적용할 해상도를 선택하는 인자이므로 Rust 명령에서는 위 표의 해상도 옵션으로 지정한다.
- Rust 명령의 `--face gfpgan`은 다시 그린 영역 안의 얼굴에 GFPGAN을 이어서 적용한다. SD 1.5 인페인팅 뒤에 GFPGAN을 이어서 적용하는 조합에서 두 단계를 한 번에 실행할 때 사용한다.
- 상자가 이미지의 짧은 변보다 길면 Rust 명령은 영역을 나누어 실행하라는 오류 문구와 함께 종료 코드 1로 중단된다. 원본 스킬의 상자 분할 절차를 따른다.

## 화질 보정

```
RS upscale adopted.png final.png --mode general --size 1024x576 --x4-out adopted_x4.png
```

| finalize.py의 인자와 답변 기록 | Rust 명령의 옵션 |
|---|---|
| 입력 경로, 출력 경로, `--size`, `--anchor-x`, `--anchor-y`, `--x4-out`, `--threads` | 같은 이름의 옵션 |
| 보정 방식(답변 기록의 `enhance`) | `--mode general` 또는 `--mode flat` |

- `--size`와 `--mode`는 실행할 때마다 지정한다. Rust 명령은 `--size`가 없으면 입력의 4배 크기로 저장하고 `--mode`가 없으면 general을 적용한다.

## 원본 스크립트 실행 조건

| 조건 | 이유 |
|---|---|
| 사용자가 GPU 실행을 조건으로 제시한 기능 | Rust 실행 파일은 CPU로만 계산한다 |
| 그래픽 프리셋의 기본값 설정과 스텝 LoRA를 사용하지 않는 직접 입력 | Rust 실행 파일은 그래픽 프리셋을 스텝 LoRA를 적용한 설정으로만 생성한다 |
| 직접 입력의 `mmap=off` | Rust 실행 파일에 대응하는 옵션이 없다 |
| finalize.py의 `--x4-in`(4배 결과물을 목표 크기로 축소) | 연산 시간이 짧은 단계이며 Rust 명령에 대응하는 옵션이 없다 |
| `RS probe`의 `fits_memory`가 false인 설정 | Rust 실행 파일은 메모리 부족을 경고만 하고 실행하므로 속도가 크게 저하될 수 있다 |

## 결과 기록

Rust 명령은 결과 파일마다 JSON 한 줄을 표준 출력에 기록한다. 진행 상황과 경고는 표준 오류에 기록한다.

| 명령 | 항목 |
|---|---|
| `gen` | `path`, `prompt`, `seed`, `preset`, `gen_setting`, `steps`, `guidance`, `resolution`, `generation_size`, `size`, `working_size`, `seconds`, `load_seconds`(첫 장), 표준, 경량, 플랫은 `dtype`, 정밀, 고품질, 그래픽은 `quant`와 `text_encoder`, 입력 이미지가 있으면 `input_image`와 `strength` |
| `face` | `path`, `faces`, `detections`, `seconds` |
| `inpaint` | `path`, `box`, `method`, `seed`, `size`, `seconds` |
| `upscale` | `path`, `mode`, `size`, `x4_path`, `seconds` |

- 모든 기록에 `runtime`(`rust`)과 `device`(`cpu`)가 포함된다.
- `gen`의 `seconds`는 그 장을 생성하고 저장한 시간이다. `load_seconds`는 모델 적재 시간이며 정밀, 고품질, 그래픽에서는 프롬프트 해석 시간을 포함한다. 세 프리셋의 실제 시간을 원본 스크립트의 `seconds`와 비교할 때는 결과 기록의 `seconds`와 `load_seconds`를 코드로 더해 사용한다.
- 표준, 경량, 플랫 프리셋은 모델 파일을 첫 장의 생성 중에 디스크에서 읽으므로 첫 장의 `seconds`가 둘째 장보다 길다. 실제 시간의 비교에는 둘째 장 이후의 값을 우선 사용한다.
- 모델을 내려받는 첫 실행에서는 `gen`의 `load_seconds`와 `inpaint`, `face`, `upscale`의 `seconds`에 모델 내려받기 시간이 포함된다. 실제 시간의 비교에는 내려받기가 없는 실행의 값을 사용한다.
- `gen_setting`과 `resolution`은 스텝 수나 생성 크기를 직접 지정하면 `custom`으로 기록된다.

## 모델 파일

Rust 실행 파일은 원본 스킬과 같은 모델 파일을 사용하고 원본 스킬의 캐시 폴더에 원본 스킬과 같은 위치로 저장한다. 원본 스크립트나 Rust 실행 파일이 이미 내려받은 파일은 다시 내려받지 않는다. 모델 파일의 배포처와 라이선스는 원본 스킬의 문서(image-gen은 references/components.md, image-gen-lite는 NOTICE.md)에 있다.

| 프리셋 또는 기능 | 내려받기 용량 |
|---|---|
| 표준(`dreamshaper-8-lcm`) | 약 4.3GB |
| 경량(`sdxs`) | 약 1.8GB |
| 플랫(`tiny-sd`) | 약 1.1GB |
| 정밀(`flux2-klein-4b`) | 최적화 설정 약 5.1GB, 기본값 설정 약 8.8GB |
| 고품질(`z-image-turbo`) | 최적화 설정 약 6.4GB, 기본값 설정 약 11.0GB |
| 그래픽(`moss-image`) | 약 10.6GB, 입력 이미지를 사용하면 약 1.5GB 추가 |
| 기본 방식의 부위 다시 그리기 | 약 2.3GB |
| 얼굴 복원 | 약 0.5GB |
| 화질 보정 | 0.1GB 미만 |

- 정밀과 고품질은 양자화 수준이 같으면 텍스트 인코더(4비트 약 2.5GB, 8비트 약 4.3GB)를 함께 사용한다. 부위 다시 그리기의 정밀은 정밀 프리셋의 파일을 사용한다. 부위 다시 그리기의 그래픽은 그래픽 프리셋의 파일과 입력 이미지용 파일을 사용한다. 정밀과 그래픽은 VAE(약 0.2GB)를 함께 사용한다.
- 저장 위치는 원본 스킬과 같은 규칙(`IMAGE_GEN_HOME`, `IMAGE_GEN_LITE_HOME`, `HF_HUB_CACHE`, `HF_HOME`)으로 정해진다. image-gen과 image-gen-lite의 캐시 폴더가 모두 있으면 Rust 실행 파일은 image-gen의 캐시 폴더에 내려받고 image-gen-lite의 모델 폴더에 하드 링크로 연결한다. 두 폴더의 디스크가 다르면 연결을 생략한다.
- Hugging Face 파일은 모델 폴더에서 huggingface_hub이 고정 버전의 파일을 찾는 위치(`snapshots/{버전}/{경로}`)에 저장된다. 내려받은 파일은 SHA-256을 대조한 뒤 사용한다.
- 원본 스크립트는 표준, 경량, 플랫, 기본 방식의 부위 다시 그리기 모델을 저장소의 최신 버전으로 요청한다. 저장소가 갱신되어 최신 버전이 Rust 실행 파일의 고정 버전과 달라지면 원본 스크립트는 최신 버전의 파일을 내려받는다.
- 플랫 프리셋은 PyTorch 형식 파일을 첫 실행 때 한 번 변환한다. 변환 파일(약 1.1GB)은 애드온 캐시 폴더의 `converted` 폴더에 저장된다. 환경변수 `IMAGE_GEN_BOOST_HOME`을 지정하면 변환 파일은 지정한 폴더의 `converted` 폴더에 저장되고, Rust 실행 파일과 빌드 중간 파일의 위치는 그대로 유지된다.
