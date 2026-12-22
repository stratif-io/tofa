<!-- title: Copy a 2FA code to the clipboard from the terminal -->
<!-- description: Copy a TOTP code with tofa code --copy, or send it to pbcopy, xclip or wl-copy. On macOS, X11 and Wayland. -->

# Copying codes to the clipboard

`tofa code` prints nothing but the code to **stdout**, which makes it
pipe-friendly. There's also a built-in `--copy` flag that handles the platform
clipboard for you.

## Built-in flag

```bash
tofa code GitHub:you --copy
```

Works on macOS and on Linux, with X11 or Wayland.

On Linux the clipboard empties itself when the program that filled it ends, so
`tofa` stays in the background, for 10 minutes at most or until something else is
copied.

## Your own tool

`--raw` prints the digits without the space in the middle, for the clipboard
tool of your choice:

### macOS

```bash
tofa code GitHub:you --raw | pbcopy
```

### Linux (X11)

```bash
tofa code GitHub:you --raw | xclip -selection clipboard
```

### Linux (Wayland)

```bash
tofa code GitHub:you --raw | wl-copy
```

## Avoid leaving the code in the clipboard

The TOTP expires every 30 seconds anyway, but if you want to clear sooner:

```bash
tofa code GitHub:you --raw | pbcopy && (sleep 15; pbcopy < /dev/null)
```
