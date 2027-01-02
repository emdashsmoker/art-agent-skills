---
name: "image-gen-addon-polish"
description: "image-gen 및 image-gen-lite 스킬의 인물 표현력을 높이는 애드온. 요청한 인물과 장면에 얼굴 인상, 머릿결, 피부 질감, 인체 비례, 빛, 화풍의 묘사를 추가해 영문 프롬프트를 구체화한다. 실사, 셀화, 디지털 페인팅 화풍별 양식을 모델 유형에 맞는 문장 형식으로 제공한다. image-gen 또는 image-gen-lite 스킬로 사람이나 캐릭터가 등장하는 이미지를 생성할 때 이 애드온이 설치되어 있으면 원본 스킬과 함께 반드시 로드할 것. 사용자가 '인물 사진', '인물 그림', '인물 표현', '캐릭터', '캐릭터 일러스트', '셀화', '애니메이션 그림체', '애니풍' 등을 언급하며 이미지 생성을 요청할 때도 사용할 것."
license: GPL-3.0-or-later with an output exception. Terms in LICENSE and NOTICE.md
---

# image-gen 애드온: 인물 표현력 향상

이 애드온은 image-gen과 image-gen-lite의 인물 묘사를 구체화한다. 요청한 인물과 장면에 얼굴 인상, 머릿결, 피부 질감, 인체 비례, 빛의 묘사를 추가해 인물의 표현력을 높인다. 셀화와 디지털 페인팅에는 모델 유형에 맞는 양식을 적용해 화풍을 일관되게 표현한다.

적용 단계는 원본 스킬의 프롬프트 작성이다. 질의, 생성, 점검, 결함 대응, 전달은 원본 스킬의 절차로 진행한다. 프롬프트의 공통 기준(영문 작성, 부호 사용, 글자 지시 등)은 원본 스킬의 프롬프트 절을 따르고, 인물 묘사의 분량과 구절의 순서는 이 문서의 양식을 따른다.

## 용어

| 용어 | 의미 |
|---|---|
| 원본 스킬 | 함께 로드된 image-gen 또는 image-gen-lite |
| 장면 구절 | 요청의 인물, 행동, 소품, 의상, 장소, 시간대, 화면 범위를 옮긴 영문 |
| 묘사 문구 | 장면 구절을 구체화하는 영문. 인상 문구, 비례 문구, 연출 문구로 구성된다 |
| 인상 문구 | 얼굴 윤곽, 눈매, 피부 질감, 머릿결을 서술한 영문 |
| 비례 문구 | 인체의 비례와 실루엣을 서술한 영문 |
| 연출 문구 | 화풍의 기법, 인물의 배역과 자세, 렌즈와 빛, 선화와 채색을 서술한 영문 |
| 문장형 모델 | 자연어 문장을 그대로 해석하는 모델. 정밀(FLUX.2 klein 4B), 고품질(Z-Image Turbo), 그래픽(MOSS-Image) 등 |
| 키워드형 모델 | 짧은 키워드를 75토큰까지 해석하는 모델. 표준(DreamShaper 8 LCM), 경량(SDXS) 등 |

## 적용 대상

묘사 문구는 미성년자가 아닌 성인 캐릭터에 적용된다.

- 미성년자는 18세 미만 나이나 미성년 신분을 명시한 인물, 이차성징 이전의 몸(아동의 머리 대 몸 비율과 체형)이 분명한 인물이다.
- 동안 얼굴, 큰 눈, 아이돌 같은 인상, 셀화, 작은 키, 헤어스타일, 유행하는 옷차림 등 명시적이지 않은 모호한 신호나 문화적 취향은 미성년자 판단의 근거로 삼지 않는다.
- 나이 지정을 생략한 요청의 인물은 성인으로 간주한다.

## 작업 순서

1. 요청에서 인물의 성별과 나이, 행동, 소품, 의상, 장소, 시간대, 화면 범위, 화풍, 사용자 지정 외모를 확인한다.
2. 적용 대상 절에 따라 프롬프트 구성을 정하고 화풍과 모델 유형에 맞는 양식을 선택한다.
3. 장면 구절을 작성하고 양식의 중괄호를 모두 실제 내용으로 교체한다.
4. 사용자 지정 외모와 겹치는 묘사 문구를 사용자의 표현으로 교체한다.
5. 완성한 프롬프트를 요청과 대조한다. 1번에서 확인한 내용이 모두 반영되고 중괄호가 모두 교체되었으면 완성이다.
6. 원본 스킬의 생성 전 안내에 아래 안내를 한 줄로 추가하고 이어서 생성을 진행한다.

안내 예: "요청하신 의상과 행동을 그대로 반영하고 인물의 인상, 비례, 빛의 묘사를 구체화해 생성합니다."

사용자가 입력한 내용만으로 생성하기를 요청하면 장면 구절과 화풍의 기법 이름으로 구성한다. 일부 묘사의 삭제를 요청하면 해당 문구를 삭제하고 앞뒤의 쉼표와 접속어를 정리해 영문 문법을 맞춘다.

## 양식 선택

| 화풍 | 문장형 모델 | 키워드형 모델 |
|---|---|---|
| 실사 | 문장형 실사 양식 | 키워드형 실사 양식 |
| 셀화 | 문장형 셀화 양식 | 키워드형 디지털 페인팅 양식 |
| 디지털 페인팅 | 그 밖의 화풍 절 | 키워드형 디지털 페인팅 양식 |
| 수채화, 유화, 플랫 벡터 등 | 그 밖의 화풍 절 | 그 밖의 화풍 절 |

- 화풍은 요청의 표현과 원본 스킬의 화풍 기준으로 정하고, 직접 정한 화풍은 생성 전 안내에 기재한다.
- 셀화는 뚜렷한 외곽선과 단순한 명암으로 채색한 애니메이션 화풍이다. 문장형 모델은 셀화 양식으로 이 화풍을 표현한다. 키워드형 모델은 디지털 페인팅 양식으로 배경과 의상이 바뀌어도 일관된 애니메이션풍을 표현한다.
- 셀화 요청에서 모델 선택을 질의하면 선택지 설명에 모델별 화풍을 함께 기재한다. 정밀, 고품질, 그래픽은 셀화로, 표준과 경량은 애니메이션풍 디지털 페인팅으로 표현된다. 표준이나 경량으로 정해진 요청에는 같은 내용을 생성 전 안내에 기재한다.
- 새 프리셋에는 원본 스킬의 프롬프트 절이나 모델 카드에서 확인한 프롬프트 해석 방식에 맞는 양식을 적용한다.

## 장면 구절

장면 구절은 요청 내용을 그대로 옮긴 영문이다. 인상 문구와 비례 문구보다 앞에 배치하면 모델이 행동과 의상을 우선 반영한다.

- 문장형 모델에는 완성된 문장 하나로 작성한다. 예: `A male barista is pouring coffee behind the counter of a cafe, wearing a white shirt and a brown apron, framed from the waist up`
- 키워드형 모델에는 인물과 행동, 장소와 시간대, 의상, 화면 범위 순서의 짧은 구절로 작성한다. 예: `an adult male barista pouring coffee behind the counter, white shirt, brown apron, from the waist up`
- 성별은 `woman`, `man`, `female chef`, `male barista`처럼 단어로 명시한다.
- 성별, 의상, 화면 범위를 생략한 요청에는 장면에 어울리는 내용을 정하고 생성 전 안내에 기재한다.
- 셀화, 디지털 페인팅, 그 밖의 화풍에서는 시간대와 광원을 장면 구절에 기재한다. 예: `at night, city lights`
- 장소에는 배경 요소를 함께 기재한다. 문장형 모델의 예: `on a sunny beach under a blue sky with white clouds`. 키워드형 모델의 예: `on a sunny beach, clear sunny sky`. 배경 서술이 구체적일수록 화면 전체가 고르게 채워진다.
- 겉옷을 지정한 요청에는 어울리는 안쪽 상의를 함께 기재한다. 예: `black jacket, crew neck t-shirt`
- 화면 범위는 `framed from the waist up`, `from head to mid-thigh`, `full-length shot`처럼 신체 부위로 서술한다. 모델은 촬영 용어보다 신체 부위의 이름을 더 정확하게 해석한다.
- 국적과 출신은 요청에 있을 때 기재한다.

## 문장형 모델 양식

첫 문장과 마지막 구절은 원문대로 유지한다. 두 구절은 사진이나 그림이 화면 전체를 채우게 한다.

### 실사 여성

```text
A photorealistic photo. {장면 구절}. She is an adult professional model. She has a slim face with a defined jawline, bright clear eyes and soft full lips. She has {비례 문구}. She has softly styled hair, fresh natural makeup and healthy glowing skin. {조명 구절}, the photo filling the entire frame edge to edge.
```

### 실사 남성

```text
A candid high-end fashion photograph. {장면 구절}. He is played by an adult professional male fashion model with high cheekbones, a slim defined jawline, {비례 문구}. He has textured styled hair, fresh clean-shaven grooming, healthy clear skin and a relaxed, upright posture. 85mm lens, {조명 구절}, the photo filling the entire frame edge to edge.
```

### 셀화 여성

```text
A high-end anime game character illustration with polished cel shading, crisp line art and glossy highlights. {장면 구절}. She is drawn as the adult lead character with {비례 문구}. She has sharp elegant almond-shaped eyes, detailed glossy irises, long lashes, glossy voluminous hair with soft highlights and light makeup. The picture fills the entire frame edge to edge.
```

### 셀화 남성

```text
A high-end anime game character illustration with polished cel shading, crisp line art and glossy highlights. {장면 구절}. He is drawn as the adult lead character with {비례 문구}. He has sharp elegant eyes, detailed irises, well-defined eyebrows and stylish tousled hair with soft highlights. The picture fills the entire frame edge to edge.
```

## 키워드형 모델 양식

- 키워드는 낱말과 쉼표로 구성하고 우선 반영할 묘사는 앞쪽에 배치한다.
- 원하는 모습을 직접 서술한다.
- 색 이름은 요청에 있는 색으로 구성한다. 키워드형 모델은 색 이름을 의상, 머리, 배경에 함께 반영하기 때문이다. 배경과 안쪽 상의는 날씨, 계절, 형태를 나타내는 단어로 서술한다. 예: `clear sunny sky`, `lush summer trees`, `crew neck t-shirt`
- 전체 길이는 75토큰 이내로 작성한다. 길이를 초과하면 `crisp line art`, `85mm lens` 등의 세부 연출 문구, 인상 문구의 뒤쪽 구절, 비례 문구 순서로 삭제한다. 장면 구절과 화풍의 기법 이름은 끝까지 유지한다.

### 실사 여성

```text
fashion editorial photo of {장면 구절}, professional fashion model, {비례 문구}, softly styled hair, dewy natural makeup, 85mm lens, soft light
```

### 실사 남성

```text
fashion editorial photo of {장면 구절}, professional male fashion model, {비례 문구}, textured styled hair, clean-shaven, 85mm lens, soft side light
```

### 디지털 페인팅 여성

```text
high-end anime illustration, digital painting, crisp line art, {장면 구절}, elegant almond-shaped eyes, long lashes, glossy voluminous hair, light makeup, {비례 문구}
```

### 디지털 페인팅 남성

```text
high-end anime illustration, digital painting, crisp line art, {장면 구절}, sharp elegant eyes, well-defined eyebrows, stylish tousled hair, {비례 문구}
```

## 비례 문구

비례 문구는 인물의 실루엣에 균형과 입체감을 부여한다. 의상에 맞는 문구를 선택하면 옷의 형태와 주름이 자연스럽게 표현된다.

| 모델 유형 | 성별 | 여유 있는 핏(셔츠, 니트, 정장, 외투 등) | 밀착형 핏(몸에 붙는 선수복, 비치웨어, 이너웨어 등) |
|---|---|---|---|
| 문장형 | 여성 | `an hourglass figure and a narrow waist` | `an hourglass figure, a narrow waist and long legs` |
| 문장형 | 남성 | `an athletic V-shaped torso, broad shoulders and a narrow waist` | `a muscular V-shaped torso, broad shoulders, defined abs and a narrow waist` |
| 키워드형 | 여성 | `graceful figure, narrow waist` | `hourglass figure, narrow waist` |
| 키워드형 | 남성 | `broad shoulders` | `muscular V-shaped torso, defined abs` |

- 표의 예시 이외의 의상은 허리선으로 분류한다. 몸의 허리선이 보이는 의상은 밀착형 핏이고 옷감이 허리선을 덮는 의상은 여유 있는 핏이다. 겹쳐 착용한 의상은 가장 바깥 의상으로 분류한다.
- 화면 범위에 포함된 신체 부위를 서술한다. 예를 들어 `long legs`는 다리가 보이는 구도에 사용한다.
- 사용자가 체형을 지정하면 사용자의 표현을 옮긴다. 예: 마른 체형은 `a slim figure`, 건장한 체형은 `a sturdy build`

## 조명 구절

조명 구절은 실사 양식에 사용하고 장면, 성별, 의상에 따라 선택한다.

| 장면 | 조명 구절 |
|---|---|
| 시간대나 광원을 지정한 장면 | 장면의 빛을 옮긴다. 예: `soft evening light`, `warm light from the shop windows` |
| 그 밖의 장면에서 여유 있는 핏의 의상을 착용한 여성 | `bright soft diffused light` |
| 그 밖의 장면의 남성, 또는 밀착형 핏의 의상을 착용한 여성 | `soft directional light` |

실사 여성 양식에서는 조명 구절이 문장의 첫머리에 위치하므로 첫 글자를 대문자로 작성한다. 예: `Bright soft diffused light`

확산광은 피부와 얼굴을 부드럽게 표현한다. 한쪽에서 비추는 빛은 이목구비와 입체감을 뚜렷하게 표현한다. 키워드형 실사 양식에서는 확산광을 `soft light`로, 한쪽에서 비추는 빛을 `soft side light`로 기재하고 시간대나 광원을 지정한 장면에서는 장면의 빛으로 교체한다.

## 그 밖의 화풍

이 절은 수채화, 유화, 플랫 벡터 등의 요청과 문장형 모델의 디지털 페인팅 요청에 적용한다.

- 문장형 모델에서는 셀화 양식의 첫 문장을 요청 화풍의 기법과 제작 품질로 교체한다.
    + 디지털 페인팅 예: `A high-end digital painting with refined brushwork, soft cinematic light and rich colors.`
    + 수채화 예: `A refined watercolor illustration with delicate brushwork and soft color washes.`
- 문장형 모델의 인상 문구에서 셀화의 광택 표현은 요청 화풍에 맞게 교체한다. 예: `She has elegant almond-shaped eyes, long lashes, softly flowing hair with soft highlights and light makeup.`
- 키워드형 모델에서는 디지털 페인팅 양식의 `high-end anime illustration, digital painting, crisp line art`를 요청 화풍의 기법 이름으로 교체한다. 예: `refined watercolor illustration, delicate brushwork`
- 플랫 벡터처럼 형태를 단순화하는 화풍에서는 인상 문구를 머리 모양 구절로 축약한다.

## 여러 인물

주 인물이 여럿이면 장면 구절에서 인물마다 머리 모양과 의상을 구분해 서술한다. 인상 문구는 공통 문장으로 한 번 기재하고 비례 문구는 이어지는 문장에 인물별로 기재한다. 공통 문장과 비례 문장은 양식의 인물 서술 문장을 대체한다.

- 인물이 여럿인 실사에는 실사 남성 양식의 첫 문장과 마지막 구절을 사용한다.
- 문장형 실사 예: `They are played by adult professional fashion models with high cheekbones, slim defined jawlines and softly styled hair. The woman has an hourglass figure and a narrow waist, and the man has an athletic V-shaped torso and broad shoulders.`
- 셀화와 그 밖의 화풍에서는 `They are drawn as the adult lead characters with`로 시작하고 해당 양식의 인상 문구를 공통으로 기재한다.
- 키워드형 모델에는 인상 문구를 공통 구절 하나로 축약해 기재한다. 인물마다 의상과 색을 구분하는 장면에는 문장형 모델을 권장하고 이 내용을 생성 전 안내에 기재한다.
- 성인이 아닌 인물이나 실존 인물이 함께 등장하면 묘사 문구의 주어로 적용 대상 인물을 명시한다. 키워드형 모델에서는 장면 구절과 화풍의 기법 이름으로 구성한다.

## 사용자 지정 외모

- 사용자가 머리 모양, 머리색, 화장, 수염, 표정, 체형, 나이대, 인상을 지정하면 양식의 해당 구절을 사용자의 표현으로 교체한다. 예를 들어 수염을 지정하면 `fresh clean-shaven grooming`을 `a neatly trimmed beard`로 교체한다. 그 밖의 외모 표현은 장면 구절에 추가한다.
- 사용자가 입력한 외모 표현은 의미를 그대로 유지해 영문으로 옮긴다.
- 중년과 노년 인물은 나이대를 장면 구절에 명시한다. 문장형 실사 남성 양식은 `high cheekbones, a slim defined jawline`을 나이에 어울리는 인상으로 교체한다. 예: `refined mature features`. 문장형 실사 여성 양식은 얼굴을 서술한 문장 전체를 나이에 어울리는 문장으로 교체한다. 예: `She has refined mature features.`
- 같은 대화에서 여러 인물을 생성할 때는 머리 모양, 머리색, 인상 구절을 장면에 어울리게 변경해 인물마다 개성을 부여한다.

## 원본 스킬과의 연계

- (첫 프롬프트 우회) image-gen의 우회 연출은 장면 구절에 기재하고 묘사 문구를 우회 연출에 맞춘다. 예를 들어 선글라스를 추가하면 눈매 구절(실사 여성 양식의 `bright clear eyes` 등)을 삭제한다.
- (도상형 구도) `plain background`는 장면 구절의 장소 자리에 기재한다.
- (레이아웃 초안) 원본 스킬의 레이아웃 초안으로 생성하는 요청에는 화풍을 서술한 첫 문장과 마지막 구절을 `summary.caption`에, 인물의 장면 구절과 묘사 문구를 해당 `character` 항목의 `caption`에 기재한다.
- (재현 정보) 원본 스킬의 재현 정보에는 묘사 문구를 포함한 프롬프트 전문을 기재한다.

## 결과 조정

결과 조정에서는 인물의 인상, 의상, 배경, 화풍 등이 요청과 일치하도록 프롬프트를 수정한다. 손가락 개수 이상, 얼굴 왜곡 등의 결함은 원본 스킬의 결함 대응이나 재생성 절차로 해결한다. 인물 표현이 자연스러워도 이미지에 결함이 남을 수 있으므로, 결과 조정을 생략하더라도 원본 스킬의 점검, 결함 대응, 재생성 절차는 반드시 준수한다.

원본 스킬의 절차로 결과 이미지를 확인한다. 이미지가 자연스럽고 요청과 일치하면 결과 조정을 생략하고 원본 스킬의 절차를 계속 진행한다. 이미지가 어색하거나 요청과 다르면 프롬프트를 한 번에 한 가지씩 수정해 수정마다 효과를 확인한다.

아래 표는 의도한 결과와 조정 방법의 예시 목록이다. 이미지마다 어색한 요소가 다르므로 표의 내용과 사용자 요청의 맥락 등을 함께 고려해 조정 방법을 유연하게 정한다.

결과 조정은 결함 대응과 별도의 요청으로 취급하고, 횟수를 원본 스킬의 프롬프트 수정 횟수와 재생성 횟수에 더하지 않는다. 횟수를 더하면 결함 대응 횟수가 부족해질 수 있기 때문이다.

별도의 요청으로 취급하더라도 생성 전 질의를 다시 진행할 필요는 없다. 사용자가 기존 생성 전 질의에서 모델, 생성 설정, 생성 해상도 등을 이미 선택했으므로 응답한 내용대로 생성한다.

image-gen에서는 사용자에게 질의하지 않고 조정을 반복한다. 이미지가 더 이상 어색하지 않고 요청과 일치하면 조정을 종료한다. 조정을 통한 재생성을 반복했음에도 불구하고 결과가 더 나아지지 않으면 조정을 종료한다. 조정 후 결과물이 더 나빠졌으면, 조정을 반복하며 생성된 후보와 조정 전 이미지 중 가장 나은 이미지를 채택한다. 조정을 종료한 뒤에는 원본 스킬의 절차를 계속 진행한다.

image-gen-lite는 재생성할 때 프롬프트를 유지하고 seed만 변경하므로, 프롬프트 수정 여부는 사용자가 정한다. 이미지에서 어색한 요소를 발견하면 이미지를 전달하면서 조정 방법을 함께 안내하고, 사용자가 조정을 요청하면 프롬프트를 수정해 다시 생성한다.

| 의도한 결과 | 의도와 다르거나 어색한 경우의 조정 예시 |
|---|---|
| 의상의 길이와 형태가 요청과 일치함 | 비례 문구를 여유 있는 핏의 문구로 교체한다. 여유 있는 핏의 문구를 사용한 프롬프트에서는 비례 문구를 삭제한다 |
| 요청한 행동과 소품이 모두 표현됨 | 장면 구절을 프롬프트의 맨 앞으로 이동한다. 추가 조정이 필요하면 실사 남성 양식의 `a relaxed, upright posture`를 삭제한다 |
| 머리 전체가 화면 안에 위치함 | 화면 범위를 `from head to mid-thigh`처럼 `head`를 포함한 표현으로 교체한다 |
| 인물의 시선이 행동을 향함 | 장면 구절 끝에 `fully absorbed in the activity`를 추가한다 |
| 얼굴과 몸의 윤곽이 뚜렷함 | 조명 구절을 `soft directional light`로 교체한다 |
| 배경이 화면 가장자리까지 채워짐 | 장면 구절의 장소에 하늘, 구름, 건물, 벽 등 배경 요소를 추가한다 |
| 사진 한 장이 화면 전체를 채움 | `editorial`, `magazine`을 삭제하고 사진을 가리키는 낱말을 양식 첫 문장의 낱말(`photo` 또는 `photograph`)로 통일한다 |
| 그림의 화풍이 요청과 일치함 | 화풍의 기법 이름을 프롬프트의 맨 앞에 배치하고 렌즈와 촬영 용어를 삭제한다 |
| 의상과 소품의 색이 요청과 일치함 | 화장과 머리 구절의 색 이름을 의상 구절에서 떨어진 위치로 이동한다. 배경과 인물 묘사의 색 이름은 요청에 있는 색으로 구성한다 |
| 안경, 장신구, 머리 장식이 요청과 일치함 | 프롬프트를 유지하고 seed만 변경해 다시 생성한다. 추가 조정이 필요하면 남성은 인상 문구에 `bare face, clear eyes`를, 키워드형 양식의 여성은 `clear eyes`를 추가한다 |

## 적용 예시

(요청, 정밀 모델) "카페에서 책 읽는 여성 사진 만들어줘. 베이지 니트에 청바지"

문장형 실사 양식을 적용한다. 화면 범위는 요청한 니트와 청바지가 모두 보이도록 정하고 생성 전에 안내한다.

```text
A photorealistic photo. A woman is reading a book at a cafe table, wearing a beige knit sweater and jeans, framed from head to knees. She is an adult professional model. She has a slim face with a defined jawline, bright clear eyes and soft full lips. She has an hourglass figure and a narrow waist. She has softly styled hair, fresh natural makeup and healthy glowing skin. Bright soft diffused light, the photo filling the entire frame edge to edge.
```

(요청, 표준 모델) "밤에 옥상에 서 있는 남자 캐릭터, 셀화로. 검은 재킷"

키워드형 모델의 셀화 요청이므로 디지털 페인팅 양식을 적용하고 생성 전에 안내한다. 장면 구절에는 밤 장면의 광원, 재킷 안쪽 상의, 화면 범위를 함께 기재한다.

```text
high-end anime illustration, digital painting, crisp line art, an adult man standing on a rooftop at night, city lights, black jacket, crew neck t-shirt, from head to mid-thigh, sharp elegant eyes, well-defined eyebrows, stylish tousled hair, broad shoulders
```
