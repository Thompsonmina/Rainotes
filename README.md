# Rainnotes
### Discover your whimsy

A simple terminal notetaking app that writes in rainbow colors.
Written mostly cause I wanted to learn how to make TUIs in Rust.

---

## How to Use

```
cargo run
```

Once inside:

| Key | Action |
|-----|--------|
| Type | Write your note |
| `Enter` | New line |
| `Backspace` | Delete last character |
| `Ctrl+S` | Save — prompts for a filename, saves as `.txt` |
| `Ctrl+R` | Toggle rainbow mode between `Char` and `Word` |
| `Ctrl+X` | Exit |

The UI accent colour changes randomly each time you launch.
