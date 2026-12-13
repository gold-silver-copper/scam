# muemacs

The native editor example for x86_64 and AArch64 GNU/Linux, implemented in scam. From the repository root:

```sh
cargo build --release --example muemacs --locked --offline
target/release/examples/muemacs --init examples/muemacs/demo.init notes.txt
```

Omit `--init examples/muemacs/demo.init` for a plain editor, or omit the file for scratch space. For a persistent session, start with `--new` instead:

```sh
target/release/examples/muemacs --new work --init examples/muemacs/demo.init notes.txt
# After detaching with Ctrl-x d, reconnect from another terminal:
target/release/examples/muemacs --attach work
```

One client attaches at a time. Detaching leaves the editor, its buffers, Lisp environment and shells running in a local process. Attaching takes only the name. This is not a disk checkpoint: quitting the editor ends the session.

## Keys

`C-` means hold Ctrl; `M-x` and `M-:` mean Alt-x and Alt-: (or Esc quickly followed by the character). Spaces between keys mean press them in sequence.

| Keys | Action |
|---|---|
| Arrows; `C-f` / `C-b`; `C-a` / `C-e` | Move; forward/back one Unicode scalar; line start/end |
| `C-Space`, `C-w`, `C-y` | Set mark, cut region, yank |
| `C-_` / `M-_`; `C-s` | Undo/redo; search from point |
| `C-x n` / `C-x b` | New scratch / cycle buffers in the focused pane |
| `C-x 2` / `C-x 3`; `C-x o` | Split stacked / side by side; focus other pane |
| `C-x 1` / `C-x 0` | Keep focused / other pane; hiding a shell does not close it |
| `C-x t` / `C-x k` | Open shell / close focused shell, leaving a blank buffer (`M-x shell` / `shell-close`) |
| `M-x` / `M-:` | Run a named command / evaluate Lisp; Return submits, `C-g` cancels |
| `C-x e` | Explicitly evaluate marked text, or the whole text buffer without a mark; never evaluates a shell screen |
| `C-x C-s`; `C-x C-c` | Save buffer 0; quit editor. If any text is unsaved or a shell is live, `y` confirms quit; any other key cancels |

Opening a shell from a single pane keeps the original visible. Shells receive ordinary input, including `C-c`, arrows and paste. `C-x` chords, `M-x`, `M-:` and F2 stay with the editor; `C-x C-x` sends literal Ctrl-x. Explicit key bindings take precedence over ordinary shell input.

## Extensions

`--init` runs one form or `bind KEY COMMAND` per nonblank line. **Use trusted init files and definitions only:** there is no sandbox. Opening a document, marking a region or receiving terminal output never automatically evaluates it.

`demo.init` defines `(def first (vau xs site (eval (car xs) site)))`. This is a FEXPR: it receives unevaluated operands and their caller’s environment. Try `(first 42 unknown)` at `M-:`; only `42` is evaluated. The demo also names `(dyn greet (insert "λ!"))` and binds F2 to `greet`.

For a live shell workflow, submit each line separately at `M-:`:

```lisp
(shell)
(send "echo hi")
(key "Return")
(screen)
```

`send` queues bytes without a newline. Read `(screen)` after the shell has responded: it reads the focused buffer’s visible text snapshot, not a transcript. Within **one evaluation**, reads see the starting snapshot; requested actions are staged in order until evaluation succeeds. Sending a command and reading the screen in that same evaluation cannot capture its reply.

For a static command, submit `(command step2 (+ point 2))` at `M-:`, then run `step2` at `M-x`. A command returns a cursor position; an action such as `(action echo (fmt "insert:{}" text))` returns an editor instruction. Installing definitions recompiles the native set and replaces its worker on success. This needs `rustc` and a linker at runtime; ordinary editing and dynamic Lisp do not.

## Limits

Only buffer 0 saves to the startup path. Reads and saves accept regular UTF-8 files up to 1 MiB. Saving checks for changed contents and refuses symlinks, hard-linked replacements and unsupported attributes; it cannot lock out unrelated writers. Buffers and undo history live in memory. Text positions count Unicode scalars, not display columns. Shell panes emulate a subset of terminal controls on a grid capped at 128 rows by 256 columns, without scrollback.
