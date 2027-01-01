# Third-party notices

Runtime and library notices accompany the relevant files in `base/App/py`, `base/App/sdk` and `resort/linux/ABOUT.txt`. The following notice applies to the animation code in the resort plugins.

## ViceHook

The movement plugin (`plugins/moves/scene.rs`) does in Rust what ViceHook's `src/animscene.cpp` and a part of its `src/spawn.cpp` do in C++: finding the methods of the game's animated
scenes and holding such a scene. See https://github.com/0x000NULL/vicehook for the original source.

> MIT License
> 
> Copyright (c) 2026 Ethan Aldrich
> 
> Permission is hereby granted, free of charge, to any person obtaining a copy
> of this software and associated documentation files (the "Software"), to deal
> in the Software without restriction, including without limitation the rights
> to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
> copies of the Software, and to permit persons to whom the Software is
> furnished to do so, subject to the following conditions:
> 
> The above copyright notice and this permission notice shall be included in all
> copies or substantial portions of the Software.
> 
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
> IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
> FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
> AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
> LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
> OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
> SOFTWARE.
