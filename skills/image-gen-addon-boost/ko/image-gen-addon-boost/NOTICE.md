# Notice

image-gen-addon-boost
Copyright (C) 2026 Em Dash Smoker

This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with this program in the file LICENSE. If not, see <https://www.gnu.org/licenses/>.

SPDX-License-Identifier: GPL-3.0-or-later

## Output exception

As an additional permission under section 7 of the GNU General Public License version 3, the copyright holder grants the following.

Files that this program produces when you run it, such as documents, slides, spreadsheets, charts, images, audio and data (the "Output"), are not covered by the GNU General Public License. This applies even when the Output contains text, templates, layouts, styles or other material taken from this program.

This permission covers the Output only. The program itself, including its instructions, references, scripts, source code and templates, remains under GPL-3.0-or-later.

If you modify this program, you may extend this permission to your version, but you are not obligated to do so. If you do not wish to do so, delete this permission from your version.

## Source code and binaries

The folder `rust` holds the complete source code of the program `image-gen-boost`. This package contains no compiled binary. The program is built from this source on the machine that uses it.

## Bundled third-party material

`rust/assets/clip_merges.txt` is the merge table of the CLIP tokenizer, published by OpenAI with CLIP (https://github.com/openai/CLIP) under the MIT License.

    Copyright (c) 2021 OpenAI

    Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

## Models

The models that this program downloads at run time are the same files that image-gen and image-gen-lite download. Their sources and licenses are listed in the license documents of those skills. Some of them, such as the models under CreativeML OpenRAIL-M or OpenRAIL++-M, restrict how the model and its output may be used. The output exception above does not lift those restrictions.

## Third-party software

Rust crates that the build downloads, and models that this program downloads at run time, are not part of this program. They keep their own licenses.
