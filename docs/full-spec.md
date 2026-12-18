# Full Markdown Specification Test

This file exercises every Markdown construct supported by the renderer:
CommonMark core, GitHub Flavored Markdown (GFM), math, and the inline HTML subset.

## 1. Headings

# Heading level 1
## Heading level 2
### Heading level 3
#### Heading level 4
##### Heading level 5
###### Heading level 6

Setext style:
Title With Underline
=====================

Subtitle With Dash Underline
----------------------------

## 2. Emphasis and inline spans

Regular text with *italic*, _underscore italic_, **bold**, __double bold__,
***bold italic***, ~~strikethrough~~, and `inline code`.

Escaped characters: \*not italic\* \_no emphasis\_ \# not a heading.

Entity references: &amp; &lt; &gt; &copy; &#65;.

Hard line break (two trailing spaces):  
next line after a hard break.

## 3. Code

Fenced code block with language:

```rust
fn main() {
    println!("Hello, mdview!");
}
```

Fenced code block without language:

```
plain fenced content
```

Indented code block:

    indented code stays monospace
    second line of indented code

## 4. Links

[Inline link](https://example.com)

[Reference link][ref1] with a definition below.

Autolink: <https://example.com> and bare GFM autolink https://gpui.io

Link with title: [titled](https://example.com "The Title")

[ref1]: https://example.org "Reference definition"

## 5. Images

![Embedded data URL image](data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAGAAAAAwCAIAAABhdOiYAAABBklEQVR4nO3aMQ7CMAyFYRP1bGVl5iRMGTJxEmYGFjgdEiOQvNQ0DY7fv4Za6qe2iJTdnG7C8oXCGiMQjlcQiEAgAoEIBCIQaMot3I9Xadz+cpC/j1cQiEAgAmmfQRZLj3NuKc4nv0Ap7/L5maVS0/A0Xw+pZ5r80OiYgkOdRXOCW53KacGzTs3M4FwHTrYE1CUCjQKUmt1f5flmgHpFIBCBQAQaBShq9yt+nG8GqFcEGggoNrvLCpMtAUkbo/JMY0CythGcZg9I1jOqmWN1yzW+zk39A238PWk1k6+3Gm/nzPdiHb7jTD6kt4xAIAJpH9Im/t20QbyCQAQCEQhEIBCBQASSck+VEUNpKL8A2wAAAABJRU5ErkJggg==)

Image wrapped in a link:

[![Linked image](https://example.com/badge.png)](https://example.com)

## 6. Lists

Unordered with dashes:

- First item
- Second item
- Third item

Unordered with asterisks:

* Alpha
* Beta

Unordered with plus:

+ Gamma
+ Delta

Nested list:

- Outer item
  - Inner item A
  - Inner item B
    - Deeper item
- Outer item two

Ordered list:

1. First
2. Second
3. Third

Ordered list starting at 5:

5. Five
6. Six

Task list:

- [ ] Unfinished task
- [x] Finished task
- [ ] Another unfinished one

## 7. Blockquotes

> A simple blockquote.
> Second line of the same quote.

Nested blockquote:

> Outer quote
> > Inner quote inside outer
> Back to outer level

Quote containing a list:

> - quoted item one
> - quoted item two

## 8. Horizontal rules

---

***

___

## 9. Tables

Basic table:

| Column A | Column B | Column C |
|----------|----------|----------|
| value 1  | value 2  | value 3  |
| value 4  | value 5  | value 6  |

Table with alignment:

| Left | Center | Right |
|:-----|:------:|------:|
| l1   | c1     | r1    |
| l2   | c2     | r2    |

## 10. Footnotes

Here is a sentence with a footnote reference.[^1]

[^1]: This is the footnote content, shown at the end of the document.

Inline footnote style if supported: text with an inline note.^[Maybe inline.]

## 11. Math

Inline math: $E = mc^2$ and $a^2 + b^2 = c^2$.

Block math:

$$
\int_0^\infty e^-x^2 \, dx = \frac{\sqrt{\pi}}{2}
$$

## 12. Inline HTML subset

<b>bold via html</b>, <i>italic via html</i>, <strong>strong</strong>,
<em>emphasis</em>, <del>deleted</del>, <s>strikethrough s</s>,
<u>underlined</u>, x<sup>2</sup> superscript, H<sub>2</sub>O subscript,
<code>html code</code>, <mark>highlighted</mark>, <a href="https://example.com">html link</a>,
line one<br>line after br tag.

<img src="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAGAAAAAwCAIAAABhdOiYAAABBklEQVR4nO3aMQ7CMAyFYRP1bGVl5iRMGTJxEmYGFjgdEiOQvNQ0DY7fv4Za6qe2iJTdnG7C8oXCGiMQjlcQiEAgAoEIBCIQaMot3I9Xadz+cpC/j1cQiEAgAmmfQRZLj3NuKc4nv0Ap7/L5maVS0/A0Xw+pZ5r80OiYgkOdRXOCW53KacGzTs3M4FwHTrYE1CUCjQKUmt1f5flmgHpFIBCBQAQaBShq9yt+nG8GqFcEGggoNrvLCpMtAUkbo/JMY0CythGcZg9I1jOqmWN1yzW+zk39A238PWk1k6+3Gm/nzPdiHb7jTD6kt4xAIAJpH9Im/t20QbyCQAQCEQhEIBCBQASSck+VEUNpKL8A2wAAAABJRU5ErkJggg==" alt="html image" width="96" height="48">

## 13. Mixed document flow

Paragraph followed immediately by a list:
- item without blank line before it

Text with **bold inside** and `code inside` mixed.

> Quote at the end of the document.
