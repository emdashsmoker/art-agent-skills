# Notice

image-gen
Copyright (C) 2026 Em Dash Smoker

This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with this program in the file LICENSE. If not, see <https://www.gnu.org/licenses/>.

SPDX-License-Identifier: GPL-3.0-or-later

## Output exception

As an additional permission under section 7 of the GNU General Public License version 3, the copyright holder grants the following.

Files that this program produces when you run it, such as documents, slides, spreadsheets, charts, images, audio and data (the "Output"), are not covered by the GNU General Public License. This applies even when the Output contains text, templates, layouts, styles or other material taken from this program.

This permission covers the Output only. The program itself, including its instructions, references, scripts and templates, remains under GPL-3.0-or-later.

If you modify this program, you may extend this permission to your version, but you are not obligated to do so. If you do not wish to do so, delete this permission from your version.

## Models

The models that this program downloads at run time are listed with their licenses in `references/components.md`. Some of them, such as the models under CreativeML OpenRAIL-M or OpenRAIL++-M, restrict how the model and its output may be used. The output exception above does not lift those restrictions.

## Third-party software

Packages, programs, fonts and models that this program installs or downloads at run time are not part of this program. They keep their own licenses.

## Bundled third-party code

`scripts/compile_prompt.py` is the layout prompt converter of MOSS-Image, copied without changes from https://github.com/OpenMOSS/MOSS-Image at commit a8b4ca1e2b4b6e863fb9ba054addf084fa5a4484. Its copyright belongs to the MOSS-Image authors (OpenMOSS). It is licensed under the Apache License, Version 2.0, and the full license text is in `scripts/LICENSE-compile_prompt-Apache-2.0.txt`. `scripts/layout_prompt.py` calls it to turn a layout draft into the prompt of the graphic preset.
