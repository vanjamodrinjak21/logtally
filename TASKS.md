# Tasks

- [x] Add a `-n <count>` option that sets how many patterns are printed, with a test for parsing it
- [x] Add `--help` and `--version` options and describe them in README.md
- [ ] Include the file name in the error message when a file cannot be read
- [ ] Print a clear error for unknown options instead of treating them as file names
- [ ] Add a `--min <count>` option that hides patterns seen fewer times, with a test
- [ ] Remove ANSI colour codes from lines before grouping them, with a test
- [ ] Treat long hexadecimal ids without digits, such as `deadbeef`, as ids, with a test
- [ ] Add a `--percent` option that also prints each pattern's share of all lines, with a test
- [ ] Add a `--example` option that prints the first original line of each pattern, with a test
- [ ] Add a `--grep <text>` option that only counts lines containing the text, with a test
- [ ] Add a `--json` option that prints the result as JSON with correct escaping, with a test
- [ ] Read input line by line instead of loading whole files into memory
- [ ] Add an integration test in tests/ that runs the program on a small log from stdin
