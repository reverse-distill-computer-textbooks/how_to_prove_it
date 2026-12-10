# How to Prove It: study companion

Original notes for Daniel J. Velleman’s *How to Prove It: A Structured Approach*, [Cambridge University Press, third edition (2019)](https://assets.cambridge.org/97811084/24189/frontmatter/9781108424189_frontmatter.pdf), ISBN 9781108424189. The book first appeared in 1994; the second edition appeared in 2006. The third edition adds a number theory chapter and over 150 exercises, according to the author’s preface. This companion uses only third-edition numbering. Its worked proofs, practice questions, and lab are original, not the publisher’s solution appendix.

## Read

Run `python3 -m http.server 8000 --bind 127.0.0.1` at the repository root and open [localhost:8000](http://127.0.0.1:8000/). The reader loads Markdown over HTTP and uses pinned CDN scripts. You can also open [Start here](chapters/start.md) directly on GitHub.

## Run the lab

Requires Python 3.10+ and stable Rust. The two versions compute reflexive transitive closure. Each is checked against a separate matrix algorithm on all 512 directed graphs on three labeled vertices, including self-loops. These tests exercise the programs; the argument in the notes explains the general mathematical property.

```sh
python3 -m unittest discover -s labs -p closure.py
python3 labs/closure.py
rustc --edition=2021 --test labs/closure.rs -o /tmp/closure-test
/tmp/closure-test
rustc --edition=2021 labs/closure.rs -o /tmp/closure
/tmp/closure
```

Both demos print `ordered pairs: 8`. The companion’s license covers its original material, not the textbook.
