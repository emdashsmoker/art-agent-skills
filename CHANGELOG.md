# Changelog

Dates are in UTC.

날짜는 UTC 기준으로 표기

<!--
Changelog rules
- (Timing) Record each pull request right after it is merged into main.
- (Scope) Check all main history since the last commit that changed CHANGELOG.md and record every merge that is still missing.
- (History command) TZ=UTC git log --first-parent --date=format-local:%Y-%m-%d origin/main
- (Date) Use the UTC date of the merge commit in YYYY-MM-DD format.
- (Date order) Keep the newest date at the top.
- (Entry unit) Write one entry for each change that users can notice.
- (Grouping) Combine same-day pull requests on the same topic into one entry and list every pull request number.
- (Splitting) Split a pull request that contains unrelated changes into separate entries.
- (Skill header) Group the entries of each date under ### headers named after the folders under skills/. Use ### Common for repository-wide changes and changes that apply to every skill. Repeat a change that applies to several skills under each of their headers.
- (Entry order) Put the Common header first and sort the other headers by skill folder name. List the entries under each header in pull request order.
- (English entries) List the English entries first under each header with the "-" bullet.
- (Korean entries) Leave one blank line after the English entries and list the same changes in the same order with the "*" bullet so that they render as a separate list.
- (English format) - Description that starts with the change type verb (#PR number)
- (Korean format) * Korean noun-ending description that ends with the change type word (#PR number)
- (Korean style) Write each Korean entry in formal note style as a simple sentence (단문) with a noun ending. Keep one subject-predicate relation per entry, turn other clauses into noun phrases, and split an entry that carries two messages. Avoid colloquial expressions and placeholder nouns such as 것, 곳, 거, 셈 and 부분.
- (Change types) Added (추가), Changed (변경), Fixed (수정), Removed (삭제), Action needed (필요)
- (Include) Changes to skill outputs, usage steps, or installation.
- (Exclude) Typo and wording fixes, demo image replacements, README changes unrelated to installation, internal refactoring without behavior changes, and commits that only change CHANGELOG.md.
- (Push) Commit on top of the latest main and push directly to main.
-->

## 2026-12-06

### cel-glow-atelier
- Added a check to the wrapping item of references/inspection.md for a garment that runs past its neckline, sleeve ends, or hem and covers skin (#57)
- Added a placement check to references/inspection.md for glasses, earphones, earrings, hairpins, and other items worn on the face and head (#58)
- Added an animal check to references/inspection.md for the number of body parts, the facial features, and the body shape and proportions (#59)
- Added face and hair checks to references/inspection.md for the placement of the facial features, the gaze, scalp coverage, and how much of the face the hair covers (#61)
- Added grip and footwear checks to references/inspection.md for the fingers around a held object and the shoe around the foot and ankle (#61)
- Added a check to the placement item of references/inspection.md for hats, helmets, hoods, masks, and other items that cover the head (#61)
- Added an overlap section to references/inspection.md that checks the depth order, occlusion, boundary, hidden form, and volume of overlapping limbs, hands, feet, faces, and other forms (#63)
- Added an overflow section to references/inspection.md that checks forms and colors against the frame edge, outlines, containing forms, garment ends, and supporting surfaces (#63)
- Added target states for folded arms and crossed legs and an entry for forms that reach the frame edge to the defect-prone subjects of references/inspection.md (#63)
- Changed the staging adjustment of references/inspection.md to cover a change of what is pictured, the composition, or the pose and a workaround for the defect (#63)
- Added checks to the overlap section of references/inspection.md for objects, furniture, an object in a container, and background lines behind a form (#65)
- Added a check to the occlusion item of references/inspection.md for forms seen through glass, lenses, and garments of see-through material (#65)
- Added checks to the overflow section of references/inspection.md for objects at the frame edge, object and surface patterns, and forms inside a container, a frame, or a wall (#65)
- Added a background check to references/inspection.md for the horizon, lines that follow the perspective of the scene, and repeated forms (#65)
- Added contact, part-count, and symmetry checks for objects to references/inspection.md (#65)
- Added grouped or contained objects, see-through materials, background lines behind a form, and repeated forms to the defect-prone subjects of references/inspection.md (#65)
- Added a check to the overflow section of references/inspection.md for a garment opening that goes around the limb and for a thin strip of skin left outside the garment (#67)
- Added checks to the wrapping item of references/inspection.md for where each piece of a garment sits and for a garment line on the center line of the body (#67)
- Added head direction checks to references/inspection.md for the parts of the head seen from one direction and for how far the head turns (#67)
- Added checks to the grip item of references/inspection.md for the path of a held object through the hand, a flexible object, and an object held between two fingers (#67)
- Added places where a limb comes out of a garment and garments placed against the center line of the body to the defect-prone subjects of references/inspection.md (#67)
- Changed the inspection order of references/inspection.md to zoom in on every hand that holds an object and every garment opening that a limb comes out of (#67)
- Changed the back view guidance of SKILL.md and references/figure-spec.md to recommend the profile look-back and to use the three-quarter look-back when the user asks for it (#67)

* references/inspection.md 감쌈 항목에 옷이 목선, 소매 끝, 밑단을 넘어 살을 덮는 결함의 검수 기준 추가 (#57)
* references/inspection.md에 안경, 이어폰, 귀걸이, 머리핀 등 얼굴과 머리 착용물의 착용 위치 검수 기준 추가 (#58)
* references/inspection.md에 동물의 신체 부위 수, 이목구비, 몸의 모양과 비례의 검수 기준 추가 (#59)
* references/inspection.md에 이목구비의 위치, 시선, 두피 덮임, 얼굴을 덮는 머리카락 범위 등 얼굴과 머리카락의 검수 기준 추가 (#61)
* references/inspection.md에 사물을 쥔 손가락과 발을 감싼 신발의 검수 기준 추가 (#61)
* references/inspection.md 착용 위치 항목에 모자, 헬멧, 후드, 마스크 등 머리를 덮는 착용물의 검수 기준 추가 (#61)
* references/inspection.md에 겹친 팔다리, 손, 발, 얼굴 등의 앞뒤 순서, 가림, 경계, 가려진 형태, 부피를 확인하는 겹침 절 추가 (#63)
* references/inspection.md에 화면 틀, 윤곽, 담긴 형태, 옷과 착용물의 끝, 받치는 면을 넘은 형태와 색을 확인하는 넘침 절 추가 (#63)
* references/inspection.md 결함이 잦은 소재에 팔짱과 꼰 다리의 목표 상태 및 화면 가장자리에 닿는 형태 추가 (#63)
* references/inspection.md 연출 조정의 범위를 피사체 변경, 구도 변경, 자세 변경, 결함 우회 등으로 변경 (#63)
* references/inspection.md 겹침 절에 사물, 가구, 그릇에 담긴 사물, 형태 뒤를 지나는 배경의 선 등의 검수 기준 추가 (#65)
* references/inspection.md 가림 항목에 유리, 렌즈, 비치는 재질의 옷 등의 뒤로 비쳐 보이는 형태의 검수 기준 추가 (#65)
* references/inspection.md 넘침 절에 화면 가장자리의 사물, 사물과 면의 무늬, 그릇과 틀과 벽면 안에 놓이는 형태 등의 검수 기준 추가 (#65)
* references/inspection.md에 지평선, 장면의 투시를 따르는 선, 되풀이되는 형태 등 배경의 검수 기준 추가 (#65)
* references/inspection.md에 사물의 접촉, 부품 수, 대칭의 검수 기준 추가 (#65)
* references/inspection.md 결함이 잦은 소재에 담아 놓은 사물, 비치는 재질, 형태 뒤를 지나는 배경의 선, 되풀이되는 형태 추가 (#65)
* references/inspection.md 넘침 절에 팔다리를 두르는 옷 입구의 너비와 옷 바깥에 남은 가는 살색 띠의 검수 기준 추가 (#67)
* references/inspection.md 감쌈 항목에 옷 조각이 놓이는 몸의 자리와 몸의 중심선에 맞는 옷 중심선의 검수 기준 추가 (#67)
* references/inspection.md에 머리 부위의 방향 일치와 머리가 돌아가는 범위의 검수 기준 추가 (#67)
* references/inspection.md 쥠 항목에 쥔 사물이 손을 지나는 자리, 휘는 사물, 두 손가락 사이에 끼운 사물의 검수 기준 추가 (#67)
* references/inspection.md 결함이 잦은 소재에 팔다리가 옷에서 나오는 자리 및 몸의 중심선에 맞추어 놓이는 옷 추가 (#67)
* references/inspection.md 검수 순서를 사물을 쥔 손과 팔다리가 나오는 옷의 입구를 모두 확대하는 순서로 변경 (#67)
* SKILL.md와 references/figure-spec.md의 뒷모습 돌아보기 안내를 옆얼굴 권장 및 사용자 지정 시 반측면 사용으로 변경 (#67)

### clay-cel-canvas
- Changed the rounds of rendering and inspection needed for one picture from 5-15 to at least 5 (#57)
- Added a check to the wrapping item of references/inspection.md for a garment that runs past its neckline, sleeve ends, or hem and covers skin (#57)
- Added a placement check to references/inspection.md for glasses, earphones, earrings, hairpins, and other items worn on the face and head (#58)
- Added an animal check to references/inspection.md for the number of body parts, the facial features, and the body shape and proportions (#59)
- Added face and hair checks to references/inspection.md for the placement of the facial features, the gaze, scalp coverage, and how much of the face the hair covers (#61)
- Added grip and footwear checks to references/inspection.md for the fingers around a held object and the shoe around the foot and ankle (#61)
- Added a check to the placement item of references/inspection.md for hats, helmets, hoods, masks, and other items that cover the head (#61)
- Added an overlap section to references/inspection.md that checks the depth order, occlusion, boundary, hidden form, and volume of overlapping limbs, hands, feet, faces, and other forms (#63)
- Added an overflow section to references/inspection.md that checks forms and colors against the frame edge, outlines, containing forms, garment ends, and supporting surfaces (#63)
- Added target states for folded arms and crossed legs and an entry for forms that reach the frame edge to the defect-prone subjects of references/inspection.md (#63)
- Changed the staging adjustment of references/inspection.md to cover a change of what is pictured, the composition, or the pose and a workaround for the defect (#63)
- Added checks to the overlap section of references/inspection.md for objects, furniture, an object in a container, and background lines behind a form (#65)
- Added a check to the occlusion item of references/inspection.md for forms seen through glass, lenses, and garments of see-through material (#65)
- Added checks to the overflow section of references/inspection.md for objects at the frame edge, object and surface patterns, and forms inside a container, a frame, or a wall (#65)
- Added a background check to references/inspection.md for the horizon, lines that follow the perspective of the scene, and repeated forms (#65)
- Added contact, part-count, and symmetry checks for objects to references/inspection.md (#65)
- Added grouped or contained objects, see-through materials, background lines behind a form, and repeated forms to the defect-prone subjects of references/inspection.md (#65)
- Added a check to the overflow section of references/inspection.md for a garment opening that goes around the limb and for a thin strip of skin left outside the garment (#67)
- Added checks to the wrapping item of references/inspection.md for where each piece of a garment sits and for a garment line on the center line of the body (#67)
- Added head direction checks to references/inspection.md for the parts of the head seen from one direction and for how far the head turns (#67)
- Added checks to the grip item of references/inspection.md for the path of a held object through the hand, a flexible object, and an object held between two fingers (#67)
- Added places where a limb comes out of a garment and garments placed against the center line of the body to the defect-prone subjects of references/inspection.md (#67)
- Changed the inspection order of references/inspection.md to zoom in on every hand that holds an object and every garment opening that a limb comes out of (#67)

* 한 장에 필요한 렌더링과 검수의 반복 횟수를 5-15회에서 5회 이상으로 변경 (#57)
* references/inspection.md 감쌈 항목에 옷이 목선, 소매 끝, 밑단을 넘어 살을 덮는 결함의 검수 기준 추가 (#57)
* references/inspection.md에 안경, 이어폰, 귀걸이, 머리핀 등 얼굴과 머리 착용물의 착용 위치 검수 기준 추가 (#58)
* references/inspection.md에 동물의 신체 부위 수, 이목구비, 몸의 모양과 비례의 검수 기준 추가 (#59)
* references/inspection.md에 이목구비의 위치, 시선, 두피 덮임, 얼굴을 덮는 머리카락 범위 등 얼굴과 머리카락의 검수 기준 추가 (#61)
* references/inspection.md에 사물을 쥔 손가락과 발을 감싼 신발의 검수 기준 추가 (#61)
* references/inspection.md 착용 위치 항목에 모자, 헬멧, 후드, 마스크 등 머리를 덮는 착용물의 검수 기준 추가 (#61)
* references/inspection.md에 겹친 팔다리, 손, 발, 얼굴 등의 앞뒤 순서, 가림, 경계, 가려진 형태, 부피를 확인하는 겹침 절 추가 (#63)
* references/inspection.md에 화면 틀, 윤곽, 담긴 형태, 옷과 착용물의 끝, 받치는 면을 넘은 형태와 색을 확인하는 넘침 절 추가 (#63)
* references/inspection.md 결함이 잦은 소재에 팔짱과 꼰 다리의 목표 상태 및 화면 가장자리에 닿는 형태 추가 (#63)
* references/inspection.md 연출 조정의 범위를 피사체 변경, 구도 변경, 자세 변경, 결함 우회 등으로 변경 (#63)
* references/inspection.md 겹침 절에 사물, 가구, 그릇에 담긴 사물, 형태 뒤를 지나는 배경의 선 등의 검수 기준 추가 (#65)
* references/inspection.md 가림 항목에 유리, 렌즈, 비치는 재질의 옷 등의 뒤로 비쳐 보이는 형태의 검수 기준 추가 (#65)
* references/inspection.md 넘침 절에 화면 가장자리의 사물, 사물과 면의 무늬, 그릇과 틀과 벽면 안에 놓이는 형태 등의 검수 기준 추가 (#65)
* references/inspection.md에 지평선, 장면의 투시를 따르는 선, 되풀이되는 형태 등 배경의 검수 기준 추가 (#65)
* references/inspection.md에 사물의 접촉, 부품 수, 대칭의 검수 기준 추가 (#65)
* references/inspection.md 결함이 잦은 소재에 담아 놓은 사물, 비치는 재질, 형태 뒤를 지나는 배경의 선, 되풀이되는 형태 추가 (#65)
* references/inspection.md 넘침 절에 팔다리를 두르는 옷 입구의 너비와 옷 바깥에 남은 가는 살색 띠의 검수 기준 추가 (#67)
* references/inspection.md 감쌈 항목에 옷 조각이 놓이는 몸의 자리와 몸의 중심선에 맞는 옷 중심선의 검수 기준 추가 (#67)
* references/inspection.md에 머리 부위의 방향 일치와 머리가 돌아가는 범위의 검수 기준 추가 (#67)
* references/inspection.md 쥠 항목에 쥔 사물이 손을 지나는 자리, 휘는 사물, 두 손가락 사이에 끼운 사물의 검수 기준 추가 (#67)
* references/inspection.md 결함이 잦은 소재에 팔다리가 옷에서 나오는 자리 및 몸의 중심선에 맞추어 놓이는 옷 추가 (#67)
* references/inspection.md 검수 순서를 사물을 쥔 손과 팔다리가 나오는 옷의 입구를 모두 확대하는 순서로 변경 (#67)

### dollhouse-maker
- Added a check to the wrapping item of references/inspection.md for a garment that runs past its neckline, sleeve ends, or hem and covers skin (#57)
- Added a placement check to references/inspection.md for glasses, earphones, earrings, hairpins, and other items worn on the face and head (#58)
- Added an animal check to references/inspection.md for the number of body parts, the facial features, and the body shape and proportions (#59)
- Added face and hair checks to references/inspection.md for the placement of the facial features, the gaze, scalp coverage, and how much of the face the hair covers (#61)
- Added grip and footwear checks to references/inspection.md for the fingers around a held object and the shoe around the foot and ankle (#61)
- Added a check to the placement item of references/inspection.md for hats, helmets, hoods, masks, and other items that cover the head (#61)
- Added an overlap section to references/inspection.md that checks the depth order, occlusion, boundary, hidden form, and volume of overlapping limbs, hands, feet, faces, and other forms (#63)
- Added an overflow section to references/inspection.md that checks forms and colors against the frame edge, outlines, containing forms, garment ends, and supporting surfaces (#63)
- Added target states for folded arms and crossed legs and an entry for forms that reach the frame edge to the defect-prone subjects of references/inspection.md (#63)
- Changed the staging adjustment of references/inspection.md to cover a change of what is pictured, the composition, or the pose and a workaround for the defect (#63)
- Added checks to the overlap section of references/inspection.md for objects, furniture, an object in a container, and background lines behind a form (#65)
- Added a check to the occlusion item of references/inspection.md for forms seen through glass, lenses, and garments of see-through material (#65)
- Added checks to the overflow section of references/inspection.md for objects at the frame edge, object and surface patterns, and forms inside a container, a frame, or a wall (#65)
- Added a background check to references/inspection.md for the horizon, lines that follow the perspective of the scene, and repeated forms (#65)
- Added contact, part-count, and symmetry checks for objects to references/inspection.md (#65)
- Added grouped or contained objects, see-through materials, background lines behind a form, and repeated forms to the defect-prone subjects of references/inspection.md (#65)
- Added a check to the overflow section of references/inspection.md for a garment opening that goes around the limb and for a thin strip of skin left outside the garment (#67)
- Added checks to the wrapping item of references/inspection.md for where each piece of a garment sits and for a garment line on the center line of the body (#67)
- Added head direction checks to references/inspection.md for the parts of the head seen from one direction and for how far the head turns (#67)
- Added checks to the grip item of references/inspection.md for the path of a held object through the hand, a flexible object, and an object held between two fingers (#67)
- Added places where a limb comes out of a garment and garments placed against the center line of the body to the defect-prone subjects of references/inspection.md (#67)
- Changed the inspection order of references/inspection.md to zoom in on every hand that holds an object and every garment opening that a limb comes out of (#67)

* references/inspection.md 감쌈 항목에 옷이 목선, 소매 끝, 밑단을 넘어 살을 덮는 결함의 검수 기준 추가 (#57)
* references/inspection.md에 안경, 이어폰, 귀걸이, 머리핀 등 얼굴과 머리 착용물의 착용 위치 검수 기준 추가 (#58)
* references/inspection.md에 동물의 신체 부위 수, 이목구비, 몸의 모양과 비례의 검수 기준 추가 (#59)
* references/inspection.md에 이목구비의 위치, 시선, 두피 덮임, 얼굴을 덮는 머리카락 범위 등 얼굴과 머리카락의 검수 기준 추가 (#61)
* references/inspection.md에 사물을 쥔 손가락과 발을 감싼 신발의 검수 기준 추가 (#61)
* references/inspection.md 착용 위치 항목에 모자, 헬멧, 후드, 마스크 등 머리를 덮는 착용물의 검수 기준 추가 (#61)
* references/inspection.md에 겹친 팔다리, 손, 발, 얼굴 등의 앞뒤 순서, 가림, 경계, 가려진 형태, 부피를 확인하는 겹침 절 추가 (#63)
* references/inspection.md에 화면 틀, 윤곽, 담긴 형태, 옷과 착용물의 끝, 받치는 면을 넘은 형태와 색을 확인하는 넘침 절 추가 (#63)
* references/inspection.md 결함이 잦은 소재에 팔짱과 꼰 다리의 목표 상태 및 화면 가장자리에 닿는 형태 추가 (#63)
* references/inspection.md 연출 조정의 범위를 피사체 변경, 구도 변경, 자세 변경, 결함 우회 등으로 변경 (#63)
* references/inspection.md 겹침 절에 사물, 가구, 그릇에 담긴 사물, 형태 뒤를 지나는 배경의 선 등의 검수 기준 추가 (#65)
* references/inspection.md 가림 항목에 유리, 렌즈, 비치는 재질의 옷 등의 뒤로 비쳐 보이는 형태의 검수 기준 추가 (#65)
* references/inspection.md 넘침 절에 화면 가장자리의 사물, 사물과 면의 무늬, 그릇과 틀과 벽면 안에 놓이는 형태 등의 검수 기준 추가 (#65)
* references/inspection.md에 지평선, 장면의 투시를 따르는 선, 되풀이되는 형태 등 배경의 검수 기준 추가 (#65)
* references/inspection.md에 사물의 접촉, 부품 수, 대칭의 검수 기준 추가 (#65)
* references/inspection.md 결함이 잦은 소재에 담아 놓은 사물, 비치는 재질, 형태 뒤를 지나는 배경의 선, 되풀이되는 형태 추가 (#65)
* references/inspection.md 넘침 절에 팔다리를 두르는 옷 입구의 너비와 옷 바깥에 남은 가는 살색 띠의 검수 기준 추가 (#67)
* references/inspection.md 감쌈 항목에 옷 조각이 놓이는 몸의 자리와 몸의 중심선에 맞는 옷 중심선의 검수 기준 추가 (#67)
* references/inspection.md에 머리 부위의 방향 일치와 머리가 돌아가는 범위의 검수 기준 추가 (#67)
* references/inspection.md 쥠 항목에 쥔 사물이 손을 지나는 자리, 휘는 사물, 두 손가락 사이에 끼운 사물의 검수 기준 추가 (#67)
* references/inspection.md 결함이 잦은 소재에 팔다리가 옷에서 나오는 자리 및 몸의 중심선에 맞추어 놓이는 옷 추가 (#67)
* references/inspection.md 검수 순서를 사물을 쥔 손과 팔다리가 나오는 옷의 입구를 모두 확대하는 순서로 변경 (#67)

### flat-painterly
- Added a check to the wrapping item of references/inspection.md for a garment that runs past its neckline, sleeve ends, or hem and covers skin (#57)
- Added a placement check to references/inspection.md for glasses, earphones, earrings, hairpins, and other items worn on the face and head (#58)
- Added an animal check to references/inspection.md for the number of body parts, the facial features, and the body shape and proportions (#59)
- Added face and hair checks to references/inspection.md for the placement of the facial features, the gaze, scalp coverage, and how much of the face the hair covers (#61)
- Added grip and footwear checks to references/inspection.md for the fingers around a held object and the shoe around the foot and ankle (#61)
- Added a check to the placement item of references/inspection.md for hats, helmets, hoods, masks, and other items that cover the head (#61)
- Added an overlap section to references/inspection.md that checks the depth order, occlusion, boundary, hidden form, and volume of overlapping limbs, hands, feet, faces, and other forms (#63)
- Added an overflow section to references/inspection.md that checks forms and colors against the frame edge, outlines, containing forms, garment ends, and supporting surfaces (#63)
- Added target states for folded arms and crossed legs and an entry for forms that reach the frame edge to the defect-prone subjects of references/inspection.md (#63)
- Changed the staging adjustment of references/inspection.md to cover a change of what is pictured, the composition, or the pose and a workaround for the defect (#63)
- Added checks to the overlap section of references/inspection.md for objects, furniture, an object in a container, and background lines behind a form (#65)
- Added a check to the occlusion item of references/inspection.md for forms seen through glass, lenses, and garments of see-through material (#65)
- Added checks to the overflow section of references/inspection.md for objects at the frame edge, object and surface patterns, and forms inside a container, a frame, or a wall (#65)
- Added a background check to references/inspection.md for the horizon, lines that follow the perspective of the scene, and repeated forms (#65)
- Added contact, part-count, and symmetry checks for objects to references/inspection.md (#65)
- Added grouped or contained objects, see-through materials, background lines behind a form, and repeated forms to the defect-prone subjects of references/inspection.md (#65)
- Added a check to the overflow section of references/inspection.md for a garment opening that goes around the limb and for a thin strip of skin left outside the garment (#67)
- Added checks to the wrapping item of references/inspection.md for where each piece of a garment sits and for a garment line on the center line of the body (#67)
- Added head direction checks to references/inspection.md for the parts of the head seen from one direction and for how far the head turns (#67)
- Added checks to the grip item of references/inspection.md for the path of a held object through the hand, a flexible object, and an object held between two fingers (#67)
- Added places where a limb comes out of a garment and garments placed against the center line of the body to the defect-prone subjects of references/inspection.md (#67)
- Changed the inspection order of references/inspection.md to zoom in on every hand that holds an object and every garment opening that a limb comes out of (#67)

* references/inspection.md 감쌈 항목에 옷이 목선, 소매 끝, 밑단을 넘어 살을 덮는 결함의 검수 기준 추가 (#57)
* references/inspection.md에 안경, 이어폰, 귀걸이, 머리핀 등 얼굴과 머리 착용물의 착용 위치 검수 기준 추가 (#58)
* references/inspection.md에 동물의 신체 부위 수, 이목구비, 몸의 모양과 비례의 검수 기준 추가 (#59)
* references/inspection.md에 이목구비의 위치, 시선, 두피 덮임, 얼굴을 덮는 머리카락 범위 등 얼굴과 머리카락의 검수 기준 추가 (#61)
* references/inspection.md에 사물을 쥔 손가락과 발을 감싼 신발의 검수 기준 추가 (#61)
* references/inspection.md 착용 위치 항목에 모자, 헬멧, 후드, 마스크 등 머리를 덮는 착용물의 검수 기준 추가 (#61)
* references/inspection.md에 겹친 팔다리, 손, 발, 얼굴 등의 앞뒤 순서, 가림, 경계, 가려진 형태, 부피를 확인하는 겹침 절 추가 (#63)
* references/inspection.md에 화면 틀, 윤곽, 담긴 형태, 옷과 착용물의 끝, 받치는 면을 넘은 형태와 색을 확인하는 넘침 절 추가 (#63)
* references/inspection.md 결함이 잦은 소재에 팔짱과 꼰 다리의 목표 상태 및 화면 가장자리에 닿는 형태 추가 (#63)
* references/inspection.md 연출 조정의 범위를 피사체 변경, 구도 변경, 자세 변경, 결함 우회 등으로 변경 (#63)
* references/inspection.md 겹침 절에 사물, 가구, 그릇에 담긴 사물, 형태 뒤를 지나는 배경의 선 등의 검수 기준 추가 (#65)
* references/inspection.md 가림 항목에 유리, 렌즈, 비치는 재질의 옷 등의 뒤로 비쳐 보이는 형태의 검수 기준 추가 (#65)
* references/inspection.md 넘침 절에 화면 가장자리의 사물, 사물과 면의 무늬, 그릇과 틀과 벽면 안에 놓이는 형태 등의 검수 기준 추가 (#65)
* references/inspection.md에 지평선, 장면의 투시를 따르는 선, 되풀이되는 형태 등 배경의 검수 기준 추가 (#65)
* references/inspection.md에 사물의 접촉, 부품 수, 대칭의 검수 기준 추가 (#65)
* references/inspection.md 결함이 잦은 소재에 담아 놓은 사물, 비치는 재질, 형태 뒤를 지나는 배경의 선, 되풀이되는 형태 추가 (#65)
* references/inspection.md 넘침 절에 팔다리를 두르는 옷 입구의 너비와 옷 바깥에 남은 가는 살색 띠의 검수 기준 추가 (#67)
* references/inspection.md 감쌈 항목에 옷 조각이 놓이는 몸의 자리와 몸의 중심선에 맞는 옷 중심선의 검수 기준 추가 (#67)
* references/inspection.md에 머리 부위의 방향 일치와 머리가 돌아가는 범위의 검수 기준 추가 (#67)
* references/inspection.md 쥠 항목에 쥔 사물이 손을 지나는 자리, 휘는 사물, 두 손가락 사이에 끼운 사물의 검수 기준 추가 (#67)
* references/inspection.md 결함이 잦은 소재에 팔다리가 옷에서 나오는 자리 및 몸의 중심선에 맞추어 놓이는 옷 추가 (#67)
* references/inspection.md 검수 순서를 사물을 쥔 손과 팔다리가 나오는 옷의 입구를 모두 확대하는 순서로 변경 (#67)

### geometric-illustration
- Added a check to the wrapping item of references/inspection.md for a garment that runs past its neckline, sleeve ends, or hem and covers skin (#57)
- Added a placement check to references/inspection.md for glasses, earphones, earrings, hairpins, and other items worn on the face and head (#58)
- Added an animal check to references/inspection.md for the number of body parts, the facial features, and the body shape and proportions (#59)
- Added face and hair checks to references/inspection.md for the placement of the facial features, the gaze, scalp coverage, and how much of the face the hair covers (#61)
- Added grip and footwear checks to references/inspection.md for the fingers around a held object and the shoe around the foot and ankle (#61)
- Added a check to the placement item of references/inspection.md for hats, helmets, hoods, masks, and other items that cover the head (#61)
- Added an overlap section to references/inspection.md that checks the depth order, occlusion, boundary, hidden form, and volume of overlapping limbs, hands, feet, faces, and other forms (#63)
- Added an overflow section to references/inspection.md that checks forms and colors against the frame edge, outlines, containing forms, garment ends, and supporting surfaces (#63)
- Added target states for folded arms and crossed legs and an entry for forms that reach the frame edge to the defect-prone subjects of references/inspection.md (#63)
- Changed the staging adjustment of references/inspection.md to cover a change of what is pictured, the composition, or the pose and a workaround for the defect (#63)
- Added checks to the overlap section of references/inspection.md for objects, furniture, an object in a container, and background lines behind a form (#65)
- Added a check to the occlusion item of references/inspection.md for forms seen through glass, lenses, and garments of see-through material (#65)
- Added checks to the overflow section of references/inspection.md for objects at the frame edge, object and surface patterns, and forms inside a container, a frame, or a wall (#65)
- Added a background check to references/inspection.md for the horizon, lines that follow the perspective of the scene, and repeated forms (#65)
- Added contact, part-count, and symmetry checks for objects to references/inspection.md (#65)
- Added grouped or contained objects, see-through materials, background lines behind a form, and repeated forms to the defect-prone subjects of references/inspection.md (#65)
- Added a check to the overflow section of references/inspection.md for a garment opening that goes around the limb and for a thin strip of skin left outside the garment (#67)
- Added checks to the wrapping item of references/inspection.md for where each piece of a garment sits and for a garment line on the center line of the body (#67)
- Added head direction checks to references/inspection.md for the parts of the head seen from one direction and for how far the head turns (#67)
- Added checks to the grip item of references/inspection.md for the path of a held object through the hand, a flexible object, and an object held between two fingers (#67)
- Added places where a limb comes out of a garment and garments placed against the center line of the body to the defect-prone subjects of references/inspection.md (#67)
- Changed the inspection order of references/inspection.md to zoom in on every hand that holds an object and every garment opening that a limb comes out of (#67)

* references/inspection.md 감쌈 항목에 옷이 목선, 소매 끝, 밑단을 넘어 살을 덮는 결함의 검수 기준 추가 (#57)
* references/inspection.md에 안경, 이어폰, 귀걸이, 머리핀 등 얼굴과 머리 착용물의 착용 위치 검수 기준 추가 (#58)
* references/inspection.md에 동물의 신체 부위 수, 이목구비, 몸의 모양과 비례의 검수 기준 추가 (#59)
* references/inspection.md에 이목구비의 위치, 시선, 두피 덮임, 얼굴을 덮는 머리카락 범위 등 얼굴과 머리카락의 검수 기준 추가 (#61)
* references/inspection.md에 사물을 쥔 손가락과 발을 감싼 신발의 검수 기준 추가 (#61)
* references/inspection.md 착용 위치 항목에 모자, 헬멧, 후드, 마스크 등 머리를 덮는 착용물의 검수 기준 추가 (#61)
* references/inspection.md에 겹친 팔다리, 손, 발, 얼굴 등의 앞뒤 순서, 가림, 경계, 가려진 형태, 부피를 확인하는 겹침 절 추가 (#63)
* references/inspection.md에 화면 틀, 윤곽, 담긴 형태, 옷과 착용물의 끝, 받치는 면을 넘은 형태와 색을 확인하는 넘침 절 추가 (#63)
* references/inspection.md 결함이 잦은 소재에 팔짱과 꼰 다리의 목표 상태 및 화면 가장자리에 닿는 형태 추가 (#63)
* references/inspection.md 연출 조정의 범위를 피사체 변경, 구도 변경, 자세 변경, 결함 우회 등으로 변경 (#63)
* references/inspection.md 겹침 절에 사물, 가구, 그릇에 담긴 사물, 형태 뒤를 지나는 배경의 선 등의 검수 기준 추가 (#65)
* references/inspection.md 가림 항목에 유리, 렌즈, 비치는 재질의 옷 등의 뒤로 비쳐 보이는 형태의 검수 기준 추가 (#65)
* references/inspection.md 넘침 절에 화면 가장자리의 사물, 사물과 면의 무늬, 그릇과 틀과 벽면 안에 놓이는 형태 등의 검수 기준 추가 (#65)
* references/inspection.md에 지평선, 장면의 투시를 따르는 선, 되풀이되는 형태 등 배경의 검수 기준 추가 (#65)
* references/inspection.md에 사물의 접촉, 부품 수, 대칭의 검수 기준 추가 (#65)
* references/inspection.md 결함이 잦은 소재에 담아 놓은 사물, 비치는 재질, 형태 뒤를 지나는 배경의 선, 되풀이되는 형태 추가 (#65)
* references/inspection.md 넘침 절에 팔다리를 두르는 옷 입구의 너비와 옷 바깥에 남은 가는 살색 띠의 검수 기준 추가 (#67)
* references/inspection.md 감쌈 항목에 옷 조각이 놓이는 몸의 자리와 몸의 중심선에 맞는 옷 중심선의 검수 기준 추가 (#67)
* references/inspection.md에 머리 부위의 방향 일치와 머리가 돌아가는 범위의 검수 기준 추가 (#67)
* references/inspection.md 쥠 항목에 쥔 사물이 손을 지나는 자리, 휘는 사물, 두 손가락 사이에 끼운 사물의 검수 기준 추가 (#67)
* references/inspection.md 결함이 잦은 소재에 팔다리가 옷에서 나오는 자리 및 몸의 중심선에 맞추어 놓이는 옷 추가 (#67)
* references/inspection.md 검수 순서를 사물을 쥔 손과 팔다리가 나오는 옷의 입구를 모두 확대하는 순서로 변경 (#67)

### maquette-painter
- Added a check to the wrapping item of references/inspection.md for a garment that runs past its neckline, sleeve ends, or hem and covers skin (#57)
- Added a placement check to references/inspection.md for glasses, earphones, earrings, hairpins, and other items worn on the face and head (#58)
- Added an animal check to references/inspection.md for the number of body parts, the facial features, and the body shape and proportions (#59)
- Added face and hair checks to references/inspection.md for the placement of the facial features, the gaze, scalp coverage, and how much of the face the hair covers (#61)
- Added grip and footwear checks to references/inspection.md for the fingers around a held object and the shoe around the foot and ankle (#61)
- Added a check to the placement item of references/inspection.md for hats, helmets, hoods, masks, and other items that cover the head (#61)
- Added an overlap section to references/inspection.md that checks the depth order, occlusion, boundary, hidden form, and volume of overlapping limbs, hands, feet, faces, and other forms (#63)
- Added an overflow section to references/inspection.md that checks forms and colors against the frame edge, outlines, containing forms, garment ends, and supporting surfaces (#63)
- Added target states for folded arms and crossed legs and an entry for forms that reach the frame edge to the defect-prone subjects of references/inspection.md (#63)
- Changed the staging adjustment of references/inspection.md to cover a change of what is pictured, the composition, or the pose and a workaround for the defect (#63)
- Added checks to the overlap section of references/inspection.md for objects, furniture, an object in a container, and background lines behind a form (#65)
- Added a check to the occlusion item of references/inspection.md for forms seen through glass, lenses, and garments of see-through material (#65)
- Added checks to the overflow section of references/inspection.md for objects at the frame edge, object and surface patterns, and forms inside a container, a frame, or a wall (#65)
- Added a background check to references/inspection.md for the horizon, lines that follow the perspective of the scene, and repeated forms (#65)
- Added contact, part-count, and symmetry checks for objects to references/inspection.md (#65)
- Added grouped or contained objects, see-through materials, background lines behind a form, and repeated forms to the defect-prone subjects of references/inspection.md (#65)
- Added a check to the overflow section of references/inspection.md for a garment opening that goes around the limb and for a thin strip of skin left outside the garment (#67)
- Added checks to the wrapping item of references/inspection.md for where each piece of a garment sits and for a garment line on the center line of the body (#67)
- Added head direction checks to references/inspection.md for the parts of the head seen from one direction and for how far the head turns (#67)
- Added checks to the grip item of references/inspection.md for the path of a held object through the hand, a flexible object, and an object held between two fingers (#67)
- Added places where a limb comes out of a garment and garments placed against the center line of the body to the defect-prone subjects of references/inspection.md (#67)
- Changed the inspection order of references/inspection.md to zoom in on every hand that holds an object and every garment opening that a limb comes out of (#67)

* references/inspection.md 감쌈 항목에 옷이 목선, 소매 끝, 밑단을 넘어 살을 덮는 결함의 검수 기준 추가 (#57)
* references/inspection.md에 안경, 이어폰, 귀걸이, 머리핀 등 얼굴과 머리 착용물의 착용 위치 검수 기준 추가 (#58)
* references/inspection.md에 동물의 신체 부위 수, 이목구비, 몸의 모양과 비례의 검수 기준 추가 (#59)
* references/inspection.md에 이목구비의 위치, 시선, 두피 덮임, 얼굴을 덮는 머리카락 범위 등 얼굴과 머리카락의 검수 기준 추가 (#61)
* references/inspection.md에 사물을 쥔 손가락과 발을 감싼 신발의 검수 기준 추가 (#61)
* references/inspection.md 착용 위치 항목에 모자, 헬멧, 후드, 마스크 등 머리를 덮는 착용물의 검수 기준 추가 (#61)
* references/inspection.md에 겹친 팔다리, 손, 발, 얼굴 등의 앞뒤 순서, 가림, 경계, 가려진 형태, 부피를 확인하는 겹침 절 추가 (#63)
* references/inspection.md에 화면 틀, 윤곽, 담긴 형태, 옷과 착용물의 끝, 받치는 면을 넘은 형태와 색을 확인하는 넘침 절 추가 (#63)
* references/inspection.md 결함이 잦은 소재에 팔짱과 꼰 다리의 목표 상태 및 화면 가장자리에 닿는 형태 추가 (#63)
* references/inspection.md 연출 조정의 범위를 피사체 변경, 구도 변경, 자세 변경, 결함 우회 등으로 변경 (#63)
* references/inspection.md 겹침 절에 사물, 가구, 그릇에 담긴 사물, 형태 뒤를 지나는 배경의 선 등의 검수 기준 추가 (#65)
* references/inspection.md 가림 항목에 유리, 렌즈, 비치는 재질의 옷 등의 뒤로 비쳐 보이는 형태의 검수 기준 추가 (#65)
* references/inspection.md 넘침 절에 화면 가장자리의 사물, 사물과 면의 무늬, 그릇과 틀과 벽면 안에 놓이는 형태 등의 검수 기준 추가 (#65)
* references/inspection.md에 지평선, 장면의 투시를 따르는 선, 되풀이되는 형태 등 배경의 검수 기준 추가 (#65)
* references/inspection.md에 사물의 접촉, 부품 수, 대칭의 검수 기준 추가 (#65)
* references/inspection.md 결함이 잦은 소재에 담아 놓은 사물, 비치는 재질, 형태 뒤를 지나는 배경의 선, 되풀이되는 형태 추가 (#65)
* references/inspection.md 넘침 절에 팔다리를 두르는 옷 입구의 너비와 옷 바깥에 남은 가는 살색 띠의 검수 기준 추가 (#67)
* references/inspection.md 감쌈 항목에 옷 조각이 놓이는 몸의 자리와 몸의 중심선에 맞는 옷 중심선의 검수 기준 추가 (#67)
* references/inspection.md에 머리 부위의 방향 일치와 머리가 돌아가는 범위의 검수 기준 추가 (#67)
* references/inspection.md 쥠 항목에 쥔 사물이 손을 지나는 자리, 휘는 사물, 두 손가락 사이에 끼운 사물의 검수 기준 추가 (#67)
* references/inspection.md 결함이 잦은 소재에 팔다리가 옷에서 나오는 자리 및 몸의 중심선에 맞추어 놓이는 옷 추가 (#67)
* references/inspection.md 검수 순서를 사물을 쥔 손과 팔다리가 나오는 옷의 입구를 모두 확대하는 순서로 변경 (#67)

### paper-stage
- Added a check to the wrapping item of references/inspection.md for a garment that runs past its neckline, sleeve ends, or hem and covers skin (#57)
- Added a placement check to references/inspection.md for glasses, earphones, earrings, hairpins, and other items worn on the face and head (#58)
- Added an animal check to references/inspection.md for the number of body parts, the facial features, and the body shape and proportions (#59)
- Added face and hair checks to references/inspection.md for the placement of the facial features, the gaze, scalp coverage, and how much of the face the hair covers (#61)
- Added grip and footwear checks to references/inspection.md for the fingers around a held object and the shoe around the foot and ankle (#61)
- Added a check to the placement item of references/inspection.md for hats, helmets, hoods, masks, and other items that cover the head (#61)
- Added an overlap section to references/inspection.md that checks the depth order, occlusion, boundary, hidden form, and volume of overlapping limbs, hands, feet, faces, and other forms (#63)
- Added an overflow section to references/inspection.md that checks forms and colors against the frame edge, outlines, containing forms, garment ends, and supporting surfaces (#63)
- Added target states for folded arms and crossed legs and an entry for forms that reach the frame edge to the defect-prone subjects of references/inspection.md (#63)
- Changed the staging adjustment of references/inspection.md to cover a change of what is pictured, the composition, or the pose and a workaround for the defect (#63)
- Added checks to the overlap section of references/inspection.md for objects, furniture, an object in a container, and background lines behind a form (#65)
- Added a check to the occlusion item of references/inspection.md for forms seen through glass, lenses, and garments of see-through material (#65)
- Added checks to the overflow section of references/inspection.md for objects at the frame edge, object and surface patterns, and forms inside a container, a frame, or a wall (#65)
- Added a background check to references/inspection.md for the horizon, lines that follow the perspective of the scene, and repeated forms (#65)
- Added contact, part-count, and symmetry checks for objects to references/inspection.md (#65)
- Added grouped or contained objects, see-through materials, background lines behind a form, and repeated forms to the defect-prone subjects of references/inspection.md (#65)
- Added a check to the overflow section of references/inspection.md for a garment opening that goes around the limb and for a thin strip of skin left outside the garment (#67)
- Added checks to the wrapping item of references/inspection.md for where each piece of a garment sits and for a garment line on the center line of the body (#67)
- Added head direction checks to references/inspection.md for the parts of the head seen from one direction and for how far the head turns (#67)
- Added checks to the grip item of references/inspection.md for the path of a held object through the hand, a flexible object, and an object held between two fingers (#67)
- Added places where a limb comes out of a garment and garments placed against the center line of the body to the defect-prone subjects of references/inspection.md (#67)
- Changed the inspection order of references/inspection.md to zoom in on every hand that holds an object and every garment opening that a limb comes out of (#67)

* references/inspection.md 감쌈 항목에 옷이 목선, 소매 끝, 밑단을 넘어 살을 덮는 결함의 검수 기준 추가 (#57)
* references/inspection.md에 안경, 이어폰, 귀걸이, 머리핀 등 얼굴과 머리 착용물의 착용 위치 검수 기준 추가 (#58)
* references/inspection.md에 동물의 신체 부위 수, 이목구비, 몸의 모양과 비례의 검수 기준 추가 (#59)
* references/inspection.md에 이목구비의 위치, 시선, 두피 덮임, 얼굴을 덮는 머리카락 범위 등 얼굴과 머리카락의 검수 기준 추가 (#61)
* references/inspection.md에 사물을 쥔 손가락과 발을 감싼 신발의 검수 기준 추가 (#61)
* references/inspection.md 착용 위치 항목에 모자, 헬멧, 후드, 마스크 등 머리를 덮는 착용물의 검수 기준 추가 (#61)
* references/inspection.md에 겹친 팔다리, 손, 발, 얼굴 등의 앞뒤 순서, 가림, 경계, 가려진 형태, 부피를 확인하는 겹침 절 추가 (#63)
* references/inspection.md에 화면 틀, 윤곽, 담긴 형태, 옷과 착용물의 끝, 받치는 면을 넘은 형태와 색을 확인하는 넘침 절 추가 (#63)
* references/inspection.md 결함이 잦은 소재에 팔짱과 꼰 다리의 목표 상태 및 화면 가장자리에 닿는 형태 추가 (#63)
* references/inspection.md 연출 조정의 범위를 피사체 변경, 구도 변경, 자세 변경, 결함 우회 등으로 변경 (#63)
* references/inspection.md 겹침 절에 사물, 가구, 그릇에 담긴 사물, 형태 뒤를 지나는 배경의 선 등의 검수 기준 추가 (#65)
* references/inspection.md 가림 항목에 유리, 렌즈, 비치는 재질의 옷 등의 뒤로 비쳐 보이는 형태의 검수 기준 추가 (#65)
* references/inspection.md 넘침 절에 화면 가장자리의 사물, 사물과 면의 무늬, 그릇과 틀과 벽면 안에 놓이는 형태 등의 검수 기준 추가 (#65)
* references/inspection.md에 지평선, 장면의 투시를 따르는 선, 되풀이되는 형태 등 배경의 검수 기준 추가 (#65)
* references/inspection.md에 사물의 접촉, 부품 수, 대칭의 검수 기준 추가 (#65)
* references/inspection.md 결함이 잦은 소재에 담아 놓은 사물, 비치는 재질, 형태 뒤를 지나는 배경의 선, 되풀이되는 형태 추가 (#65)
* references/inspection.md 넘침 절에 팔다리를 두르는 옷 입구의 너비와 옷 바깥에 남은 가는 살색 띠의 검수 기준 추가 (#67)
* references/inspection.md 감쌈 항목에 옷 조각이 놓이는 몸의 자리와 몸의 중심선에 맞는 옷 중심선의 검수 기준 추가 (#67)
* references/inspection.md에 머리 부위의 방향 일치와 머리가 돌아가는 범위의 검수 기준 추가 (#67)
* references/inspection.md 쥠 항목에 쥔 사물이 손을 지나는 자리, 휘는 사물, 두 손가락 사이에 끼운 사물의 검수 기준 추가 (#67)
* references/inspection.md 결함이 잦은 소재에 팔다리가 옷에서 나오는 자리 및 몸의 중심선에 맞추어 놓이는 옷 추가 (#67)
* references/inspection.md 검수 순서를 사물을 쥔 손과 팔다리가 나오는 옷의 입구를 모두 확대하는 순서로 변경 (#67)

### pastel-picturebook
- Added a check to the wrapping item of references/inspection.md for a garment that runs past its neckline, sleeve ends, or hem and covers skin (#57)
- Added a placement check to references/inspection.md for glasses, earphones, earrings, hairpins, and other items worn on the face and head (#58)
- Added an animal check to references/inspection.md for the number of body parts, the facial features, and the body shape and proportions (#59)
- Added face and hair checks to references/inspection.md for the placement of the facial features, the gaze, scalp coverage, and how much of the face the hair covers (#61)
- Added grip and footwear checks to references/inspection.md for the fingers around a held object and the shoe around the foot and ankle (#61)
- Added a check to the placement item of references/inspection.md for hats, helmets, hoods, masks, and other items that cover the head (#61)
- Added an overlap section to references/inspection.md that checks the depth order, occlusion, boundary, hidden form, and volume of overlapping limbs, hands, feet, faces, and other forms (#63)
- Added an overflow section to references/inspection.md that checks forms and colors against the frame edge, outlines, containing forms, garment ends, and supporting surfaces (#63)
- Added target states for folded arms and crossed legs and an entry for forms that reach the frame edge to the defect-prone subjects of references/inspection.md (#63)
- Changed the staging adjustment of references/inspection.md to cover a change of what is pictured, the composition, or the pose and a workaround for the defect (#63)
- Added checks to the overlap section of references/inspection.md for objects, furniture, an object in a container, and background lines behind a form (#65)
- Added a check to the occlusion item of references/inspection.md for forms seen through glass, lenses, and garments of see-through material (#65)
- Added checks to the overflow section of references/inspection.md for objects at the frame edge, object and surface patterns, and forms inside a container, a frame, or a wall (#65)
- Added a background check to references/inspection.md for the horizon, lines that follow the perspective of the scene, and repeated forms (#65)
- Added contact, part-count, and symmetry checks for objects to references/inspection.md (#65)
- Added grouped or contained objects, see-through materials, background lines behind a form, and repeated forms to the defect-prone subjects of references/inspection.md (#65)
- Added a check to the overflow section of references/inspection.md for a garment opening that goes around the limb and for a thin strip of skin left outside the garment (#67)
- Added checks to the wrapping item of references/inspection.md for where each piece of a garment sits and for a garment line on the center line of the body (#67)
- Added head direction checks to references/inspection.md for the parts of the head seen from one direction and for how far the head turns (#67)
- Added checks to the grip item of references/inspection.md for the path of a held object through the hand, a flexible object, and an object held between two fingers (#67)
- Added places where a limb comes out of a garment and garments placed against the center line of the body to the defect-prone subjects of references/inspection.md (#67)
- Changed the inspection order of references/inspection.md to zoom in on every hand that holds an object and every garment opening that a limb comes out of (#67)

* references/inspection.md 감쌈 항목에 옷이 목선, 소매 끝, 밑단을 넘어 살을 덮는 결함의 검수 기준 추가 (#57)
* references/inspection.md에 안경, 이어폰, 귀걸이, 머리핀 등 얼굴과 머리 착용물의 착용 위치 검수 기준 추가 (#58)
* references/inspection.md에 동물의 신체 부위 수, 이목구비, 몸의 모양과 비례의 검수 기준 추가 (#59)
* references/inspection.md에 이목구비의 위치, 시선, 두피 덮임, 얼굴을 덮는 머리카락 범위 등 얼굴과 머리카락의 검수 기준 추가 (#61)
* references/inspection.md에 사물을 쥔 손가락과 발을 감싼 신발의 검수 기준 추가 (#61)
* references/inspection.md 착용 위치 항목에 모자, 헬멧, 후드, 마스크 등 머리를 덮는 착용물의 검수 기준 추가 (#61)
* references/inspection.md에 겹친 팔다리, 손, 발, 얼굴 등의 앞뒤 순서, 가림, 경계, 가려진 형태, 부피를 확인하는 겹침 절 추가 (#63)
* references/inspection.md에 화면 틀, 윤곽, 담긴 형태, 옷과 착용물의 끝, 받치는 면을 넘은 형태와 색을 확인하는 넘침 절 추가 (#63)
* references/inspection.md 결함이 잦은 소재에 팔짱과 꼰 다리의 목표 상태 및 화면 가장자리에 닿는 형태 추가 (#63)
* references/inspection.md 연출 조정의 범위를 피사체 변경, 구도 변경, 자세 변경, 결함 우회 등으로 변경 (#63)
* references/inspection.md 겹침 절에 사물, 가구, 그릇에 담긴 사물, 형태 뒤를 지나는 배경의 선 등의 검수 기준 추가 (#65)
* references/inspection.md 가림 항목에 유리, 렌즈, 비치는 재질의 옷 등의 뒤로 비쳐 보이는 형태의 검수 기준 추가 (#65)
* references/inspection.md 넘침 절에 화면 가장자리의 사물, 사물과 면의 무늬, 그릇과 틀과 벽면 안에 놓이는 형태 등의 검수 기준 추가 (#65)
* references/inspection.md에 지평선, 장면의 투시를 따르는 선, 되풀이되는 형태 등 배경의 검수 기준 추가 (#65)
* references/inspection.md에 사물의 접촉, 부품 수, 대칭의 검수 기준 추가 (#65)
* references/inspection.md 결함이 잦은 소재에 담아 놓은 사물, 비치는 재질, 형태 뒤를 지나는 배경의 선, 되풀이되는 형태 추가 (#65)
* references/inspection.md 넘침 절에 팔다리를 두르는 옷 입구의 너비와 옷 바깥에 남은 가는 살색 띠의 검수 기준 추가 (#67)
* references/inspection.md 감쌈 항목에 옷 조각이 놓이는 몸의 자리와 몸의 중심선에 맞는 옷 중심선의 검수 기준 추가 (#67)
* references/inspection.md에 머리 부위의 방향 일치와 머리가 돌아가는 범위의 검수 기준 추가 (#67)
* references/inspection.md 쥠 항목에 쥔 사물이 손을 지나는 자리, 휘는 사물, 두 손가락 사이에 끼운 사물의 검수 기준 추가 (#67)
* references/inspection.md 결함이 잦은 소재에 팔다리가 옷에서 나오는 자리 및 몸의 중심선에 맞추어 놓이는 옷 추가 (#67)
* references/inspection.md 검수 순서를 사물을 쥔 손과 팔다리가 나오는 옷의 입구를 모두 확대하는 순서로 변경 (#67)

### polygon-cel
- Added a check to the wrapping item of references/inspection.md for a garment that runs past its neckline, sleeve ends, or hem and covers skin (#57)
- Added a placement check to references/inspection.md for glasses, earphones, earrings, hairpins, and other items worn on the face and head (#58)
- Added an animal check to references/inspection.md for the number of body parts, the facial features, and the body shape and proportions (#59)
- Added face and hair checks to references/inspection.md for the placement of the facial features, the gaze, scalp coverage, and how much of the face the hair covers (#61)
- Added grip and footwear checks to references/inspection.md for the fingers around a held object and the shoe around the foot and ankle (#61)
- Added a check to the placement item of references/inspection.md for hats, helmets, hoods, masks, and other items that cover the head (#61)
- Added an overlap section to references/inspection.md that checks the depth order, occlusion, boundary, hidden form, and volume of overlapping limbs, hands, feet, faces, and other forms (#63)
- Added an overflow section to references/inspection.md that checks forms and colors against the frame edge, outlines, containing forms, garment ends, and supporting surfaces (#63)
- Added target states for folded arms and crossed legs and an entry for forms that reach the frame edge to the defect-prone subjects of references/inspection.md (#63)
- Changed the staging adjustment of references/inspection.md to cover a change of what is pictured, the composition, or the pose and a workaround for the defect (#63)
- Added checks to the overlap section of references/inspection.md for objects, furniture, an object in a container, and background lines behind a form (#65)
- Added a check to the occlusion item of references/inspection.md for forms seen through glass, lenses, and garments of see-through material (#65)
- Added checks to the overflow section of references/inspection.md for objects at the frame edge, object and surface patterns, and forms inside a container, a frame, or a wall (#65)
- Added a background check to references/inspection.md for the horizon, lines that follow the perspective of the scene, and repeated forms (#65)
- Added contact, part-count, and symmetry checks for objects to references/inspection.md (#65)
- Added grouped or contained objects, see-through materials, background lines behind a form, and repeated forms to the defect-prone subjects of references/inspection.md (#65)
- Added a check to the overflow section of references/inspection.md for a garment opening that goes around the limb and for a thin strip of skin left outside the garment (#67)
- Added checks to the wrapping item of references/inspection.md for where each piece of a garment sits and for a garment line on the center line of the body (#67)
- Added head direction checks to references/inspection.md for the parts of the head seen from one direction and for how far the head turns (#67)
- Added checks to the grip item of references/inspection.md for the path of a held object through the hand, a flexible object, and an object held between two fingers (#67)
- Added places where a limb comes out of a garment and garments placed against the center line of the body to the defect-prone subjects of references/inspection.md (#67)
- Changed the inspection order of references/inspection.md to zoom in on every hand that holds an object and every garment opening that a limb comes out of (#67)

* references/inspection.md 감쌈 항목에 옷이 목선, 소매 끝, 밑단을 넘어 살을 덮는 결함의 검수 기준 추가 (#57)
* references/inspection.md에 안경, 이어폰, 귀걸이, 머리핀 등 얼굴과 머리 착용물의 착용 위치 검수 기준 추가 (#58)
* references/inspection.md에 동물의 신체 부위 수, 이목구비, 몸의 모양과 비례의 검수 기준 추가 (#59)
* references/inspection.md에 이목구비의 위치, 시선, 두피 덮임, 얼굴을 덮는 머리카락 범위 등 얼굴과 머리카락의 검수 기준 추가 (#61)
* references/inspection.md에 사물을 쥔 손가락과 발을 감싼 신발의 검수 기준 추가 (#61)
* references/inspection.md 착용 위치 항목에 모자, 헬멧, 후드, 마스크 등 머리를 덮는 착용물의 검수 기준 추가 (#61)
* references/inspection.md에 겹친 팔다리, 손, 발, 얼굴 등의 앞뒤 순서, 가림, 경계, 가려진 형태, 부피를 확인하는 겹침 절 추가 (#63)
* references/inspection.md에 화면 틀, 윤곽, 담긴 형태, 옷과 착용물의 끝, 받치는 면을 넘은 형태와 색을 확인하는 넘침 절 추가 (#63)
* references/inspection.md 결함이 잦은 소재에 팔짱과 꼰 다리의 목표 상태 및 화면 가장자리에 닿는 형태 추가 (#63)
* references/inspection.md 연출 조정의 범위를 피사체 변경, 구도 변경, 자세 변경, 결함 우회 등으로 변경 (#63)
* references/inspection.md 겹침 절에 사물, 가구, 그릇에 담긴 사물, 형태 뒤를 지나는 배경의 선 등의 검수 기준 추가 (#65)
* references/inspection.md 가림 항목에 유리, 렌즈, 비치는 재질의 옷 등의 뒤로 비쳐 보이는 형태의 검수 기준 추가 (#65)
* references/inspection.md 넘침 절에 화면 가장자리의 사물, 사물과 면의 무늬, 그릇과 틀과 벽면 안에 놓이는 형태 등의 검수 기준 추가 (#65)
* references/inspection.md에 지평선, 장면의 투시를 따르는 선, 되풀이되는 형태 등 배경의 검수 기준 추가 (#65)
* references/inspection.md에 사물의 접촉, 부품 수, 대칭의 검수 기준 추가 (#65)
* references/inspection.md 결함이 잦은 소재에 담아 놓은 사물, 비치는 재질, 형태 뒤를 지나는 배경의 선, 되풀이되는 형태 추가 (#65)
* references/inspection.md 넘침 절에 팔다리를 두르는 옷 입구의 너비와 옷 바깥에 남은 가는 살색 띠의 검수 기준 추가 (#67)
* references/inspection.md 감쌈 항목에 옷 조각이 놓이는 몸의 자리와 몸의 중심선에 맞는 옷 중심선의 검수 기준 추가 (#67)
* references/inspection.md에 머리 부위의 방향 일치와 머리가 돌아가는 범위의 검수 기준 추가 (#67)
* references/inspection.md 쥠 항목에 쥔 사물이 손을 지나는 자리, 휘는 사물, 두 손가락 사이에 끼운 사물의 검수 기준 추가 (#67)
* references/inspection.md 결함이 잦은 소재에 팔다리가 옷에서 나오는 자리 및 몸의 중심선에 맞추어 놓이는 옷 추가 (#67)
* references/inspection.md 검수 순서를 사물을 쥔 손과 팔다리가 나오는 옷의 입구를 모두 확대하는 순서로 변경 (#67)

### soft-diorama
- Added a check to the wrapping item of references/inspection.md for a garment that runs past its neckline, sleeve ends, or hem and covers skin (#57)
- Added a placement check to references/inspection.md for glasses, earphones, earrings, hairpins, and other items worn on the face and head (#58)
- Added an animal check to references/inspection.md for the number of body parts, the facial features, and the body shape and proportions (#59)
- Added face and hair checks to references/inspection.md for the placement of the facial features, the gaze, scalp coverage, and how much of the face the hair covers (#61)
- Added grip and footwear checks to references/inspection.md for the fingers around a held object and the shoe around the foot and ankle (#61)
- Added a check to the placement item of references/inspection.md for hats, helmets, hoods, masks, and other items that cover the head (#61)
- Added an overlap section to references/inspection.md that checks the depth order, occlusion, boundary, hidden form, and volume of overlapping limbs, hands, feet, faces, and other forms (#63)
- Added an overflow section to references/inspection.md that checks forms and colors against the frame edge, outlines, containing forms, garment ends, and supporting surfaces (#63)
- Added target states for folded arms and crossed legs and an entry for forms that reach the frame edge to the defect-prone subjects of references/inspection.md (#63)
- Changed the staging adjustment of references/inspection.md to cover a change of what is pictured, the composition, or the pose and a workaround for the defect (#63)
- Added checks to the overlap section of references/inspection.md for objects, furniture, an object in a container, and background lines behind a form (#65)
- Added a check to the occlusion item of references/inspection.md for forms seen through glass, lenses, and garments of see-through material (#65)
- Added checks to the overflow section of references/inspection.md for objects at the frame edge, object and surface patterns, and forms inside a container, a frame, or a wall (#65)
- Added a background check to references/inspection.md for the horizon, lines that follow the perspective of the scene, and repeated forms (#65)
- Added contact, part-count, and symmetry checks for objects to references/inspection.md (#65)
- Added grouped or contained objects, see-through materials, background lines behind a form, and repeated forms to the defect-prone subjects of references/inspection.md (#65)
- Added a check to the overflow section of references/inspection.md for a garment opening that goes around the limb and for a thin strip of skin left outside the garment (#67)
- Added checks to the wrapping item of references/inspection.md for where each piece of a garment sits and for a garment line on the center line of the body (#67)
- Added head direction checks to references/inspection.md for the parts of the head seen from one direction and for how far the head turns (#67)
- Added checks to the grip item of references/inspection.md for the path of a held object through the hand, a flexible object, and an object held between two fingers (#67)
- Added places where a limb comes out of a garment and garments placed against the center line of the body to the defect-prone subjects of references/inspection.md (#67)
- Changed the inspection order of references/inspection.md to zoom in on every hand that holds an object and every garment opening that a limb comes out of (#67)

* references/inspection.md 감쌈 항목에 옷이 목선, 소매 끝, 밑단을 넘어 살을 덮는 결함의 검수 기준 추가 (#57)
* references/inspection.md에 안경, 이어폰, 귀걸이, 머리핀 등 얼굴과 머리 착용물의 착용 위치 검수 기준 추가 (#58)
* references/inspection.md에 동물의 신체 부위 수, 이목구비, 몸의 모양과 비례의 검수 기준 추가 (#59)
* references/inspection.md에 이목구비의 위치, 시선, 두피 덮임, 얼굴을 덮는 머리카락 범위 등 얼굴과 머리카락의 검수 기준 추가 (#61)
* references/inspection.md에 사물을 쥔 손가락과 발을 감싼 신발의 검수 기준 추가 (#61)
* references/inspection.md 착용 위치 항목에 모자, 헬멧, 후드, 마스크 등 머리를 덮는 착용물의 검수 기준 추가 (#61)
* references/inspection.md에 겹친 팔다리, 손, 발, 얼굴 등의 앞뒤 순서, 가림, 경계, 가려진 형태, 부피를 확인하는 겹침 절 추가 (#63)
* references/inspection.md에 화면 틀, 윤곽, 담긴 형태, 옷과 착용물의 끝, 받치는 면을 넘은 형태와 색을 확인하는 넘침 절 추가 (#63)
* references/inspection.md 결함이 잦은 소재에 팔짱과 꼰 다리의 목표 상태 및 화면 가장자리에 닿는 형태 추가 (#63)
* references/inspection.md 연출 조정의 범위를 피사체 변경, 구도 변경, 자세 변경, 결함 우회 등으로 변경 (#63)
* references/inspection.md 겹침 절에 사물, 가구, 그릇에 담긴 사물, 형태 뒤를 지나는 배경의 선 등의 검수 기준 추가 (#65)
* references/inspection.md 가림 항목에 유리, 렌즈, 비치는 재질의 옷 등의 뒤로 비쳐 보이는 형태의 검수 기준 추가 (#65)
* references/inspection.md 넘침 절에 화면 가장자리의 사물, 사물과 면의 무늬, 그릇과 틀과 벽면 안에 놓이는 형태 등의 검수 기준 추가 (#65)
* references/inspection.md에 지평선, 장면의 투시를 따르는 선, 되풀이되는 형태 등 배경의 검수 기준 추가 (#65)
* references/inspection.md에 사물의 접촉, 부품 수, 대칭의 검수 기준 추가 (#65)
* references/inspection.md 결함이 잦은 소재에 담아 놓은 사물, 비치는 재질, 형태 뒤를 지나는 배경의 선, 되풀이되는 형태 추가 (#65)
* references/inspection.md 넘침 절에 팔다리를 두르는 옷 입구의 너비와 옷 바깥에 남은 가는 살색 띠의 검수 기준 추가 (#67)
* references/inspection.md 감쌈 항목에 옷 조각이 놓이는 몸의 자리와 몸의 중심선에 맞는 옷 중심선의 검수 기준 추가 (#67)
* references/inspection.md에 머리 부위의 방향 일치와 머리가 돌아가는 범위의 검수 기준 추가 (#67)
* references/inspection.md 쥠 항목에 쥔 사물이 손을 지나는 자리, 휘는 사물, 두 손가락 사이에 끼운 사물의 검수 기준 추가 (#67)
* references/inspection.md 결함이 잦은 소재에 팔다리가 옷에서 나오는 자리 및 몸의 중심선에 맞추어 놓이는 옷 추가 (#67)
* references/inspection.md 검수 순서를 사물을 쥔 손과 팔다리가 나오는 옷의 입구를 모두 확대하는 순서로 변경 (#67)

### tableau-vivant
- Added a check to the wrapping item of references/inspection.md for a garment that runs past its neckline, sleeve ends, or hem and covers skin (#57)
- Added a placement check to references/inspection.md for glasses, earphones, earrings, hairpins, and other items worn on the face and head (#58)
- Added an animal check to references/inspection.md for the number of body parts, the facial features, and the body shape and proportions (#59)
- Added face and hair checks to references/inspection.md for the placement of the facial features, the gaze, scalp coverage, and how much of the face the hair covers (#61)
- Added grip and footwear checks to references/inspection.md for the fingers around a held object and the shoe around the foot and ankle (#61)
- Added a check to the placement item of references/inspection.md for hats, helmets, hoods, masks, and other items that cover the head (#61)
- Added an overlap section to references/inspection.md that checks the depth order, occlusion, boundary, hidden form, and volume of overlapping limbs, hands, feet, faces, and other forms (#63)
- Added an overflow section to references/inspection.md that checks forms and colors against the frame edge, outlines, containing forms, garment ends, and supporting surfaces (#63)
- Added target states for folded arms and crossed legs and an entry for forms that reach the frame edge to the defect-prone subjects of references/inspection.md (#63)
- Changed the staging adjustment of references/inspection.md to cover a change of what is pictured, the composition, or the pose and a workaround for the defect (#63)
- Added checks to the overlap section of references/inspection.md for objects, furniture, an object in a container, and background lines behind a form (#65)
- Added a check to the occlusion item of references/inspection.md for forms seen through glass, lenses, and garments of see-through material (#65)
- Added checks to the overflow section of references/inspection.md for objects at the frame edge, object and surface patterns, and forms inside a container, a frame, or a wall (#65)
- Added a background check to references/inspection.md for the horizon, lines that follow the perspective of the scene, and repeated forms (#65)
- Added contact, part-count, and symmetry checks for objects to references/inspection.md (#65)
- Added grouped or contained objects, see-through materials, background lines behind a form, and repeated forms to the defect-prone subjects of references/inspection.md (#65)
- Added a check to the overflow section of references/inspection.md for a garment opening that goes around the limb and for a thin strip of skin left outside the garment (#67)
- Added checks to the wrapping item of references/inspection.md for where each piece of a garment sits and for a garment line on the center line of the body (#67)
- Added head direction checks to references/inspection.md for the parts of the head seen from one direction and for how far the head turns (#67)
- Added checks to the grip item of references/inspection.md for the path of a held object through the hand, a flexible object, and an object held between two fingers (#67)
- Added places where a limb comes out of a garment and garments placed against the center line of the body to the defect-prone subjects of references/inspection.md (#67)
- Changed the inspection order of references/inspection.md to zoom in on every hand that holds an object and every garment opening that a limb comes out of (#67)

* references/inspection.md 감쌈 항목에 옷이 목선, 소매 끝, 밑단을 넘어 살을 덮는 결함의 검수 기준 추가 (#57)
* references/inspection.md에 안경, 이어폰, 귀걸이, 머리핀 등 얼굴과 머리 착용물의 착용 위치 검수 기준 추가 (#58)
* references/inspection.md에 동물의 신체 부위 수, 이목구비, 몸의 모양과 비례의 검수 기준 추가 (#59)
* references/inspection.md에 이목구비의 위치, 시선, 두피 덮임, 얼굴을 덮는 머리카락 범위 등 얼굴과 머리카락의 검수 기준 추가 (#61)
* references/inspection.md에 사물을 쥔 손가락과 발을 감싼 신발의 검수 기준 추가 (#61)
* references/inspection.md 착용 위치 항목에 모자, 헬멧, 후드, 마스크 등 머리를 덮는 착용물의 검수 기준 추가 (#61)
* references/inspection.md에 겹친 팔다리, 손, 발, 얼굴 등의 앞뒤 순서, 가림, 경계, 가려진 형태, 부피를 확인하는 겹침 절 추가 (#63)
* references/inspection.md에 화면 틀, 윤곽, 담긴 형태, 옷과 착용물의 끝, 받치는 면을 넘은 형태와 색을 확인하는 넘침 절 추가 (#63)
* references/inspection.md 결함이 잦은 소재에 팔짱과 꼰 다리의 목표 상태 및 화면 가장자리에 닿는 형태 추가 (#63)
* references/inspection.md 연출 조정의 범위를 피사체 변경, 구도 변경, 자세 변경, 결함 우회 등으로 변경 (#63)
* references/inspection.md 겹침 절에 사물, 가구, 그릇에 담긴 사물, 형태 뒤를 지나는 배경의 선 등의 검수 기준 추가 (#65)
* references/inspection.md 가림 항목에 유리, 렌즈, 비치는 재질의 옷 등의 뒤로 비쳐 보이는 형태의 검수 기준 추가 (#65)
* references/inspection.md 넘침 절에 화면 가장자리의 사물, 사물과 면의 무늬, 그릇과 틀과 벽면 안에 놓이는 형태 등의 검수 기준 추가 (#65)
* references/inspection.md에 지평선, 장면의 투시를 따르는 선, 되풀이되는 형태 등 배경의 검수 기준 추가 (#65)
* references/inspection.md에 사물의 접촉, 부품 수, 대칭의 검수 기준 추가 (#65)
* references/inspection.md 결함이 잦은 소재에 담아 놓은 사물, 비치는 재질, 형태 뒤를 지나는 배경의 선, 되풀이되는 형태 추가 (#65)
* references/inspection.md 넘침 절에 팔다리를 두르는 옷 입구의 너비와 옷 바깥에 남은 가는 살색 띠의 검수 기준 추가 (#67)
* references/inspection.md 감쌈 항목에 옷 조각이 놓이는 몸의 자리와 몸의 중심선에 맞는 옷 중심선의 검수 기준 추가 (#67)
* references/inspection.md에 머리 부위의 방향 일치와 머리가 돌아가는 범위의 검수 기준 추가 (#67)
* references/inspection.md 쥠 항목에 쥔 사물이 손을 지나는 자리, 휘는 사물, 두 손가락 사이에 끼운 사물의 검수 기준 추가 (#67)
* references/inspection.md 결함이 잦은 소재에 팔다리가 옷에서 나오는 자리 및 몸의 중심선에 맞추어 놓이는 옷 추가 (#67)
* references/inspection.md 검수 순서를 사물을 쥔 손과 팔다리가 나오는 옷의 입구를 모두 확대하는 순서로 변경 (#67)

### vinyl-cel
- Changed the fix for slow 3D rendering to finish reviewing and fixing sheets with --preview before rendering at final size (#57)
- Added a check to the wrapping item of references/inspection.md for a garment that runs past its neckline, sleeve ends, or hem and covers skin (#57)
- Added a placement check to references/inspection.md for glasses, earphones, earrings, hairpins, and other items worn on the face and head (#58)
- Added an animal check to references/inspection.md for the number of body parts, the facial features, and the body shape and proportions (#59)
- Added face and hair checks to references/inspection.md for the placement of the facial features, the gaze, scalp coverage, and how much of the face the hair covers (#61)
- Added grip and footwear checks to references/inspection.md for the fingers around a held object and the shoe around the foot and ankle (#61)
- Added a check to the placement item of references/inspection.md for hats, helmets, hoods, masks, and other items that cover the head (#61)
- Added an overlap section to references/inspection.md that checks the depth order, occlusion, boundary, hidden form, and volume of overlapping limbs, hands, feet, faces, and other forms (#63)
- Added an overflow section to references/inspection.md that checks forms and colors against the frame edge, outlines, containing forms, garment ends, and supporting surfaces (#63)
- Added target states for folded arms and crossed legs and an entry for forms that reach the frame edge to the defect-prone subjects of references/inspection.md (#63)
- Changed the staging adjustment of references/inspection.md to cover a change of what is pictured, the composition, or the pose and a workaround for the defect (#63)
- Added checks to the overlap section of references/inspection.md for objects, furniture, an object in a container, and background lines behind a form (#65)
- Added a check to the occlusion item of references/inspection.md for forms seen through glass, lenses, and garments of see-through material (#65)
- Added checks to the overflow section of references/inspection.md for objects at the frame edge, object and surface patterns, and forms inside a container, a frame, or a wall (#65)
- Added a background check to references/inspection.md for the horizon, lines that follow the perspective of the scene, and repeated forms (#65)
- Added contact, part-count, and symmetry checks for objects to references/inspection.md (#65)
- Added grouped or contained objects, see-through materials, background lines behind a form, and repeated forms to the defect-prone subjects of references/inspection.md (#65)
- Added a check to the overflow section of references/inspection.md for a garment opening that goes around the limb and for a thin strip of skin left outside the garment (#67)
- Added checks to the wrapping item of references/inspection.md for where each piece of a garment sits and for a garment line on the center line of the body (#67)
- Added head direction checks to references/inspection.md for the parts of the head seen from one direction and for how far the head turns (#67)
- Added checks to the grip item of references/inspection.md for the path of a held object through the hand, a flexible object, and an object held between two fingers (#67)
- Added places where a limb comes out of a garment and garments placed against the center line of the body to the defect-prone subjects of references/inspection.md (#67)
- Changed the inspection order of references/inspection.md to zoom in on every hand that holds an object and every garment opening that a limb comes out of (#67)

* 느린 3D 렌더의 처방을 --preview 검수와 수정 완료 뒤 최종 크기 렌더로 변경 (#57)
* references/inspection.md 감쌈 항목에 옷이 목선, 소매 끝, 밑단을 넘어 살을 덮는 결함의 검수 기준 추가 (#57)
* references/inspection.md에 안경, 이어폰, 귀걸이, 머리핀 등 얼굴과 머리 착용물의 착용 위치 검수 기준 추가 (#58)
* references/inspection.md에 동물의 신체 부위 수, 이목구비, 몸의 모양과 비례의 검수 기준 추가 (#59)
* references/inspection.md에 이목구비의 위치, 시선, 두피 덮임, 얼굴을 덮는 머리카락 범위 등 얼굴과 머리카락의 검수 기준 추가 (#61)
* references/inspection.md에 사물을 쥔 손가락과 발을 감싼 신발의 검수 기준 추가 (#61)
* references/inspection.md 착용 위치 항목에 모자, 헬멧, 후드, 마스크 등 머리를 덮는 착용물의 검수 기준 추가 (#61)
* references/inspection.md에 겹친 팔다리, 손, 발, 얼굴 등의 앞뒤 순서, 가림, 경계, 가려진 형태, 부피를 확인하는 겹침 절 추가 (#63)
* references/inspection.md에 화면 틀, 윤곽, 담긴 형태, 옷과 착용물의 끝, 받치는 면을 넘은 형태와 색을 확인하는 넘침 절 추가 (#63)
* references/inspection.md 결함이 잦은 소재에 팔짱과 꼰 다리의 목표 상태 및 화면 가장자리에 닿는 형태 추가 (#63)
* references/inspection.md 연출 조정의 범위를 피사체 변경, 구도 변경, 자세 변경, 결함 우회 등으로 변경 (#63)
* references/inspection.md 겹침 절에 사물, 가구, 그릇에 담긴 사물, 형태 뒤를 지나는 배경의 선 등의 검수 기준 추가 (#65)
* references/inspection.md 가림 항목에 유리, 렌즈, 비치는 재질의 옷 등의 뒤로 비쳐 보이는 형태의 검수 기준 추가 (#65)
* references/inspection.md 넘침 절에 화면 가장자리의 사물, 사물과 면의 무늬, 그릇과 틀과 벽면 안에 놓이는 형태 등의 검수 기준 추가 (#65)
* references/inspection.md에 지평선, 장면의 투시를 따르는 선, 되풀이되는 형태 등 배경의 검수 기준 추가 (#65)
* references/inspection.md에 사물의 접촉, 부품 수, 대칭의 검수 기준 추가 (#65)
* references/inspection.md 결함이 잦은 소재에 담아 놓은 사물, 비치는 재질, 형태 뒤를 지나는 배경의 선, 되풀이되는 형태 추가 (#65)
* references/inspection.md 넘침 절에 팔다리를 두르는 옷 입구의 너비와 옷 바깥에 남은 가는 살색 띠의 검수 기준 추가 (#67)
* references/inspection.md 감쌈 항목에 옷 조각이 놓이는 몸의 자리와 몸의 중심선에 맞는 옷 중심선의 검수 기준 추가 (#67)
* references/inspection.md에 머리 부위의 방향 일치와 머리가 돌아가는 범위의 검수 기준 추가 (#67)
* references/inspection.md 쥠 항목에 쥔 사물이 손을 지나는 자리, 휘는 사물, 두 손가락 사이에 끼운 사물의 검수 기준 추가 (#67)
* references/inspection.md 결함이 잦은 소재에 팔다리가 옷에서 나오는 자리 및 몸의 중심선에 맞추어 놓이는 옷 추가 (#67)
* references/inspection.md 검수 순서를 사물을 쥔 손과 팔다리가 나오는 옷의 입구를 모두 확대하는 순서로 변경 (#67)

## 2026-12-05

### cel-glow-atelier
- Added references/inspection.md, a common inspection reference with inspection items, zoomed inspection of defect-prone areas, revision steps, and delivery conditions (#56)
- Changed the review step to read references/inspection.md first, zoom in on each defect-prone area, and deliver after the defects found are resolved (#56)
- Removed the rule to offer alternatives after three revisions (#56)
- Changed requests outside the supported lists to be drawn with newly made elements and reported at delivery (#56)

* 검수 항목, 결함이 잦은 부위의 확대 검수, 수정 절차, 전달 조건을 담은 공통 검수 문서 references/inspection.md 추가 (#56)
* references/inspection.md 선행 읽기, 결함이 잦은 부위별 확대 확인, 결함 해결 뒤 전달을 포함하는 검수 단계 변경 (#56)
* 3회 수정 뒤 대안 제시 규칙 삭제 (#56)
* 지원 목록 밖 요청을 새 요소 제작과 전달 시 보고로 처리하는 방식 변경 (#56)

### clay-cel-canvas
- Added references/inspection.md, a common inspection reference with inspection items, zoomed inspection of defect-prone areas, revision steps, and delivery conditions (#56)
- Changed the review step to read references/inspection.md first, zoom in on each defect-prone area, and deliver after the defects found are resolved (#56)
- Changed requests outside the supported lists to be drawn with newly made elements and reported at delivery (#56)

* 검수 항목, 결함이 잦은 부위의 확대 검수, 수정 절차, 전달 조건을 담은 공통 검수 문서 references/inspection.md 추가 (#56)
* references/inspection.md 선행 읽기, 결함이 잦은 부위별 확대 확인, 결함 해결 뒤 전달을 포함하는 검수 단계 변경 (#56)
* 지원 목록 밖 요청을 새 요소 제작과 전달 시 보고로 처리하는 방식 변경 (#56)

### dollhouse-maker
- Added references/inspection.md, a common inspection reference with inspection items, zoomed inspection of defect-prone areas, revision steps, and delivery conditions (#56)
- Changed the review step to read references/inspection.md first, zoom in on each defect-prone area, and deliver after the defects found are resolved (#56)
- Changed requests outside the supported lists to be drawn with newly made elements and reported at delivery (#56)

* 검수 항목, 결함이 잦은 부위의 확대 검수, 수정 절차, 전달 조건을 담은 공통 검수 문서 references/inspection.md 추가 (#56)
* references/inspection.md 선행 읽기, 결함이 잦은 부위별 확대 확인, 결함 해결 뒤 전달을 포함하는 검수 단계 변경 (#56)
* 지원 목록 밖 요청을 새 요소 제작과 전달 시 보고로 처리하는 방식 변경 (#56)

### flat-painterly
- Added references/inspection.md, a common inspection reference with inspection items, zoomed inspection of defect-prone areas, revision steps, and delivery conditions (#56)
- Changed the review step to read references/inspection.md first, zoom in on each defect-prone area, and deliver after the defects found are resolved (#56)
- Removed the limits of three fixes per round and three review rounds (#56)
- Changed requests outside the supported lists to be drawn with newly made elements and reported at delivery (#56)

* 검수 항목, 결함이 잦은 부위의 확대 검수, 수정 절차, 전달 조건을 담은 공통 검수 문서 references/inspection.md 추가 (#56)
* references/inspection.md 선행 읽기, 결함이 잦은 부위별 확대 확인, 결함 해결 뒤 전달을 포함하는 검수 단계 변경 (#56)
* 회차당 결함 3개와 검수 3회로 정한 수정 상한 삭제 (#56)
* 지원 목록 밖 요청을 새 요소 제작과 전달 시 보고로 처리하는 방식 변경 (#56)

### geometric-illustration
- Added references/inspection.md, a common inspection reference with inspection items, zoomed inspection of defect-prone areas, revision steps, and delivery conditions (#56)
- Changed the review step to read references/inspection.md first, zoom in on each defect-prone area, and deliver after the defects found are resolved (#56)
- Changed requests outside the supported lists to be drawn with newly made elements and reported at delivery (#56)

* 검수 항목, 결함이 잦은 부위의 확대 검수, 수정 절차, 전달 조건을 담은 공통 검수 문서 references/inspection.md 추가 (#56)
* references/inspection.md 선행 읽기, 결함이 잦은 부위별 확대 확인, 결함 해결 뒤 전달을 포함하는 검수 단계 변경 (#56)
* 지원 목록 밖 요청을 새 요소 제작과 전달 시 보고로 처리하는 방식 변경 (#56)

### maquette-painter
- Added references/inspection.md, a common inspection reference with inspection items, zoomed inspection of defect-prone areas, revision steps, and delivery conditions (#56)
- Changed the review step to read references/inspection.md first, zoom in on each defect-prone area, and deliver after the defects found are resolved (#56)
- Removed the rule to change the approach after two fixes and the three-round revision limit (#56)
- Changed requests outside the supported lists to be drawn with newly made elements and reported at delivery (#56)

* 검수 항목, 결함이 잦은 부위의 확대 검수, 수정 절차, 전달 조건을 담은 공통 검수 문서 references/inspection.md 추가 (#56)
* references/inspection.md 선행 읽기, 결함이 잦은 부위별 확대 확인, 결함 해결 뒤 전달을 포함하는 검수 단계 변경 (#56)
* 2회 수정 뒤 접근 변경 규칙과 3회 반복 한도 삭제 (#56)
* 지원 목록 밖 요청을 새 요소 제작과 전달 시 보고로 처리하는 방식 변경 (#56)

### paper-stage
- Added references/inspection.md, a common inspection reference with inspection items, zoomed inspection of defect-prone areas, revision steps, and delivery conditions (#56)
- Changed the review step to read references/inspection.md first, zoom in on each defect-prone area, and deliver after the defects found are resolved (#56)
- Changed the condition for rebuilding a part from two failed fixes to value changes that do not reduce the defect (#56)
- Changed requests outside the supported lists to be drawn with newly made elements and reported at delivery (#56)

* 검수 항목, 결함이 잦은 부위의 확대 검수, 수정 절차, 전달 조건을 담은 공통 검수 문서 references/inspection.md 추가 (#56)
* references/inspection.md 선행 읽기, 결함이 잦은 부위별 확대 확인, 결함 해결 뒤 전달을 포함하는 검수 단계 변경 (#56)
* 조각 구성 방식의 전환 조건을 2회 수정에서 값 조정으로 줄지 않는 결함으로 변경 (#56)
* 지원 목록 밖 요청을 새 요소 제작과 전달 시 보고로 처리하는 방식 변경 (#56)

### pastel-picturebook
- Added references/inspection.md, a common inspection reference with inspection items, zoomed inspection of defect-prone areas, revision steps, and delivery conditions (#56)
- Changed the review step to read references/inspection.md first, zoom in on each defect-prone area, and deliver after the defects found are resolved (#56)
- Changed requests outside the supported lists to be drawn with newly made elements and reported at delivery (#56)

* 검수 항목, 결함이 잦은 부위의 확대 검수, 수정 절차, 전달 조건을 담은 공통 검수 문서 references/inspection.md 추가 (#56)
* references/inspection.md 선행 읽기, 결함이 잦은 부위별 확대 확인, 결함 해결 뒤 전달을 포함하는 검수 단계 변경 (#56)
* 지원 목록 밖 요청을 새 요소 제작과 전달 시 보고로 처리하는 방식 변경 (#56)

### polygon-cel
- Added references/inspection.md, a common inspection reference with inspection items, zoomed inspection of defect-prone areas, revision steps, and delivery conditions (#56)
- Changed the review step to read references/inspection.md first, zoom in on each defect-prone area, and deliver after the defects found are resolved (#56)
- Removed the recommendation to keep draft iterations to three or fewer (#56)
- Changed requests the spec cannot express to be drawn by extending the engine and reported at delivery, without the prior confirmation question (#56)

* 검수 항목, 결함이 잦은 부위의 확대 검수, 수정 절차, 전달 조건을 담은 공통 검수 문서 references/inspection.md 추가 (#56)
* references/inspection.md 선행 읽기, 결함이 잦은 부위별 확대 확인, 결함 해결 뒤 전달을 포함하는 검수 단계 변경 (#56)
* 초안 반복 3회 이내 권장 삭제 (#56)
* 스펙으로 표현할 수 없는 요청을 사전 질의 없이 엔진 확장과 전달 시 보고로 처리하는 방식 변경 (#56)

### soft-diorama
- Added references/inspection.md, a common inspection reference with inspection items, zoomed inspection of defect-prone areas, revision steps, and delivery conditions (#56)
- Changed the review step to read references/inspection.md first, zoom in on each defect-prone area, and deliver after the defects found are resolved (#56)
- Changed requests outside the supported lists to be drawn with newly made elements and reported at delivery (#56)

* 검수 항목, 결함이 잦은 부위의 확대 검수, 수정 절차, 전달 조건을 담은 공통 검수 문서 references/inspection.md 추가 (#56)
* references/inspection.md 선행 읽기, 결함이 잦은 부위별 확대 확인, 결함 해결 뒤 전달을 포함하는 검수 단계 변경 (#56)
* 지원 목록 밖 요청을 새 요소 제작과 전달 시 보고로 처리하는 방식 변경 (#56)

### tableau-vivant
- Added references/inspection.md, a common inspection reference with inspection items, zoomed inspection of defect-prone areas, revision steps, and delivery conditions (#56)
- Changed the review step to read references/inspection.md first, zoom in on each defect-prone area, and deliver after the defects found are resolved (#56)
- Changed requests outside the supported lists to be drawn with newly made elements and reported at delivery (#56)

* 검수 항목, 결함이 잦은 부위의 확대 검수, 수정 절차, 전달 조건을 담은 공통 검수 문서 references/inspection.md 추가 (#56)
* references/inspection.md 선행 읽기, 결함이 잦은 부위별 확대 확인, 결함 해결 뒤 전달을 포함하는 검수 단계 변경 (#56)
* 지원 목록 밖 요청을 새 요소 제작과 전달 시 보고로 처리하는 방식 변경 (#56)

### vinyl-cel
- Added references/inspection.md, a common inspection reference with inspection items, zoomed inspection of defect-prone areas, revision steps, and delivery conditions (#56)
- Changed the review step to read references/inspection.md first, zoom in on each defect-prone area, and deliver after the defects found are resolved (#56)
- Changed requests outside the rigs and examples to be drawn with newly made elements and reported at delivery, without the prior question about extending (#56)

* 검수 항목, 결함이 잦은 부위의 확대 검수, 수정 절차, 전달 조건을 담은 공통 검수 문서 references/inspection.md 추가 (#56)
* references/inspection.md 선행 읽기, 결함이 잦은 부위별 확대 확인, 결함 해결 뒤 전달을 포함하는 검수 단계 변경 (#56)
* 리그와 예제에 없는 요청을 사전 질의 없이 새 요소 제작과 전달 시 보고로 처리하는 방식 변경 (#56)

## 2026-11-29

### image-gen
- Added a post-upscaling recheck rule that treats an anomaly as one that existed before upscaling when it is unclear whether the same shape appears on the adopted image before upscaling (#53)
- Changed 4x result restoration to run after the post-upscaling recheck on every adopted image that received working-size restoration, with or without a face defect, when final upscaling is chosen (#54)
- Changed the 4x result restoration comparison to adopt the result with sharper pupils, lashes, and teeth when the compared results have equal defects (#54)

* 보정 전 채택본에서 같은 형태가 보이는지 판정하기 어려운 이상을 보정 전부터 있던 이상으로 간주하는 화질 보정 후 재점검 기준 추가 (#53)
* 화질 보정을 선택한 요청에서 작업 크기 복원을 적용한 모든 채택본에 얼굴 결함과 상관없이 진행하는 4배 결과물 복원 조건 변경 (#54)
* 결함 수가 같을 때 눈동자, 속눈썹, 치아가 더 선명한 결과를 채택하는 4배 결과물 복원 비교 기준 변경 (#54)

### image-gen-addon-codeformer
- Added a rule that uses the same w on the working-size and 4x result restoration paths that image-gen compares (#54)
- Added a w lowering order that finishes the comparison of both restoration paths at the current w first and reruns both paths at each lower w (#54)

* image-gen이 비교하는 작업 크기 복원 경로와 4배 결과물 복원 경로에 같은 w를 사용하는 규칙 추가 (#54)
* 현재 w의 두 복원 경로 비교 뒤 낮춘 w마다 두 경로를 다시 비교하는 w 하향 순서 추가 (#54)

## 2026-11-21

### image-gen
- Changed the high-quality preset description to the most realistic texture and fine detail of people and objects, with lower shape accuracy than the precise preset for faces, hands, and feet and for objects and props with complex, precise shapes (#51)
- Changed the precise preset description to the most reliable rendering of anatomy and of objects and props with complex, precise shapes (#51)
- Removed the preset claims that test generations did not reproduce: little change with the seed for the high-quality preset, feet cut off by the precise preset, more faithful shot framing by the high-quality preset, and hard-to-count small hands for both engine presets (#51)
- Changed a quality-first request to use the precise preset for full-body framing of a person or for an object or prop with a complex, precise shape (#51)
- Added the cel shading tendencies to the preset traits, with the standard preset tending toward semi-realistic digital painting and both engine presets rendering solid fills and crisp edges (#51)
- Added 4x result face restoration, which restores the unrestored 4x result when a face defect remains after working-size restoration and keeps the working-size path when the results are equal (#51)
- Added the finalize.py --x4-in option, which downscales a restored 4x result to the target size without a second super-resolution pass (#51)
- Changed the face_fix.py output to one JSON line that lists every detected face box with its score and whether it was restored (#51)
- Added the face_fix.py --keep option, which restores only confirmed faces and keeps the original pixels of a falsely detected area (#51)
- Added a note to the post-upscaling recheck that the small generation size of the engine presets hides defects that appear on the 4x result, especially often with the high-quality preset (#51)

* 인물과 사물의 사실적 질감, 정밀 프리셋보다 낮은 형태 정확도를 담은 고품질 프리셋 설명 변경 (#51)
* 인체 형상, 형태가 복잡하고 정밀한 사물과 소품의 안정적 표현을 담은 정밀 프리셋 설명 변경 (#51)
* 시험 생성에서 재현되지 않은 프리셋 서술(고품질의 seed 둔감성, 정밀의 발 잘림, 고품질의 샷 범위 충실성, 두 엔진 프리셋의 작은 손 특성) 삭제 (#51)
* 인물 전신 구도, 형태가 복잡하고 정밀한 사물과 소품에 정밀 프리셋을 적용하는 품질 우선 요청 기준 변경 (#51)
* 표준 프리셋의 반사실적 디지털 페인팅 경향과 두 엔진 프리셋의 단색 면 표현을 담은 셀화 지시 성향 추가 (#51)
* 작업 크기 복원 뒤 남은 얼굴 결함을 대상으로 하는 4배 결과물 복원과 결과 비교 절차 추가 (#51)
* 복원한 4배 결과물을 초해상도 재적용 없이 목표 크기로 축소하는 finalize.py --x4-in 옵션 추가 (#51)
* 탐지한 얼굴 상자, 점수, 복원 여부를 한 줄의 JSON으로 출력하는 face_fix.py 출력 형식 변경 (#51)
* 확인한 얼굴만 복원하고 오탐 영역의 원본 화소를 유지하는 face_fix.py --keep 옵션 추가 (#51)
* 엔진 프리셋의 작은 생성 크기로 인한 4배 결과물 결함 식별, 고품질 프리셋의 높은 식별 빈도를 담은 화질 보정 후 재점검 안내 추가 (#51)

### image-gen-addon-codeformer
- Changed the face_fix_codeformer.py output to one JSON line that lists every detected face box in input pixels with its score and whether it was restored (#51)
- Added the face_fix_codeformer.py --keep option, which follows the image-gen check for false face detections (#51)
- Added the w rules for image-gen 4x result face restoration, with the unrestored 4x result as the input when w is lowered (#51)

* 입력 이미지 화소 기준의 얼굴 상자, 점수, 복원 여부를 한 줄의 JSON으로 출력하는 face_fix_codeformer.py 출력 형식 변경 (#51)
* image-gen의 얼굴 오탐 확인 절차를 따르는 face_fix_codeformer.py --keep 옵션 추가 (#51)
* w를 낮출 때 복원하지 않은 4배 결과물을 입력으로 사용하는 image-gen 4배 결과물 복원용 w 규칙 추가 (#51)

### image-gen-lite
- Changed the high-quality preset description and its model choice to the most realistic texture and fine detail of people and objects, with lower shape accuracy than the precise preset (#51)
- Changed the precise preset description and its model choice to the most reliable rendering of anatomy and of objects and props with complex, precise shapes (#51)
- Removed the preset claims that test generations did not reproduce: little change with the seed for the high-quality preset, feet cut off by the precise preset, and more faithful shot framing by the high-quality preset (#51)
- Changed a quality-first request to use the precise model for full-body framing of a person or for an object or prop with a complex, precise shape (#51)
- Added the tendency of the standard preset to turn cel shading instructions into semi-realistic digital painting (#51)

* 인물과 사물의 사실적 질감, 정밀 프리셋보다 낮은 형태 정확도를 담은 고품질 프리셋 설명과 모델 선택지 문구 변경 (#51)
* 인체 형상, 형태가 복잡하고 정밀한 사물과 소품의 안정적 표현을 담은 정밀 프리셋 설명과 모델 선택지 문구 변경 (#51)
* 시험 생성에서 재현되지 않은 프리셋 서술(고품질의 seed 둔감성, 정밀의 발 잘림, 고품질의 샷 범위 충실성) 삭제 (#51)
* 인물 전신 구도, 형태가 복잡하고 정밀한 사물과 소품에 정밀 모델을 적용하는 품질 우선 요청 기준 변경 (#51)
* 셀화 지시를 반사실적 디지털 페인팅으로 생성하는 표준 프리셋 경향 추가 (#51)

## 2026-11-20

### image-gen
- Added the high-quality preset z-image-turbo (Z-Image Turbo) for photographic people and scenes, a slower choice than the precise preset that runs on the same pinned engine and shares its text encoder file (#49)
- Changed the engine script name from generate_klein.py to generate_sdcpp.py, which takes the required --preset argument (#49)
- Changed the engine folder in the cache from klein to sdcpp, with cache.py delete all removing a klein folder left by an earlier version (#49)
- Changed cache.py so that deleting the precise or high-quality preset keeps the shared text encoder and engine while the other preset still has its model files (#49)
- Changed the probe.py key precise_tier_supported to engine_presets_supported, reported together with a time estimate for the high-quality preset (#49)
- Changed the model choices for a person as the main subject to Standard, Precise, and High quality, and a quality-first request to use High quality, or Precise for an object recognized by how its parts connect (#49)
- Changed the role wording of the precise preset to what a same-prompt, same-seed comparison of the two presets showed (#49)
- Changed the automatic candidate multiplier, the automatic regeneration limit multiplier, and the regeneration limit table to treat the high-quality preset like the precise preset (#49)

* 정밀 프리셋과 같은 고정 엔진과 텍스트 인코더 파일을 사용하는 사진풍 인물과 장면용 고품질 프리셋 z-image-turbo(Z-Image Turbo) 추가 (#49)
* 필수 인자 --preset을 받는 generate_sdcpp.py로의 엔진 스크립트 이름(기존 generate_klein.py) 변경 (#49)
* 이전 버전의 klein 폴더를 cache.py delete all로 삭제할 수 있는 캐시 엔진 폴더 이름의 sdcpp 변경 (#49)
* 다른 엔진 프리셋의 모델 파일이 남아 있는 동안 공유 텍스트 인코더와 엔진을 유지하는 cache.py의 정밀과 고품질 프리셋 삭제 방식 변경 (#49)
* 고품질 프리셋의 예상 시간을 함께 출력하는 probe.py 키(기존 precise_tier_supported)의 engine_presets_supported 변경 (#49)
* 인물 주 피사체의 모델 선택지(표준, 정밀, 고품질)와 품질 우선 요청의 프리셋 기준(고품질, 부품의 연결로 식별하는 사물은 정밀) 변경 (#49)
* 두 프리셋의 같은 프롬프트와 seed 비교 결과에 따른 정밀 프리셋 역할 문구 변경 (#49)
* 고품질 프리셋을 정밀 프리셋과 같게 다루는 후보 배수 자동 판단, 재생성 상한 배수 자동 판단, 재생성 상한 표 변경 (#49)

### image-gen-lite
- Added the high-quality preset z-image-turbo (Z-Image Turbo) as choice e) of the model question, on the operating systems that run the precise preset (#49)
- Changed the engine folder in the cache from klein to sdcpp, so a klein folder left by an earlier version is no longer used (#49)
- Changed the role wording of the precise preset to what a same-prompt, same-seed comparison of the two presets showed, and a quality-first request to use High quality, or Precise for an object recognized by how its parts connect (#49)
- Changed the automatic candidate multiplier and the automatic regeneration limit to use 1x and 1 or less with the high-quality preset, as with the precise preset (#49)

* 정밀 프리셋을 실행하는 운영체제에서 모델 선택 질의의 선택지 e)로 제공하는 고품질 프리셋 z-image-turbo(Z-Image Turbo) 추가 (#49)
* 이전 버전의 klein 폴더를 사용하지 않는 캐시 엔진 폴더 이름의 sdcpp 변경 (#49)
* 두 프리셋의 같은 프롬프트와 seed 비교 결과에 따른 정밀 프리셋 역할 문구와 품질 우선 요청의 프리셋 기준(고품질, 부품의 연결로 식별하는 사물은 정밀) 변경 (#49)
* 고품질 프리셋에 정밀 프리셋과 같은 1배와 1회 이하를 적용하는 후보 배수 자동 판단과 재생성 상한 자동 판단 변경 (#49)

## 2026-11-04

### image-gen-lite
- Added the image-gen-lite skill in Korean and English editions, a lite edition of image-gen that generates with the same local CPU presets and delivers the model's output as is, without edge trimming, face restoration, region redrawing, or upscaling (#46)
- Changed the composition so that it is no longer asked and is decided in order from a stated composition, a described setting or time of day (scene), and the intended use, falling back to an icon as image-gen does (#48)
- Changed the style so that it is no longer asked when unspecified, and the questions instead report one recommended style in one line, chosen for the request and the model, with digital painting as the fallback and another style accepted in the answer (#48)
- Added an automatic choice to the candidate multiplier item that picks 1x to 3x from defect-prone subjects, uses 1x with the precise preset, and is reported with a one-line reason before generation (#48)
- Added an automatic choice to the regeneration limit item that picks 0 to 3 from defect-prone subjects and a large use or a quality-first request, uses 1 or less with the precise preset and 0 when speed comes first, never picks unlimited, and is reported with a one-line reason before generation (#48)
- Changed the choice letters of the candidate multiplier item to automatic d) and custom e), and of the regeneration limit item to automatic d), custom e), and unlimited f), in the same order as image-gen (#48)

* image-gen과 같은 로컬 CPU 프리셋의 생성 결과를 가장자리 정리, 얼굴 복원, 부분 다시 그리기, 업스케일 없이 그대로 전달하는 경량판 image-gen-lite 스킬의 한국어판 및 영어판 추가 (#46)
* 질의 생략, 지정 구도, 직접 묘사한 배경이나 시간대(장면형), 사용처 순서의 판단, image-gen과 같은 도상형 기본값을 담은 구도 결정 방식 변경 (#48)
* 화풍 미지정 시 질의 생략, 요청과 모델에 맞춘 추천 화풍의 한 줄 안내, 디지털 페인팅 기본값, 답변 내 다른 화풍 지정을 담은 화풍 결정 방식 변경 (#48)
* 결함이 잦은 피사체 기준의 1-3배 결정, 정밀 프리셋의 1배 고정, 생성 전 근거 안내를 담은 후보 배수 자동 선택지 추가 (#48)
* 결함이 잦은 피사체, 큰 사용처나 품질 우선 요청 기준의 0-3회 결정, 정밀 프리셋의 1회 이하 제한, 속도 우선 시 0회, 무제한 제외, 생성 전 근거 안내를 담은 재생성 상한 자동 선택지 추가 (#48)
* image-gen과 같은 순서에 따른 후보 배수 선택지 기호(자동 d, 직접 입력 e)와 재생성 상한 선택지 기호(자동 d, 직접 입력 e, 무제한 f) 변경 (#48)

## 2026-11-03

### image-gen
- Added an automatic choice to the regeneration limit multiplier item that picks 1x to 3x from defect-prone subjects, a large use or a quality-first request, the estimated time per image, and any stated time limit, never picks unlimited, and is reported with a one-line reason before generation (#43)
- Changed the choice letters of the regeneration limit multiplier item to automatic d), custom e), and unlimited f), in the same order as candidate generation (#43)
- Added the preflight.py --regen-scale auto answer, which requires the decided whole-number multiplier in --regen-scale-resolved and a one-line reason in --regen-scale-reason (#43)
- Fixed the regeneration count, which runs read in different ways, so that prompt edits and seed changes for general defects always count separately from the stage limits, with one more generation for message, diagram, and unsubstituted scene requests that change the stand-in or element combination (#44)
- Fixed the pre-generation regeneration notice, which counted only the stage limits, to state the maximum regenerations for shape defects and for other defects separately with the maximum added time of using both, marked as an upper bound that is usually shorter and excluding checks and post-processing (#44)
- Fixed the automatic regeneration limit multiplier, which left general defect regenerations out of its maximum added time, so that a work time limit the user states now holds (#44)
- Fixed the pre-generation regeneration notice, which called the maximum added time an upper bound that is usually shorter, to say that the actual time may be shorter or longer because the time per image is estimated before generation (#45)

* 결함이 잦은 피사체, 큰 사용처나 품질 우선 요청, 장당 예상 시간, 작업 시간 한도 기준의 1-3배 결정, 무제한 제외, 생성 전 근거 안내를 담은 재생성 상한 배수 자동 선택지 추가 (#43)
* 후보 생성과 같은 순서에 따른 재생성 상한 배수 선택지 기호(자동 d, 직접 입력 e, 무제한 f) 변경 (#43)
* 결정 배수(--regen-scale-resolved)와 근거 한 줄(--regen-scale-reason)을 필수로 받는 preflight.py --regen-scale auto 답 추가 (#43)
* 단계 상한과 분리한 일반 결함의 프롬프트 수정과 seed 변경 횟수, 메시지 요청, 도해 요청, 치환 없는 장면형 요청의 1회 추가 생성을 담은 재생성 횟수 기준 수정 (#44)
* 형태 결함과 그 밖의 결함의 최대 재생성 횟수, 두 횟수를 모두 쓸 때의 최대 추가 시간, 상한 표기, 점검과 후처리 시간 제외 안내를 담은 생성 전 재생성 안내 수정 (#44)
* 일반 결함 재생성 시간을 포함한 재생성 상한 배수 자동 판단의 최대 추가 시간 계산 수정 (#44)
* 최대 추가 시간보다 짧거나 길 수 있는 실제 시간을 반영한 생성 전 재생성 안내의 시간 표기 수정 (#45)

## 2026-11-02

### image-gen
- Added a post-upscaling recheck that saves the 4x result with the new finalize.py --x4-out option and, before delivery, applies every visual check item again to that result, sending defects that existed before upscaling through the existing defect handling on the pre-upscaling image (#38)
- Removed the check of the final upscaling result for a waxy look, exaggerated nostril and lip edges, clumped hair, and lost texture, along with the question that asked the user to choose between that result and a plain enlargement (#38)
- Added a rule to the post-upscaling recheck that redoes the original-versus-restored comparison of a restored three-quarter view or profile face with the newly found defect counted, checks the side that was not adopted on a grid_measure.py enlargement, and reruns finalize.py and the recheck when the adopted image changes (#39)
- Added a required regeneration limit multiplier item to the pre-generation questions, placed before model choice with 1x (default), 2x, 3x, custom, and unlimited, which multiplies each stage limit, subtracts candidate pool swaps from the stage 1 limit, and is recorded by preflight.py as a required --regen-scale answer (#41)
- Added a choice at the regeneration limit to continue with a higher multiplier or unlimited, counting on from the attempts already used (#41)
- Added an unlimited option that follows the 3x path and then, without asking, keeps regenerating with the best result's prompt and a new seed until success, a user stop, or a runtime environment limit, with periodic one-line progress reports and an attempts.jsonl record in the output folder (#41)
- Added one definition of the best result, the attempt with the fewest remaining defect parts after trimming and stage 3 post-processing and, on a tie, the one closest to the original request, used wherever the best result is presented (#41)
- Changed the Korean documents, including the pre-generation question texts shown to users, to a formal style without colloquial wording or placeholder nouns (#42)

* finalize.py --x4-out의 4배 결과물 저장, 전달 전 눈 점검 항목 전체의 재적용, 보정 전부터 있던 결함의 기존 결함 대응을 담은 화질 보정 후 재점검 추가 (#38)
* 화질 보정 결과의 밀랍 질감, 콧구멍과 입술 경계 과장, 머리카락 뭉침, 질감 손실 확인과 단순 확대 안 비교 질의 삭제 (#38)
* 복원한 비정면 얼굴의 4배 재점검 결함을 포함한 원본과 복원본 비교 재진행, 채택하지 않은 쪽의 grid_measure.py 확대 확인, 채택본 변경 시 finalize.py와 재점검의 재실행을 담은 재비교 규칙 추가 (#39)
* 모델 선택 앞 배치, 단계별 상한의 배수 적용, 1단계 상한의 후보 풀 교체 횟수 차감, preflight.py 필수 답(--regen-scale) 기록을 담은 재생성 상한 배수 질의 항목(1배 기본값, 2배, 3배, 직접 입력, 무제한) 추가 (#41)
* 사용 횟수를 이어서 세는 배수 상향과 무제한 전환의 재생성 상한 도달 선택지 추가 (#41)
* 3배 경로 이후 질의 없는 가장 나은 결과 프롬프트의 seed 반복, 성공, 사용자 중단, 실행 환경 한계 기준의 종료, 주기적 한 줄 진행 안내, 출력 폴더의 attempts.jsonl 기록을 담은 무제한 운영 규칙 추가 (#41)
* 트림과 3단계 후처리 후 남은 결함 부위 수, 동수 시 원 요청과의 근접도를 기준으로 삼은 가장 나은 결과 단일 정의 추가 (#41)
* 구어 표현과 빈자리 명사 없는 격식체로 한국어판 생성 전 질의 문안과 문서 문체 변경 (#42)

### image-gen-addon-codeformer
- Added a rule that a retry with a lower w does not restore an image that was already restored, so that the recorded w reproduces the result (#39)
- Changed the recommended combination and the record script example to include the regeneration limit multiplier as item 11, with model choice moving to item 12 (#41)

* 기록한 w의 결과 재현을 위해 w를 낮춘 재복원에서 이미 복원한 이미지를 입력으로 쓰지 않는 규칙 추가 (#39)
* 재생성 상한 배수의 11번 배치와 모델 선택의 12번 이동을 반영한 권장 조합과 기록 스크립트 예시 변경 (#41)

## 2026-11-01

### image-gen
- Changed when the references are read: defects.md after every generation before the check, and postprocess.md as well when the answers use post-processing (#26)
- Changed the visual check to name defect types with example lists, take a second look at each fragile part enlarged on its own, and keep a one-line record per image that lists the enlarged files (#26, #30)
- Changed the candidate mode procedures into references/candidates.md, read only when the candidate generation answer is not 1x (#27)
- Added a body count item to the visual check with standard counts such as 5 fingers per hand, 5 toes per foot, 2 arms, 2 legs, and 4 legs for a four-legged animal, recorded as numbers per part, with all five digits as the ideal for exposed hands and feet and a note that hands touching the floor, the body, clothing, hair, and the like are easy to miss (#28, #30, #31)
- Added a face defect item to the visual check with placement criteria for the eyes, nose, and mouth (#28)
- Added body distortion of large parts (including melting into another body part, except twists the pose explains), distorted machine structures, and distorted building forms to the visual check examples (#28, #29, #30)
- Changed shape judgment to one rule that treats a difference no visible cause explains, and any unsure case, as a defect for every subject including objects and buildings, with occlusion limited to something visibly covering the part and unintended darkness, blur, or out-of-focus areas not counted as occlusion (#28, #30)
- Changed the slight-blur exception and the uncounted distant figures to apply only to the background (#30)
- Added an upfront workaround item to the pre-generation questions: off (default), optimize (keeps the subject and scene and removes, hides, or frames out defect-prone parts), and maximum (keeps only the message and may replace the subject after a confirmation), recorded by preflight.py as a required --upfront-workaround answer (#32)
- Added a visual check item that treats a typical diffusion model defect, a visually wrong part, or staging the user asked for that did not appear as a defect, even outside the list (#32)
- Added a prompt rule that replaces proper nouns, technical terms, and rare words the model may not know with a similar common object or spells out their look with 2 or 3 simple shapes, materials, or colors, and reports each rewrite on delivery (#32)
- Changed the content policy to match the other non-diffusion image generation skills (#33)
- Added pose rules to the workarounds that prefer simple static poses, avoid staging that is harder to draw, and place hands where a remaining defect is easy to trim (#34)
- Fixed the pre-generation question texts that differed from the defect handling order, now with trimming and seed changes ahead of workarounds, lowered hands first in the optimize example, and the use of the image kept under maximum (#35)
- Changed the Korean and English documents, including the pre-generation question texts shown to users, to a formal style without colloquial wording (#36)
- Changed the English choice labels Candidate pick, Agent pick, User pick, and Free ratio too to Candidate selection, Agent selection, User selection, and Free ratio allowed (#36)
- Added a non-frontal face rule that, after each restoration of a three-quarter view or profile face, adopts whichever of the original and the restored image has fewer defects without asking, keeps the restored image on a tie, records the result, and adds a one-line notice to the face restoration scope question (#37)

* 생성 직후 점검 전의 defects.md 읽기와 후처리 사용 시 postprocess.md 읽기로 참조 문서 읽기 시점 변경 (#26)
* 예시 목록을 붙인 결함 유형 항목, 취약 부위별 단독 확대 확인, 확대 파일을 적는 이미지별 한 줄 기록을 담은 눈 점검 방식 변경 (#26, #30)
* 1배 이외 후보 생성 답의 경우에만 읽는 references/candidates.md로 후보 모드 절차 분리 변경 (#27)
* 부위별 숫자 기록, 드러난 손발의 정확한 다섯 개 묘사 목표, 닿은 손(바닥, 몸, 옷, 머리카락 등)의 결함 주의, 신체 개수 기준(사람의 한 손 손가락 5개, 한 발 발가락 5개, 팔 2개, 다리 2개, 네발 동물의 다리 4개 등)을 담은 눈 점검 항목 추가 (#28, #30, #31)
* 눈코입 배치 기준을 포함한 얼굴 결함 눈 점검 항목 추가 (#28)
* 큰 부위의 신체 왜곡(다른 신체 부위와의 섞임 포함, 자세로 설명되는 비틀림 제외), 기계 구조의 왜곡, 건물 형태의 왜곡에 대한 눈 점검 예시 추가 (#28, #29, #30)
* 보이는 원인으로 설명되지 않는 차이와 애매한 경우를 사물과 건물까지 모든 피사체의 결함으로 보는 단일 형태 판정 원칙과 앞을 덮은 물체만 인정하는 가림 기준(의도하지 않은 어둠, 흐림, 아웃포커스 제외)으로 변경 (#28, #30)
* 약한 흐림 예외와 원경 인물 개수 생략 예외의 적용 대상을 배경 인물로 변경 (#30)
* 미사용(기본값), 최적화(피사체와 장면 유지 상태의 결함 부분 제거, 가림, 프레임아웃), 최대 우회(메시지만 유지, 확인 후 피사체 교체 가능) 선택지와 preflight.py 필수 답(--upfront-workaround) 기록을 담은 첫 프롬프트 우회 질의 항목 추가 (#32)
* 목록 밖의 확산모델 전형 결함, 시각적으로 어색한 부분, 요청한 연출의 미반영을 결함으로 보는 눈 점검 항목 추가 (#32)
* 모델이 모를 수 있는 고유명사, 전문용어, 드문 단어에 대한 흔한 사물 대체, 단순한 구성요소(모양, 재질, 색 2-3개) 묘사, 전달 시 원래 단어 알림을 담은 프롬프트 규칙 추가 (#32)
* 다른 비확산 이미지 생성 스킬과 같은 기준으로 콘텐츠 정책 변경 (#33)
* 단순한 정적 자세 우선, 그리기 어려운 연출 회피, 결함이 남아도 트림하기 쉬운 손 위치를 담은 우회 자세 기준 추가 (#34)
* 우회보다 앞선 트림과 seed 변경, 최적화 예시의 내린 손 우선, 최대 우회의 쓰일 자리 유지를 담은 생성 전 질의 문구 수정 (#35)
* 구어 표현 없는 격식체로 생성 전 질의 문안과 문서 문체(한국어판, 영어판) 변경 (#36)
* Candidate selection, Agent selection, User selection, Free ratio allowed로 영어판 선택지 이름(Candidate pick, Agent pick, User pick, Free ratio too) 변경 (#36)
* 3/4 측면과 옆모습 얼굴의 복원마다 원본과 복원본 중 결함이 적은 쪽의 질의 없는 채택, 동점 시 복원본 유지, 비교 결과 기록, 얼굴 복원 범위 질의의 안내 한 줄을 담은 비정면 얼굴 규칙 추가 (#37)

### image-gen-addon-codeformer
- Changed the CodeFormer license consent to one line in the pre-generation questions instead of a question right before the first installation (#34)
- Added a "Do not use" choice to the face restoration strength item for users who decline the license or have a commercial purpose (#34)
- Fixed the question numbering example and the recommended combination for delegated answers that left out image-gen's upfront workaround item (#34)
- Fixed the stepwise strength lowering that could run with defect post-processing set to workarounds only (#34)
- Fixed the always-on scope to choose w from the face in the generated original (#34)
- Fixed the non-photographic style rule that left out image-gen's handling for environments that cannot show images (#34)
- Changed the Korean and English documents, including the face restoration strength question text, to a formal style without colloquial wording (#36)
- Changed the strength for non-frontal faces to stay at w=0.5 even with the aggressive strength, with a remaining defect moving to image-gen's next response stages instead of a lower w, and noted it in the face restoration strength question (#37)
- Added image-gen's non-frontal face comparison to CodeFormer restoration (#37)
- Changed the correction scope to exclude the natural asymmetry of a face angle, such as the far eye looking narrower (#37)

* 생성 전 질의의 한 줄 안내로 CodeFormer 라이선스 동의 시점 변경 (#34)
* 라이선스 미동의 사용자와 상업 목적 사용자를 위한 얼굴 복원 강도 항목의 사용 안 함 선택지 추가 (#34)
* image-gen 첫 프롬프트 우회 항목이 누락된 질의 번호 예시와 위임 권장 조합 수정 (#34)
* 결함 후처리가 우회만 자동인 경우에도 진행될 수 있던 단계 강도 낮추기 수정 (#34)
* 생성 원본 얼굴 기준의 상시 적용 w 결정 방식 수정 (#34)
* 이미지 표시 수단이 없는 환경의 image-gen 처리를 누락한 비사진 화풍 규칙 수정 (#34)
* 구어 표현 없는 격식체로 얼굴 복원 강도 질의 문안과 문서 문체(한국어판, 영어판) 변경 (#36)
* 적극 강도의 w=0.5 유지, 남은 결함의 image-gen 다음 대응 단계 진행, 얼굴 복원 강도 질의의 안내 문장을 담은 비정면 얼굴 강도 기준 변경 (#37)
* CodeFormer 복원에 대한 image-gen 비정면 얼굴 비교 규칙 적용 추가 (#37)
* 얼굴 각도로 생기는 자연스러운 비대칭(먼 쪽 눈이 좁아 보이는 현상 등)의 제외를 담은 보정 범위 변경 (#37)

## 2026-10-31

### image-gen
- Added candidate generation that makes more candidates than the target count at once and adopts from them (#24)
- Added a user pick that chooses candidates by number from a numbered contact sheet (#24)
- Added a question about deleting the spare candidates that were not picked (#24)
- Changed the pre-generation questions to leave out choices that need a preview where images cannot be shown to the user (#24)
- Changed the limits of the automatic candidate multiplier (a 3x cap and a total under 10 images) into recommended criteria (#25)

* 목표 장수보다 많은 후보를 한 번에 만들어 고르는 후보 생성 기능 추가 (#24)
* 번호를 붙인 모아보기에서 후보를 고르는 사용자 선택 추가 (#24)
* 고르지 않은 여분 후보의 삭제 여부 질의 추가 (#24)
* 이미지 표시 수단이 없는 환경의 미리보기 선택지 제외를 위한 생성 전 질의 변경 (#24)
* 후보 배수 자동 판단의 한도(3배 상한, 총 10장 미만)를 권장 기준으로 변경 (#25)

### image-gen-addon-codeformer
- Changed the question numbering example to include the new candidate items of image-gen (#24)

* image-gen 후보 항목을 반영한 질의 번호 예시 변경 (#24)

## 2026-10-27

### geometric-illustration
- Fixed the Korean spec-reference.md table that ended before the line.weight row on GitHub (#22)

* GitHub 화면에서 line.weight 행이 표 밖으로 밀려나던 한국어판 spec-reference.md 표 오류 수정 (#22)

### pastel-picturebook
- Fixed the side placeholders in lift part names that GitHub hid in pipeline.md and subjects.md (#22)

* GitHub 화면에서 lift 부위 이름의 side 자리 표시자가 사라지던 pipeline.md, subjects.md 표기 오류 수정 (#22)

### soft-diorama
- Fixed the tree row of the api.md table that lost its description column on GitHub (#22)

* GitHub 화면에서 api.md 표 tree 행의 설명 열이 사라지던 오류 수정 (#22)

### vinyl-cel
- Fixed the yaw row of the English api.md table that lost the text after the absolute value bars on GitHub (#22)

* GitHub 화면에서 영어판 api.md 표 yaw 행의 설명 일부가 사라지던 오류 수정 (#22)

## 2026-10-18

### image-gen
- Added a step that attaches the GitHub repositories before downloading weights (#16)
- Fixed face restoration installs that stopped when basicsr failed to build on newer Python (#18, #19)

* 가중치 다운로드 전 GitHub 저장소 연결 단계 추가 (#16)
* 최신 Python 환경의 basicsr 빌드 실패로 얼굴 복원 설치가 중단되는 오류 수정 (#18, #19)

### image-gen-addon-codeformer
- Added a step that attaches the GitHub repositories before downloading weights (#16)
- Fixed the face helper downloading the detection and parsing weights again into the package folder (#18)

* 가중치 다운로드 전 GitHub 저장소 연결 단계 추가 (#16)
* 얼굴 보조 모듈이 검출 및 파싱 가중치를 패키지 폴더에 중복 다운로드하는 오류 수정 (#18)

## 2026-10-17

### Common
- Added SHA256SUMS.txt files with the checksums of the install packages to each skill folder (#14)
- Added a README note on building a dependency skill with offline-deps-builder where network access is blocked (#15)

* 스킬 폴더별 설치용 패키지의 체크섬을 담은 SHA256SUMS.txt 파일 추가 (#14)
* 네트워크 차단 환경에서 offline-deps-builder로 의존성 스킬을 생성하는 README 안내 추가 (#15)

## 2026-10-14

### cel-glow-atelier
- Changed the English edition skill name to the Korean edition name (#11)

* 영어판 스킬 이름을 한국어판 스킬 이름과 동일하게 변경 (#11)

### clay-cel-canvas
- Changed the English edition skill name to the Korean edition name (#11)

* 영어판 스킬 이름을 한국어판 스킬 이름과 동일하게 변경 (#11)

### geometric-illustration
- Changed the English edition skill name to the Korean edition name (#11)

* 영어판 스킬 이름을 한국어판 스킬 이름과 동일하게 변경 (#11)

### maquette-painter
- Changed the English edition skill name to the Korean edition name (#11)

* 영어판 스킬 이름을 한국어판 스킬 이름과 동일하게 변경 (#11)

### paper-stage
- Changed the English edition skill name to the Korean edition name (#11)

* 영어판 스킬 이름을 한국어판 스킬 이름과 동일하게 변경 (#11)

### polygon-cel
- Changed the English edition skill name to the Korean edition name (#11)

* 영어판 스킬 이름을 한국어판 스킬 이름과 동일하게 변경 (#11)

### soft-diorama
- Changed the English edition skill name to the Korean edition name (#11)

* 영어판 스킬 이름을 한국어판 스킬 이름과 동일하게 변경 (#11)

### tableau-vivant
- Changed the English edition skill name to the Korean edition name (#11)

* 영어판 스킬 이름을 한국어판 스킬 이름과 동일하게 변경 (#11)

### vinyl-cel
- Changed the English edition skill name to the Korean edition name (#11)

* 영어판 스킬 이름을 한국어판 스킬 이름과 동일하게 변경 (#11)

## 2026-10-13

### Common
- Added the first public release with the Korean and English editions of the skills

* 한국어판 및 영어판 스킬을 담은 최초 공개 버전 추가
