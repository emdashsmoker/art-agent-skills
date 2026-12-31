"""부분 교체 합성 시험의 기준 파일을 만든다.

원본 스킬(image-gen)의 region_fix.py가 쓰는 함수를 그대로 불러 마스크, 붙여 넣기 마스크, 합성 결과를 저장한다.
사용법: python reference.py <image-gen 스킬의 scripts 폴더> <원본 사진> <이 폴더>
"""
import sys
from pathlib import Path

from PIL import Image, ImageOps

sys.path.insert(0, sys.argv[1])
import region_fix  # noqa: E402

BOX = [70, 60, 130, 100]
DRAWN_SIZE = 64
out = Path(sys.argv[3])
image = Image.open(sys.argv[2]).convert("RGB").resize((200, 160), Image.LANCZOS)
image.save(out / "image.png")
crop = region_fix.square_crop_box(BOX, *image.size)
area, mask, side = image.crop(crop), region_fix.build_mask(BOX, crop), crop[2] - crop[0]
mask.save(out / "mask.png")
region_fix.build_fade(BOX, crop).save(out / "fade.png")

# 기본 방식: 모델이 그린 그림 대신 영역의 색을 뒤집은 그림을 덮는다
painted = ImageOps.invert(area.resize((region_fix.CROP_SIZE,) * 2, Image.LANCZOS))
painted = region_fix.enlarge(painted, side, False, "cpu")
region_fix.paste_back(image, painted, crop, mask).crop(crop).save(out / "basic.png")

# 정밀 방식: 영역 전체의 색을 옮기고 상자 안에 단색 사각형을 그린 그림을 덮는다
drawn = area.resize((DRAWN_SIZE,) * 2, Image.LANCZOS).point(lambda v: v * 9 // 10 + 20)
drawn.paste((30, 200, 90), (28, 26, 40, 36))
drawn = region_fix.enlarge(drawn, side, False, "cpu")
drawn = region_fix.match_colors(drawn, area, mask)
region_fix.paste_back(image, drawn, crop, region_fix.build_fade(BOX, crop)).crop(crop).save(out / "precise.png")
print(crop)
