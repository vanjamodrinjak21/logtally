# logtally

Shows which log lines repeat most. Lines that differ only in numbers or ids are counted as one.

```sh
journalctl -b -o cat | logtally
logtally app.log other.log
```

It prints the 20 most frequent patterns. Use `-n <count>` to print a different number, for example `logtally -n 5 app.log`. It has no dependencies.

## Options

- `-n <count>`: print `<count>` patterns instead of 20.
- `--min <count>`: hide patterns seen fewer than `<count>` times.
- `--percent`: also print each pattern's share of all counted lines, as a percentage.
- `-h`, `--help`: print a short usage summary and exit.
- `-V`, `--version`: print the program name and version (for example `logtally 0.1.0`) and exit.
