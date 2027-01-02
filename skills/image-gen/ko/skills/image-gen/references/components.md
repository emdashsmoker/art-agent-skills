# 외부 구성 요소와 출처

스킬 패키지에는 모델 가중치, 실행 파일, 글꼴, 외부 패키지가 포함되어 있지 않다. 동봉한 외부 코드는 아래 동봉한 외부 코드 절의 파일 하나다. 그 밖의 구성 요소는 모두 실행 시 각 배포처에서 실행 환경으로 내려받는다. 내려받은 파일은 각 배포처의 라이선스를 따른다. 아래 표의 라이선스는 배포처가 명시한 값이며, 사용 전에 원문을 확인한다.

## 모델

| 용도 | 구성 요소 | 배포처 | 라이선스 |
|---|---|---|---|
| 표준 프리셋 | DreamShaper 8 LCM | https://huggingface.co/Lykon/dreamshaper-8-lcm | CreativeML OpenRAIL-M |
| 경량 프리셋 | SDXS-512-DreamShaper | https://huggingface.co/IDKiro/sdxs-512-dreamshaper | OpenRAIL++-M |
| 플랫 프리셋 | tiny-sd | https://huggingface.co/segmind/tiny-sd | CreativeML OpenRAIL-M |
| 정밀 프리셋 확산 모델 | FLUX.2 [klein] 4B, GGUF Q4_0과 Q8_0 변환본 | https://huggingface.co/unsloth/FLUX.2-klein-4B-GGUF | Apache-2.0 |
| 정밀과 고품질 프리셋 텍스트 인코더 | Qwen3-4B, GGUF Q4_K_M과 Q8_0 변환본 | https://huggingface.co/unsloth/Qwen3-4B-GGUF | Apache-2.0 |
| 정밀과 그래픽 프리셋 VAE | FLUX.2 [klein] 4B VAE | https://huggingface.co/black-forest-labs/FLUX.2-klein-4B | Apache-2.0 |
| 고품질 프리셋 확산 모델 | Z-Image Turbo, GGUF Q4_0과 Q8_0 변환본 | https://huggingface.co/leejet/Z-Image-Turbo-GGUF | Apache-2.0 |
| 고품질 프리셋 VAE | Z-Image Turbo VAE | https://huggingface.co/Tongyi-MAI/Z-Image-Turbo | Apache-2.0 |
| 그래픽 프리셋 확산 모델 | MOSS-Image SFT 5B, GGUF Q4_0 변환본 | https://huggingface.co/leejet/MOSS-Image-SFT-GGUF | Apache-2.0 |
| 그래픽 프리셋 텍스트 인코더와 이미지 인코더 | Qwen3.5-9B, GGUF Q4_K_M 변환본과 이미지 인코더(mmproj) | https://huggingface.co/unsloth/Qwen3.5-9B-GGUF | Apache-2.0 |
| 그래픽 프리셋 토크나이저 | MOSS-Image SFT의 tokenizer.json | https://huggingface.co/OpenMOSS-Team/MOSS-Image-SFT | Apache-2.0 |
| 그래픽 프리셋 4스텝 LoRA | MOSS-Image-SFT-4-steps | https://huggingface.co/akhaliq/MOSS-Image-SFT-4-steps | Apache-2.0 |
| 그래픽 프리셋 편집 LoRA | MOSS-Image-Edit-HQ | https://huggingface.co/akhaliq/MOSS-Image-Edit-HQ | Apache-2.0 |
| SD 1.5 얼굴 복원과 부위 다시 그리기 | Stable Diffusion 1.5 Inpainting | https://huggingface.co/stable-diffusion-v1-5/stable-diffusion-inpainting | CreativeML OpenRAIL-M |
| SD 1.5 얼굴 복원과 부위 다시 그리기 가속 | LCM-LoRA SD 1.5 | https://huggingface.co/latent-consistency/lcm-lora-sdv1-5 | OpenRAIL++-M |
| 화질 보정 | Real-ESRGAN realesr-general-x4v3, realesr-animevideov3 | https://github.com/xinntao/Real-ESRGAN/releases/tag/v0.2.5.0 | BSD-3-Clause |
| 얼굴 복원 | GFPGAN v1.3 | https://github.com/TencentARC/GFPGAN/releases/tag/v1.3.0 | Apache-2.0 |
| 얼굴 탐지와 영역 분할 | facexlib 보조 가중치 | https://github.com/xinntao/facexlib/releases | MIT |

- OpenRAIL 계열 라이선스는 모델과 산출물의 사용에 제한 조항(부속서의 사용 제한 목록)을 둔다. 스킬 사용자는 이 조항을 준수해야 한다.
- GFPGAN 저장소의 라이선스는 Apache-2.0이며, 저장소 안의 일부 제3자 구성 요소에는 다른 라이선스가 적용된다고 명시한다. 이 스킬은 사용자 정의 CUDA 연산이 필요 없는 clean 구조(`arch="clean"`)로만 추론한다.
- tiny-sd는 가중치를 PyTorch pickle 형식으로 배포한다. diffusers와 transformers는 이 파일을 텐서만 읽는 방식으로 적재한다.
- 화질 보정과 GFPGAN의 가중치, 정밀, 고품질, 그래픽 프리셋의 실행 파일, 기본 글꼴은 스크립트에 기재된 SHA-256과 대조한 뒤 사용한다. Hugging Face 모델은 정밀, 고품질, 그래픽 프리셋에서 고정 리비전으로 내려받는다.

## 실행 파일

| 용도 | 구성 요소 | 배포처 | 라이선스 |
|---|---|---|---|
| 정밀, 고품질, 그래픽 프리셋 실행 | stable-diffusion.cpp 사전 빌드 CLI(릴리스 master-1352-400a530, 리눅스 x86_64, 윈도우 x64, macOS용. CPU 실행과 GPU 가속을 함께 지원하는 빌드) | https://github.com/leejet/stable-diffusion.cpp/releases/tag/master-1352-400a530 | MIT |

## 글꼴

| 용도 | 구성 요소 | 배포처 | 라이선스 |
|---|---|---|---|
| 글자 덮어쓰기의 기본 글꼴 | Pretendard Bold 1.3.9 | https://github.com/orioncactus/pretendard | SIL Open Font License 1.1 |

## 동봉한 외부 코드

| 파일 | 용도 | 출처 | 라이선스 |
|---|---|---|---|
| `scripts/compile_prompt.py` | 레이아웃 초안을 모델용 프롬프트로 변환 | OpenMOSS의 MOSS-Image 저장소 skills/moss-image-prompt-enhancer/scripts/compile_prompt.py, 커밋 a8b4ca1e2b4b6e863fb9ba054addf084fa5a4484(https://github.com/OpenMOSS/MOSS-Image) | Apache-2.0 |

이 파일은 원본을 수정하지 않고 사용한다. 라이선스 전문은 `scripts/LICENSE-compile_prompt-Apache-2.0.txt`에 있다.

## 파이썬 패키지

| 패키지 | 설치 경로 | 라이선스 |
|---|---|---|
| torch, torchvision | PyTorch CPU 인덱스(GPU 가속은 SKILL.md GPU 가속 절의 인덱스) | BSD-3-Clause 계열(torch는 여러 오픈소스 라이선스의 조합) |
| diffusers, transformers, accelerate, safetensors, peft, huggingface_hub | PyPI | Apache-2.0 |
| Pillow | PyPI | MIT-CMU |
| numpy | PyPI | BSD-3-Clause 계열 |
| gfpgan, basicsr | PyPI | Apache-2.0 |
| facexlib | PyPI | MIT(PyPI 표기는 Apache-2.0) |
| opencv-python | PyPI | Apache-2.0 |

## 안전 검사기

생성 파이프라인은 diffusers의 안전 검사기를 비활성화하고 실행한다. 안전 검사기는 별도 모델(약 1.2GB)을 추가로 내려받아야 하고, 검출된 결과 전체를 검은 이미지로 대체한다. 내용 기준은 SKILL.md의 미성년자 보호 절을 따른다.

정밀, 고품질, 그래픽 프리셋은 stable-diffusion.cpp CLI와 가중치 파일만으로 실행한다. 이 실행 경로에는 안전 검사기, 프롬프트 필터, 출력 분류기가 포함되어 있지 않고 스크립트도 이러한 장치를 추가하지 않는다. 내용 기준은 다른 프리셋과 같이 SKILL.md의 미성년자 보호 절을 따른다.
