# Brand: the wordmark

Every Buddy app writes its name the same way: the first part in the text
colour with a 2 px rule under it, and `Buddy` in the accent colour without a
rule. For this app that is <u>Peek</u>**Buddy**, with `Buddy` in the colour
below. The sibling sites do it with `border-b-2 border-foreground` on the first
part; the viewer builds the same two-section `LayoutJob`.

## Spec

| Part | Colour | Rule |
| --- | --- | --- |
| `Peek` | the text colour of the theme | 2 px, text colour |
| `Buddy` | accent: light `#ad5725`, dark `#e0954f` | none |

- The two parts touch; there is no space.
- The accent is for the wordmark only: never for buttons, links or the selected
  row (the site keeps the same rule, wordmark and chrome need different
  contrast). A test fails if another source file names the accent constants.
- `Buddy` keeps 4.5:1 against the top bar in both themes (computed in a test:
  light 5.0:1 or more, dark 7.0:1 or more). The dark shade is lighter so it
  reads on near-black.
- Code: `peekbuddy_viewer::brand::wordmark(ui, size)`. The layout is built once
  per size and theme and kept in the egui context, so a steady frame builds
  nothing.

## Where it appears

The viewer's top bar draws the wordmark, and nothing else does: the bar is on
every screen, the welcome screens and the About section among them, so a second
one shows the name twice (a test counts the callers).

## Where it cannot

Windows draws the window title bar, the tray tooltip and the tray menu, Task
Manager and the Start menu; they have no colour or
underline and say plain `PeekBuddy`.

## Font

egui's default font has no semibold weight. The wordmark uses the default
font at a larger size. The family display font (Archivo, SIL OFL) is not
embedded: a subset of the glyphs of `PeekBuddy` was not measured, and the
binary budget is already over its target with the renderer (#252).

## Icons

The logo is `assets/icon/peek.svg`, the folder with eyes from nobuddy.org.
The exe icon (`assets/icon/peekbuddy.ico`, embedded by `build.rs`) and the
64 px window and taskbar icon of the viewer (`assets/icon/window-64.rgba`)
are rendered from it; `assets/icon/README.md` has the details.
