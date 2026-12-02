#!/usr/bin/env python3
"""Build the Suhina masterplan and open issues page from live upstream data.

Reads upstream/next (ADR 0016, ROADMAP.md, docs/spec front matter), the open issues and pull
requests of suhina-daw/suhina-daw (gh CLI), the fork's branches, and the hand-kept
fork-items.json and scope-map.json beside this file. Writes build/data.json (the snapshot) and
build/index.html (the page). Python standard library and gh only.

    python3 artifacts/masterplan/build.py              # fetch upstream, query GitHub, build
    python3 artifacts/masterplan/build.py --offline    # rebuild the page from build/data.json
"""
import argparse
import datetime as dt
import json
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = "suhina-daw/suhina-daw"
GH = "https://github.com/" + REPO
UPSTREAM = "upstream/next"
BRANCH_PATTERNS = ["suhina/*", "feature/*", "pr/*"]
PATH_RE = re.compile(r"\b((?:crates|apps|devices|docs|scripts|packs|presets)/[\w./-]+)")
REF_RE = re.compile(r"(?:issues/|pull/|#)(\d{2,5})\b")


def run(*cmd, cwd=None, check=True):
    p = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    if check and p.returncode != 0:
        sys.exit(f"failed: {' '.join(cmd)}\n{p.stderr.strip()[:400]}")
    return p.stdout


def git(*args, check=True):
    return run("git", *args, cwd=ROOT, check=check)


def show(path):
    return git("show", f"{UPSTREAM}:{path}", check=False)


# ---------- upstream documents ----------

def front_matter(text):
    m = re.match(r"---\n(.*?)\n---\n", text, re.S)
    out, key = {}, None
    if not m:
        return out
    for line in m.group(1).splitlines():
        if re.match(r"^\s+- ", line) and key:
            out.setdefault(key, []).append(line.strip()[2:].strip())
        elif ":" in line and not line.startswith(" "):
            key, _, val = line.partition(":")
            key = key.strip()
            out[key] = val.strip() if val.strip() else []
    return out


def strip_md(s):
    s = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", s)
    return re.sub(r"[*`]", "", s).strip()


def refs(s):
    return sorted({int(n) for n in REF_RE.findall(s)})


def parse_adr():
    text = show("docs/decisions/0016-scope.md")
    fm = front_matter(text)
    tiers, tier = [], None
    for line in text.splitlines():
        h = re.match(r"^### The (\w+) tier: (.*)", line)
        if h:
            tier = {"name": h.group(1).capitalize() + " tier", "why": h.group(2).strip(), "items": []}
            tiers.append(tier)
            continue
        if line.startswith("### "):
            tier = None
            continue
        r = re.match(r"^\|\s*(\d+)\s*\|(.*)\|\s*([^|]*)\|(.*)\|\s*$", line)
        if tier is not None and r:
            item = r.group(2).strip()
            name = re.match(r"\*\*(.+?)\*\*", item)
            tier["items"].append({
                "n": int(r.group(1)),
                "name": strip_md(name.group(1)) if name else strip_md(item.split(":")[0]),
                "text": strip_md(item),
                "size": r.group(3).strip(),
                "why": strip_md(r.group(4)),
                "refs": refs(item + r.group(4)),
                "specs": re.findall(r"docs/spec/([\w-]+)\.md", item),
            })
    return {"status": fm.get("status", ""), "built": fm.get("built", ""),
            "last_verified": fm.get("last_verified", ""), "tiers": [t for t in tiers if t["items"]]}


def parse_roadmap():
    text = show("ROADMAP.md")
    miles = []
    for line in text.splitlines():
        r = re.match(r"^\|\s*(M\d+)\s*\|(.*)\|(.*)\|\s*$", line)
        if r:
            miles.append({"id": r.group(1), "name": strip_md(r.group(2)).split(":")[0],
                          "text": strip_md(r.group(2)), "status": strip_md(r.group(3)),
                          "refs": refs(r.group(2) + r.group(3))})
    nxt = []
    m = re.search(r"^## Next.*?\n(.*?)^## ", text, re.S | re.M)
    if m:
        for block in re.split(r"\n(?=\d+\. )", m.group(1)):
            b = re.match(r"(\d+)\. (.*)", block.strip(), re.S)
            if b:
                body = " ".join(b.group(2).split())
                nxt.append({"n": int(b.group(1)), "text": strip_md(body), "refs": refs(body),
                            "specs": re.findall(r"docs/spec/([\w-]+)\.md", body)})
    return {"milestones": miles, "next": nxt}


def parse_specs():
    names = git("ls-tree", "--name-only", UPSTREAM, "docs/spec/").split()
    specs = []
    for path in names:
        if not path.endswith(".md") or path.endswith("README.md"):
            continue
        text = show(path)
        fm = front_matter(text)
        st = re.search(r"^- \*\*Status:\*\*\s*(.+?)(?:\n(?!\s)|\n\s*\n)", text, re.M | re.S)
        covers = fm.get("covers") if isinstance(fm.get("covers"), list) else []
        specs.append({
            "name": Path(path).stem, "status": fm.get("status", ""), "built": fm.get("built", "") or "",
            "verified": fm.get("last_verified", ""), "about": strip_md(fm.get("description", "") or "")[:220],
            "line": strip_md(" ".join(st.group(1).split()))[:300] if st else "",
            "covers": covers, "refs": refs(text),
        })
    return specs


# ---------- GitHub ----------

def gh_json(*args):
    out = run("gh", *args, check=False)
    try:
        return json.loads(out) if out.strip() else []
    except json.JSONDecodeError:
        return []


def fetch_issues():
    raw = run("gh", "api", "--paginate", f"repos/{REPO}/issues?state=open&per_page=100",
              "--jq", ".[] | select(.pull_request == null) | {number, title, body, updated_at, created_at,"
              " user: .user.login, labels: [.labels[].name], assignees: [.assignees[].login],"
              " type: .type.name, comments, subs: .sub_issues_summary.total}")
    issues = [json.loads(line) for line in raw.splitlines() if line.strip()]
    for i in issues:
        body = i.pop("body") or ""
        i["paths"] = sorted(set(PATH_RE.findall(body)))[:40]
        i["refs"] = [n for n in refs(body) if n != i["number"]][:20]
    return issues


def fetch_ready():
    """Board Status (Backlog/Ready/In progress) needs the read:project token scope."""
    q = """query($c:String){repository(owner:"suhina-daw",name:"suhina-daw"){issues(states:OPEN,first:100,after:$c){
      pageInfo{hasNextPage endCursor} nodes{number projectItems(first:5){nodes{fieldValueByName(name:"Status"){
      ... on ProjectV2ItemFieldSingleSelectValue{name}}}}}}}}"""
    status, cursor = {}, None
    for _ in range(20):
        args = ["gh", "api", "graphql", "-f", "query=" + q] + (["-f", f"c={cursor}"] if cursor else [])
        p = subprocess.run(args, capture_output=True, text=True)
        if p.returncode != 0:
            return None
        data = json.loads(p.stdout)["data"]["repository"]["issues"]
        for n in data["nodes"]:
            vals = [x["fieldValueByName"]["name"] for x in n["projectItems"]["nodes"] if x.get("fieldValueByName")]
            if vals:
                status[n["number"]] = vals[0]
        if not data["pageInfo"]["hasNextPage"]:
            break
        cursor = data["pageInfo"]["endCursor"]
    return status


def fetch_prs():
    prs = gh_json("pr", "list", "-R", REPO, "-s", "open", "-L", "300", "--json",
                  "number,title,author,isDraft,labels,assignees,updatedAt,headRefName,files,closingIssuesReferences,reviewDecision")
    out = []
    for p in prs:
        out.append({
            "number": p["number"], "title": p["title"], "user": p["author"]["login"],
            "draft": p["isDraft"], "labels": [x["name"] for x in p["labels"]],
            "assignees": [x["login"] for x in p["assignees"]], "updated_at": p["updatedAt"],
            "head": p["headRefName"], "files": [f["path"] for f in p["files"]],
            "closes": [c["number"] for c in p["closingIssuesReferences"]], "review": p.get("reviewDecision") or "",
        })
    return out


# ---------- fork ----------

def fork_branches(ignore):
    refs_out = git("for-each-ref", "--format=%(refname)", *[f"refs/heads/{p}" for p in BRANCH_PATTERNS],
                   *[f"refs/remotes/origin/{p}" for p in BRANCH_PATTERNS])
    names = {}
    for r in refs_out.split():
        short = r.split("refs/heads/", 1)[-1] if r.startswith("refs/heads/") else r.split("refs/remotes/origin/", 1)[1]
        names.setdefault(short, {})["local" if r.startswith("refs/heads/") else "origin"] = r
    out = []
    for name, rr in sorted(names.items()):
        tip = rr.get("local") or rr["origin"]
        sha = git("rev-parse", "--short=8", tip).strip()
        pushed = "origin" in rr and git("rev-parse", rr["origin"]).strip() == git("rev-parse", tip).strip()
        behind, ahead = git("rev-list", "--left-right", "--count", f"{UPSTREAM}...{tip}").split()
        mb = git("merge-base", UPSTREAM, tip).strip()
        files = [f for f in git("diff", "--name-only", mb, tip).split() if f not in ignore]
        subj, date = git("log", "-1", "--format=%s%x09%cs", tip).strip().split("\t")
        out.append({"name": name, "sha": sha, "ahead": int(ahead), "behind": int(behind), "pushed": pushed,
                    "local_only": "origin" not in rr, "files": files, "last": subj, "date": date})
    return out


def touches(paths, files):
    """Paths an issue names that a branch changes: a named file exactly, or a directory three levels deep or more."""
    hits = []
    for p in paths:
        p = p.rstrip("/.,")
        if "." in p.rsplit("/", 1)[-1]:
            if p in files:
                hits.append(p)
        elif p.count("/") >= 2 and any(f.startswith(p + "/") for f in files):
            hits.append(p + "/")
    return sorted(set(hits))


PRIMARY = "suhina/tablet"


def is_ancestor(a, b):
    return subprocess.run(["git", "merge-base", "--is-ancestor", a, b], cwd=ROOT).returncode == 0


def merged_into(branches, ignore):
    """Branches already inside the primary fork branch get no overlap list of their own; branches built
    on top of it are compared by their own files beyond it."""
    prim = next((x for x in branches if x["name"] == PRIMARY), None)
    for b in branches:
        if b["ahead"] == 0:
            b["merged_into"] = "(no commits yet)"
        elif prim and b is not prim and is_ancestor(b["sha"], prim["sha"]):
            b["merged_into"] = PRIMARY
        elif prim and b is not prim and is_ancestor(prim["sha"], b["sha"]):
            b["on_top_of"] = PRIMARY
            b["files"] = [f for f in git("diff", "--name-only", prim["sha"], b["sha"]).split() if f not in ignore]


def overlaps(branches, issues, prs, fork_items):
    res = []
    area_of = {}
    for it in fork_items:
        for b in it["branches"]:
            area_of.setdefault(b, set()).update(it["areas"])
    for b in branches:
        if b.get("merged_into"):
            continue
        fs = set(b["files"])
        hit_prs = []
        for p in prs:
            if p["head"] == b["name"] or b["name"].endswith(p["head"]):
                continue
            shared = sorted(fs & set(p["files"]))
            if shared:
                hit_prs.append({"number": p["number"], "n": len(shared), "files": shared[:8]})
        hit_issues = []
        for i in issues:
            t = touches(i["paths"], fs)
            if t:
                hit_issues.append({"number": i["number"], "n": len(t), "files": t[:6]})
        areas = sorted(area_of.get(b["name"], set()))
        area_issues = [i["number"] for i in issues if set(i["labels"]) & set(areas)]
        res.append({"branch": b["name"], "prs": sorted(hit_prs, key=lambda x: -x["n"]),
                    "issues": sorted(hit_issues, key=lambda x: -x["n"]), "areas": areas, "area_issues": area_issues})
    return res


def link_items(adr, roadmap, specs, issues, prs, scope):
    spec_status = {s["name"]: s for s in specs}
    for tier in adr["tiers"]:
        for it in tier["items"]:
            hint = scope["items"].get(str(it["n"]), {})
            pat = re.compile(hint.get("match", "$^"), re.I)
            areas = set(hint.get("areas", []))
            linked = set(it["refs"])
            for i in issues + prs:
                ia = {l for l in i["labels"] if l.startswith("area:")} | ({"chore"} & set(i["labels"]))
                if pat.search(i["title"]) and (not ia or ia & areas):
                    linked.add(i["number"])
            it["linked"] = sorted(linked)
            it["specs"] = sorted(set(it["specs"]) | set(hint.get("specs", [])))
            it["spec_state"] = [{"name": s, "status": spec_status.get(s, {}).get("status", "missing")} for s in it["specs"]]
            it["areas"] = sorted(areas)
    for s in specs:
        cov = set(s["covers"])
        s["open"] = sorted({i["number"] for i in issues if f"docs/spec/{s['name']}.md" in i["paths"]}
                           | {p["number"] for p in prs if f"docs/spec/{s['name']}.md" in p["files"] or cov & set(p["files"])})


def collect():
    run("git", "fetch", "-q", "upstream", "next", cwd=ROOT, check=False)
    run("git", "fetch", "-q", "origin", cwd=ROOT, check=False)
    scope = json.loads((HERE / "scope-map.json").read_text())
    fork = json.loads((HERE / "fork-items.json").read_text())
    head = git("log", "-1", "--format=%H%x09%s%x09%cI", UPSTREAM).strip().split("\t")
    adr, roadmap, specs = parse_adr(), parse_roadmap(), parse_specs()
    issues, prs, ready = fetch_issues(), fetch_prs(), fetch_ready()
    for i in issues:
        i["ready"] = (ready or {}).get(i["number"], "")
    branches = fork_branches(set(scope.get("overlap_ignore", [])))
    merged_into(branches, set(scope.get("overlap_ignore", [])))
    link_items(adr, roadmap, specs, issues, prs, scope)
    ov = overlaps(branches, issues, prs, fork["items"])
    me = {"xrcstrecords"}
    for b in branches:
        b["nfiles"] = len(b["files"])
        b["files"] = b["files"][:60]
    return {
        "generated": dt.datetime.now(dt.timezone.utc).isoformat(timespec="minutes"),
        "repo": REPO, "next": {"sha": head[0], "subject": head[1], "date": head[2]},
        "ready_known": ready is not None, "adr": adr, "roadmap": roadmap, "specs": specs,
        "issues": issues, "prs": prs, "branches": branches, "overlaps": ov,
        "fork": fork, "ours": sorted({x["number"] for x in issues + prs if x["user"] in me}),
    }


def slim(data):
    """What the page needs; the full snapshot stays in build/data.json."""
    d = json.loads(json.dumps(data))
    for i in d["issues"]:
        i.pop("paths", None)
        i.pop("refs", None)
    for p in d["prs"]:
        p["nfiles"] = len(p.pop("files"))
    for s in d["specs"]:
        s.pop("covers", None)
        s.pop("refs", None)
    for b in d["branches"]:
        b["files"] = b["files"][:25]
    return d


def render(data, out):
    tpl = (HERE / "template.html").read_text()
    blob = json.dumps(slim(data), separators=(",", ":"), ensure_ascii=False).replace("</", "<\\/")
    out.write_text(tpl.replace("/*DATA*/null", blob))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--offline", action="store_true", help="reuse build/data.json")
    ap.add_argument("--out", default=str(HERE / "build"))
    a = ap.parse_args()
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    snap = out / "data.json"
    data = json.loads(snap.read_text()) if a.offline else collect()
    if not a.offline:
        snap.write_text(json.dumps(data, indent=1, ensure_ascii=False))
    render(data, out / "index.html")
    print(f"ok {out/'index.html'}: {len(data['issues'])} issues, {len(data['prs'])} PRs, "
          f"{len(data['branches'])} branches, ready={'yes' if data['ready_known'] else 'no (gh needs read:project)'}")


ROOT = Path(run("git", "rev-parse", "--show-toplevel", cwd=HERE).strip())
if __name__ == "__main__":
    main()
