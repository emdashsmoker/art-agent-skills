---
name: image-gen-addon-codeformer
description: "image-gen 스킬의 얼굴 복원에 CodeFormer를 추가하는 애드온. 설치되어 있으면 image-gen의 생성 전 질의 가운데 얼굴 복원 도구 항목에 CodeFormer 선택지를 추가하고, 비대칭이나 이목구비 위치가 어긋난 얼굴을 CodeFormer로 보정하도록 image-gen의 얼굴 복원 절차를 변경한다. image-gen 스킬로 인물이 등장하는 이미지를 생성하거나 얼굴 보정, 얼굴 복원, 얼굴 뒤틀림 수정을 진행할 때 이 애드온이 설치되어 있으면 image-gen과 함께 반드시 로드할 것. image-gen 스킬이 없으면 동작하지 않는다. CodeFormer는 비상업 용도로만 사용할 수 있는 라이선스(S-Lab License 1.0)로 배포되므로 생성 전 질의에서 사용자 동의를 받는다."
license: GPL-3.0-or-later with an output exception. Terms in LICENSE and NOTICE.md
---

# image-gen 애드온: CodeFormer 얼굴 복원

이 애드온은 image-gen 스킬의 얼굴 복원을 확장한다. image-gen은 GFPGAN으로 흐린 얼굴을 선명하게 복원하지만, 눈의 위치가 어긋나거나 좌우가 비대칭인 얼굴은 원본을 따라가 결함이 일부 남는다. CodeFormer는 사전 학습한 얼굴 부품 사전(codebook)으로 얼굴을 재구성하므로 결함으로 판정된 비대칭과 이목구비 위치 왜곡도 보정한다. 충실도 가중치 w가 낮을수록 얼굴 부품 사전으로 재구성하는 비중이 커져 보정이 강해지고, 높을수록 원본 인상을 유지한다.

아래 생성 전 질의 규칙은 image-gen과 함께 로드되었을 때 항상 적용한다. 그 밖의 규칙은 얼굴 복원 도구의 답에 CodeFormer가 있을 때 image-gen의 해당 규칙을 대체한다. 대체하지 않은 규칙은 image-gen의 규칙을 그대로 따른다.

## 사용 조건

CodeFormer는 S-Lab License 1.0으로 배포된다. 이 라이선스는 비상업 목적의 사용과 재배포만 허용하고, 상업 목적이면 저작자와 별도로 협의하도록 명시한다. 이 조건은 생성 전 질의에 한 줄로 포함해 같은 답변에서 동의를 받는다(생성 전 질의 절). image-gen은 생성 전에 질의를 모두 마쳐 자동 진행이 중단되지 않도록 하므로 설치 시점에 별도로 질의하지 않는다. 사용자가 동의하지 않거나 상업 목적이라고 답하면 이 애드온을 사용하지 않고 image-gen만으로 진행한다. 이 경우 답에서 CodeFormer를 제외한 도구를 기록하고, 남는 도구가 없으면 GFPGAN으로 기록한다. 기록한 도구는 한 줄로 안내한다.

- 원문: https://github.com/sczhou/CodeFormer/blob/master/LICENSE
- 패키지: codeformer-pip(https://github.com/kadirnar/codeformer-pip), 같은 라이선스를 표기한다.

## 바뀌는 규칙

### 생성 전 질의

image-gen의 얼굴 복원 도구 항목 끝에 CodeFormer 선택지 두 개를 추가한다. 항목의 번호, 다른 항목의 조건, 권장 표기는 image-gen과 같다.

- 질의 조건: image-gen의 얼굴 복원 도구 항목과 같다.
- 조합 선택지의 예시에는 CodeFormer가 들어간 조합을 추가한다. 사용자는 CodeFormer를 다른 도구와 자유롭게 조합할 수 있다.
- 사용 조건 한 줄은 이 항목 설명에 추가한다. CodeFormer 선택지나 CodeFormer가 들어간 조합을 선택하면 동의로 간주한다.
- 사용자가 요청에서 CodeFormer의 강도(단계 또는 적극)까지 직접 언급했으면 이 항목의 선택지는 질의하지 않는다. 사용 조건 한 줄과 동의 여부는 같은 질의에서 확인한다.
- 위임 발화에는 image-gen의 권장 조합을 그대로 제시한다. 권장 조합의 얼굴 복원 도구는 GFPGAN이므로 사용 조건을 기재하지 않는다.

질의 예시(image-gen 예시의 5번 항목에 추가한다. 선택지 기호는 image-gen의 마지막 선택지에 이어서 붙인다):

> 5. [얼굴 복원 도구] (image-gen의 항목 설명에 이어서) CodeFormer는 비상업 용도로만 사용할 수 있는 라이선스(S-Lab License 1.0)로 배포됩니다. j나 k를 선택하시거나 i의 조합에 CodeFormer를 적으시면 이 조건에 동의하신 것으로 간주합니다. 상업 목적이거나 조건에 동의하지 않으시면 CodeFormer가 없는 선택지를 선택해 주세요. 얼굴이 비스듬하거나 옆을 향한 인물에는 CodeFormer를 w=0.5로 적용합니다.
>    i) 조합: (image-gen의 예시에 이어서) 5-i GFPGAN 후 안 되면 CodeFormer, 5-i CodeFormer 후 안 되면 SD 1.5, 정밀, 그래픽 중 하나, 5-i SD 1.5 후 이어서 CodeFormer
>    j) CodeFormer, 단계: 흐림, 비대칭, 이목구비 위치의 왜곡을 CodeFormer만으로 보정합니다. w=0.5로 시작하고 결함이 남으면 0.25, 0.0 순으로 낮춥니다. 첫 실행 시 약 0.8GB를 내려받습니다
>    k) CodeFormer, 적극: 처음부터 w=0.0으로 한 번에 보정합니다. 얼굴 인상이 원본과 달라질 수 있습니다. 내려받기 용량은 j와 같습니다

답에 CodeFormer가 있으면 image-gen의 preflight.py를 실행한 직후 이 애드온의 기록 스크립트를 실행한다. image-gen의 `--face-tool`에는 CodeFormer를 제외한 도구를 같은 순서로 지정하고, 남는 도구가 없으면 `gfpgan`을 지정한다. 기록 스크립트는 같은 기록의 `face_tool`을 CodeFormer가 포함된 전체 답으로 변경하고 강도를 추가한다. image-gen의 기록을 다시 작성할 때마다 이 기록 스크립트도 다시 실행한다.

```
PY scripts/preflight_codeformer.py --out ./outputs --face-strength stepwise --user-reply "1-b, 2-c, 3-a, 4-b, 5-j, 6-a-a, 7-d, 8-b, 9-c, 10-a, 11-a, 12-b, 13-a"
PY scripts/preflight_codeformer.py --out ./outputs --face-tool gfpgan,codeformer --face-strength stepwise --user-reply "1-b, 2-c, 3-a, 4-b, 5-i GFPGAN 후 안 되면 CodeFormer, 6-a-a, 7-d, 8-b, 9-c, 10-a, 11-a, 12-b, 13-a"
```

- `scripts/`는 이 애드온 폴더 안의 scripts 폴더 경로다. `PY`는 image-gen의 가상환경 파이썬이다.
- `--face-tool`은 조합일 때만 지정하고 image-gen과 같은 방식으로 쉼표와 더하기로 연결한다. 예: `gfpgan,codeformer`, `codeformer,sd15`. 조합에 정밀(`precise`)이나 그래픽(`graphic`)이 있으면 image-gen의 preflight.py에 그 도구와 `--face-resolution`을 먼저 기록한다.
- `--face-strength`는 단계가 `stepwise`, 적극이 `aggressive`다. 조합에 강도가 없으면 단계로 정하고 생성 전에 한 줄로 안내한다.
- 답에 CodeFormer가 없거나 사용자가 상업 목적이라고 답하면 기록 스크립트를 실행하지 않는다. 이후 이 애드온을 사용하지 않고 image-gen만으로 진행한다. image-gen의 생성 스크립트는 이 애드온의 기록이 없어도 동작한다.

### 보정 절차

CodeFormer의 보정 절차는 image-gen의 GFPGAN 보정 절차와 같다. image-gen 문서가 GFPGAN을 대상으로 기재한 절차와 조건은 CodeFormer로 복원한 얼굴에도 그대로 적용한다. image-gen 문서에는 image-gen이 제공하는 도구의 이름만 기재되어 있기 때문이다.

- 4배 결과물 복원: 화질 보정을 선택한 요청에서는 CodeFormer로 복원한 모든 채택본에 image-gen의 4배 결과물 복원을 진행한다. 화질 보정이 생성한 4배 초해상도 결과물에 CodeFormer를 적용하고, 작업 크기 복원 경로와 비교해 결함이 적은 결과를 채택한다. 정밀이나 그래픽과 CodeFormer를 이어서 적용하는 조합은 순서와 상관없이 image-gen과 같이 작업 크기에서만 복원한다. 얼굴 결함이 보이지 않아도 진행하는 조건, 비교 대상, 채택 기준, 실행 순서는 image-gen과 같다.
- 복원 결과의 확인: 얼굴 오탐 확인, 비정면 얼굴의 원본 비교, 비사진 화풍의 전후 비교를 같은 기준으로 진행한다.
- 적용 범위: 상시 적용의 순서, 후보 모드의 처리 범위, 조합의 진행 순서도 같다. 조합에서 CodeFormer 다음의 도구는 아래 규칙이 허용하는 w를 모두 시도한 뒤에도 결함이 남을 때 사용한다.
- CodeFormer에만 해당하는 규칙: 도구와 w의 선택, 실행 스크립트, 설치는 아래 절을 따른다. image-gen의 명령에 있는 face_fix.py는 이 애드온의 face_fix_codeformer.py로 대체하고 w를 지정한다.

```
PY scripts/face_fix_codeformer.py adopted_x4.png adopted_x4_face.png 0.5   # 4배 결과물 복원, w는 작업 크기 복원과 같은 값
```

### 얼굴 도구 선택

얼굴 복원 도구의 답이 CodeFormer 하나이면 얼굴 복원 범위와 결함의 종류에 관계없이 CodeFormer만 사용한다. 조합이면 사용자가 적은 도구와 순서를 따른다. 두 경우 모두 CodeFormer의 w는 아래 표와 규칙에 따라 정한다.

| 복원 전 얼굴 | w의 시작값 |
|---|---|
| 결함이 보임(흐림, 비대칭, 이목구비 위치 왜곡 등) | 선택한 강도의 시작값(단계는 0.5, 적극은 0.0) |
| 결함이 보이지 않음(상시 적용) | 0.5 |

- 아래 규칙이 허용하는 w를 모두 시도한 뒤에도 결함이 남으면 조합의 다음 도구를 사용하고, 다음 도구가 없으면 image-gen의 다음 대응 단계로 진행한다.
- 상시 적용의 w를 정할 때는 복원 전 생성 원본의 얼굴 방향과 결함 여부를 확인한다. 복원 후의 얼굴 결함 판정은 image-gen 규칙에 따라 진행한다.
- 단계는 w=0.5에서 시작해 결함이 남으면 0.25, 0.0 순으로 낮춘다. w를 낮출수록 원본 인상이 바뀌지만 결함 해소를 우선한다.
- w를 낮춰 다시 복원하는 작업은 image-gen 대응 3단계의 결함 수리다. 후보 모드에서는 채택본에만 w를 낮춰 다시 복원한다. 결함 후처리 답 등 image-gen의 3단계 규칙을 그대로 따른다. 결함 후처리가 우회만 자동이면 w를 낮추지 않고 조합의 다음 도구를 사용하며, 다음 도구가 없으면 image-gen의 다음 대응 단계로 진행한다.
- w를 낮춰 다시 복원할 때는 이미 복원한 이미지에 다시 적용하지 않는다. 복원 결과에 다시 복원하면 기록한 w로 결과를 재현할 수 없기 때문이다. 앞 도구에 이어서 CodeFormer를 적용하는 조합에서는 앞 도구의 결과를 매번 입력으로 사용한다.
- 4배 결과물 복원의 도구와 w에도 같은 규칙을 적용한다. 4배 결과물 복원에서 w를 낮출 때는 CodeFormer를 적용하기 전의 4배 결과물을 입력으로 사용한다.
- image-gen이 비교하는 작업 크기 복원 경로와 4배 결과물 복원 경로에는 같은 w를 사용한다. w가 다르면 두 결과의 차이가 경로에서 생겼는지 w에서 생겼는지 구분할 수 없기 때문이다.
- image-gen의 4배 결과물 복원 조건에 해당하면 w를 낮추기 전에 현재 w로 4배 결과물 복원과 비교를 먼저 마친다. w를 유지한 비교가 원본 인상을 더 많이 유지하기 때문이다. 비교로 채택한 결과에도 결함이 남으면 w를 한 단계 낮춘 뒤 두 경로의 복원을 모두 다시 실행해 비교한다.
- w=0.0은 인상이 다른 사람처럼 바뀔 수 있다. 같은 인물이 여러 장에 등장하면 비교해 확인한다.
- 비사진 화풍에서 복원 얼굴이 사진처럼 바뀌는 문제는 CodeFormer에도 동일하게 발생한다. 전후 비교, 표시 경로가 없을 때의 직접 선택, 후보 모드의 채택본 한정 비교 등 image-gen의 비사진 화풍 규칙을 그대로 따른다.
- 비정면 얼굴에서 복원 후 이목구비가 어색해지거나 질감 오류가 생기는 문제는 CodeFormer에도 동일하게 발생한다. 원본과 복원본의 비교, 결함이 적은 이미지의 채택, 질의 없는 에이전트 판정 등 image-gen의 비정면 얼굴 규칙을 그대로 따른다.
- 비정면 얼굴(얼굴 방향이 3/4 측면이나 옆모습인 얼굴)은 w를 0.5 아래로 낮추지 않는다. 선택한 강도가 적극이어도 w=0.5를 사용하고, w=0.5에서 결함이 남으면 조합의 다음 도구나 image-gen의 다음 대응 단계로 진행한다. w=0.0은 입력 얼굴의 특징 없이 정면 위주 사진으로 학습한 얼굴 부품 사전만으로 얼굴을 재구성하기 때문이다. CodeFormer 경로는 얼굴 탐지 신뢰도 하한이 0.8이므로 image-gen의 GFPGAN 경로(0.97)보다 신뢰도가 낮은 얼굴까지 복원한다.
- 얼굴 각도에서 생기는 자연스러운 비대칭(먼 쪽 눈이 좁아 보이는 현상 등)은 보정 대상에서 제외하고, w를 정하거나 낮출 때 결함으로 간주하지 않는다. image-gen의 형태 이상 정의에서 얼굴 각도로 설명되는 차이는 결함이 아니기 때문이다.
- 얼굴이 심하게 무너진 그림은 CodeFormer가 얼굴을 재구성하지 못하고 질감만 변경하는 경우가 있다.
- 얼굴 이외의 영역과 손은 원본 그대로 유지한다. 손 결함은 보정하지 못한다.

```
PY scripts/face_fix_codeformer.py in.png out_face.png 0.5
```

- 짧은 변이 512px보다 작은 입력은 패키지 안에서 확대된 채 저장되므로, 스크립트가 복원 후 입력 크기로 되돌린다. 트림 작업본의 크기와 눈금 좌표가 복원 전후로 유지된다.
- 출력 JSON의 `detections`와 `--keep`은 image-gen의 얼굴 복원 스크립트와 같은 형식이다. 상자 좌표는 입력 이미지의 화소 기준이다. 얼굴 오탐 확인은 image-gen의 절차를 그대로 따른다. CodeFormer 경로는 탐지 신뢰도 하한이 낮아 얼굴이 아닌 영역을 탐지할 가능성이 GFPGAN 경로보다 높다. `--keep`은 w 뒤에 지정한다(예: `in.png out_face.png 0.5 --keep 212,40,286,130`).
- 채택 기록에 선택한 강도와 사용한 w를 추가한다.
- 얼굴 복원은 CPU로 실행되며, image-gen의 GPU 가속 절에 따라 NVIDIA나 AMD GPU용 PyTorch를 설치했으면 자동으로 가속된다. `--device cpu`를 지정하면 CPU로 실행한다. 출력 JSON의 `device`에 사용한 장치가 기록된다.
- 종료 코드는 image-gen의 실패 대응 표를 따른다. 인자 오류와 입력 파일 누락은 2, codeformer-pip 미설치는 4다.

### 설치

얼굴 복원 도구의 답에 CodeFormer가 있으면 설치한다. 답이 GFPGAN이 있는 조합이면 image-gen의 GFPGAN 설치를 먼저 마친다. 답이 CodeFormer 하나이면 image-gen의 `--face-tool`에 `gfpgan`을 지정했어도 GFPGAN을 설치하지 않는다.

```
PY -m pip install --no-cache-dir --extra-index-url https://download.pytorch.org/whl/cpu codeformer-pip
PY <image-gen 폴더>/scripts/patch_basicsr.py   # GFPGAN을 설치한 경우에만
PY scripts/patch_codeformer.py
```

- CPU 인덱스를 함께 지정하는 이유는 image-gen의 GFPGAN 설치와 같다.
- patch_basicsr.py는 GFPGAN과 함께 설치되는 basicsr 패키지를 수정하고, basicsr가 없으면 중단된다. 답에 GFPGAN이 없으면 GFPGAN 설치와 이 명령을 생략한다.
- patch_codeformer.py는 PyTorch에서 삭제된 `torch.jit.script` 장식자를 codeformer 패키지 안에서만 제거하고, 최신 PyTorch가 기본 설정으로 읽지 않는 구형 형식 가중치를 읽도록 같은 패키지의 `torch.load` 호출에 `weights_only=False`를 지정한다.
- codeformer-pip을 다시 설치하면 이 수정이 사라지므로, codeformer를 import하거나 가중치를 읽는 중 `torch.jit` 속성 오류나 `weights_only` 오류가 발생하면 이 스크립트를 실행한 뒤 다시 시도한다.
- 답이 GFPGAN이 있는 조합인데 GFPGAN을 설치할 수 없으면, 이유와 함께 GFPGAN을 제외한 도구로 진행하는 방법 등 가능한 대안을 제시한다.
- codeformer-pip은 import 시 현재 폴더 아래에 가중치(약 0.6GB)를 내려받고 결과를 `output/out.png`에 저장한다. 얼굴 보조 모듈은 검출 가중치와 분석 가중치를 패키지 설치 폴더에 한 번 더 내려받으려 한다. face_fix_codeformer.py는 작업 폴더를 image-gen 캐시 폴더 안의 `codeformer` 폴더로 전환하고, import 전에 얼굴 보조 모듈의 기준 폴더도 같은 위치로 지정한다. 가중치는 이 폴더에만 저장된다. 사용자 폴더, 스킬 폴더, 가상환경에는 파일이 생성되지 않는다.
- 가중치는 GitHub `sczhou/CodeFormer` 저장소의 릴리스에서 내려받는다. 세션에 GitHub 저장소를 연결하는 도구가 실행 환경에 있으면 첫 실행 전에 호출한다. 인자는 소유자 `sczhou`, 저장소 이름 `CodeFormer`를 각각 별도로 전달한다. 도구 응답이 안내하는 접근 경로를 따른다. 도구가 없거나 호출이 거부되면 이 단계를 생략한다.

### 정리

```
PY scripts/face_fix_codeformer.py --cleanup
PY -m pip uninstall codeformer-pip
```

- 삭제 조건은 image-gen과 같다. 캐시 폴더는 디스크가 부족하거나 사용자가 요청할 때만 삭제하고, 패키지는 사용자가 요청할 때만 삭제한다.
- `--cleanup`은 image-gen 캐시 폴더 안의 `codeformer` 폴더만 삭제한다. image-gen의 `cache.py delete all`도 이 폴더를 삭제한다.
