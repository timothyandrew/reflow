# reflow

Unwrap and dehyphenate text copied from PDFs.

PDF text often arrives with hard line breaks and hyphenated word splits. `reflow`
joins those lines back into proper paragraphs.

## Install

```sh
cargo install --git https://github.com/timothyandrew/reflow
```

## Usage

```sh
pbpaste | rf              # write reflowed text to stdout
pbpaste | rf -c           # also copy the result to the clipboard
pbpaste | rf > out.txt
```

### What it does

- Joins line-broken words: `proces-\nsors` → `processors`
- Preserves real compound hyphens across line breaks: `single-instruction-\nmultiple-data`
  → `single-instruction-multiple-data` (kept because the left fragment already
  contains a hyphen)
- Collapses runs of whitespace inside a paragraph to a single space
- Preserves paragraph breaks (blank lines)
- Normalizes curly quotes/apostrophes to ASCII (disable with `--no-normalize-quotes`-style off; on by default)

## License

MIT
