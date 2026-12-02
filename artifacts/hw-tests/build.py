#!/usr/bin/env python3
"""Build the hand-test page: embed tests.json into template.html, write build/index.html."""
import json
import pathlib

here = pathlib.Path(__file__).resolve().parent
tests = json.loads((here / "tests.json").read_text())
ids = [t["id"] for g in tests["groups"] for t in g["tests"]]
assert len(ids) == len(set(ids)), "duplicate test id"
data = json.dumps(tests, ensure_ascii=False).replace("<", "\\u003c")
page = (here / "template.html").read_text()
assert "/*TESTS*/null" in page
out = here / "build" / "index.html"
out.parent.mkdir(exist_ok=True)
out.write_text(page.replace("/*TESTS*/null", data))
print(out, len(ids), "tests")
