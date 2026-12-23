# docs/tui.tape — the full-screen interface in twenty seconds, for the docs and for wherever a GIF is asked for.
#
#   vhs docs/tui.tape        (brew install vhs, and tofa on the PATH)
#
# It opens the vault that the site gives away, and copies a code of it to your clipboard.
# Start it when 11 seconds are left before a new code: they then all change on screen.

Output docs/book/src/getting-started/tui.gif

Set Shell "bash"
Set FontSize 20
Set Width 1040
Set Height 700
Set Padding 26
Set Framerate 20
Set TypingSpeed 60ms
Set LoopOffset 32%
Set Theme { "background": "#0a0a12", "foreground": "#f4f3f8", "cursor": "#b89eff", "cursorAccent": "#0a0a12", "selection": "#3a3650", "black": "#0a0a12", "red": "#f87171", "green": "#86efac", "yellow": "#fbbf24", "blue": "#b89eff", "magenta": "#b89eff", "cyan": "#9adcff", "white": "#f4f3f8", "brightBlack": "#6f6b82", "brightRed": "#f87171", "brightGreen": "#86efac", "brightYellow": "#fbbf24", "brightBlue": "#b89eff", "brightMagenta": "#d5c5ff", "brightCyan": "#9adcff", "brightWhite": "#ffffff" }

Hide
Type "cd landing/public && PS1='$ ' && clear"
Enter
Sleep 500ms
Show

# Open the vault. Every code changes at once while the list is on screen.
Type "tofa --vault demo-vault.enc"
Sleep 300ms
Enter
Sleep 700ms
Type "winkwink"
Sleep 200ms
Enter
Sleep 4500ms

# Copy one.
Down
Sleep 250ms
Down
Sleep 700ms
Type "y"
Sleep 1500ms

# See it from across the room, then hand it to a phone.
Space
Sleep 2500ms
Type "r"
Sleep 2200ms
Escape
Sleep 500ms
Escape
Sleep 600ms

# Find another by a piece of its name.
Type "/"
Sleep 300ms
Type "git"
Sleep 1800ms
