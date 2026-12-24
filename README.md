# logtally

Shows which log lines repeat most. Lines that differ only in numbers or ids are counted as one.

```sh
journalctl -b -o cat | logtally
logtally app.log other.log
```

It prints the 20 most frequent patterns. Use `-n <count>` to print a different number, for example `logtally -n 5 app.log`. It has no dependencies.
