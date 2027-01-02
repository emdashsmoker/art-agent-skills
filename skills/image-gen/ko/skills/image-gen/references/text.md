# 이미지 안 글자: 질의, 레이아웃 초안, 대조, 글자 덮어쓰기

이미지 안에 글자를 배치하는 절차를 정리한 문서다. 요청에 이미지 안의 글자가 필요하면 생성 전 질의보다 먼저 읽는다. 도해 요청, 문구가 있는 포스터와 표지, 간판이나 칠판의 글자 등이 해당한다. 도해 요청을 그림으로 치환해 그리는 경우에는 이 문서 대신 composition.md를 따른다.

## 모델별 글자 표현

| 프리셋 | 글자 표현 | 글자의 위치 지정 |
|---|---|---|
| 그래픽 | 영문은 대체로 정확하고 한글은 일부 음절이 틀린다 | 레이아웃 초안으로 문구마다 상자를 지정한다 |
| 고품질, 정밀 | 짧은 영문을 표현하고 한글과 긴 문장은 틀리는 경우가 잦다 | 프롬프트의 문장으로 서술한다 |
| 표준, 경량, 플랫 | 읽을 수 있는 글자를 표현하지 못한다 | 해당 없음 |

- 글자가 필요한 요청의 모델 선택지는 그래픽, 고품질, 정밀이며 그래픽을 권장한다.
- 세 프리셋을 모두 실행할 수 없는 환경에서는 이 항목을 질의하지 않는다. 이유를 한 줄로 안내하고 도해 요청은 composition.md의 치환 절차로, 그 밖의 요청은 글자 없는 그림으로 진행한다. 글자는 완성된 이미지의 빈 영역에 text_overlay.py의 `--box`로 추가할 수 있다.

## 질의

SKILL.md 생성 전 질의의 이미지 안 글자 생성 항목은 이 절에 따라 작성한다. 모델이 그린 글자는 결과가 일정하지 않고 보정에 시간이 추가되므로 글자를 그리는 주체를 사용자가 선택한다.

- 항목은 한글과 영문을 나누지 않고 하나로 질의한다. 선택지는 a) 사용 안 함, b) 사용 순서이며 기본값은 사용 안 함이다.
- 사용자가 글자를 그릴 주체를 요청에서 직접 지정했으면 질의에서 제외하고 그 값을 기록한다.
- 문구가 확정되지 않은 요청은 같은 질의에서 이미지에 표시할 문구를 함께 확인한다.

사물만 등장하는 요청에서 10번 생성 해상도 뒤에 이어지는 예시:

> 11. [이미지 안 글자 생성] 모델이 그린 글자는 틀리거나 뭉개질 수 있습니다. 작은 글자와 긴 문장에서 더 자주 발생하며 보정한 뒤에도 오류가 남을 수 있습니다.
>    a) 사용 안 함(기본값): 모델은 글자 자리를 비워 두고 프로그램이 글자를 그립니다. 글자를 배치한 완성본, 글자 없는 그림, 글자 위치 파일을 함께 드리므로 편집 도구에서 직접 수정하실 수도 있습니다
>    b) 사용: 모델이 글자를 직접 그립니다. 요청하신 문구와 한 글자씩 대조하고 틀린 글자가 있으면 이미지의 모든 글자를 프로그램으로 다시 그립니다. 간판, 옷, 칠판처럼 물체 표면을 따라가는 글자에 적합합니다

답은 `preflight.py`에 `--visible-text`와 함께 기록한다.

```
PY scripts/preflight.py --out ./outputs --subject other --display available --enhance general --trim same --candidates 1 --upfront-workaround off --regen-scale 1 --preset moss-image --gen-setting optimized --resolution optimized --visible-text --text-render off --user-reply "{사용자 답변}"
```

## 레이아웃 초안

레이아웃 초안은 화면 전체의 서술과 요소별 상자를 기재한 JSON 파일이다. 구조도, 인포그래픽, 포스터처럼 여러 문구를 정해진 위치에 배치하는 요청에 사용한다. 그래픽 프리셋만 초안을 읽는다. 사진 속 간판처럼 글자가 적고 위치를 정확히 지정할 필요가 없는 요청은 프롬프트 문장으로 생성한다.

```json
{
 "width": 768, "height": 432, "bbox_coord_space": "abs", "bbox_format": "xyxy",
 "summary": {"canvas": "single", "caption": "A clean flat diagram on a white background in navy and pale blue. A title is at the top. Two rounded panels sit side by side, joined by one arrow."},
 "items": [
  {"label": "text", "caption": "Large bold navy title centered at the top.", "text": "데이터 처리 단계", "bbox": [184, 24, 584, 76]},
  {"label": "text", "caption": "A flat pale blue rounded rectangle with bold navy centered text.", "text": "수집", "bbox": [64, 168, 304, 264]},
  {"label": "text", "caption": "A flat navy blue rounded rectangle with bold white centered text.", "text": "분석", "bbox": [464, 168, 704, 264]},
  {"label": "object", "caption": "Navy arrow pointing right.", "bbox": [324, 200, 444, 232]}
 ]
}
```

- `width`와 `height`는 16의 배수이며 두 값의 비율이 결과의 비율이 된다. 비율은 1:2부터 2:1까지의 범위에서 정한다.
- `bbox`는 왼쪽 위를 원점으로 한 `[왼쪽, 위, 오른쪽, 아래]` 화소 좌표다. 좌표는 초안의 크기를 기준으로 작성한다. generate_sdcpp.py가 좌표를 생성 크기에 맞춰 변환하므로 생성 해상도가 바뀌어도 같은 초안을 사용한다.
- `label`은 사물과 도형이 `object`, 인물이 `character`, 문구가 `text`다. `text` 항목에는 표시할 문구를 `text`에 요청과 같은 철자로 기재한다. 문구의 줄바꿈은 `\n`으로 지정한다.
- 상자는 배치할 범위만 정하고 테두리나 도형을 만들지 않는다. 도형의 모양과 색, 글자의 굵기와 색은 그 항목의 `caption`에 영문으로 서술한다.
- `summary.caption`에는 화면 전체의 구성, 배경, 색, 화풍을 영문으로 서술한다. `canvas`는 한 장면이면 `single`, 칸을 나눈 화면이면 `multi_panel`, 조각을 모은 화면이면 `collage`다.
- 문구의 상자는 글자 크기와 문구 길이에 맞게 확보한다. 글자가 작아 읽기 어려우면 상자를 확대하거나 문구를 줄인다.
- 같은 역할의 문구(같은 층의 상자 이름 등)는 `caption`과 상자의 높이를 같게 작성한다. 글자 덮어쓰기가 `caption`과 상자의 높이가 같은 문구의 글자 크기를 통일한다.
- 상자 사이의 연결 관계는 좌표로 지정되지 않는다. 화살표는 항목으로 추가하고, 생성한 뒤 화살표의 방향과 개수를 초안과 대조한다.
- 항목이 많을수록 프롬프트가 길어져 생성 시간이 늘어난다. 항목이 많은 초안은 이 내용을 생성 전 안내에 기재한다.
- 정의되지 않은 항목 이름이나 화면을 벗어난 상자가 있으면 스크립트가 종료 코드 2로 중단되고 위치를 알려 준다.

초안은 결과 이미지와 같은 폴더에 저장한다. 대조, 글자 덮어쓰기, 재생성에서 다시 사용하기 때문이다. 초안으로 생성할 때는 프롬프트, `--ratio`, `--image`를 지정하지 않는다.

```
PY scripts/generate_sdcpp.py ./outputs/stages.png --preset moss-image --layout ./outputs/stages_layout.json --seed 42
```

## 프롬프트

초안 없이 생성할 때는 표시할 문구를 영문 프롬프트 안에 큰따옴표로 기재하고 글자의 크기, 색, 위치, 글자가 놓이는 면을 함께 서술한다. 문구는 번역하지 않고 요청의 언어와 철자를 유지한다. 명령행의 큰따옴표는 사용하는 셸의 규칙에 맞게 이스케이프한다. 그래픽 프리셋의 괄호와 대괄호는 스크립트가 글자 그대로 전달한다.

```
PY scripts/generate_sdcpp.py "A photorealistic photo of a small bakery storefront. A wooden sign above the door reads \"OPEN\" in large white letters." ./outputs/bakery.png --preset moss-image --ratio 4:3 --seed 42
```

## 프로그램의 글자 배치(사용 안 함)

1. 레이아웃 초안을 작성해 원본으로 보관한다. 초안을 읽지 못하는 프리셋에서도 글자의 상자를 기록하는 용도로 작성한다.
2. 생성용 초안을 별도 파일로 만든다. 원본의 `text` 항목을 글자 없는 판이나 여백을 서술하는 `object` 항목으로 교체하고(예: `An empty flat pale blue rounded rectangle.`), `summary.caption`에 글자가 없는 그림임을 명시한다(예: `There is no text, no letters and no numbers anywhere.`).
3. 생성용 초안으로 그림을 생성하고 결함 대응과 화질 보정까지 마친다. 고품질과 정밀은 초안 대신 빈 판과 여백의 위치를 프롬프트 문장으로 서술한다.
4. 원본 초안으로 글자를 배치한다.
5. 배치한 결과를 대조한 뒤 전달한다.

```
PY scripts/text_overlay.py ./outputs/stages_blank.png ./outputs/stages.png --layout ./outputs/stages_layout.json
```

## 모델의 글자 생성(사용)

1. 원본 초안이나 문구를 기재한 프롬프트로 생성한다.
2. 이미지의 모든 글자를 요청한 문구와 대조한다.
3. 모두 일치하면 모델이 그린 글자를 그대로 사용한다.
4. 틀린 글자가 있으면 결함 대응과 화질 보정을 마친 뒤 아래 절에 따라 모든 글자를 교체한다.

## 대조와 교체

- 이미지를 열어 문구마다 한 글자씩 대조하고 결과를 점검 기록에 기재한다. 작은 글자는 grid_measure.py로 확대해 확인한다.
- 틀린 글자가 하나라도 있으면 이미지의 모든 글자를 교체한다. 일부만 교체하면 서로 다른 글꼴이 한 화면에 섞인다.
- 레이아웃 초안으로 생성했으면 `--layout`에 원본 초안을 지정한다. 상자는 이미지 크기에 맞춰 변환되므로 화질 보정으로 확대한 이미지에도 같은 초안을 사용한다.
- 초안 없이 생성했거나, 트림과 잘라내기로 비율이 달라졌거나, 글자가 초안의 상자를 벗어났으면 grid_measure.py로 상자를 측정한다. 상자는 글자 전체와 주변의 바탕이 함께 들어가게 지정한다. 문구가 여럿이면 이미지 크기(`width`, `height`)와 측정한 상자를 초안의 `items` 형식으로 기재한 파일을 `--layout`에 지정한다. 같은 역할의 문구가 같은 글자 크기로 통일되기 때문이다.
- 교체한 결과를 다시 대조한다. 오류가 남으면 상자나 문구를 수정해 다시 실행한다.
- 글자 교체는 재생성 횟수에 더하지 않는다. 도형의 누락, 어긋난 위치, 화살표의 오류 등은 일반 결함으로 대응한다.
- 요청하지 않은 글자가 나타나면 장면에 어울리는 문구로 교체하거나 지운 뒤 전달할 때 안내한다.

```
PY scripts/text_overlay.py in.png out.png --layout layout.json                                   # 초안의 모든 문구
PY scripts/text_overlay.py in.png out.png --box 412,153,556,277 --text "시험 운영" --font brand.otf   # 문구 하나, 사용자가 제공한 글꼴
PY scripts/text_overlay.py in.png out.png --box 412,153,556,277                                   # 글자 지우기
```

| 인자 | 사용 |
|---|---|
| `--font` | 사용자가 제공한 글꼴 파일을 지정한다. 생략하면 Pretendard Bold를 한 번 내려받아 사용한다. 기본 글꼴에 없는 문자(한자 등)가 있으면 그 문자를 지원하는 글꼴을 지정한다 |
| `--align left` | 목록처럼 왼쪽을 맞출 문구에 지정한다. 기본값은 가운데 정렬이다 |
| `--color` | 글자 색을 지정한다. 생략하면 기존 글자의 색을 따르고, 빈 상자에서는 바탕과 대비되는 색을 사용한다 |

### 물체 표면의 글자

text_overlay.py는 정면을 향한 평평한 면에 글자를 수평으로 그린다. 기울어진 간판, 옷의 주름, 손글씨, 질감이 있는 글자처럼 글꼴로 대체하기 어려운 글자는 모델로 다시 쓴다.

1. 글자를 먼저 지운다. 바탕이 고르면 text_overlay.py에 `--box`만 지정하고, 기울거나 질감이 있는 면이면 region_fix.py에 글자 없는 면을 지시한다. 틀린 글자가 남아 있으면 모델이 그 글자를 따라 그리기 때문이다.
2. 지운 자리에 문구를 다시 쓴다.
3. 결과를 대조한다. 작은 면이나 한글은 다시 틀리는 경우가 잦으므로, seed를 변경해도 일치하지 않으면 글자를 지운 이미지를 사용하거나 문구를 줄이는 방법을 선택지로 제시한다.

```
PY scripts/region_fix.py sign.png sign_blank.png 210,80,420,170 "Remove all letters from the sign and leave a clean, empty wooden surface. Keep everything else unchanged." 42 --preset moss-image
PY scripts/region_fix.py sign_blank.png sign_text.png 210,80,420,170 "Write \"OPEN\" on the sign in large white painted letters that follow its surface. Keep everything else unchanged." 42 --preset moss-image
```

## 전달

- 사용 안 함이면 완성본, 글자 없는 그림, 원본 초안을 함께 전달한다. 사용자가 편집 도구에서 글자를 수정할 때 초안의 상자 좌표를 사용할 수 있다.
- 사용이면 완성본과 함께 교체한 문구와 글꼴을 안내한다.
- 남은 오탈자나 요청과 다른 글자가 있으면 위치와 문구를 기재한다.
- 재현 정보에 레이아웃 초안의 경로, 이미지 안 글자 생성의 답, 사용한 글꼴을 추가한다.
