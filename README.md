# inlay

Inline your CSS and JS into a single, standalone HTML file.

## Install

```sh
cargo install --git https://github.com/whittle-tools-and-games/inlay
```

## Usage

```sh
inlay path/to/index.html > dist/index.html
```

## Development

The implementation is neither complete nor ready for general use. I still have a lot that I would like to add and fix. Despite this, `inlay` is currently being used by [wtg.dev](https://wtg.dev) and I'll add more features as they become necessary. Next on my list:

- Support includes that aren't on their own line (currently they break, as does a `</body>` that isn't on its own line when using `defer`)
- Match tags regardless of attribute order and quote style (currently only `<link rel="stylesheet" href="...">` and `<script src="...">` work)
- Handle `<script type="module">`
- Handle `<script src="demo_async.js" async/>`
- Handle root-absolute paths (`/style.css`) and skip remote URLs instead of panicking
- Preserve indentation so `<pre>` and `<textarea>` content isn't altered
- Inline other assets such as images and fonts
- What if a js file has `<script>` as part of the code? I need intelligent parsing...
- Handle remote files (JS, CSS, Images, etc.)
- Handle other file formats (mp4, png, etc.)

Beyond fixes, the next feature I want is to [minify](https://en.wikipedia.org/wiki/Minification_(programming)) the CSS, HTML, and JS. After that, I may tackle [bundling](https://en.wikipedia.org/wiki/Module_bundler) and/or [tree shaking](https://en.wikipedia.org/wiki/Tree_shaking). 

I also want to make the thing way faster:

- ~~Use `BufWriter` to avoid flushing every line~~
- Rather than `.lines`, which allocates new strings, read the whole file or pass in a buffer to `.read_line`
- `io::copy(&mut File::open(&css_path)?, &mut out)` -> I don't need to read in the file. I can stream it to output. Then, I can save files and loop through them the end for deferred js.
- Byte-level matching may be faster?
- I could look into threading, but I'm not convinced that is the right call
- Build settings?

## Why Am I Making This?

There are a lot of implementations of this: [Bun](https://bun.com/docs/bundler/standalone-html), [vite-plugin-singlefile](https://github.com/richardtallent/vite-plugin-singlefile), [bun-plugin-html](https://github.com/BjornTheProgrammer/bun-plugin-html), [html-inline-script-webpack-plugin](https://github.com/icelam/html-inline-script-webpack-plugin), [inline-source](https://www.npmjs.com/package/inline-source), [web-resource-inliner](https://www.npmjs.com/package/web-resource-inliner), [html-inline](https://www.npmjs.com/package/html-inline), [inliner](https://github.com/remy/inliner), [iffy/inliner](https://github.com/iffy/inliner), [gulp-inline-source](https://www.npmjs.com/package/gulp-inline-source), and [gulp-inline](https://www.npmjs.com/package/gulp-inline). So, why am I making another tool that does what has already been done?

I want to have as few dependencies as possible. There are many reasons why, but I believe a good summary comes from [a talk by Richard Feldman on dependency cultures](https://www.youtube.com/watch?v=E82ly38YEEQ). Beyond that, I personally want to avoid using JavaScript for anything other than websites, and all of the tools listed above are JavaScript tools or plugins.

## Disclosure of AI Usage

All code, for better or for worse, is written by me. However, all code is checked by an AI for correctness and for determining if there are better approaches.
